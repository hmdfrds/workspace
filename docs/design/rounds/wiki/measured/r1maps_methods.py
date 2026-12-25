# How often does code a page could cite change in one year: whole file vs one method body vs signature+annotations vs one config key
import subprocess,re,sys
R='C:/Users/Firda/src/thingsboard-master-history';A='78beec0d75bfacfcd90100f49b8683314404b8d3';B='HEAD'
def g(*a,inp=None): return subprocess.run(['git','-C',R,*a],input=inp,capture_output=True).stdout
def files(rev,pat):
    return [l for l in g('ls-tree','-r','--name-only',rev).decode('utf8','replace').split('\n') if re.search(pat,l)]
def cat(rev,fs):
    out=g('cat-file','--batch',inp=''.join(f'{rev}:{f}\n' for f in fs).encode());r={};i=0
    for f in fs:
        j=out.index(b'\n',i);h=out[i:j].split()
        if h[-1]==b'missing': i=j+1;continue
        n=int(h[2]);r[f]=re.sub(r'^\s*/\*.*?\*/','',out[j+1:j+1+n].decode('utf8','replace'),count=1,flags=re.S);i=j+1+n+1
    return r
SIG=re.compile(r'^    (?:public|protected|private)[^;={}()]*?\b(\w+)\s*\(',re.M)
def methods(t):
    d={}
    for m in SIG.finditer(t):
        i=t.find('{',m.end());s=t.find(';',m.end())
        if i<0 or (0<=s<i): continue
        k=i;dep=0
        while k<len(t):
            if t[k]=='{':dep+=1
            elif t[k]=='}':
                dep-=1
                if dep==0:break
            k+=1
        # annotations above
        a=m.start();ls=t[:a].split('\n')[:-1];ann=[]
        while ls and re.match(r'^    (@|  )',ls[-1]) : ann.insert(0,ls.pop())
        ann=[x for x in ann if re.search(r'@(Pre|Get|Post|Put|Delete|Request|Transactional|Scheduled)',x)]
        n=lambda s:re.sub(r'\s+','',re.sub(r'//.*|/\*.*?\*/','',s,flags=re.S) if False else re.sub(r'\s+','',s))
        head=n('\n'.join(ann)+t[a:i]); d.setdefault(m[1],[]).append((head,n(t[i:k+1])))
    return d
for name,pat in [('controllers',r'src/main/java/.*Controller\.java$'),('services',r'src/main/java/.*Service(Impl)?\.java$')]:
    fs=files(A,pat);o=cat(A,fs);n=cat(B,fs)
    ft=fc=mt=mb=mh=mg=0
    allB={}
    for f in fs:
        ft+=1
        if f not in n: fc+=1
        elif n[f]!=o[f]: fc+=1
        x=methods(o[f]);y=methods(n.get(f,''))
        for k,v in x.items():
            mt+=1
            if k not in y: mg+=1
            else:
                if sorted(q[0] for q in v)!=sorted(q[0] for q in y[k]): mh+=1
                if sorted(q[1] for q in v)!=sorted(q[1] for q in y[k]): mb+=1
    print(name,'files',ft,'changed/gone',fc,f'{fc/ft:.0%}','| methods',mt,'gone',mg,f'{mg/mt:.1%}','head changed',mh,f'{mh/mt:.1%}','body changed',mb,f'{mb/mt:.1%}')
y='application/src/main/resources/thingsboard.yml'
def keys(t):
    st=[];d={}
    for l in t.split('\n'):
        m=re.match(r'^(\s*)([\w.\-"\[\]]+):\s*(.*)$',l)
        if not m or l.strip().startswith('#'):continue
        i=len(m[1])
        while st and st[-1][0]>=i: st.pop()
        st.append((i,m[2]));v=re.sub(r'\s+#.*','',m[3]).strip()
        if v and not v.startswith('#'): d['.'.join(s[1] for s in st)]=v
    return d
a=keys(cat(A,[y])[y]);b=keys(cat(B,[y])[y])
print('yml keys',len(a),'gone',sum(k not in b for k in a),'value changed',sum(k in b and b[k]!=a[k] for k in a),'new',sum(k not in a for k in b))
