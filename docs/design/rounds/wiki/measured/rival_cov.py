import subprocess,re,sys
def run(r,*a): return subprocess.run(["git","-C",r,*a],capture_output=True).stdout.decode("utf8","replace")
M=re.compile(r'@(Get|Post|Put|Delete|Patch|Request)Mapping\s*(\(([^)]*)\))?')
CONST=re.compile(r'String\s+(\w+)\s*=\s*"([^"]*)"')
def cat(r,ps):
    p=subprocess.run(["git","-C",r,"cat-file","--batch"],input="".join("HEAD:"+x+"\n" for x in ps).encode(),capture_output=True).stdout
    out=[];i=0
    for x in ps:
        j=p.index(b"\n",i);n=int(p[i:j].split()[-1]);out.append(p[j+1:j+1+n].decode("utf8","replace"));i=j+2+n
    return out
def norm(u):
    u=u.split("?")[0]; u=re.sub(r'\{[^}]*\}','*',u); return [s for s in u.strip("/").split("/") if s]
r=sys.argv[1]
f=run(r,"ls-tree","-r","--name-only","HEAD").splitlines()
ctl=[x for x in f if x.startswith("application/src/main") and x.endswith("Controller.java")]
tst=[x for x in f if x.startswith("application/src/test") and x.endswith(".java")]
T=cat(r,tst)
calls=set()
# a call = verb helper + url literal(s) up to line end
V={"doGet":"Get","doPost":"Post","doPut":"Put","doDelete":"Delete"}
for t in T:
    for m in re.finditer(r'\b(doGet|doPost|doPut|doDelete)\w*\s*\(([^;]{0,220})',t):
        a=m.group(2).split(";")[0]
        if not a.lstrip().startswith('"'): continue
        # glue "x" + id + "y"
        s="";k=0
        for q in re.finditer(r'"([^"]*)"|\+\s*([^"+,;]+)|(,)',a):
            if q.group(3): break
            s+= q.group(1) if q.group(1) is not None else "{x}"
        calls.add((V[m.group(1)],tuple(norm(s))))
eps=[]
for p,t in zip(ctl,cat(r,ctl)):
    c=dict(CONST.findall(t))
    base="/api"
    h=t.split("public class")[0]; b=re.findall(r'@RequestMapping\(([^)]*)\)',h); q=re.search(r'"([^"]*)"',b[-1]) if b else None
    B=q.group(1).rstrip("/") if q else ("/api/admin" if b and "admin" in b[-1].lower() else "/api")
    if b and not q: print("base?",p.split("/")[-1],b[-1])
    for m in M.finditer(t):
        if m.start()<len(h): continue
        k,a=m.group(1),m.group(3) or ""
        if "class" in t[m.end():m.end()+200].split("{")[0]: continue
        mm=re.search(r'RequestMethod\.(\w+)',a)
        if k=="Request": k=(mm.group(1).title() if mm else "Get")
        u=re.search(r'(?:value|path)?\s*=?\s*\{?\s*"([^"]*)"',a)
        if not u: continue
        eps.append((k,B+"/"+u.group(1).lstrip("/"),p))
def hit(k,u):
    n=norm(u)
    for ck,cn in calls:
        if ck!=k: continue
        c=list(cn)
        for pre in ([],["api"]):
            w=pre+n
            if len(w)==len(c) and all(a=="*" or a==b or b=="*" for a,b in zip(w,c)): return True
    return False
h=[e for e in eps if hit(e[0],e[1])]
print("controllers",len(ctl),"tests",len(tst),"distinct calls",len(calls),"endpoints",len(eps),"called by a test",len(h),round(100*len(h)/len(eps),1))
miss=[e for e in eps if e not in h]
for e in miss[:12]: print("miss",e[0],e[1],e[2].split("/")[-1])
