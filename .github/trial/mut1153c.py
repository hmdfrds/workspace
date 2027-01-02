import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
V='pkg/script/view.blood'; H='pkg/script/hand.blood'
# As it stands in the script, and here as Blood has it.
e=lambda t: t.replace('\\','\\\\').replace('"','\\"').replace('$','$$')
mutlib.run([(f,e(a),e(b)) for f,a,b in [
(V,"kind === best && createHash(kind)","createHash(kind)"),
(V,".replaceAll(\"'\", '%27')",""),
(H,"...new Set([...own, ...names])","...[...own, ...names]"),
]],['pkg/script','-k','(#1153)'])
