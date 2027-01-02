import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
C='pkg/browser/browser_win.c'; B='pkg/browser/browser.blood'
mutlib.run([
# 0: the queue and the files
(C,"if (v->unread > MOST) return;",""),
(C,"if (v->unread++ == MOST)","if (v->unread++ == MOST + 1)"),
(C,"item->kind == SAID || item->kind == ASKED || item->kind == GOES","item->kind == ASKED || item->kind == GOES"),
(C,"queue.first = item->next; if (!queue.first) queue.last = NULL;","queue.first = item->next;"),
(C,"if (SUCCEEDED(ICoreWebView2HttpRequestHeaders_Contains(heads, L\"Range\", &part)) && part)","if (part)"),
(C,"        ICoreWebView2WebResourceRequestedEventArgs_AddRef(args);\n",""),
(C,"if (one->n != wait) continue;",""),
(C,"put_of_page(SAID, me->view, 0, text);","put_of_page(GOES, me->view, 0, text);"),
(C,"workspace_view_tell(uint32_t n, const wchar_t *text) { View *v = view_of(n); if (v && v->page)","workspace_view_tell(uint32_t n, const wchar_t *text) { View *v = view_of(n); if (v && !v->page)"),
(C,"status, status < 300 ? L\"OK\" : L\"No\", heads,","status, L\"OK\", L\"\","),
# 1: where it goes, and what it may
(C,"!path || (path[0] == L'/' && !wcschr(L\"?#\", path[1]))","!path"),
(C,"!path || (path[0] == L'/' && !wcschr(L\"?#\", path[1]))","!path || path[0] == L'/'"),
(C,"        ICoreWebView2NavigationStartingEventArgs_put_Cancel(args, TRUE);\n",""),
(C,"&& wcschr(L\"/?#\", address[size])",""),
(C,"    ICoreWebView2NewWindowRequestedEventArgs_put_Handled(args, TRUE);\n",""),
(C,"if (address && !me->view->closed) put_of_page(GOES, me->view, hand, address);",""),
(C,"? COREWEBVIEW2_PERMISSION_STATE_ALLOW : COREWEBVIEW2_PERMISSION_STATE_DENY","? COREWEBVIEW2_PERMISSION_STATE_DENY : COREWEBVIEW2_PERMISSION_STATE_ALLOW"),
(C,"SUCCEEDED(how) ? pid : how","SUCCEEDED(how) ? 0 : how"),
(C,"if (v->closed) { if (controller) ICoreWebView2Controller_Close(controller); return S_OK; }","if (v->closed) return S_OK;"),
(C,"if (v->controller) { ICoreWebView2Controller_Close(v->controller);","if (v->controller) {"),
# 2: closing, and the place
(C,"if (!g.views && g.env) {","if (0 && g.env) {"),
(C,"if (v->host) { DestroyWindow(v->host); v->host = NULL; }",""),
(C,"if (FAILED(how) || !env || !g.views) { nobody(how); return S_OK; }","if (FAILED(how) || !env) { nobody(how); return S_OK; }"),
(C,"lay(v); v->at = was;","lay(v);"),
(C,"case WM_EXITSIZEMOVE: g.pulled = FALSE; break;","case WM_EXITSIZEMOVE: break;"),
(C,"v->at.right += is.right - g.size.cx;",""),
(C,"v->at.bottom += is.bottom - g.size.cy;",""),
(C,"if (w > 0 && h > 0) {","if (1) {"),
(C,"RGN_DIFF","RGN_AND"),
(C,"if (covered) SetFocus(g.window);",""),
# 3: keys, and failing
(C,"if (v->host) EnableWindow(v->host, !covered);",""),
(C,"case WM_LBUTTONDOWN: case WM_RBUTTONDOWN: case WM_MBUTTONDOWN: pressed_here(); break;",""),
(C,"    lay(v);\n}\n\n// The place where","}\n\n// The place where"),
(C,"if (!loader) return HRESULT_FROM_WIN32(GetLastError());","if (!loader) return E_FAIL;"),
(C,"for (View *v = g.views; v; v = v->next) put(FAILED, v->n, how, NULL, 0); }","(void)how; }"),
(C,"for (View *v = g.views; v; v = v->next) make(v);","make(g.views);"),
(C,"if (!gone_ahead) {","if (1) {"),
(B,"if size < 0 { return all }","if size <= 0 { return all }"),
(B,"parts.len() != 3","parts.len() == 99"),
(B,"0xFFFF_FFFF => \"The page said","0xFFFF_FFFE => \"The page said"),
],['pkg/browser','--timeout','120'])
