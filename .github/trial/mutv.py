import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
P='pkg/pages/pages.blood'; R='pkg/pages/run.blood'; T='pkg/pages/turns.blood'; V='pkg/pages/sight.blood'
mutlib.run([
# 0: the run
(R,"if a.above is .Some(_) || a.sight is .Some(_) { [] } else {","if a.above is .Some(_) { [] } else {"),
(R,"    if a.sight is .Some(s) { b.show(s, .Numbered { run: b.next }) }\n",""),
(R,"b.show(s, .Numbered { run: b.next })","b.show(s, .Numbered { run: b.next + 1 })"),
(R,"{ r.called || r.seen }","{ r.called }"),
(T,"if b.runs[ix].in_json() { \",","if b.runs[ix].called { \","),
(R,"if reply.status is .Read || reply.status is .Done { .Gave {","if reply.status is .Read { .Gave {"),
(R,"{ .No { status: last.status,","{ .No { status: .Unavailable,"),
(R,"printed: named(b.runs[ix].page, printed) } })","printed } })"),
(R,"b.runs[ix].also = more.clone(); ",""),
(R,'            b.runs[ix].also = "${b.runs[ix].also}${unsaid}".trim().clone()\n',""),
(R,"why: last.text.clone(), printed: named(","why: reply.text.clone(), printed: named("),
# 1: how long, and who keeps it
(R,"b.runs[ix].above is .Some(_) || b.runs[ix].seen ||","b.runs[ix].above is .Some(_) ||"),
(R,"b.runs[ix].above is .Some(_) || b.runs[ix].seen ||","b.runs[ix].above is .Some(_) || (b.runs[ix].seen && b.runs[ix].act) ||"),
(R,"else { b.acts_of_before(page, used, now); b.finish(","else { b.finish("),
(R,"if b.runs[ix].act && b.runs[ix].stage is .Waits && b.runs[ix].page == page {","if b.runs[ix].act && b.runs[ix].stage is .Waits {"),
(R,"if b.runs[ix].act && b.runs[ix].stage is .Waits && b.runs[ix].page == page {","if b.runs[ix].seen && b.runs[ix].act && b.runs[ix].stage is .Waits && b.runs[ix].page == page {"),
(R,"(r.above is .Some(_) || (r.seen && !r.act))","(r.above is .Some(_))"),
(R,"(r.above is .Some(_) || (r.seen && !r.act))","(r.above is .Some(_) || r.seen)"),
(R,"else if r.seen && !r.act { \"A page","else if false { \"A page"),
# the door
(P,"if a.sight is .Some(s) { let no = s.old(page, used); if no != \"\" { return .Some((.Refused, no)) } }\n","\n"),
(P,"else if a.sight is .Some(s) { b.show(s, .No { status, why: text, printed: \"\" }) }\n","\n"),
(P,"&& !(a.want is .Ask { .. } || a.want is .Do { .. })","&& false"),
(V,"if s.version != now.number {","if s.version > now.number {"),
(V,"if s.sum != now.sum() {","if false {"),
# 2: closed
(V,"s.view == view) { continue }","s.view != view) { continue }"),
(V,"        b.runs[ix].sight = .None\n",""),
(V,"if b.runs[ix].act || b","if !b.runs[ix].act || b"),
(V,"if b.runs[ix].act || b","if b"),
(V,"b.runs[ix].stage is .Over { .. } || ",""),
(V,"        b.stop(ix, \"Its page was closed.\", now)\n",""),
(V,"call: s.call, what }","call: s.call + 1, what }"),
],['pkg/pages','--timeout','300'])
