import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
V='pkg/script/serve.blood'; W='pkg/script/serve_win.c'; P='pkg/script/process.blood'
mutlib.run([
(V,'if what.line != "" {','if false {'),
(W,'!at || at < born ? older : own','!at ? older : own'),
(P,'for s in move served { let Served { child, .. } = move s; for c in move child { (move c).abort() } }','for s in move served { let Served { child, .. } = move s; for c in move child { match (move c).detach() { .Ok(_) => {}, .Err(e) => { let std.sys.IoDetachError { child: kept, .. } = move e; (move kept).abort() } } } }'),
],['pkg/script'])
