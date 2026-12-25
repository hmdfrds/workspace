"""Can `#member` tell equal words apart? Java and TypeScript at HEAD of the clones. Also: YAML files that are templates or hold several documents."""
import re, subprocess, collections, sys
SRC="C:/Users/Firda/src/"
def git(r,*a,inp=None): return subprocess.run(["git","-C",SRC+r,*a],input=inp,capture_output=True,check=True).stdout
def load(r,names):
    out=git(r,"cat-file","--batch",inp="\n".join("HEAD:"+n for n in names).encode()+b"\n"); i=0; d={}
    for n in names:
        e=out.index(b"\n",i); h=out[i:e].split()
        if h[-1]==b"missing": i=e+1; continue
        k=int(h[2]); d[n]=out[e+1:e+1+k].decode("utf8","replace").replace("\r\n","\n"); i=e+2+k
    return d
sq=lambda t: re.sub(r"[\s\\]+","",t)
def blank(t): # same length, without strings and comments
    return re.sub(r'"""[\s\S]*?"""|"(?:\\.|[^"\\\n])*"|\'(?:\\.|[^\'\\\n])*\'|//[^\n]*|/\*[\s\S]*?\*/',lambda m: re.sub(r"[^\n]"," ",m[0]),t)
KEY={"if","for","while","switch","catch","return","else","try","synchronized","new","throw","super","this"}
NAME=re.compile(r"^(?:(?:public|protected|private|static|final|abstract|synchronized|default) )*(?:<[^(]{1,80}> )?[\w.<>\[\],?]+ ?[\w.<>\[\],? ]{0,60} (\w+) ?\(|^(?:public|protected|private) (\w+) ?\(")
def members(t):
    """Members of a class: at depth 1 or 2 outside strings and comments, the text since the last ; { or } up to the closing bracket."""
    b=blank(t); out=[]; stack=[]; s=0; par=0
    for i,ch in enumerate(b):
        if ch=="(": par+=1
        elif ch==")": par-=1
        elif par: continue
        elif ch==";": s=i+1
        elif ch=="{":
            head=re.sub(r"\s+"," ",re.sub(r"@\w+(?:\.\w+)*(?:\s*\([^()]*(?:\([^()]*\)[^()]*)*\))?"," ",b[s:i])).strip()[:300]
            m=NAME.match(head); n=(m[1] or m[2]) if m else None
            if n in KEY or head.split(" ")[0] in KEY or "=" in head.split("(")[0]: n=None
            stack.append((n,s)); s=i+1
        elif ch=="}":
            if stack:
                n,f=stack.pop()
                if n: out.append((n,f,i))
            s=i+1
    return out
def words(t):
    L=t.split("\n"); pos=0
    for i,l in enumerate(L):
        if re.match(r"\s*@(PreAuthorize|Secured|RolesAllowed)\b.*\)\s*$",l): yield "annotation",l.strip(),pos
        elif re.match(r"\s*if \(.*\{\s*$",l) and i+1<len(L) and re.match(r"\s*(throw|return)\b",L[i+1]): yield "condition",l.strip(),pos
        pos+=len(l)+1
for r in ["dspace-main-history","thingsboard-master-history"]:
    fs=[f for f in git(r,"ls-tree","-r","--name-only","HEAD").decode().split("\n") if f.endswith(".java") and "/test/" not in f]
    T=load(r,fs); c=collections.Counter(); mm=over=0; ex=[]; lens=[]
    for f,t in T.items():
        ws=list(words(t)); 
        M=members(t); names=collections.Counter(m[0] for m in M); mm+=len(M); over+=sum(1 for m in M if names[m[0]]>1)
        lens+= [t.count("\n",a,b) for _,a,b in M]
        if not ws: continue
        whole=sq(t)
        for kind,w,p in ws:
            c[kind,"all"]+=1
            n=whole.count(sq(w))
            if n<2: continue
            c[kind,"several in file"]+=1
            own=[m for m in M if m[1]<=p<m[2]]
            if not own: c[kind,"  no member found"]+=1; continue
            own=min(own,key=lambda m:m[2]-m[1])
            if names[own[0]]>1: c[kind,"  member name stands several times"]+=1; ex.append((f,own[0],w))
            elif sq(t[own[1]:own[2]]).count(sq(w))>1: c[kind,"  several inside the member"]+=1
            else: c[kind,"  member tells them apart"]+=1
    lens.sort()
    print("\n##",r,len(T),"files; members",mm,"with a name that stands several times",over, "lines middle/90%",lens[len(lens)//2],lens[len(lens)*9//10])
    for k,v in sorted(c.items()): print("  ",k,v)
    for e in ex[:4]: print("     ",e)
r="dspace-angular-main-history"
fs=[f for f in git(r,"ls-tree","-r","--name-only","HEAD").decode().split("\n") if f.endswith("routes.ts")]
T=load(r,fs); a=s=0
for f,t in T.items():
    whole=sq(t)
    for m in re.finditer(r"canActivate(?:Child)?: \[[^\]]*\]",t):
        a+=1; s+= whole.count(sq(m[0]))>1
print("\n## angular route guards:",a,"stand several times in their file:",s,"of",len(T),"files")
for r in ["prometheus-charts-main-history","thingsboard-master-history","dspace-main-history"]:
    fs=[f for f in git(r,"ls-tree","-r","--name-only","HEAD").decode().split("\n") if f.endswith((".yaml",".yml"))]
    T=load(r,fs); print("\n##",r,"yaml",len(T),"with {{ at a place yaml cannot read (line begins with {{)",sum(bool(re.search(r"^\s*\{\{",t,re.M)) for t in T.values()),"several documents",sum(len(re.findall(r"^---\s*$",t,re.M))>1 for t in T.values()))
