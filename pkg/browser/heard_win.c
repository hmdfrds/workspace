// What the browser tells of a page, copied into a queue for the next turn of the window. The other half of browser_win.c, which says what this is and what was tried.
// Two things cannot wait for that turn, and stand here: the keys go to our window at the very press in it, and a page that takes them without a press does not get them.
// Tests: browser_live_tests.blood, keys_live_tests.blood.
#include "browser_win.h"

// Of Blood's window (pkg/ui/win/shell_win.c:3487 of v0.0.28): after the messages of Windows it goes to sleep, and would not look into our queue before something else happens.
// Weak: a test has a window of its own and no Blood in it.
extern void blood_win_wake_ui(void) __attribute__((weak));

// So much may wait unread of one page, each message counted as its text and 1 KB, then the page has failed [choice]: one that sends without an end would fill the memory of the program.
enum { MOST = 64 << 20, EACH = 1 << 10 };

// --- Memory ---
// Without memory Blood ends the program as well. Nothing here could go on.
void *workspace_view_fetch(size_t size) { void *is = calloc(1, size); if (!is) abort(); return is; }
#define fetch workspace_view_fetch

static char *to_utf8(const wchar_t *text, size_t *size) {
    int units = (int)wcslen(text), bytes = WideCharToMultiByte(CP_UTF8, 0, text, units, NULL, 0, NULL, NULL);
    char *out = fetch((size_t)bytes + 1);
    WideCharToMultiByte(CP_UTF8, 0, text, units, out, bytes, NULL, NULL);
    *size = (size_t)bytes;
    return out;
}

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
// Nothing comes of a view any more that is closed or has failed.
static BOOL speaks(const View *v) { return v && !v->closed && !v->failed; }
void workspace_view_put(uint32_t kind, const View *v, int64_t number) { if (speaks(v)) put(kind, v->n, number, NULL, 0); }
// Its page ends at once and not when the window gets to it: what it goes on sending piles up in the processes of the browser. Ours had 155 MB at most, all together more than 2 GB (docs/design/browser.md).
// Posted, for this is called in the middle of a call of the browser.
void workspace_view_fail(View *v, int64_t why) {
    if (!speaks(v)) return;
    workspace_view_put(FAILED, v, why);
    v->failed = TRUE;
    PostMessageW(g.window, FAILS, v->n, 0);
}
// For a number that never became a view.
void workspace_view_no(uint32_t n, int64_t why) { put(FAILED, n, why, NULL, 0); }
// What the page itself can send as often as it likes. -1 as the number of a failure: too much at once.
static void put_of_page(uint32_t kind, View *v, int64_t number, const wchar_t *text) {
    if (!speaks(v)) return;
    size_t size; char *own = to_utf8(text, &size);
    v->unread += size + EACH;
    if (v->unread > MOST) workspace_view_fail(v, -1); else put(kind, v->n, number, own, size);
    free(own);
}
static View *view_of(uint32_t n) { View *v = g.views; while (v && v->n != n) v = v->next; return v; }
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
    if (v && (item->kind == SAID || item->kind == ASKED || item->kind == GOES)) v->unread -= item->size + EACH;
    free(item);
}
void workspace_view_empty(void) { while (queue.first) { Item *item = queue.first; queue.first = item->next; free(item); } queue.last = NULL; }

// --- Who has the keys ---
// The keys are our window's from now on. What a page says of an earlier press counts no more, also when it says so only later: in the queue, and in `got`.
// At a press they change hands before the next key is taken out of the line of Windows: in our next turn it would be too late for somebody quick (6 to 18 of 20 words were whole in the trial, and 200 of
// 200 this way).
void workspace_view_to_window(void) {
    g.keys = 0; g.press = ++g.presses;
    for (Item *item = queue.first; item; item = item->next) if (item->kind == TOOK || item->kind == LED) item->kind = 0;
    if (g.window) SetFocus(g.window);
}
// Whether a button is held over the page, and not over a part of ours that is cut out of it.
static BOOL pressed_over(const View *v) {
    POINT at;
    if (!((GetAsyncKeyState(VK_LBUTTON) | GetAsyncKeyState(VK_RBUTTON) | GetAsyncKeyState(VK_MBUTTON)) & 0x8000) || !GetCursorPos(&at)) return FALSE;
    HWND over = WindowFromPoint(at);
    return over && (over == v->host || IsChild(v->host, over));
}

// --- Handlers of COM ---
static void let_view(View *v) { if (InterlockedDecrement(&v->counted) == 0) { if (v->env) ICoreWebView2Environment_Release(v->env); free(v->origin); free(v); } }
ULONG STDMETHODCALLTYPE workspace_view_add(Ear *me) { return me->view ? (ULONG)InterlockedIncrement(&me->view->counted) : 1; }
ULONG STDMETHODCALLTYPE workspace_view_let(Ear *me) {
    if (!me->view) return 1;        // one of those that belong to no view and live as long as the program
    ULONG left = (ULONG)(me->view->counted - 1);
    let_view(me->view);
    return left;
}
HRESULT STDMETHODCALLTYPE workspace_view_ask(Ear *me, REFIID id, void **out) {
    *out = NULL;
    if (!IsEqualIID(id, &IID_IUnknown) && !IsEqualIID(id, ((const Table *)me->table)->is)) return E_NOINTERFACE;
    workspace_view_add(me);
    *out = me;
    return S_OK;
}

static HRESULT STDMETHODCALLTYPE told(Ear *me, ICoreWebView2 *from, ICoreWebView2WebMessageReceivedEventArgs *args) {
    (void)from;
    LPWSTR text = NULL;
    // Anything but a text is not from our script.
    if (SUCCEEDED(ICoreWebView2WebMessageReceivedEventArgs_TryGetWebMessageAsString(args, &text)) && text) put_of_page(SAID, me->view, 0, text);
    CoTaskMemFree(text);
    return S_OK;
}
TABLE(told, WebMessageReceivedEvent);

// The keys that belong to our window also while the page has them. Of the browser's own only the search in the page stays (`AreBrowserAcceleratorKeysEnabled` is off): F5 would throw typed words away.
// A key as Blood's window names it: by the sign that it gives alone on the keyboard of now (`win_vk_base_scalar` in Blood's shell_win.c), also on the number pad. Without a sign: its number, and bit 19.
// By the number alone, Ctrl and the plus of the number pad would do nothing in a page, and on a German keyboard Ctrl and a letter would be Ctrl+`.
uint32_t workspace_view_key(uint32_t code) {
    enum { DEAD = 0x80000000u, BARE = 1u << 19 };
    uint32_t sign = (code >= 'A' && code <= 'Z') || (code >= '0' && code <= '9') ? code : MapVirtualKeyW(code, MAPVK_VK_TO_CHAR);
    if (sign & DEAD || (sign &= 0xFFFF) < ' ') return code | BARE;
    return sign >= 'A' && sign <= 'Z' ? sign + ('a' - 'A') : sign;
}

// With Ctrl, Shift and Alt as the bits 16, 17 and 18.
uint32_t workspace_view_held(uint32_t code) { return workspace_view_key(code) | (GetKeyState(VK_CONTROL) < 0 ? 1u << 16 : 0) | (GetKeyState(VK_SHIFT) < 0 ? 1u << 17 : 0) | (GetKeyState(VK_MENU) < 0 ? 1u << 18 : 0); }

static HRESULT STDMETHODCALLTYPE pressed(Ear *me, ICoreWebView2Controller *from, ICoreWebView2AcceleratorKeyPressedEventArgs *args) {
    (void)from;
    UINT key = 0; COREWEBVIEW2_KEY_EVENT_KIND kind = COREWEBVIEW2_KEY_EVENT_KIND_KEY_UP; COREWEBVIEW2_PHYSICAL_KEY_STATUS state = { 0 };
    ICoreWebView2AcceleratorKeyPressedEventArgs_get_VirtualKey(args, &key);
    ICoreWebView2AcceleratorKeyPressedEventArgs_get_KeyEventKind(args, &kind);
    ICoreWebView2AcceleratorKeyPressedEventArgs_get_PhysicalKeyStatus(args, &state);
    if (kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN) return S_OK;
    uint32_t held = workspace_view_held(key);
    for (uint64_t ix = 0; ix < g.many_ours; ix++) if (g.ours[ix] == held) {
        ICoreWebView2AcceleratorKeyPressedEventArgs_put_Handled(args, TRUE);
        // At the press, and not again and again while it is held.
        if (!state.WasKeyDown) workspace_view_put(KEY, me->view, held);
        return S_OK;
    }
    ICoreWebView2AcceleratorKeyPressedEventArgs2 *more = NULL;
    if (held == ('f' | 1u << 16) && SUCCEEDED(ICoreWebView2AcceleratorKeyPressedEventArgs_QueryInterface(args, &IID_ICoreWebView2AcceleratorKeyPressedEventArgs2, (void **)&more))) {
        ICoreWebView2AcceleratorKeyPressedEventArgs2_put_IsBrowserAcceleratorKeyEnabled(more, TRUE);
        ICoreWebView2AcceleratorKeyPressedEventArgs2_Release(more);
    }
    return S_OK;
}
TABLE(pressed, AcceleratorKeyPressedEvent);

static HRESULT STDMETHODCALLTYPE got(Ear *me, ICoreWebView2Controller *from, IUnknown *args) {
    (void)from; (void)args;
    View *v = me->view;
    if (v->closed) return S_OK;
    // A press in the page: Windows has just told of it, or the button is still down over it. Which of the two comes first differs. One that is older than the last press in our window is none.
    if ((v->press > g.press && GetTickCount64() - v->pressed < 500) || (!g.down && pressed_over(v))) { g.keys = v->n; workspace_view_put(TOOK, v, 0); }
    // `autofocus`, or `focus()` by a timer. Who writes to Lead while the page opens goes on writing to Lead.
    else if (g.keys != v->n) SetFocus(g.window);
    return S_OK;
}
TABLE(got, FocusChangedEvent);

// Tab at the last part of the page, or Shift+Tab at the first: our window goes on.
static HRESULT STDMETHODCALLTYPE tabbed(Ear *me, ICoreWebView2Controller *from, ICoreWebView2MoveFocusRequestedEventArgs *args) {
    (void)from;
    COREWEBVIEW2_MOVE_FOCUS_REASON why = COREWEBVIEW2_MOVE_FOCUS_REASON_NEXT;
    ICoreWebView2MoveFocusRequestedEventArgs_get_Reason(args, &why);
    ICoreWebView2MoveFocusRequestedEventArgs_put_Handled(args, TRUE);
    workspace_view_put(LEFT, me->view, why == COREWEBVIEW2_MOVE_FOCUS_REASON_PREVIOUS);
    return S_OK;
}
TABLE(tabbed, MoveFocusRequestedEvent);

static HRESULT STDMETHODCALLTYPE broke(Ear *me, ICoreWebView2 *from, ICoreWebView2ProcessFailedEventArgs *args) {
    (void)from;
    COREWEBVIEW2_PROCESS_FAILED_KIND kind = COREWEBVIEW2_PROCESS_FAILED_KIND_UNKNOWN_PROCESS_EXITED;
    ICoreWebView2ProcessFailedEventArgs_get_ProcessFailedKind(args, &kind);
    // An environment whose browser is gone makes no views any more, and another view that has failed with it may still stand there.
    if (kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED && me->view->env == g.env) workspace_view_forget();
    // The others come back by themselves, or only a frame inside of the page is gone (WebView2.idl, the words beside each kind). One that does not answer may be at work.
    if (kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED || kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED) workspace_view_fail(me->view, kind);
    return S_OK;
}
TABLE(broke, ProcessFailedEvent);

// Whether an address is one of this page. `http://retro.localhost.other.com` and another port are not.
uint32_t workspace_view_of_page(const wchar_t *origin, const wchar_t *address) {
    size_t size = wcslen(origin);
    return address && !wcsncmp(address, origin, size) && wcschr(L"/?#", address[size]);          // the 0 at the end is found too
}

// A question without an answer is asked elsewhere: "If this object is set, the web resource request is completed with the specified response" (WebView2.idl, `put_Response`). So each one gets one, also a no.
void workspace_view_reply(View *v, ICoreWebView2WebResourceRequestedEventArgs *args, int status, const wchar_t *heads, const uint8_t *body, uint64_t size) {
    IStream *stream = size && size <= UINT_MAX ? SHCreateMemStream(body, (UINT)size) : NULL;
    ICoreWebView2WebResourceResponse *response = NULL;
    // Windows has no room for it, or it is too large.
    if ((size && !stream) || FAILED(ICoreWebView2Environment_CreateWebResourceResponse(v->env, stream, status, status < 300 ? L"OK" : L"No", heads, &response)))
        ICoreWebView2Environment_CreateWebResourceResponse(v->env, NULL, 500, L"No", L"", &response);
    if (response) { ICoreWebView2WebResourceRequestedEventArgs_put_Response(args, response); ICoreWebView2WebResourceResponse_Release(response); }
    if (stream) IStream_Release(stream);
}

static LPWSTR head_of(ICoreWebView2HttpRequestHeaders *heads, const wchar_t *name) {
    BOOL is = FALSE; LPWSTR text = NULL;
    if (heads && SUCCEEDED(ICoreWebView2HttpRequestHeaders_Contains(heads, name, &is)) && is) ICoreWebView2HttpRequestHeaders_GetHeader(heads, name, &text);
    return text;
}

// The page asks for a file. The window has the files: it answers with `workspace_view_answer`, and until then the page waits for this one and goes on with the others.
static HRESULT STDMETHODCALLTYPE wants(Ear *me, ICoreWebView2 *from, ICoreWebView2WebResourceRequestedEventArgs *args) {
    (void)from;
    View *v = me->view;
    ICoreWebView2WebResourceRequest *request = NULL;
    LPWSTR address = NULL, method = NULL, range = NULL, worker = NULL;
    ICoreWebView2HttpRequestHeaders *heads = NULL;
    ICoreWebView2Deferral *until = NULL;
    if (speaks(v) && SUCCEEDED(ICoreWebView2WebResourceRequestedEventArgs_get_Request(args, &request))) {
        ICoreWebView2WebResourceRequest_get_Uri(request, &address);
        ICoreWebView2WebResourceRequest_get_Method(request, &method);
        ICoreWebView2WebResourceRequest_get_Headers(request, &heads);
        // A film asks for one part after the other.
        range = head_of(heads, L"Range");
        // A service worker would stay in the store and give out the files of an old version. The browser marks the question for its script (w3.org/TR/service-workers, "Service-Worker").
        worker = head_of(heads, L"Service-Worker");
        if (heads) ICoreWebView2HttpRequestHeaders_Release(heads);
        ICoreWebView2WebResourceRequest_Release(request);
    }
    if (address && !worker && SUCCEEDED(ICoreWebView2WebResourceRequestedEventArgs_GetDeferral(args, &until))) {
        Wait *wait = fetch(sizeof *wait);
        *wait = (Wait){ v->waits, ++g.last_wait, args, until };
        v->waits = wait;
        ICoreWebView2WebResourceRequestedEventArgs_AddRef(args);
        // Three lines: none of the three can have a line break in it.
        size_t size = wcslen(address) + (method ? wcslen(method) : 0) + (range ? wcslen(range) : 0) + 3;
        wchar_t *all = fetch(size * sizeof *all);
        swprintf(all, size, L"%ls\n%ls\n%ls", address, method ? method : L"", range ? range : L"");
        put_of_page(ASKED, v, wait->n, all);
        free(all);
    } else workspace_view_reply(v, args, 503, L"", NULL, 0);
    CoTaskMemFree(address); CoTaskMemFree(method); CoTaskMemFree(range); CoTaskMemFree(worker);
    return S_OK;
}
TABLE(wants, WebResourceRequestedEvent);

// Only the page itself is shown here: its beginning, and where it stands now when it loads itself anew. Where a link leads, the window decides. A form that no script has stopped leads to `/?name=x`, or sends
// something along: it would throw the page away with all that was typed, so it is told like a link.
static HRESULT STDMETHODCALLTYPE starts(Ear *me, ICoreWebView2 *from, ICoreWebView2NavigationStartingEventArgs *args) {
    View *v = me->view;
    LPWSTR address = NULL, now = NULL, sent = NULL; BOOL hand = FALSE;
    ICoreWebView2HttpRequestHeaders *heads = NULL;
    ICoreWebView2NavigationStartingEventArgs_get_Uri(args, &address);
    ICoreWebView2NavigationStartingEventArgs_get_IsUserInitiated(args, &hand);
    ICoreWebView2_get_Source(from, &now);
    if (SUCCEEDED(ICoreWebView2NavigationStartingEventArgs_get_RequestHeaders(args, &heads)) && heads) { sent = head_of(heads, L"Content-Type"); ICoreWebView2HttpRequestHeaders_Release(heads); }
    const wchar_t *path = workspace_view_of_page(v->origin, address) ? address + wcslen(v->origin) : NULL;
    size_t size = address ? wcscspn(address, L"#") : 0;
    BOOL first = path && (!*path || *path == L'#' || (*path == L'/' && (!path[1] || path[1] == L'#')));
    BOOL anew = path && now && wcscspn(now, L"#") == size && !wcsncmp(address, now, size);
    if (sent || !(first || anew)) {
        ICoreWebView2NavigationStartingEventArgs_put_Cancel(args, TRUE);
        if (address) put_of_page(GOES, v, hand, address);
    }
    CoTaskMemFree(address); CoTaskMemFree(now); CoTaskMemFree(sent);
    return S_OK;
}
TABLE(starts, NavigationStartingEvent);

static HRESULT STDMETHODCALLTYPE window(Ear *me, ICoreWebView2 *from, ICoreWebView2NewWindowRequestedEventArgs *args) {
    (void)from;
    LPWSTR address = NULL; BOOL hand = FALSE;
    ICoreWebView2NewWindowRequestedEventArgs_get_Uri(args, &address);
    ICoreWebView2NewWindowRequestedEventArgs_get_IsUserInitiated(args, &hand);
    ICoreWebView2NewWindowRequestedEventArgs_put_Handled(args, TRUE);
    if (address) put_of_page(GOES, me->view, hand, address);
    CoTaskMemFree(address);
    return S_OK;
}
TABLE(window, NewWindowRequestedEvent);

// Camera, place, clipboard: a page can do anything (#970), and a strange frame inside of it nothing.
static HRESULT STDMETHODCALLTYPE may(Ear *me, ICoreWebView2 *from, ICoreWebView2PermissionRequestedEventArgs *args) {
    (void)from;
    LPWSTR who = NULL;
    ICoreWebView2PermissionRequestedEventArgs_get_Uri(args, &who);
    ICoreWebView2PermissionRequestedEventArgs_put_State(args, workspace_view_of_page(me->view->origin, who) ? COREWEBVIEW2_PERMISSION_STATE_ALLOW : COREWEBVIEW2_PERMISSION_STATE_DENY);
    CoTaskMemFree(who);
    return S_OK;
}
TABLE(may, PermissionRequestedEvent);

// The process of the page is told, so that the window can hold it to a limit. It is asked for when a document begins, before any script of that runs ("ContentLoading ... fires before any content is loaded, including
// scripts"), for a page that loads itself anew can get another one. What a strange frame inside of the page takes is not in it: that has a process of its own.
static UINT32 main_frame(const View *v) {
    ICoreWebView2_20 *page = NULL; UINT32 id = 0;
    if (v->page && SUCCEEDED(ICoreWebView2_QueryInterface(v->page, &IID_ICoreWebView2_20, (void **)&page))) { ICoreWebView2_20_get_FrameId(page, &id); ICoreWebView2_20_Release(page); }
    return id;
}
static BOOL has_frame(ICoreWebView2ProcessExtendedInfo *one, UINT32 id) {
    ICoreWebView2FrameInfoCollection *all = NULL; ICoreWebView2FrameInfoCollectionIterator *at = NULL;
    BOOL found = FALSE, more = FALSE;
    if (FAILED(ICoreWebView2ProcessExtendedInfo_get_AssociatedFrameInfos(one, &all)) || !all) return FALSE;
    if (SUCCEEDED(ICoreWebView2FrameInfoCollection_GetIterator(all, &at)) && at) {
        ICoreWebView2FrameInfoCollectionIterator_get_HasCurrent(at, &more);
        while (more && !found) {
            ICoreWebView2FrameInfo *any = NULL; ICoreWebView2FrameInfo2 *frame = NULL; UINT32 its = 0;
            if (SUCCEEDED(ICoreWebView2FrameInfoCollectionIterator_GetCurrent(at, &any)) && any) {
                if (SUCCEEDED(ICoreWebView2FrameInfo_QueryInterface(any, &IID_ICoreWebView2FrameInfo2, (void **)&frame))) { ICoreWebView2FrameInfo2_get_FrameId(frame, &its); ICoreWebView2FrameInfo2_Release(frame); }
                ICoreWebView2FrameInfo_Release(any);
            }
            found = its == id;
            if (FAILED(ICoreWebView2FrameInfoCollectionIterator_MoveNext(at, &more))) more = FALSE;
        }
        ICoreWebView2FrameInfoCollectionIterator_Release(at);
    }
    ICoreWebView2FrameInfoCollection_Release(all);
    return found;
}
static HRESULT STDMETHODCALLTYPE listed(Ear *me, HRESULT how, ICoreWebView2ProcessExtendedInfoCollection *all) {
    UINT count = 0, id = speaks(me->view) ? main_frame(me->view) : 0;
    if (FAILED(how) || !all || !id) return S_OK;
    ICoreWebView2ProcessExtendedInfoCollection_get_Count(all, &count);
    for (UINT ix = 0; ix < count; ix++) {
        ICoreWebView2ProcessExtendedInfo *one = NULL; ICoreWebView2ProcessInfo *process = NULL; INT32 pid = 0;
        if (FAILED(ICoreWebView2ProcessExtendedInfoCollection_GetValueAtIndex(all, ix, &one)) || !one) continue;
        if (has_frame(one, id) && SUCCEEDED(ICoreWebView2ProcessExtendedInfo_get_ProcessInfo(one, &process)) && process) { ICoreWebView2ProcessInfo_get_ProcessId(process, &pid); ICoreWebView2ProcessInfo_Release(process); }
        ICoreWebView2ProcessExtendedInfo_Release(one);
        if (pid) { workspace_view_put(RUNS, me->view, pid); break; }
    }
    return S_OK;
}
TABLE(listed, GetProcessExtendedInfosCompleted);
static HRESULT STDMETHODCALLTYPE loads(Ear *me, ICoreWebView2 *from, ICoreWebView2ContentLoadingEventArgs *args) {
    (void)from; (void)args;
    ICoreWebView2Environment13 *env = NULL;
    if (SUCCEEDED(ICoreWebView2Environment_QueryInterface(me->view->env, &IID_ICoreWebView2Environment13, (void **)&env))) {
        ICoreWebView2Environment13_GetProcessExtendedInfos(env, (void *)&me->view->ears[LISTED]);
        ICoreWebView2Environment13_Release(env);
    }
    return S_OK;
}
TABLE(loads, ContentLoadingEvent);

// The order of the numbers TOLD and on.
const Table *const workspace_view_ears[MADE] = { &told_table, &pressed_table, &got_table, &tabbed_table, &broke_table, &wants_table, &starts_table, &window_table, &may_table, &loads_table, &listed_table };
