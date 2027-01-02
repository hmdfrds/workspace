import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
V='pkg/pages/servers.blood'; C='pkg/pages/calls.blood'; G='pkg/pages/pages.blood'
mutlib.run([
# the four mistakes of the critic: early, down, left, join
(V,'waits: [to] })\n','waits: [] })\n    b.hears(to, std.json.encode("${name} is up."))\n'),
(V,'    b.servers[at].stops.push(.Page(to))\n','    b.hears(to, std.json.encode("${l.name} is down."))\n'),
(V,'if had > 0 && b.servers[at].waits.len() == 0 &&','if had > 0 &&'),
(V,'else { b.servers[at].waits.push(to) }','else { b.hears(to, std.json.encode("${name} is up.")) }'),
# who starts nothing
(V,'if !b.runs[ix].act { b.hears_no(to, .Refused, "Only an act starts or ends a program."); return }',''),
(V,'let no = if s.goes == .Ends {','let no = if false {'),
(V,'else if !s.what.same(what) {','else if false {'),
(V,'else if s.goes == .Starts && s.was {','else if false {'),
(V,'if what.port != 0 && b.servers.find_index(|s| s.goes != .Down && s.what.port == what.port)','if false && b.servers.find_index(|s| s.goes != .Down && s.what.port == what.port)'),
(V,'for old in [s.n for s in b.servers if s.page == page && s.name == name] { b.drop_server(old) }',''),
(V,'a.cwd == b.cwd && a.port == b.port && a.text == b.text','a.cwd == b.cwd'),
# what was seen, and what becomes of it
(V,'if b.servers[at].goes == .Ends || b.servers[at].goes == .Down { return }','if b.servers[at].goes == .Down { return }'),
(V,'    if goes == .Ends || goes == .Down { return }\n','    if goes == .Down { return }\n'),
(V,'    b.servers[at].was = true\n',''),
(V,'if !b.servers[at].was { b.end_server(at, "Port','if true { b.end_server(at, "Port'),
(V,'if b.servers[at].ended == "" { b.servers[at].ended = how.clone() }','b.servers[at].ended = how.clone()'),
(V,'if s.stops.len() > 0 { "" } else { named(s.name, printed) }','named(s.name, printed)'),
(V,'if s.stops.len() > 0 { "" } else { named(s.name, printed) }','if s.stops.len() > 0 { "" } else { printed.clone() }'),
(V,'if began { .Unavailable } else { .Refused }','.Unavailable'),
(V,'if left == "" { "" } else {','if true { "" } else {'),
(V,'if down.len() > DOWN_MOST {','if false {'),
(V,'b.servers[ix].since < b.servers[first].since','b.servers[ix].since > b.servers[first].since'),
# who waits no more
(V,'&& b.servers[at].goes == .Starts && !b.servers[at].was { b.end_server(at, "The act','&& b.servers[at].goes != .Down { b.end_server(at, "The act'),
(V,'b.servers[at].stops.retain(|e| !(e is .Page(w) && w.run == run))',''),
(V,'if s.goes != .Starts || s.was || now - s.since < UP_MS','if s.goes != .Starts || now - s.since < UP_MS'),
(V,'now - s.since < UP_MS { continue }','true { continue }'),
# what is said
(V,'if s.goes == .Down { b.tell(from, .Already,','if false { b.tell(from, .Already,'),
(V,'let up = s.goes == .Up || (s.goes == .Ends && s.was)','let up = s.goes == .Up'),
(V,'if s.was { "it runs, and nobody has listened','if false { "it runs, and nobody has listened'),
(V,'if page == "" || s.page == page]','if true]'),
(G,' || b.servers.any(|s| s.goes == .Ends || (s.goes == .Starts && !s.was)) }',' }'),
(G,' && !b.servers.any(|s| s.goes != .Down) }',' }'),
],['pkg/pages'])
