// Sees to it that the file is chosen in the folder that Windows has just opened, for `show` in open.blood (#1043). The first time after signing in, Windows answers "done"
// before its Explorer can choose anything: 10 of 10 fresh machines, also in the way of Chromium and Firefox, and when it is called twice at once (hmdfrds/workspace-evidence,
// docs/design/trials/105-real-hands). So a thread of its own looks whether something is chosen there, and chooses it while nothing is, in the very window that it looked at
// (`IShellView::SelectItem`). The call that opens the folder would open it again when the person closes it between the look and the call. How a window of Explorer is asked
// for what it shows: learn.microsoft.com, "IShellWindows interface" and "IFolderView::ItemCount".
// Test: app/folder.ps1 with the built program, on a machine of GitHub, which is always a fresh one.
#define UNICODE
#define COBJMACROS
#include <windows.h>
#include <shlobj.h>
#include <shobjidl.h>
#include <exdisp.h>
#include <stdlib.h>
#include <string.h>

// In milliseconds. On 7 fresh machines the file was chosen 3.0 to 5.3 s after the click, and about 2 s of that are over when Windows answers. Three times what is left, for a slow
// disk; longer, and the list could jump under somebody who has begun to look through it.
enum { EVERY = 250, MOST = 10000 };

typedef enum { ELSEWHERE, NOTHING, SOMETHING } Seen;

// Does this window show the folder, and is anything chosen in it? If nothing is, the file gets chosen.
static Seen seen_in(IDispatch *window, IShellItem *folder, PCUITEMID_CHILD file) {
    Seen seen = ELSEWHERE;
    IServiceProvider *service = NULL;
    IShellBrowser *browser = NULL;
    IShellView *view = NULL;
    IFolderView *list = NULL;
    IShellItem *here = NULL;
    int order = 1, count = 0;
    if (SUCCEEDED(IDispatch_QueryInterface(window, &IID_IServiceProvider, (void **)&service))
        && SUCCEEDED(IServiceProvider_QueryService(service, &SID_STopLevelBrowser, &IID_IShellBrowser, (void **)&browser))
        && SUCCEEDED(IShellBrowser_QueryActiveShellView(browser, &view))
        && SUCCEEDED(IShellView_QueryInterface(view, &IID_IFolderView, (void **)&list))
        && SUCCEEDED(IFolderView_GetFolder(list, &IID_IShellItem, (void **)&here))
        // Canonical: a folder has a short and a long name.
        && SUCCEEDED(IShellItem_Compare(here, folder, SICHINT_CANONICAL, &order)) && order == 0
        && SUCCEEDED(IFolderView_ItemCount(list, SVGIO_SELECTION, &count))) seen = count > 0 ? SOMETHING : NOTHING;
    // Whether it worked shows the next look.
    if (seen == NOTHING) IShellView_SelectItem(view, file, SVSI_SELECT | SVSI_FOCUSED | SVSI_ENSUREVISIBLE | SVSI_DESELECTOTHERS);
    if (here) IShellItem_Release(here);
    if (list) IFolderView_Release(list);
    if (view) IShellView_Release(view);
    if (browser) IShellBrowser_Release(browser);
    if (service) IServiceProvider_Release(service);
    return seen;
}

static Seen seen_in_all(IShellWindows *windows, IShellItem *folder, PCUITEMID_CHILD file) {
    Seen seen = ELSEWHERE;
    long count = 0;
    if (FAILED(IShellWindows_get_Count(windows, &count))) return ELSEWHERE;
    for (long ix = 0; ix < count && seen != SOMETHING; ix++) {
        VARIANT at = { .vt = VT_I4, .lVal = ix };
        IDispatch *window = NULL;
        // S_FALSE and no window: it has just been closed.
        if (FAILED(IShellWindows_Item(windows, at, &window)) || window == NULL) continue;
        Seen one = seen_in(window, folder, file);
        if (one > seen) seen = one;
        IDispatch_Release(window);
    }
    return seen;
}

static DWORD WINAPI until_chosen(void *given) {
    wchar_t *path = given;
    if (SUCCEEDED(CoInitializeEx(NULL, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE))) {
        PIDLIST_ABSOLUTE place = ILCreateFromPathW(path);
        IShellItem *file = NULL, *folder = NULL;
        IShellWindows *windows = NULL;
        if (place && SUCCEEDED(SHCreateItemFromIDList(place, &IID_IShellItem, (void **)&file)) && SUCCEEDED(IShellItem_GetParent(file, &folder))
            && SUCCEEDED(CoCreateInstance(&CLSID_ShellWindows, NULL, CLSCTX_ALL, &IID_IShellWindows, (void **)&windows))) {
            for (int waited = 0; waited < MOST; waited += EVERY) {
                Sleep(EVERY);
                if (seen_in_all(windows, folder, ILFindLastID(place)) == SOMETHING) break;
            }
        }
        if (windows) IShellWindows_Release(windows);
        if (folder) IShellItem_Release(folder);
        if (file) IShellItem_Release(file);
        ILFree(place);
        CoUninitialize();
    }
    free(path);
    return 0;
}

// Does not wait. Without a thread it stays as Windows left it: the folder is open.
void workspace_until_chosen(const wchar_t *path) {
    wchar_t *own = _wcsdup(path);
    if (own == NULL) return;
    HANDLE thread = CreateThread(NULL, 0, until_chosen, own, 0, NULL);
    if (thread == NULL) free(own); else CloseHandle(thread);
}
