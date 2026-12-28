// The folder window of Windows for folder.blood. In C, for Blood calls an object of COM only through addresses that nobody checks (`@indirect`, which wants
// `std.Unsafe` in everything that uses this package); here the header of Windows checks each call. Blood's own toolkit does it in the same way.
#define UNICODE
#define COBJMACROS
#include <windows.h>
#include <shobjidl.h>
#include <stdint.h>
#include <string.h>

// The numbers that folder.blood reads.
enum { CHOSEN = 0, CANCELLED = 1, NO_START = 2, NO_WINDOW = 3, NO_PATH = 4 };

static int32_t ask(IFileOpenDialog *window, HWND owner, const wchar_t *title, const wchar_t *start) {
    FILEOPENDIALOGOPTIONS how = 0;
    if (FAILED(IFileOpenDialog_GetOptions(window, &how))) return NO_WINDOW;
    // Without FOS_NOCHANGEDIR the program itself would move into the folder.
    how |= FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR | FOS_PATHMUSTEXIST;
    if (FAILED(IFileOpenDialog_SetOptions(window, how)) || FAILED(IFileOpenDialog_SetTitle(window, title))) return NO_WINDOW;
    if (start[0] != L'\0') {
        IShellItem *first = NULL;
        // In a Linux this starts that Linux.
        if (FAILED(SHCreateItemFromParsingName(start, NULL, &IID_IShellItem, (void **)&first))) return NO_START;
        HRESULT set = IFileOpenDialog_SetFolder(window, first);
        IShellItem_Release(first);
        if (FAILED(set)) return NO_START;
    }
    HRESULT shown = IFileOpenDialog_Show(window, owner);
    if (shown == HRESULT_FROM_WIN32(ERROR_CANCELLED)) return CANCELLED;
    return FAILED(shown) ? NO_WINDOW : CHOSEN;
}

static int32_t path_of(IFileOpenDialog *window, wchar_t *path, uint64_t room) {
    IShellItem *folder = NULL;
    if (FAILED(IFileOpenDialog_GetResult(window, &folder))) return NO_PATH;
    PWSTR name = NULL;
    HRESULT named = IShellItem_GetDisplayName(folder, SIGDN_FILESYSPATH, &name);
    IShellItem_Release(folder);
    if (FAILED(named)) return NO_PATH;
    size_t units = wcslen(name) + 1;
    if (units <= room) memcpy(path, name, units * sizeof(wchar_t));
    CoTaskMemFree(name);
    return units <= room ? CHOSEN : NO_PATH;
}

// Waits until the window is closed. An empty `start` leaves the first folder to Windows.
int32_t workspace_choose_folder(uint64_t owner, const wchar_t *title, const wchar_t *start, wchar_t *path, uint64_t room) {
    if (FAILED(CoInitializeEx(NULL, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE))) return NO_WINDOW;
    int32_t came = NO_WINDOW;
    IFileOpenDialog *window = NULL;
    if (SUCCEEDED(CoCreateInstance(&CLSID_FileOpenDialog, NULL, CLSCTX_INPROC_SERVER, &IID_IFileOpenDialog, (void **)&window))) {
        came = ask(window, (HWND)(uintptr_t)owner, title, start);
        if (came == CHOSEN) came = path_of(window, path, room);
        IFileOpenDialog_Release(window);
    }
    CoUninitialize();
    return came;
}
