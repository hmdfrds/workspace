// Pages of Microsoft's browser part (WebView2) as child windows inside of a window of Blood, for browser.blood (#1153).
//
// It decides nothing that a person would notice: each call back of the browser copies what it heard into the queue and wakes the window, which reads it in its next turn.
// Two things cannot wait for that turn, and stand here: the keys go to our window at the very press in it, and a page that takes them without a press does not get them.
// Everything runs on the thread of the window, for WebView2 "must be created on a UI thread that uses a message pump" and answers there (learn.microsoft.com, "Threading model for WebView2 apps").
//
// Blood draws above all child windows (its picture is the topmost layer, pkg/ui/win/shell_win.c:3218 of v0.0.28), so it paints over a page that opens, and Lead stays in sight over one. Only
// the mouse does not know that, hence `cut`.
//
// What was tried in a real window, with a real mouse, real keys and real input methods: workspace-evidence, docs/design/trials/1153-window ("the trial" below). Tests: browser_live_tests.blood.
#define UNICODE
#define COBJMACROS
#define CINTERFACE
#include <windows.h>
#include <commctrl.h>
#include <imm.h>
#include <shlwapi.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>
#include "microsoft/WebView2.h"

// Of Blood's window (pkg/ui/win/shell_win.c:3487 of v0.0.28): after the messages of Windows it goes to sleep, and would not look into our queue before something else happens.
// Weak: a test has a window of its own and no Blood in it.
extern void blood_win_wake_ui(void) __attribute__((weak));

// What came, as browser.blood reads it.
enum { SAID = 1, READY, FAILED, TOOK, LEFT, KEY, ASKED, GOES };
// Messages to our own window, far above those of Blood (WM_APP + 1, shell_win.c:10).
enum { KEYS_TO_PAGE = WM_APP + 201, WARMED = WM_APP + 202 };
// Of our procedure on the window.
enum { OURS = 1153 };
// So many unread messages of one page, then it has failed [choice]: a page that sends without an end would fill the memory of the program. 200,000 in a row were tried in the trial.
enum { MOST = 1000 };

// --- Memory ---
// Without memory Blood ends the program as well. Nothing here could go on.
static void *fetch(size_t size) { void *is = calloc(1, size); if (!is) abort(); return is; }

static char *to_utf8(const wchar_t *text, size_t *size) {
    int units = (int)wcslen(text), bytes = WideCharToMultiByte(CP_UTF8, 0, text, units, NULL, 0, NULL, NULL);
    char *out = fetch((size_t)bytes + 1);
    WideCharToMultiByte(CP_UTF8, 0, text, units, out, bytes, NULL, NULL);
    *size = (size_t)bytes;
    return out;
}

// --- A view ---
typedef struct View View;
// One handler of COM. All handlers of a view are counted together with it, so it stays in memory until the browser has let go of the last one: an answer may come after the view was closed.
typedef struct { const void *table; View *view; } Ear;
enum { MADE, TOLD, PRESSED, GOT, TABBED, BROKE, WANTS, STARTS, WINDOW, MAY, EARS };

// A file that the page waits for.
typedef struct Wait { struct Wait *next; uint32_t n; ICoreWebView2WebResourceRequestedEventArgs *args; ICoreWebView2Deferral *until; } Wait;

struct View {
    View *next;
    LONG counted;
    uint32_t n;
    BOOL closed, covered, hidden;
    int unread;                     // of its messages in the queue
    wchar_t *origin;                // `http://retro.localhost`
    HWND host;
    ICoreWebView2Controller *controller;
    ICoreWebView2 *page;
    uint32_t browser;               // which one it was made by, as `g.run` counts them
    RECT at;
    ULONGLONG pressed;              // when Windows last told of a press inside
    Wait *waits;
    Ear ears[EARS];
};

typedef enum { NOBODY, ASKING, THERE } Browser;

static struct {
    HWND window;
    wchar_t *store, *loader;
    const uint32_t *ours; uint64_t many_ours;
    Browser browser;
    ICoreWebView2Environment *env;
    uint32_t run;                   // the number of the browser of `env`
    View *views;
    uint32_t keys;                  // the view that shall have the keys, 0: our window
    uint32_t last_wait;
    BOOL pulled; SIZE size;         // the edge of the window is pulled, and the size from before
} g;

static View *view_of(uint32_t n) { View *v = g.views; while (v && v->n != n) v = v->next; return v; }

static void let_view(View *v) { if (InterlockedDecrement(&v->counted) == 0) { free(v->origin); free(v); } }

// --- The queue. Only the thread of the window touches it. ---
typedef struct Item { struct Item *next; uint32_t kind, view; int64_t number; size_t size; char text[]; } Item;
static struct { Item *first, *last; } queue;

static void put(uint32_t kind, uint32_t view, int64_t number, const char *text, size_t size) {
    Item *item = fetch(sizeof *item + size);
    item->kind = kind; item->view = view; item->number = number; item->size = size;
    if (size) memcpy(item->text, text, size);
    if (queue.last) queue.last->next = item; else queue.first = item;
    queue.last = item;
    if (blood_win_wake_ui) blood_win_wake_ui();
}
// What the page itself can send as often as it likes. -1 as the number of a failure: too much at once.
static void put_of_page(uint32_t kind, View *v, int64_t number, const wchar_t *text) {
    if (v->unread > MOST) return;
    if (v->unread++ == MOST) { put(FAILED, v->n, -1, NULL, 0); return; }
    size_t size; char *own = to_utf8(text, &size);
    put(kind, v->n, number, own, size);
    free(own);
}
// The size of the text of the next one, -1: there is none.
int64_t workspace_view_next(uint32_t *kind, uint32_t *view, int64_t *number) {
    Item *item = queue.first;
    if (!item) return -1;
    *kind = item->kind; *view = item->view; *number = item->number;
    return (int64_t)item->size;
}
void workspace_view_take(uint8_t *text, uint64_t size) {
    Item *item = queue.first;
    if (!item) return;
    memcpy(text, item->text, size < item->size ? size : item->size);
    queue.first = item->next; if (!queue.first) queue.last = NULL;
    View *v = view_of(item->view);
    if (v && (item->kind == SAID || item->kind == ASKED || item->kind == GOES)) v->unread--;
    free(item);
}

// --- Who has the keys ---
// A press in our window. The keys change hands before the next one is taken out of the line of Windows: in our next turn it would be too late for somebody quick (6 to 18 of 20 words were whole in
// the trial, and 200 of 200 this way). What a page said of the keys before this press counts no more.
static void pressed_here(void) {
    g.keys = 0;
    for (Item *item = queue.first; item; item = item->next) if (item->kind == TOOK) item->kind = 0;
    SetFocus(g.window);
}
static BOOL may_have_keys(const View *v) { return v && v->controller && !v->covered; }

// --- Handlers of COM ---
static ULONG STDMETHODCALLTYPE ear_add(Ear *me) { return me->view ? (ULONG)InterlockedIncrement(&me->view->counted) : 1; }
static ULONG STDMETHODCALLTYPE ear_let(Ear *me) {
    if (!me->view) return 1;        // one of those that belong to no view and live as long as the program
    ULONG left = (ULONG)(me->view->counted - 1);
    let_view(me->view);
    return left;
}
typedef struct { void *ask, *add, *let, *call; const IID *is; } Table;
static HRESULT STDMETHODCALLTYPE ear_ask(Ear *me, REFIID id, void **out) {
    *out = NULL;
    if (!IsEqualIID(id, &IID_IUnknown) && !IsEqualIID(id, ((const Table *)me->table)->is)) return E_NOINTERFACE;
    ear_add(me);
    *out = me;
    return S_OK;
}
#define TABLE(NAME, IS) static const Table NAME##_table = { (void *)ear_ask, (void *)ear_add, (void *)ear_let, (void *)NAME, &IID_ICoreWebView2##IS##EventHandler }

static HRESULT STDMETHODCALLTYPE told(Ear *me, ICoreWebView2 *from, ICoreWebView2WebMessageReceivedEventArgs *args) {
    (void)from;
    LPWSTR text = NULL;
    // Anything but a text is not from our script.
    if (!me->view->closed && SUCCEEDED(ICoreWebView2WebMessageReceivedEventArgs_TryGetWebMessageAsString(args, &text)) && text) put_of_page(SAID, me->view, 0, text);
    CoTaskMemFree(text);
    return S_OK;
}
TABLE(told, WebMessageReceived);

// The keys that belong to our window also while the page has them. Of the browser's own only the search in the page stays (`AreBrowserAcceleratorKeysEnabled` is off): F5 would throw typed words away.
static HRESULT STDMETHODCALLTYPE pressed(Ear *me, ICoreWebView2Controller *from, ICoreWebView2AcceleratorKeyPressedEventArgs *args) {
    (void)from;
    UINT key = 0; COREWEBVIEW2_KEY_EVENT_KIND kind = COREWEBVIEW2_KEY_EVENT_KIND_KEY_UP; COREWEBVIEW2_PHYSICAL_KEY_STATUS state = { 0 };
    ICoreWebView2AcceleratorKeyPressedEventArgs_get_VirtualKey(args, &key);
    ICoreWebView2AcceleratorKeyPressedEventArgs_get_KeyEventKind(args, &kind);
    ICoreWebView2AcceleratorKeyPressedEventArgs_get_PhysicalKeyStatus(args, &state);
    if (me->view->closed || (kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN)) return S_OK;
    uint32_t held = key | (GetKeyState(VK_CONTROL) < 0 ? 1u << 16 : 0) | (GetKeyState(VK_SHIFT) < 0 ? 1u << 17 : 0) | (GetKeyState(VK_MENU) < 0 ? 1u << 18 : 0);
    for (uint64_t ix = 0; ix < g.many_ours; ix++) if (g.ours[ix] == held) {
        ICoreWebView2AcceleratorKeyPressedEventArgs_put_Handled(args, TRUE);
        // At the press, and not again and again while it is held.
        if (!state.WasKeyDown) put(KEY, me->view->n, held, NULL, 0);
        return S_OK;
    }
    ICoreWebView2AcceleratorKeyPressedEventArgs2 *more = NULL;
    if (held == ('F' | 1u << 16) && SUCCEEDED(ICoreWebView2AcceleratorKeyPressedEventArgs_QueryInterface(args, &IID_ICoreWebView2AcceleratorKeyPressedEventArgs2, (void **)&more))) {
        ICoreWebView2AcceleratorKeyPressedEventArgs2_put_IsBrowserAcceleratorKeyEnabled(more, TRUE);
        ICoreWebView2AcceleratorKeyPressedEventArgs2_Release(more);
    }
    return S_OK;
}
TABLE(pressed, AcceleratorKeyPressed);

static HRESULT STDMETHODCALLTYPE got(Ear *me, ICoreWebView2Controller *from, IUnknown *args) {
    (void)from; (void)args;
    View *v = me->view;
    if (v->closed) return S_OK;
    POINT at; RECT place;
    // A press in the page: the button is still down over it, or Windows has just told of it. Which of the two comes first differs.
    BOOL down = (GetAsyncKeyState(VK_LBUTTON) | GetAsyncKeyState(VK_RBUTTON) | GetAsyncKeyState(VK_MBUTTON)) & 0x8000;
    BOOL press = (down && GetCursorPos(&at) && GetWindowRect(v->host, &place) && PtInRect(&place, at)) || GetTickCount64() - v->pressed < 500;
    if (press) { g.keys = v->n; put(TOOK, v->n, 0, NULL, 0); }
    // `autofocus`, or `focus()` by a timer. Who writes to Lead while the page opens goes on writing to Lead.
    else if (g.keys != v->n) SetFocus(g.window);
    return S_OK;
}
TABLE(got, FocusChanged);

// Tab at the last part of the page, or Shift+Tab at the first: our window goes on.
static HRESULT STDMETHODCALLTYPE tabbed(Ear *me, ICoreWebView2Controller *from, ICoreWebView2MoveFocusRequestedEventArgs *args) {
    (void)from;
    COREWEBVIEW2_MOVE_FOCUS_REASON why = COREWEBVIEW2_MOVE_FOCUS_REASON_NEXT;
    ICoreWebView2MoveFocusRequestedEventArgs_get_Reason(args, &why);
    ICoreWebView2MoveFocusRequestedEventArgs_put_Handled(args, TRUE);
    if (!me->view->closed) put(LEFT, me->view->n, why == COREWEBVIEW2_MOVE_FOCUS_REASON_PREVIOUS, NULL, 0);
    return S_OK;
}
TABLE(tabbed, MoveFocusRequested);

// The next view asks for a browser anew.
static void forget_browser(void) { if (g.env) { ICoreWebView2Environment_Release(g.env); g.env = NULL; g.browser = NOBODY; } }

static HRESULT STDMETHODCALLTYPE broke(Ear *me, ICoreWebView2 *from, ICoreWebView2ProcessFailedEventArgs *args) {
    (void)from;
    COREWEBVIEW2_PROCESS_FAILED_KIND kind = COREWEBVIEW2_PROCESS_FAILED_KIND_UNKNOWN_PROCESS_EXITED;
    ICoreWebView2ProcessFailedEventArgs_get_ProcessFailedKind(args, &kind);
    // An environment whose browser is gone makes no views any more, and another view that has failed with it may still stand there.
    if (kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED && me->view->browser == g.run) forget_browser();
    // The others come back by themselves, or only a frame inside of the page is gone (WebView2.idl, the words beside each kind). One that does not answer may be at work.
    if (!me->view->closed && (kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED || kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED)) put(FAILED, me->view->n, kind, NULL, 0);
    return S_OK;
}
TABLE(broke, ProcessFailed);

// Whether an address is one of this page. `http://retro.localhost.other.com` and another port are not.
static BOOL of_page(const View *v, const wchar_t *address) {
    size_t size = wcslen(v->origin);
    return address && !wcsncmp(address, v->origin, size) && wcschr(L"/?#", address[size]);       // the 0 at the end is found too
}

// The page asks for a file. The window has the files: it answers with `workspace_view_answer`, and until then the page waits for this one and goes on with the others.
static HRESULT STDMETHODCALLTYPE wants(Ear *me, ICoreWebView2 *from, ICoreWebView2WebResourceRequestedEventArgs *args) {
    (void)from;
    View *v = me->view;
    ICoreWebView2WebResourceRequest *request = NULL;
    LPWSTR address = NULL, method = NULL, range = NULL;
    ICoreWebView2HttpRequestHeaders *heads = NULL;
    BOOL part = FALSE;
    if (v->closed || FAILED(ICoreWebView2WebResourceRequestedEventArgs_get_Request(args, &request))) return S_OK;
    ICoreWebView2WebResourceRequest_get_Uri(request, &address);
    ICoreWebView2WebResourceRequest_get_Method(request, &method);
    // A film asks for one part after the other.
    if (SUCCEEDED(ICoreWebView2WebResourceRequest_get_Headers(request, &heads))) {
        if (SUCCEEDED(ICoreWebView2HttpRequestHeaders_Contains(heads, L"Range", &part)) && part) ICoreWebView2HttpRequestHeaders_GetHeader(heads, L"Range", &range);
        ICoreWebView2HttpRequestHeaders_Release(heads);
    }
    Wait *wait = fetch(sizeof *wait);
    if (address && SUCCEEDED(ICoreWebView2WebResourceRequestedEventArgs_GetDeferral(args, &wait->until))) {
        wait->n = ++g.last_wait; wait->args = args; wait->next = v->waits; v->waits = wait;
        ICoreWebView2WebResourceRequestedEventArgs_AddRef(args);
        // Three lines: none of the three can have a line break in it.
        size_t size = wcslen(address) + (method ? wcslen(method) : 0) + (range ? wcslen(range) : 0) + 3;
        wchar_t *all = fetch(size * sizeof *all);
        swprintf(all, size, L"%ls\n%ls\n%ls", address, method ? method : L"", range ? range : L"");
        put_of_page(ASKED, v, wait->n, all);
        free(all);
    } else free(wait);
    CoTaskMemFree(address); CoTaskMemFree(method); CoTaskMemFree(range);
    ICoreWebView2WebResourceRequest_Release(request);
    return S_OK;
}
TABLE(wants, WebResourceRequested);

// Only the page itself is shown here, also when it loads itself anew. Where a link leads, the window decides.
static HRESULT STDMETHODCALLTYPE starts(Ear *me, ICoreWebView2 *from, ICoreWebView2NavigationStartingEventArgs *args) {
    (void)from;
    View *v = me->view;
    LPWSTR address = NULL; BOOL hand = FALSE;
    ICoreWebView2NavigationStartingEventArgs_get_Uri(args, &address);
    ICoreWebView2NavigationStartingEventArgs_get_IsUserInitiated(args, &hand);
    const wchar_t *path = of_page(v, address) ? address + wcslen(v->origin) : NULL;
    if (!path || (path[0] == L'/' && !wcschr(L"?#", path[1]))) {
        ICoreWebView2NavigationStartingEventArgs_put_Cancel(args, TRUE);
        if (address && !v->closed) put_of_page(GOES, v, hand, address);
    }
    CoTaskMemFree(address);
    return S_OK;
}
TABLE(starts, NavigationStarting);

static HRESULT STDMETHODCALLTYPE window(Ear *me, ICoreWebView2 *from, ICoreWebView2NewWindowRequestedEventArgs *args) {
    (void)from;
    LPWSTR address = NULL; BOOL hand = FALSE;
    ICoreWebView2NewWindowRequestedEventArgs_get_Uri(args, &address);
    ICoreWebView2NewWindowRequestedEventArgs_get_IsUserInitiated(args, &hand);
    ICoreWebView2NewWindowRequestedEventArgs_put_Handled(args, TRUE);
    if (address && !me->view->closed) put_of_page(GOES, me->view, hand, address);
    CoTaskMemFree(address);
    return S_OK;
}
TABLE(window, NewWindowRequested);

// Camera, place, clipboard: a page can do anything (#970), and a strange frame inside of it nothing.
static HRESULT STDMETHODCALLTYPE may(Ear *me, ICoreWebView2 *from, ICoreWebView2PermissionRequestedEventArgs *args) {
    (void)from;
    LPWSTR who = NULL;
    ICoreWebView2PermissionRequestedEventArgs_get_Uri(args, &who);
    ICoreWebView2PermissionRequestedEventArgs_put_State(args, of_page(me->view, who) ? COREWEBVIEW2_PERMISSION_STATE_ALLOW : COREWEBVIEW2_PERMISSION_STATE_DENY);
    CoTaskMemFree(who);
    return S_OK;
}
TABLE(may, PermissionRequested);

// --- A view opens ---
static void lay(const View *v) {
    if (!v->host) return;
    // The browser has to be told too, or a page that moves goes on with it: 750 to 892 million cycles of the processor in a second, and 6 to 16 when it knows
    // (workspace-evidence, rounds/custom-pages/study/08).
    if (v->hidden) { if (v->controller) ICoreWebView2Controller_put_IsVisible(v->controller, FALSE); ShowWindow(v->host, SW_HIDE); return; }
    int w = v->at.right - v->at.left, h = v->at.bottom - v->at.top;
    SetWindowPos(v->host, NULL, v->at.left, v->at.top, w, h, SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW);
    if (v->controller) { ICoreWebView2Controller_put_Bounds(v->controller, ((RECT){ 0, 0, w, h })); ICoreWebView2Controller_put_IsVisible(v->controller, TRUE); }
}

static HRESULT settings(ICoreWebView2 *page) {
    ICoreWebView2Settings *any = NULL; ICoreWebView2Settings8 *set = NULL;
    HRESULT how = ICoreWebView2_get_Settings(page, &any);
    if (FAILED(how)) return how;
    if (SUCCEEDED(how = ICoreWebView2Settings_QueryInterface(any, &IID_ICoreWebView2Settings8, (void **)&set))) {
        ICoreWebView2Settings8_put_AreDevToolsEnabled(set, FALSE);
        ICoreWebView2Settings8_put_IsZoomControlEnabled(set, FALSE);
        ICoreWebView2Settings8_put_IsPinchZoomEnabled(set, FALSE);
        ICoreWebView2Settings8_put_IsStatusBarEnabled(set, FALSE);
        ICoreWebView2Settings8_put_AreBrowserAcceleratorKeysEnabled(set, FALSE);
        // What is typed belongs to the workspace, not to a store of the browser.
        ICoreWebView2Settings8_put_IsPasswordAutosaveEnabled(set, FALSE);
        ICoreWebView2Settings8_put_IsGeneralAutofillEnabled(set, FALSE);
        // The check of addresses by Microsoft. 20 of 24 ends took over 6 s with it (workspace-evidence, rounds/custom-pages/study/08), and our pages have no address that it could know.
        ICoreWebView2Settings8_put_IsReputationCheckingRequired(set, FALSE);
        ICoreWebView2Settings8_Release(set);
    }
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
    lay(v);
    swprintf(to, 300, L"%ls/", v->origin);
    TRY(ICoreWebView2_Navigate(v->page, to));
#undef TRY
    return S_OK;
}

static HRESULT STDMETHODCALLTYPE made(Ear *me, HRESULT how, ICoreWebView2Controller *controller) {
    View *v = me->view;
    if (v->closed) { if (controller) ICoreWebView2Controller_Close(controller); return S_OK; }      // somebody left while it opened
    if (SUCCEEDED(how) && controller) {
        v->controller = controller; ICoreWebView2Controller_AddRef(controller);
        how = equip(v);
    }
    UINT32 pid = 0;
    if (SUCCEEDED(how) && v->page) ICoreWebView2_get_BrowserProcessId(v->page, &pid);
    put(SUCCEEDED(how) ? READY : FAILED, v->n, SUCCEEDED(how) ? pid : how, NULL, 0);
    return S_OK;
}
static const Table made_table = { (void *)ear_ask, (void *)ear_add, (void *)ear_let, (void *)made, &IID_ICoreWebView2CreateCoreWebView2ControllerCompletedHandler };

// The order of the numbers MADE and on.
static const Table *const tables[EARS] = { &made_table, &told_table, &pressed_table, &got_table, &tabbed_table, &broke_table, &wants_table, &starts_table, &window_table, &may_table };

static void make(View *v) {
    v->browser = g.run;
    HRESULT how = ICoreWebView2Environment_CreateCoreWebView2Controller(g.env, v->host, (void *)&v->ears[MADE]);
    if (FAILED(how)) put(FAILED, v->n, how, NULL, 0);
}

// --- The browser part ---
//
//     NOBODY ──a view opens──▶ ASKING ──▶ THERE ──the last view closes──▶ NOBODY
//                                 └── it fails, or nobody waits any more ──▶ NOBODY
static void nobody(HRESULT how) { g.browser = NOBODY; for (View *v = g.views; v; v = v->next) put(FAILED, v->n, how, NULL, 0); }

static HRESULT STDMETHODCALLTYPE there(Ear *me, HRESULT how, ICoreWebView2Environment *env) {
    (void)me;
    if (FAILED(how) || !env || !g.views) { nobody(how); return S_OK; }
    g.env = env; ICoreWebView2Environment_AddRef(env);
    g.browser = THERE; g.run++;
    for (View *v = g.views; v; v = v->next) make(v);
    return S_OK;
}
static const Table there_table = { (void *)ear_ask, (void *)ear_add, (void *)ear_let, (void *)there, &IID_ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler };
static Ear there_ear = { &there_table, NULL };

static HRESULT environment(Ear *ear) {
    // By its full path: nothing else of this name is ever taken.
    HMODULE loader = LoadLibraryW(g.loader);
    if (!loader) return HRESULT_FROM_WIN32(GetLastError());
    HRESULT (STDAPICALLTYPE *create)(PCWSTR, PCWSTR, ICoreWebView2EnvironmentOptions *, ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler *) = (void *)GetProcAddress(loader, "CreateCoreWebView2EnvironmentWithOptions");
    return create ? create(NULL, g.store, NULL, (void *)ear) : E_NOTIMPL;
}

// The first time after Windows has started, the browser part is read from the disk, and its caller stands still for 0.4 to 3.3 s (9 of 9 machines in the trial). So a thread of its own goes first and throws
// away what it gets; after it the thread of the window needs 0.13 to 0.18 s. With an unseen page on that thread it would be 0.1 s: not worth a second browser for 0.05 s once a day.
static HRESULT STDMETHODCALLTYPE warmed(Ear *me, HRESULT how, ICoreWebView2Environment *env) { (void)me; (void)how; (void)env; PostQuitMessage(0); return S_OK; }
static const Table warmed_table = { (void *)ear_ask, (void *)ear_add, (void *)ear_let, (void *)warmed, &IID_ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler };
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
    static BOOL gone_ahead;
    g.browser = ASKING;
    if (!gone_ahead) {
        HANDLE thread = CreateThread(NULL, 0, warm, g.window, 0, NULL);
        if (thread) { gone_ahead = TRUE; CloseHandle(thread); return; }
    }
    HRESULT how = environment(&there_ear);
    if (FAILED(how)) nobody(how);
}

static LRESULT CALLBACK host_heard(HWND host, UINT code, WPARAM w, LPARAM l) {
    if (code == WM_ERASEBKGND) return 1;            // the page fills all of it, and a white ground would flash
    if (code == WM_PARENTNOTIFY && (LOWORD(w) == WM_LBUTTONDOWN || LOWORD(w) == WM_RBUTTONDOWN || LOWORD(w) == WM_MBUTTONDOWN)) {
        View *v = view_of((uint32_t)GetWindowLongPtrW(host, GWLP_USERDATA));
        if (v) v->pressed = GetTickCount64();
    }
    return DefWindowProcW(host, code, w, l);
}

// --- What the window asks for ---
void workspace_view_open(uint32_t n, const wchar_t *origin, int32_t x, int32_t y, int32_t w, int32_t h) {
    if (!g.window || !n || view_of(n) || wcslen(origin) > 290) return;
    View *v = fetch(sizeof *v);
    v->counted = 1; v->n = n; v->at = (RECT){ x, y, x + w, y + h };
    v->origin = _wcsdup(origin); if (!v->origin) abort();
    for (int ix = 0; ix < EARS; ix++) v->ears[ix] = (Ear){ tables[ix], v };
    v->next = g.views; g.views = v;
    // In sight from its start: one that is made unseen can stay blank (MicrosoftEdge/WebView2Feedback 5673). Blood paints over it until it has drawn.
    v->host = CreateWindowExW(0, L"WorkspacePage", L"", WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS, x, y, w, h, g.window, NULL, GetModuleHandleW(NULL), NULL);
    if (!v->host) { put(FAILED, n, HRESULT_FROM_WIN32(GetLastError()), NULL, 0); return; }
    SetWindowLongPtrW(v->host, GWLP_USERDATA, n);
    if (g.browser == THERE) make(v); else if (g.browser == NOBODY) ask();
}

void workspace_view_place(uint32_t n, int32_t x, int32_t y, int32_t w, int32_t h, uint32_t seen) {
    View *v = view_of(n);
    RECT to = { x, y, x + w, y + h };
    if (!v || (EqualRect(&to, &v->at) && v->hidden == !seen)) return;
    v->at = to; v->hidden = !seen;
    lay(v);
}

// The place where a part of Blood lies over the page, in the pixels of the page, with the round corners of that part (`round`: across). It is cut out of the child window, so a press there reaches
// Blood. Rectangular, the ground of the window would show in the corners (the trial). Without a width nothing is cut out.
void workspace_view_cut(uint32_t n, int32_t x, int32_t y, int32_t w, int32_t h, int32_t round) {
    View *v = view_of(n);
    if (!v || !v->host) return;
    HRGN rest = NULL;
    if (w > 0 && h > 0) {
        HRGN part = CreateRoundRectRgn(x, y, x + w + 1, y + h + 1, round, round);
        rest = CreateRectRgn(0, 0, 32000, 32000);               // larger than any screen, so a new size needs no new region
        CombineRgn(rest, rest, part, RGN_DIFF);
        DeleteObject(part);
    }
    SetWindowRgn(v->host, rest, TRUE);                          // Windows owns it from here on
}

// Something of ours lies over the whole page, such as Search: no key and no press reaches it. The keys go first, for Windows takes them from a window that it disables and gives them to nobody.
void workspace_view_cover(uint32_t n, uint32_t covered) {
    View *v = view_of(n);
    if (!v || v->covered == (BOOL)covered) return;
    v->covered = (BOOL)covered;
    if (covered) SetFocus(g.window);
    if (v->host) EnableWindow(v->host, !covered);
}

// Posted for the page: inside of WM_SETFOCUS it broke input methods in 10 of 20 cases (MicrosoftEdge/WebView2Feedback 5799).
void workspace_view_keys(uint32_t n) {
    g.keys = n;
    if (n) PostMessageW(g.window, KEYS_TO_PAGE, n, 0); else if (g.window) SetFocus(g.window);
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
    if (!v || !g.env) return;
    for (Wait **at = &v->waits; *at; at = &(*at)->next) {
        Wait *one = *at;
        if (one->n != wait) continue;
        *at = one->next;
        IStream *stream = size ? SHCreateMemStream(body, (UINT)size) : NULL;
        ICoreWebView2WebResourceResponse *response = NULL;
        if (SUCCEEDED(ICoreWebView2Environment_CreateWebResourceResponse(g.env, stream, status, status < 300 ? L"OK" : L"No", heads, &response))) {
            ICoreWebView2WebResourceRequestedEventArgs_put_Response(one->args, response);
            ICoreWebView2WebResourceResponse_Release(response);
        }
        if (stream) IStream_Release(stream);
        end_wait(one);
        return;
    }
}

void workspace_view_close(uint32_t n) {
    View **at = &g.views;
    while (*at && (*at)->n != n) at = &(*at)->next;
    View *v = *at;
    if (!v) return;
    *at = v->next;
    v->closed = TRUE;
    if (g.keys == n) { g.keys = 0; SetFocus(g.window); }
    while (v->waits) { Wait *one = v->waits; v->waits = one->next; end_wait(one); }
    if (v->controller) { ICoreWebView2Controller_Close(v->controller); ICoreWebView2Controller_Release(v->controller); v->controller = NULL; }
    if (v->page) { ICoreWebView2_Release(v->page); v->page = NULL; }
    if (v->host) { DestroyWindow(v->host); v->host = NULL; }
    let_view(v);
    // Without it the browser ends, and with it all that it holds in memory.
    if (!g.views) forget_browser();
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

// Whether somebody works in another window. When the keys go into a page, Blood says the same as when they go there.
uint32_t workspace_view_left(void) { return g.window && GetForegroundWindow() != g.window; }

// --- Our window, with one more ear. Blood's own procedure goes on as before. ---
static LRESULT CALLBACK heard(HWND window, UINT code, WPARAM w, LPARAM l, UINT_PTR ours, DWORD_PTR unused) {
    (void)unused;
    RECT is;
    switch (code) {
        case WM_LBUTTONDOWN: case WM_RBUTTONDOWN: case WM_MBUTTONDOWN: pressed_here(); break;
        case KEYS_TO_PAGE: {
            View *v = view_of((uint32_t)w);
            if (g.keys == w && may_have_keys(v)) ICoreWebView2Controller_MoveFocus(v->controller, COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
            return 0;
        }
        case WARMED: if (g.views) ask(); else g.browser = NOBODY; return 0;
        // Small windows of the browser, such as a list, stand where the window was before without this.
        case WM_MOVE: for (View *v = g.views; v; v = v->next) if (v->controller) ICoreWebView2Controller_NotifyParentWindowPositionChanged(v->controller); break;
        // While the edge is pulled Windows has a loop of its own, and our turns stand still: the page stood in its corner in 7 of 60 looks, and in 60 of 60 with this (the trial).
        // The next turn puts it to its true place.
        case WM_ENTERSIZEMOVE: GetClientRect(window, &is); g.size = (SIZE){ is.right, is.bottom }; g.pulled = TRUE; break;
        case WM_EXITSIZEMOVE: g.pulled = FALSE; break;
        case WM_SIZE: if (g.pulled) {
            LRESULT how = DefSubclassProc(window, code, w, l);
            GetClientRect(window, &is);
            for (View *v = g.views; v; v = v->next) { RECT was = v->at; v->at.right += is.right - g.size.cx; v->at.bottom += is.bottom - g.size.cy; lay(v); v->at = was; }
            return how;
        } break;
        case WM_NCDESTROY: RemoveWindowSubclass(window, heard, ours); break;
        default: break;
    }
    return DefSubclassProc(window, code, w, l);
}

// Once, on the thread of the window. `store`: a folder for what the browser keeps. `loader`: the full path of Microsoft's small library that finds the browser part.
// `ours`: keys of our window, each the number of Windows with Ctrl, Shift and Alt as the bits 16, 17 and 18. 0: it did not work.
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
    g.store = _wcsdup(store); g.loader = _wcsdup(loader);
    if (!g.store || !g.loader) abort();
    return 1;
}

void workspace_view_end(void) {
    if (!g.window) return;
    while (g.views) workspace_view_close(g.views->n);
    RemoveWindowSubclass(g.window, heard, OURS);
    while (queue.first) { Item *item = queue.first; queue.first = item->next; free(item); }
    queue.last = NULL;
    // The three texts stay: the thread that goes ahead may still read two of them, and the program ends.
    g.window = NULL; g.keys = 0; g.pulled = FALSE;
    CoUninitialize();
}
