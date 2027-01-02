import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
V='pkg/pages/servers.blood'; G='pkg/pages/pages.blood'
mutlib.run([
(V,'    if goes == .Ends || goes == .Down { return }\n','    if goes == .Down { return }\n'),
(V,'if had > 0 && b.servers[at].waits.len() == 0 {','if b.servers[at].waits.len() == 0 {'),
(V,'if had > 0 && b.servers[at].waits.len() == 0 {','if had > 0 {'),
(G,' && !b.servers.any(|s| s.goes != .Down) }',' }'),
],['pkg/pages'])
