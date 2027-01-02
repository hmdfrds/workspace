import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
V='pkg/pages/version.blood'; A='pkg/pages/about.blood'; K='pkg/pages/keeper.blood'
mutlib.run([
(V,'u.source == o.source && u.view == o.view','u.source == o.source'),
(V,'u.source == o.source && u.view','u.view'),
(V,'source: o.source, view: o.view','source: o.source'),
(V,'source: o.source, view: o.view','view: o.view'),
(V,'acts: u.acts.clone(), view: u.view.clone()','acts: u.acts.clone()'),
(A,' && o.view is .None',''),
(K,' view: .None,',''),
(K,'Used { script: "",','Used {'),
(K,'view: .None, source, ..used','view: .None, source: [], ..used'),
(K,'view: .None, source, ..used','view: .None, ..used'),
(K,"'n' | 'r' | 't' | 'b' | 'f' | 'v' | '0'","'n' | 'r' | 't' | 'b' | 'f' | 'v'"),
(K,"hex_to(b, at + 2, 2)","at + 2"),
(K,"hex_to(b, at + 2, 4)","hex_to(b, at + 2, 5)"),
(K,"{ to + 1 } else { to }","{ to } else { to }"),
(K,"_ => { at += 2; continue }","_ => { at += 1; continue }"),
(K,"b[to] >= 'A' && b[to] <= 'F'","b[to] >= 'A' && b[to] <= 'E'"),
(K,"to < at + most && ",""),
(K,"at + 1 < b.len","at < b.len"),
],['pkg/pages'])
