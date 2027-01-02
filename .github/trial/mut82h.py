import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
C='pkg/pages/calls.blood'; R='pkg/pages/run.blood'; T='pkg/pages/turns.blood'; G='pkg/pages/pages.blood'; A='pkg/pages/acts.blood'
mutlib.run([
# the findings of the second look
# whose turn it is, and the circle
# what becomes of the call
(T,'let acts = act && b.hands.count(|h| !h.called && h.act)','let acts = act && b.hands.count(|h| h.act)'),
# what is said
(R,'let stays = b.runs[ix].above is .Some(_) || match','let stays = match'),
],['pkg/pages'])
