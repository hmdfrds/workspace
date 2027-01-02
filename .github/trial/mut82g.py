import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
C='pkg/pages/calls.blood'; R='pkg/pages/run.blood'; T='pkg/pages/turns.blood'; G='pkg/pages/pages.blood'; A='pkg/pages/acts.blood'
mutlib.run([
# the findings of the second look
(R,', printed: named(b.runs[ix].page, printed) }, now)',' }, now)'),
(R,'named(b.runs[ix].page, printed)','printed'),
(R,'    b.runs[ix].behind = l.printed.clone()\n',''),
(R,'"${behind}${if behind == "" || own == "" { "" } else { "\\n" }}${own}"','"${own}${if behind == "" || own == "" { "" } else { "\\n" }}${behind}"'),
('pkg/pages/calls.blood','${if g.printed == "" { "" } else {','${if true { "" } else {'),
(T,'for ix in b.in_turn()','for ix in 0..b.runs.len()'),
(R,'else if again && why != "" {','else if again && why == "never" {'),
# whose turn it is, and the circle
(T,' || (x.called && !called)',''),
(T,'!(x.stage is .Waits) || (x.called && !called)','(x.called && !called)'),
(T,'(x.called == called && x.n < n)','(x.n < n)'),
(C,'if n == run { return "They would wait for each other for ever: ${so}. Nothing was done." }','if n == run && false { return "They would wait for each other for ever: ${so}. Nothing was done." }'),
(C,'for more in b.waits_for(b.runs[at]) { next.push((more, so.clone())) }','if false { next.push((n, so.clone())) }'),
(C,'if r.stage is .Waits { b.same_before(r) }','if r.stage is .Waits { [] }'),
# what becomes of the call
(C,'if !b.runs[at].act || stage is .Waits {','if !b.runs[at].act {'),
(C,'        if begins { b.stop(at, "Whoever called it has ended.", now); return "" }\n','        b.stop(at, "Whoever called it has ended.", now)\n'),
(C,'        if begins { b.stop(at, "Whoever called it has ended.", now); return "" }\n',''),
(T,'b.runs[ix].called || b.has_room(page, b.runs[ix].act)','(b.runs[ix].called && !b.runs[ix].act) || b.has_room(page, b.runs[ix].act)'),
(T,'let acts = act && b.hands.count(|h| !h.called && h.act)','let acts = act && b.hands.count(|h| h.act)'),
(C,'if !o.changes || o.page { b.runs[ix].open = .None }','if !o.changes { b.runs[ix].open = .None }'),
(C,'if !o.changes || o.page { b.runs[ix].open = .None }','b.runs[ix].open = .None'),
(C,'if stage is .Works { .. } || begins { b.stop(at, "Whoever called it was stopped.", now) }',''),
(R,'let _ = b.let_go(ix, true, now)','let _ = b.let_go(ix, false, now)'),
# what is said
(C,'if number == 0 {','if false {'),
(C,'${if d.through == "" { "" } else { "${d.through}, " }}${b.runs[ix].page} ${name}','${b.runs[ix].page} ${name}'),
(C,'(d.by.clone(), "${if','("", "${if'),
(R,'b.runs[ix].gave = text.clone(); in_words(text)','b.runs[ix].gave = text.clone(); text.clone()'),
(R,'if more == "" { "" } else { "\\n${more}" }','if more == "" { "" } else { "" }'),
(R,'"${last.text}${beside(printed)}"','last.text.clone()'),
(R,"    b.runs[ix].prints(printed)\n    if l.sealed is","    if l.sealed is"),
(R,"    b.runs[ix].prints(printed)\n    if b.runs[ix].what is .Use","    if b.runs[ix].what is .Use"),
(R,'if reply.status is .Read || reply.status is .Done {','if reply.status is .Read {'),
(R,'let stays = b.runs[ix].called || match','let stays = b.runs[ix].above is .Some(_) || match'),
(G,'through: a.through.clone(), ',''),
(G,'let also = if more.len() > 0 {','let also = if false {'),
(G,'b.below(b.runs[ix]) is .Some(_)','false'),
(A,'", through ${d.through}"','""'),
('pkg/pages/run.blood','if last.status is .Read || last.status is .Done || last.status is .Already { last.clone() }','if false { last.clone() }'),
('pkg/pages/run.blood','const PRINTED_MOST: u64 = 40','const PRINTED_MOST: u64 = 41'),
('pkg/pages/run.blood','nobody understands.", now, printed)','nobody understands.", now)'),
],['pkg/pages'])
