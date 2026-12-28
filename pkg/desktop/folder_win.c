// The folder window of Windows for folder.blood. In C, for Blood calls an object of COM only through addresses that nobody checks (`@indirect`, which wants
// `std.Unsafe` in everything that uses this package); here the header of Windows checks each call. Blood's own toolkit does it in the same way.
#define UNICODE
#define COBJMACROS
#include <windows.h>
#include <shobjidl.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

// The numbers that folder.blood reads.
enum { CHOSEN = 0, CANCELLED = 1, NO_START = 2, NO_WINDOW = 3, NO_PATH = 4, WAITING = 5 };

// The longest path of Windows (learn.microsoft.com, "Maximum Path Length Limitation").
enum { LONGEST = 32768 };

// One window on a thread of its own, so that nobody has to wait for a window or a Linux that hangs. `holders`: this thread and whoever asked; the last one
// frees it. `left`: whoever asked is gone.
typedef struct {
    HWND owner;
    DWORD thread;
    volatile LONG holders, left, came;
    wchar_t title[128], start[LONGEST], path[LONGEST];
} Asked;

static void let_go(Asked *asked) {
    if (InterlockedDecrement(&asked->holders) == 0) free(asked);
}

static int32_t ask(IFileOpenDialog *window, Asked *asked) {
    FILEOPENDIALOGOPTIONS how = 0;
    if (FAILED(IFileOpenDialog_GetOptions(window, &how))) return NO_WINDOW;
    // Without FOS_NOCHANGEDIR the program itself would move into the folder.
    how |= FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR | FOS_PATHMUSTEXIST;
    if (FAILED(IFileOpenDialog_SetOptions(window, how)) || FAILED(IFileOpenDialog_SetTitle(window, asked->title))) return NO_WINDOW;
    if (asked->start[0] != L'\0') {
        IShellItem *first = NULL;
        // In a Linux this starts that Linux.
        if (FAILED(SHCreateItemFromParsingName(asked->start, NULL, &IID_IShellItem, (void **)&first))) return NO_START;
        HRESULT set = IFileOpenDialog_SetFolder(window, first);
        IShellItem_Release(first);
        if (FAILED(set)) return NO_START;
    }
    if (asked->left) return CANCELLED;
    HRESULT shown = IFileOpenDialog_Show(window, asked->owner);
    if (shown == HRESULT_FROM_WIN32(ERROR_CANCELLED)) return CANCELLED;
    return FAILED(shown) ? NO_WINDOW : CHOSEN;
}

static int32_t path_of(IFileOpenDialog *window, wchar_t *path) {
    IShellItem *folder = NULL;
    if (FAILED(IFileOpenDialog_GetResult(window, &folder))) return NO_PATH;
    PWSTR name = NULL;
    HRESULT named = IShellItem_GetDisplayName(folder, SIGDN_FILESYSPATH, &name);
    IShellItem_Release(folder);
    if (FAILED(named)) return NO_PATH;
    size_t units = wcslen(name) + 1;
    if (units <= LONGEST) memcpy(path, name, units * sizeof(wchar_t));
    CoTaskMemFree(name);
    return units <= LONGEST ? CHOSEN : NO_PATH;
}

static DWORD WINAPI on_own_thread(void *given) {
    Asked *asked = given;
    LONG came = NO_WINDOW;
    if (SUCCEEDED(CoInitializeEx(NULL, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE))) {
        IFileOpenDialog *window = NULL;
        if (SUCCEEDED(CoCreateInstance(&CLSID_FileOpenDialog, NULL, CLSCTX_INPROC_SERVER, &IID_IFileOpenDialog, (void **)&window))) {
            came = ask(window, asked);
            if (came == CHOSEN) came = path_of(window, asked->path);
            IFileOpenDialog_Release(window);
        }
        CoUninitialize();
    }
    InterlockedExchange(&asked->came, came);
    let_go(asked);
    return 0;
}

// Opens the window and does not wait. An empty `start` leaves the first folder to Windows. 0: not done.
uint64_t workspace_ask_folder(uint64_t owner, const wchar_t *title, const wchar_t *start) {
    Asked *asked = calloc(1, sizeof *asked);
    if (asked == NULL) return 0;
    asked->owner = (HWND)(uintptr_t)owner;
    asked->holders = 2;
    asked->came = WAITING;
    HANDLE thread = NULL;
    if (wcscpy_s(asked->title, 128, title) == 0 && wcscpy_s(asked->start, LONGEST, start) == 0) {
        thread = CreateThread(NULL, 0, on_own_thread, asked, CREATE_SUSPENDED, &asked->thread);
    }
    if (thread == NULL) { free(asked); return 0; }
    ResumeThread(thread);
    CloseHandle(thread);
    return (uint64_t)(uintptr_t)asked;
}

// WAITING, or what came of it; after that `given` is gone.
int32_t workspace_folder_came(uint64_t given, wchar_t *path, uint64_t room) {
    Asked *asked = (Asked *)(uintptr_t)given;
    LONG came = InterlockedCompareExchange(&asked->came, 0, 0);
    if (came == WAITING) return WAITING;
    if (came == CHOSEN && wcscpy_s(path, (size_t)room, asked->path) != 0) came = NO_PATH;
    let_go(asked);
    return came;
}

static BOOL CALLBACK close_one(HWND window, LPARAM unused) {
    (void)unused;
    // The class of all dialogs (learn.microsoft.com, "About Window Classes", "System Classes").
    if (GetClassLongPtrW(window, GCW_ATOM) == 32770) PostMessageW(window, WM_CLOSE, 0, 0);
    return TRUE;
}

// Nobody asks any more. The window and a question in front of it get the word to close, as with Escape, and nobody waits for that: Windows leaves it open when
// its owner goes, and ends its thread with the program. `given` is gone after this.
void workspace_leave_folder(uint64_t given) {
    Asked *asked = (Asked *)(uintptr_t)given;
    InterlockedExchange(&asked->left, 1);
    EnumThreadWindows(asked->thread, close_one, 0);
    let_go(asked);
}
