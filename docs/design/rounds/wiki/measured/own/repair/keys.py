"""One year of settings in ThingsBoard: which keys got another value, and which are gone, file by file. Same reading as q1first/values.py; git only."""
import re, subprocess, collections
T="C:/Users/Firda/src/thingsboard-master-history"; O,N="c6a31a1c4c","78beec0d75"
def git(*a): return subprocess.run(["git","-C",T,*a],capture_output=True).stdout.decode("utf8","replace")
def read(rev,f):
    way,out=[],{}
    for l in git("show",f"{rev}:{f}").split("\n"):
        m=re.match(r"( *)([\w.\-/]+): *(.*)$",l)
        if not m: continue
        d=len(m[1]); way=[w for w in way if w[0]<d]+[(d,m[2])]; v=re.sub(r"\s+#.*$","",m[3]).strip()
        if v: k=".".join(w[1] for w in way); out[k]=None if k in out else v
    return out
def val(v):
    v=v.strip("\"'"); m=re.fullmatch(r"\$\{[\w.]+:(.*)\}",v); return (m[1] if m else v).strip("\"'")
tot=collections.Counter()
for f in git("ls-tree","-r","--name-only",O).split("\n"):
    if not re.search(r"\.ya?ml$",f) or "test" in f: continue
    a,b=read(O,f),read(N,f)
    app="/src/main/resources/" in "/"+f
    n=[k for k,v in a.items() if v is not None]
    gone=[k for k in n if k not in b]; ch=[k for k in n if b.get(k) is not None and val(a[k])!=val(b[k])]
    g="settings of the programs" if app else "other YAML (docker, workflows)"
    tot[g,"keys"]+=len(n); tot[g,"other value"]+=len(ch) if b else 0; tot[g,"key gone, file there"]+=len(gone) if b else 0; tot[g,"file gone"]+=0 if b else len(n)
    if app and (gone or ch): print(f,len(n),"gone",len(gone),gone[:6],"changed",len(ch))
print(dict(tot))
