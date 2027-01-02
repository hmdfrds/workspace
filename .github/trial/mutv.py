import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
R='pkg/pages/run.blood'
mutlib.run([
(R,"if b.runs[ix].act && !of_this && b.runs","if b.runs[ix].act && b.runs"),
(R,"own.number == used.number && own.script == used.script","own.script == used.script && own.number <= used.number || own.number == used.number"),
(R,"own.number == used.number && own.script == used.script","own.number == used.number && own.script != used.script"),
],['pkg/pages','--timeout','300'])
