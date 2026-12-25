"""Do more words make a proof unique, without `#member`? And: how many source files are not UTF-8? Clones at HEAD."""
import re,subprocess,collections
SRC="C:/Users/Firda/src/"
def git(r,*a,inp=None): return subprocess.run(["git","-C",SRC+r,*a],input=inp,capture_output=True,check=True).stdout
sq=lambda t: re.sub(r"[\s\\]+","",t)
def load(r,names):
    out=git(r,"cat-file","--batch",inp="\n".join("HEAD:"+n for n in names).encode()+b"\n"); i=0; d={}
    for n in names:
        e=out.index(b"\n",i); h=out[i:e].split()
        if h[-1]==b"missing": i=e+1; continue
        k=int(h[2]); d[n]=out[e+1:e+1+k]; i=e+2+k
    return d
for r in ["dspace-main-history","thingsboard-master-history"]:
    fs=[f for f in git(r,"ls-tree","-r","--name-only","HEAD").decode().split("\n") if f.endswith((".java",".ts",".properties",".cfg",".yml",".yaml",".xml",".html",".scss"))]
    T=load(r,fs); bad=[]
    for f,b in T.items():
        try: b.decode("utf8")
        except UnicodeDecodeError: bad.append(f)
    c=collections.defaultdict(collections.Counter)
    for f,b in T.items():
        if not f.endswith(".java") or "/test/" in f: continue
        t=b.decode("utf8","replace"); L=t.split("\n"); whole=sq(t)
        for i,l in enumerate(L):
            if re.match(r"\s*@(PreAuthorize|Secured|RolesAllowed)\b.*\)\s*$",l):
                kind="annotation"
                if whole.count(sq(l))<2: c[kind]["one line is enough"]+=1; continue
                for j in range(i+1,min(i+15,len(L))):
                    if re.match(r"\s*(public|private|protected|default)\b.*\(",L[j]):
                        c[kind]["with the head of its method: "+("one" if whole.count(sq("".join(L[i:j+1])))==1 else "still several")]+=1; break
                else: c[kind]["no method head within 15 lines"]+=1
            elif re.match(r"\s*if \(.*\{\s*$",l) and i+1<len(L) and re.match(r"\s*(throw|return)\b",L[i+1]):
                kind="condition"
                for a,z,name in [(0,0,"one line is enough"),(0,1,"with the next line"),(1,1,"and the line before"),(3,2,"three before, two after")]:
                    if whole.count(sq("".join(L[max(0,i-a):i+z+1])))==1: c[kind][name]+=1; break
                else: c[kind]["still several"]+=1
    print("##",r,len(T),"files, not UTF-8:",len(bad),bad[:5])
    for k in c: print("  ",k,dict(c[k]))
