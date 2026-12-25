"""How often does a setting's key stand several times in one YAML file (Spring profiles, several documents)? And which YAML files are templates? Clones at HEAD, git only."""
import re, subprocess, collections
SRC="C:/Users/Firda/src/"
def git(r,*a,inp=None): return subprocess.run(["git","-C",SRC+r,*a],input=inp,capture_output=True,check=True).stdout
for r in ["thingsboard-master-history","dspace-main-history","dspace-angular-main-history","prometheus-charts-main-history"]:
    fs=[f for f in git(r,"ls-tree","-r","--name-only","HEAD").decode().split("\n") if f.endswith((".yml",".yaml"))]
    out=git(r,"cat-file","--batch",inp="\n".join("HEAD:"+n for n in fs).encode()+b"\n"); i=0; c=collections.Counter()
    for n in fs:
        e=out.index(b"\n",i); h=out[i:e].split()
        if h[-1]==b"missing": i=e+1; continue
        k=int(h[2]); t=out[e+1:e+1+k].decode("utf8","replace").replace("\r\n","\n"); i=e+2+k
        c["files"]+=1
        tpl=bool(re.search(r"^\s*\{\{",t,re.M)); c["template"]+=tpl
        c["template under templates/"]+=tpl and "/templates/" in n
        docs=[d for d in re.split(r"^---.*$",t,flags=re.M) if d.strip() and not all(l.strip()=="" or l.lstrip().startswith("#") for l in d.split("\n"))]
        c["several documents, no template"]+=len(docs)>1 and not tpl
        if n.endswith(("application.yml","application.yaml")): c["application.yml"]+=1; c["application.yml with several documents"]+=len(docs)>1
        if n.endswith("values.yaml"): c["values.yaml"]+=1; c["values.yaml that is a template"]+=tpl
    print(r,dict(c))
