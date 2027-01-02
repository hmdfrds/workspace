import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
D='pkg/backup/database.blood'; P='pkg/backup/pack.blood'; C='pkg/backup/copy.blood'
mutlib.run([
(P,'            p.add(folder, path, stop)\n            // After it: what `stop` broke off is not missing, for there is no copy.\n            if stop() { return .None }\n','            if stop() { return .None }\n            p.add(folder, path, stop)\n'),
],['pkg/backup','-k','#1184'])
