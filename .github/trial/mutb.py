import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
C='pkg/browser/browser_win.c'; H='pkg/browser/heard_win.c'
mutlib.run([
(C,"g.leads[ix] == held) {","g.leads[ix] == held || held) {"),
(C,"if (!v || !v->controller || v->hidden) return;\n    for (uint64_t ix = 0; ix < g.many_leads","if (!v || !v->controller) return;\n    for (uint64_t ix = 0; ix < g.many_leads"),
(C,"many < 4 ? many : 4","many"),
(C,"if (g.many_leads) { LRESULT how","if (g.many_leads > 9) { LRESULT how"),
(H,"if (item->kind == TOOK || item->kind == LED) item->kind = 0;","if (item->kind == TOOK) item->kind = 0;"),
(H,"if (sign & DEAD || (sign &= 0xFFFF) < ' ') return code | BARE;","if ((sign &= 0xFFFF) < ' ') return code | BARE;"),
(H,"found = its == id;","found = its == id || id;"),
],['pkg/browser','--timeout','120'])
