import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
C='pkg/browser/browser_win.c'; H='pkg/browser/heard_win.c'; B='pkg/browser/browser.blood'
mutlib.run([
(C,"g.leads[ix] == held) {","TRUE) {"),
(C,"        g.many_leads = 0;\n        v->covered","        v->covered"),
(C,"        v->covered = FALSE;\n        EnableWindow(v->host, TRUE);\n        g.keys = v->n;","        g.keys = v->n;"),
(C,"        g.keys = v->n;\n        ICoreWebView2Controller_MoveFocus(v->controller, COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);\n        workspace_view_put(LED, v, 0);","        workspace_view_put(LED, v, 0);"),
(C,"        workspace_view_put(LED, v, 0);\n",""),
(C,"if (!v || !v->controller || v->hidden) return;\n    for (uint64_t ix = 0; ix < g.many_leads","if (!v || !v->controller) return;\n    for (uint64_t ix = 0; ix < g.many_leads"),
(C,"many < 4 ? many : 4","many"),
(C,"if (g.many_leads) { LRESULT how = DefSubclassProc(window, code, w, l); lead(workspace_view_held((uint32_t)w)); return how; } break;","break;"),
(H,"if (item->kind == TOOK || item->kind == LED) item->kind = 0;","if (item->kind == TOOK) item->kind = 0;"),
(H,"if (sign & DEAD || (sign &= 0xFFFF) < ' ') return code | BARE;","if ((sign &= 0xFFFF) < ' ') return code | BARE;"),
(H,"return sign >= 'A' && sign <= 'Z' ? sign + ('a' - 'A') : sign;","return sign;"),
(H,"held == ('f' | 1u << 16)","held == ('F' | 1u << 16)"),
(H,"found = its == id;","found = TRUE;"),
(H,"if (pid) { workspace_view_put(RUNS, me->view, pid); break; }","(void)pid;"),
(C,"    TRY(ICoreWebView2_add_ContentLoading(v->page, (void *)&v->ears[LOADS], &unused));\n",""),
(B,"10 => .Some(.Led)","10 => .None"),
(B,"k.code | 0x8_0000","k.code"),
],['pkg/browser','--timeout','120'])
