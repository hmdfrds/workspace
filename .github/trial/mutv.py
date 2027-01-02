import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
P='pkg/pages/pages.blood'; R='pkg/pages/run.blood'; T='pkg/pages/turns.blood'; V='pkg/pages/sight.blood'
mutlib.run([
# 0: the run
(R,"if a.above is .Some(_) || a.sight is .Some(_) { [] } else {","if a.above is .Some(_) { [] } else {"),
(R,"    if a.sight is .Some(s) { b.show(s, .Begun { run: b.next }) }\n",""),
(R,"b.show(s, .Begun { run: b.next })","b.show(s, .Begun { run: b.next + 1 })"),
(R,"{ r.called || r.seen }","{ r.called }"),
(T,"if b.runs[ix].in_json() { \",","if b.runs[ix].called { \","),
(R,"std.mem.replace(mut b.runs[ix].sight, .None) is .Some(s)","b.runs[ix].sight is .Some(s)"),
(R,"if reply.status is .Read || reply.status is .Done { .Gave { json: gave } } else {","if reply.status is .Read { .Gave { json: gave } } else {"),
(R,"why: last.text.clone(), printed: named(","why: reply.text.clone(), printed: named("),
# 1: how long, and who keeps it
(R,"b.runs[ix].above is .Some(_) || b.runs[ix].seen ||","b.runs[ix].above is .Some(_) ||"),
(R,"b.runs[ix].above is .Some(_) || b.runs[ix].seen ||","b.runs[ix].above is .Some(_) || b.runs[ix].sight is .Some(_) ||"),
(R,"(r.above is .Some(_) || (r.seen && !r.act))","(r.above is .Some(_))"),
(R,"(r.above is .Some(_) || (r.seen && !r.act))","(r.above is .Some(_) || r.seen)"),
(R,"else if r.seen && !r.act { \"A page","else if false { \"A page"),
# the door
(P,"if a.sight is .Some(s) { let no = s.old(page, used.number); if no != \"\" { return .Some((.Refused, no)) } }\n","\n"),
(P,"else if a.sight is .Some(s) { b.show(s, .No { status, why: text, printed: \"\" }) }\n","\n"),
(V,"if s.version == now { \"\" }","if s.version <= now { \"\" }"),
# 2: closed
(V,"s.view == view) { continue }","s.view != view) { continue }"),
(V,"        b.runs[ix].sight = .None\n",""),
(V,"if !b.runs[ix].act { b.stop(","if b.runs[ix].act { b.stop("),
(V,"if !b.runs[ix].act { b.stop(","if true { b.stop("),
(V,"if !b.runs[ix].act { b.stop(","if false { b.stop("),
(V,"call: s.call, what }","call: s.call + 1, what }"),
],['pkg/pages','--timeout','300'])
