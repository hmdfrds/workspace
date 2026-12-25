"""How many rights in ThingsBoard's controllers need `#member`, and how many method names there are overloaded. Reads git only."""
import re, subprocess, collections
T="C:/Users/Firda/src/thingsboard-master-history"
g=lambda *a: subprocess.run(["git","-C",T,*a],capture_output=True).stdout.decode("utf8","replace")
c=collections.Counter()
for f in g("ls-tree","-r","--name-only","HEAD").split("\n"):
    if not f.endswith("Controller.java") or "/test/" in f: continue
    t=g("show","HEAD:"+f); flat=re.sub(r"\s+","",t)
    names=collections.Counter(re.findall(r"\n    public [^\n(=]*?(\w+)\s*\(",t))
    for m in re.finditer(r"(@PreAuthorize\(\"[^\n]*\"\))(.*?)\n    public [^\n(]*?(\w+)\s*\(",t,re.S):
        if "@PreAuthorize" in m[2]: continue
        c["rights"]+=1; c["words several times in file"]+=flat.count(re.sub(r"\s+","",m[1]))>1
        c["method name overloaded"]+=names[m[3]]>1
print(dict(c))
