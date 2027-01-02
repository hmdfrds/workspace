import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
R='pkg/files/room.blood'
mutlib.run([
# whoever gets the lock while the folder is emptied takes it for theirs
(R,'    let all = empty_room(at) && try { std.sys.Fs.remove("${at}/${LOCK}")?; true } catch { std.sys.IoError { .. } => false }\n    release(move own)\n','    release(move own)\n    let all = empty_room(at) && try { std.sys.Fs.remove("${at}/${LOCK}")?; true } catch { std.sys.IoError { .. } => false }\n'),
],['pkg/files'])
