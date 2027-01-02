// Pages of Microsoft's browser part (WebView2) as child windows inside of a window of Blood, for browser.blood (#1153).
//
// It decides nothing that a person would notice: each call back of the browser copies what it heard into the queue and wakes the window, which reads it in its next turn.
// The call backs stand in heard_win.c.
// Everything runs on the thread of the window, for WebView2 "must be created on a UI thread that uses a message pump" and answers there (learn.microsoft.com, "Threading model for WebView2 apps").
//
// Blood draws above all child windows (its picture is the topmost layer, pkg/ui/win/shell_win.c:3218 of v0.0.28), so it paints over a page that opens, and Lead stays in sight over one. Only
// the mouse does not know that, hence `cut`.
//
// What was tried in a real window, with a real mouse, real keys and real input methods: workspace-evidence, docs/design/trials/1153-window ("the trial" below). Tests: browser_live_tests.blood, keys_live_tests.blood.
#include "browser_win.h"

// Of our procedure on the window.
enum { OURS = 1153 };

struct Workspace_views g;
#define fetch workspace_view_fetch

// --- A view opens ---
// The browser has to be told, or a page that moves goes on with it: 750 to 892 million cycles of the processor in a second, and 6 to 16 when it knows
// (workspace-evidence, rounds/custom-pages/study/08).
static void tell_seen(View *v) { if (v->controller) ICoreWebView2Controller_put_IsVisible(v->controller, !v->hidden && !g.away); }

static void lay(View *v, RECT to) {
    v->laid = to;
    if (!v->host) return;
    if (v->hidden) { tell_seen(v); ShowWindow(v->host, SW_HIDE); return; }
    int w = to.right - to.left, h = to.bottom - to.top;
    SetWindowPos(v->host, NULL, to.left, to.top, w, h, SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW);
    if (v->controller) ICoreWebView2Controller_put_Bounds(v->controller, ((RECT){ 0, 0, w, h }));
    tell_seen(v);
}

static HRESULT settings(ICoreWebView2 *page) {
    ICoreWebView2Settings *any = NULL; ICoreWebView2Settings8 *set = NULL;
    HRESULT how = ICoreWebView2_get_Settings(page, &any);
    if (FAILED(how)) return how;
#define OFF(WHAT) if (SUCCEEDED(how)) how = ICoreWebView2Settings8_put_##WHAT(set, FALSE)
    if (SUCCEEDED(how = ICoreWebView2Settings_QueryInterface(any, &IID_ICoreWebView2Settings8, (void **)&set))) {
        OFF(AreDevToolsEnabled);
        OFF(IsZoomControlEnabled);
        OFF(IsPinchZoomEnabled);
        OFF(IsStatusBarEnabled);
        OFF(AreBrowserAcceleratorKeysEnabled);
        // What is typed belongs to the workspace, not to a store of the browser.
        OFF(IsPasswordAutosaveEnabled);
        OFF(IsGeneralAutofillEnabled);
        // The check of addresses by Microsoft. 20 of 24 ends took over 6 s with it (workspace-evidence, rounds/custom-pages/study/08), and our pages have no address that it could know.
        OFF(IsReputationCheckingRequired);
        ICoreWebView2Settings8_Release(set);
    }
#undef OFF
    ICoreWebView2Settings_Release(any);
    return how;
}

// Everything that a view needs. The first thing that Windows refuses is why it has failed. Nothing is taken off again: `Close` "releases the associated references to any associated event handlers".
static HRESULT equip(View *v) {
    EventRegistrationToken unused;
    HRESULT how;
    ICoreWebView2_22 *page = NULL;
    wchar_t to[300];
#define TRY(CALL) if (FAILED(how = (CALL))) return how
    TRY(ICoreWebView2Controller_get_CoreWebView2(v->controller, &v->page));
    TRY(settings(v->page));
    TRY(ICoreWebView2_add_WebMessageReceived(v->page, (void *)&v->ears[TOLD], &unused));
    TRY(ICoreWebView2_add_ProcessFailed(v->page, (void *)&v->ears[BROKE], &unused));
    TRY(ICoreWebView2_add_NavigationStarting(v->page, (void *)&v->ears[STARTS], &unused));
    TRY(ICoreWebView2_add_ContentLoading(v->page, (void *)&v->ears[LOADS], &unused));
    TRY(ICoreWebView2_add_NewWindowRequested(v->page, (void *)&v->ears[WINDOW], &unused));
    TRY(ICoreWebView2_add_PermissionRequested(v->page, (void *)&v->ears[MAY], &unused));
    TRY(ICoreWebView2_add_WebResourceRequested(v->page, (void *)&v->ears[WANTS], &unused));
    TRY(ICoreWebView2Controller_add_AcceleratorKeyPressed(v->controller, (void *)&v->ears[PRESSED], &unused));
    TRY(ICoreWebView2Controller_add_GotFocus(v->controller, (void *)&v->ears[GOT], &unused));
    TRY(ICoreWebView2Controller_add_MoveFocusRequested(v->controller, (void *)&v->ears[TABBED], &unused));
    TRY(ICoreWebView2_QueryInterface(v->page, &IID_ICoreWebView2_22, (void **)&page));
    swprintf(to, 300, L"%ls/*", v->origin);
    how = ICoreWebView2_22_AddWebResourceRequestedFilterWithRequestSourceKinds(page, to, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL, COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL);
    ICoreWebView2_22_Release(page);
    if (FAILED(how)) return how;
    lay(v, v->at);
    swprintf(to, 300, L"%ls/", v->origin);
    TRY(ICoreWebView2_Navigate(v->page, to));
#undef TRY
    return S_OK;
}

static HRESULT STDMETHODCALLTYPE made(Ear *me, HRESULT how, ICoreWebView2Controller *controller) {
    View *v = me->view;
    if (v->closed) return S_OK;              // somebody left while it opened. Nobody else holds it, so it is closed when the browser lets go of it
    if (SUCCEEDED(how) && controller) {
        v->controller = controller; ICoreWebView2Controller_AddRef(controller);
        how = equip(v);
    }
    UINT32 pid = 0;
    if (SUCCEEDED(how) && v->page) ICoreWebView2_get_BrowserProcessId(v->page, &pid);
    if (SUCCEEDED(how)) workspace_view_put(READY, v, pid); else workspace_view_fail(v, how);
    // They were given to it while it opened, and there was nothing that could take them.
    if (g.keys == v->n) PostMessageW(g.window, KEYS_TO_PAGE, v->n, 0);
    return S_OK;
}
TABLE(made, CreateCoreWebView2ControllerCompleted);

static void make(View *v) {
    v->env = g.env; ICoreWebView2Environment_AddRef(v->env);
    HRESULT how = ICoreWebView2Environment_CreateCoreWebView2Controller(v->env, v->host, (void *)&v->ears[MADE]);
    if (FAILED(how)) workspace_view_fail(v, how);
}

// --- The browser part ---
//
//     NOBODY ──a view opens──▶ ASKING ──▶ THERE ──the last view closes, or it breaks down──▶ NOBODY
//                                 └── it fails, or the last view closes ──▶ NOBODY
// A view that has failed is closed at the next message. One that opens before the last of them is, is made with the environment whose browser broke down, and that starts another browser.
// So whoever closes the page and opens it again asks anew, also when an answer never came.
static void forget(void) { if (g.env) { ICoreWebView2Environment_Release(g.env); g.env = NULL; } g.browser = NOBODY; }

static void nobody(HRESULT how) { g.browser = NOBODY; for (View *v = g.views; v; v = v->next) if (!v->env) workspace_view_fail(v, how); }

static HRESULT STDMETHODCALLTYPE there(Ear *me, HRESULT how, ICoreWebView2Environment *env) {
    (void)me;
    if (g.browser != ASKING) return S_OK;       // nobody waits any more, or an earlier question was answered too
    if (FAILED(how) || !env) { nobody(FAILED(how) ? how : E_FAIL); return S_OK; }
    g.env = env; ICoreWebView2Environment_AddRef(env);
    g.browser = THERE;
    for (View *v = g.views; v; v = v->next) if (!v->env && !v->failed) make(v);
    return S_OK;
}
TABLE(there, CreateCoreWebView2EnvironmentCompleted);
static Ear there_ear = { &there_table, NULL };

static HRESULT environment(Ear *ear) {
    // Only by its full path, and what it needs itself from its own folder or from Windows: none of the same name elsewhere is ever taken.
    HMODULE loader = LoadLibraryExW(g.loader, NULL, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!loader) return HRESULT_FROM_WIN32(GetLastError());
    HRESULT (STDAPICALLTYPE *create)(PCWSTR, PCWSTR, ICoreWebView2EnvironmentOptions *, ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler *) = (void *)GetProcAddress(loader, "CreateCoreWebView2EnvironmentWithOptions");
    return create ? create(NULL, g.store, NULL, (void *)ear) : E_NOTIMPL;
}

// The first time after Windows has started, the browser part is read from the disk, and its caller stands still for 0.4 to 3.3 s (11 of 11 machines in the trial). So a thread of its own goes first and throws
// away what it gets; after it the thread of the window needs 0.13 to 0.18 s. With an unseen page on that thread it would be 0.1 s: not worth a second browser for 0.05 s once a day.
static HRESULT STDMETHODCALLTYPE warmed(Ear *me, HRESULT how, ICoreWebView2Environment *env) { (void)me; (void)how; (void)env; PostQuitMessage(0); return S_OK; }
TABLE(warmed, CreateCoreWebView2EnvironmentCompleted);
static Ear warmed_ear = { &warmed_table, NULL };
static DWORD WINAPI warm(void *window) {
    if (SUCCEEDED(CoInitializeEx(NULL, COINIT_APARTMENTTHREADED))) {
        if (SUCCEEDED(environment(&warmed_ear))) for (MSG m; GetMessageW(&m, NULL, 0, 0) > 0;) DispatchMessageW(&m);
        CoUninitialize();
    }
    PostMessageW(window, WARMED, 0, 0);
    return 0;
}

static void ask(void) {
    g.browser = ASKING;
    if (!g.ahead) {
        HANDLE thread = CreateThread(NULL, 0, warm, g.window, 0, NULL);
        if (thread) { g.ahead = GetTickCount64(); g.warming = TRUE; CloseHandle(thread); return; }
    }
    // WARMED goes on. After 30 s [choice] nobody waits for it any more: it took 15 s at most in the trial.
    if (g.warming && GetTickCount64() - g.ahead < 30000) return;
    HRESULT how = environment(&there_ear);
    if (FAILED(how)) nobody(how);
}

static LRESULT CALLBACK host_heard(HWND host, UINT code, WPARAM w, LPARAM l) {
    if (code == WM_ERASEBKGND) return 1;            // the page fills all of it, and a white ground would flash
    if (code == WM_PARENTNOTIFY && (LOWORD(w) == WM_LBUTTONDOWN || LOWORD(w) == WM_RBUTTONDOWN || LOWORD(w) == WM_MBUTTONDOWN || LOWORD(w) == WM_POINTERDOWN)) {
        View *v = view_of((uint32_t)GetWindowLongPtrW(host, GWLP_USERDATA));
        if (v) { v->pressed = GetTickCount64(); v->press = ++g.presses; g.down = FALSE; }
    }
    return DefWindowProcW(host, code, w, l);
}

// --- What the window asks for ---
void workspace_view_open(uint32_t n, const wchar_t *origin, int32_t x, int32_t y, int32_t w, int32_t h) {
    if (!g.window || !n || view_of(n)) return;
    if (wcslen(origin) > 290) { workspace_view_no(n, E_INVALIDARG); return; }
    View *v = fetch(sizeof *v);
    v->counted = 1; v->n = n; v->at = v->laid = (RECT){ x, y, x + w, y + h };
    v->origin = _wcsdup(origin); if (!v->origin) abort();
    for (int ix = 0; ix < EARS; ix++) v->ears[ix] = (Ear){ ix == MADE ? &made_table : workspace_view_ears[ix], v };
    v->next = g.views; g.views = v;
    // In sight from its start: one that is made unseen can stay blank (MicrosoftEdge/WebView2Feedback 5673). Blood paints over it until it has drawn.
    v->host = CreateWindowExW(0, L"WorkspacePage", L"", WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS, x, y, w, h, g.window, NULL, GetModuleHandleW(NULL), NULL);
    if (!v->host) { workspace_view_fail(v, HRESULT_FROM_WIN32(GetLastError())); return; }
    SetWindowLongPtrW(v->host, GWLP_USERDATA, n);
    if (g.browser == THERE) make(v); else if (g.browser == NOBODY) ask();
}

static BOOL has_keys(const View *v) { HWND now = GetFocus(); return v->host && now && (now == v->host || IsChild(v->host, now)); }

void workspace_view_place(uint32_t n, int32_t x, int32_t y, int32_t w, int32_t h, uint32_t seen) {
    View *v = view_of(n);
    if (!v) return;
    v->at = (RECT){ x, y, x + w, y + h };
    if (EqualRect(&v->at, &v->laid) && v->hidden == !seen) return;
    // As in `cover`: an unseen page hears no key, and gets none that were on their way to it.
    if (!seen && (g.keys == v->n || has_keys(v))) workspace_view_to_window();
    v->hidden = !seen;
    lay(v, v->at);
}

// The place where a part of Blood lies over the page, in the pixels of the page, with the round corners of that part (`round`: across). It is cut out of the child window, so a press there reaches
// Blood. Rectangular, the ground of the window would show in the corners (the trial). Without a width nothing is cut out.
void workspace_view_cut(uint32_t n, int32_t x, int32_t y, int32_t w, int32_t h, int32_t round) {
    View *v = view_of(n);
    RECT part = { x, y, x + w, y + h };
    // Said again with every picture of the window, and a page is drawn anew when it is cut.
    if (!v || !v->host || (EqualRect(&part, &v->part) && round == v->round)) return;
    v->part = part; v->round = round;
    HRGN rest = NULL;
    if (w > 0 && h > 0) {
        HRGN out = CreateRoundRectRgn(x, y, x + w + 1, y + h + 1, round, round);
        rest = CreateRectRgn(0, 0, 32000, 32000);               // larger than any screen, so a new size needs no new region
        CombineRgn(rest, rest, out, RGN_DIFF);
        DeleteObject(out);
    }
    SetWindowRgn(v->host, rest, TRUE);                          // Windows owns it from here on
}

// Something of ours lies over the whole page, such as Search: no key and no press reaches it. The keys go first, for Windows takes them from a window that it disables and gives them to nobody.
void workspace_view_cover(uint32_t n, uint32_t covered) {
    View *v = view_of(n);
    if (!v || v->covered == (BOOL)covered) return;
    v->covered = (BOOL)covered;
    if (covered) workspace_view_to_window();
    if (v->host) EnableWindow(v->host, !covered);
}

// Posted for the page: inside of WM_SETFOCUS it broke input methods in 10 of 20 cases (MicrosoftEdge/WebView2Feedback 5799).
// `g.keys` names only a page that one sees and that nothing covers: `place` and `cover` take it away. Else the browser, which gives the keys to its own windows a moment later, would leave them in a deaf page.
void workspace_view_keys(uint32_t n) {
    View *v = view_of(n);
    if (!v || v->covered || v->hidden) { workspace_view_to_window(); return; }
    g.keys = n;
    PostMessageW(g.window, KEYS_TO_PAGE, n, 0);
}

// The keys of our window that lead into this page now, such as Esc while Search lies over it. They change hands at the key itself: in our next turn a letter that comes at once is Blood's already, and is lost
// (0 of 20 words were whole in the trial, and 20 of 20 this way).
void workspace_view_leads(uint32_t n, const uint32_t *keys, uint64_t many) {
    g.led = n; g.many_leads = many < 4 ? many : 4;
    for (uint64_t ix = 0; ix < g.many_leads; ix++) g.leads[ix] = keys[ix];
}
static void lead(uint32_t held) {
    View *v = view_of(g.led);
    if (!v || !v->controller || v->hidden) return;
    for (uint64_t ix = 0; ix < g.many_leads; ix++) if (g.leads[ix] == held) {
        g.many_leads = 0;
        v->covered = FALSE;
        EnableWindow(v->host, TRUE);
        g.keys = v->n;
        ICoreWebView2Controller_MoveFocus(v->controller, COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
        workspace_view_put(LED, v, 0);
        return;
    }
}

void workspace_view_tell(uint32_t n, const wchar_t *text) { View *v = view_of(n); if (v && v->page) ICoreWebView2_PostWebMessageAsString(v->page, text); }

static void end_wait(Wait *wait) {
    ICoreWebView2Deferral_Complete(wait->until);
    ICoreWebView2Deferral_Release(wait->until);
    ICoreWebView2WebResourceRequestedEventArgs_Release(wait->args);
    free(wait);
}

// `wait`: the number of ASKED. `heads`: lines with \r\n between them. One that is gone with its page gets no answer.
void workspace_view_answer(uint32_t n, int64_t wait, int32_t status, const wchar_t *heads, const uint8_t *body, uint64_t size) {
    View *v = view_of(n);
    if (!v) return;
    for (Wait **at = &v->waits; *at; at = &(*at)->next) {
        Wait *one = *at;
        if (one->n != wait) continue;
        *at = one->next;
        workspace_view_reply(v, one->args, status, heads, body, size);
        end_wait(one);
        return;
    }
}

// The one way in which a page ends, also one that has failed. With the last one go the browser and all that it holds in memory, and the next one gets a new environment: after a failure Microsoft
// recommends it, for the files of the old one may be gone after an update (learn.microsoft.com, ICoreWebView2Environment, CreateCoreWebView2Controller, 29 December 2026).
void workspace_view_close(uint32_t n) {
    View **at = &g.views;
    while (*at && (*at)->n != n) at = &(*at)->next;
    View *v = *at;
    if (!v) return;
    *at = v->next;
    v->closed = TRUE;
    // Windows would give the keys back by itself. But a press in the page can still lie in the queue.
    if (g.keys == v->n || has_keys(v)) workspace_view_to_window();
    if (v->controller) { ICoreWebView2Controller_Close(v->controller); ICoreWebView2Controller_Release(v->controller); v->controller = NULL; }
    while (v->waits) { Wait *one = v->waits; v->waits = one->next; workspace_view_reply(v, one->args, 503, L"", NULL, 0); end_wait(one); }
    if (v->page) { ICoreWebView2_Release(v->page); v->page = NULL; }
    if (v->host) { DestroyWindow(v->host); v->host = NULL; }
    if (!g.views) forget();
    workspace_view_let(&v->ears[MADE]);
}

// Esc in an open word of a Japanese input method does not end it in a child window (MicrosoftEdge/WebView2Feedback 5878). Closing the method and opening it again does, each step answered before the
// next: 0 of 20 when both are only sent, 20 of 20 so, in 3 and 15 ms (the trial). 200 ms [choice]: a method that hangs must not hold the window.
void workspace_view_end_word(void) {
    enum { SET_OPEN = 6 };                                      // IMC_SETOPENSTATUS, which imm.h keeps to itself
    GUITHREADINFO now = { .cbSize = sizeof now };
    HWND method = GetGUIThreadInfo(0, &now) && now.hwndFocus ? ImmGetDefaultIMEWnd(now.hwndFocus) : NULL;
    DWORD_PTR answer = 0;
    for (LPARAM open = 0; method && open < 2; open++) SendMessageTimeoutW(method, WM_IME_CONTROL, SET_OPEN, open, SMTO_ABORTIFHUNG, 200, &answer);
}

// Whether somebody works in another window, and not in one that belongs to ours. When the keys go into a page, Blood says the same as when they go there.
uint32_t workspace_view_left(void) { return g.window && GetAncestor(GetForegroundWindow(), GA_ROOTOWNER) != g.window; }

// --- Our window, with one more ear. Blood's own procedure goes on as before. ---
static LRESULT CALLBACK heard(HWND window, UINT code, WPARAM w, LPARAM l, UINT_PTR ours, DWORD_PTR unused) {
    (void)unused;
    RECT is;
    switch (code) {
        case WM_LBUTTONDOWN: case WM_RBUTTONDOWN: case WM_MBUTTONDOWN: workspace_view_to_window(); g.down = TRUE; break;
        case WM_LBUTTONUP: case WM_RBUTTONUP: case WM_MBUTTONUP: g.down = FALSE; break;
        // Blood hears of it first, and of the keys that are gone after it.
        case WM_KEYDOWN: case WM_SYSKEYDOWN: if (g.many_leads) { LRESULT how = DefSubclassProc(window, code, w, l); lead(workspace_view_held((uint32_t)w)); return how; } break;
        case KEYS_TO_PAGE: {
            View *v = view_of((uint32_t)w);
            if (v && g.keys == w && v->controller) ICoreWebView2Controller_MoveFocus(v->controller, COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
            return 0;
        }
        case FAILS: workspace_view_close((uint32_t)w); return 0;
        case WARMED: g.warming = FALSE; if (g.browser == ASKING) ask(); return 0;
        // Small windows of the browser, such as a list, stand where the window was before without this.
        case WM_MOVE: for (View *v = g.views; v; v = v->next) if (v->controller) ICoreWebView2Controller_NotifyParentWindowPositionChanged(v->controller); break;
        // Blood tells the program nothing of it (`if (wp == SIZE_MINIMIZED) return 0;`, shell_win.c:2312 of v0.0.28), so nobody else would say it.
        case WM_WINDOWPOSCHANGED: {
            UINT what = ((const WINDOWPOS *)l)->flags;
            if (what & (SWP_HIDEWINDOW | SWP_SHOWWINDOW)) g.hidden = (what & SWP_HIDEWINDOW) != 0;
            LRESULT how = DefSubclassProc(window, code, w, l);
            BOOL away = g.hidden || IsIconic(window);
            if (away != g.away) { g.away = away; for (View *v = g.views; v; v = v->next) tell_seen(v); }
            return how;
        }
        // While the edge is pulled Windows has a loop of its own, and our turns stand still: the page stood in its corner in 7 of 60 looks, and in 60 of 60 with this (the trial).
        // The next turn puts it to its true place.
        case WM_ENTERSIZEMOVE: GetClientRect(window, &is); g.size = (SIZE){ is.right, is.bottom }; g.pulled = TRUE; break;
        case WM_EXITSIZEMOVE: g.pulled = FALSE; break;
        case WM_SIZE: if (g.pulled) {
            LRESULT how = DefSubclassProc(window, code, w, l);
            GetClientRect(window, &is);
            for (View *v = g.views; v; v = v->next) { RECT to = v->at; to.right += is.right - g.size.cx; to.bottom += is.bottom - g.size.cy; lay(v, to); }
            return how;
        } break;
        case WM_NCDESTROY: RemoveWindowSubclass(window, heard, ours); break;
        default: break;
    }
    return DefSubclassProc(window, code, w, l);
}

// Once, on the thread of the window. `store`: a folder for what the browser keeps. `loader`: the full path of Microsoft's small library that finds the browser part.
// `ours`: keys of our window, each as `workspace_view_key` says it, with Ctrl, Shift and Alt as the bits 16, 17 and 18. 0: it did not work.
uint32_t workspace_view_begin(uint64_t window, const wchar_t *store, const wchar_t *loader, const uint32_t *ours, uint64_t many) {
    HWND to = (HWND)(uintptr_t)window;
    if (g.window || !to) return 0;
    WNDCLASSEXW kind = { .cbSize = sizeof kind, .lpfnWndProc = host_heard, .hInstance = GetModuleHandleW(NULL), .lpszClassName = L"WorkspacePage" };
    if (!RegisterClassExW(&kind) && GetLastError() != ERROR_CLASS_ALREADY_EXISTS) return 0;
    // Blood's window has done it already; then this only counts.
    if (FAILED(CoInitializeEx(NULL, COINIT_APARTMENTTHREADED))) return 0;
    if (!SetWindowSubclass(to, heard, OURS, 0)) { CoUninitialize(); return 0; }
    uint32_t *own = fetch((size_t)(many + 1) * sizeof *own);
    if (many) memcpy(own, ours, (size_t)many * sizeof *own);
    g.ours = own; g.many_ours = many; g.window = to;
    g.away = IsIconic(to);                                      // from here on WM_WINDOWPOSCHANGED says it
    g.store = _wcsdup(store); g.loader = _wcsdup(loader);
    if (!g.store || !g.loader) abort();
    return 1;
}

void workspace_view_end(void) {
    if (!g.window) return;
    while (g.views) workspace_view_close(g.views->n);
    RemoveWindowSubclass(g.window, heard, OURS);
    workspace_view_empty();
    // The three texts stay: the thread that goes ahead may still read two of them, and the program ends.
    g.window = NULL; g.keys = 0; g.many_leads = 0; g.pulled = g.down = g.warming = g.hidden = g.away = FALSE;
    CoUninitialize();
}
