import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
R='pkg/files/room.blood'; A='pkg/files/alone.blood'
mutlib.run([
(R,'if std.sys.Fs.exists(lock) ?? false {','if true {'),
(R,'if e.name != LOCK { try','if true { try'),
(R,'catch { std.sys.IoError { .. } => { all = false } }','catch { std.sys.IoError { .. } => {} }'),
(R,'if !e.name.starts_with(NAMED) || ','if '),
(R,'alone_there("${at}','alone("${at}'),
(R,'std.path.parent_in(std.path.host_flavor(), own)','std.path.parent(own)'),
(R,'std.sys.IoError { .. } => return false } { if e.name','std.sys.IoError { .. } => [] } { if e.name'),
(R,'if stop() { break }',''),
(R,'if !a.locked {','if false {'),
(R,'let all = empty_room(at) && try','let all = true && try'),
(R,'try { std.sys.Fs.remove("${at}/${LOCK}")?; true }','try { std.sys.Fs.exists("${at}/${LOCK}")? }'),
(R,'    release(move own)\n    all &&','    release(move own)\n    true &&'),
(R,'for _ in 0..ROOM_TRIES','for _ in 0..1'),
(A,'sure = false; true','true'),
(A,'        .WouldBlock => false','        .WouldBlock => true'),
],['pkg/files'])
