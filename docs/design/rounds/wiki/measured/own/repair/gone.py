"""Which groups do the 294 settings belong to that were gone after a year? Uses keys.py's reading."""
import contextlib, io, os, collections, sys
src=open(sys.argv[1],encoding="utf8").read().split("tot=")[0]; exec(src)
c=collections.Counter()
for f in git("ls-tree","-r","--name-only",O).split("\n"):
    if not re.search(r"\.ya?ml$",f) or "test" in f or "/src/main/resources/" not in "/"+f: continue
    a,b=read(O,f),read(N,f)
    for k,v in a.items():
        if v is not None and k not in b: c[".".join(k.split(".")[:2])]+=1
print(sum(c.values()),c.most_common(9))
