# Rule tried: a page names files; commits touching them since the page are shown. What does it catch, how often is a page touched, what does it cost?
import subprocess,re,random,time,collections,os
random.seed(3)
S='C:/Users/Firda/src/'
def g(r,*a): return subprocess.run(['git','-C',S+r,*a],capture_output=True,text=True,encoding='utf8',errors='replace').stdout
P=[('dspace-main-history','dspace-api/src/main/java/org/dspace/authenticate','.java'),
('dspace-angular-main-history','src/app/core/auth','.ts'),
('thingsboard-master-history','application/src/main/java/org/thingsboard/server/service/security/auth','.java')]
for r,p,e in P:
    sh=set()
    f=S+r+'/.git/shallow'
    if os.path.exists(f): sh=set(open(f).read().split())
    cs=[c for c in g(r,'log','--no-merges','--format=%H','-20','--',p).split() if c not in sh]
    fs=[x for x in g(r,'ls-tree','-r','-l',cs[-1],'--',p+'/').splitlines()]
    fs=[(int(x.split()[3]),x.split('\t')[1]) for x in fs if x.endswith(e) and '.spec.' not in x]
    fs.sort(reverse=True)
    for n in (3,5,8):
        named={x for _,x in fs[:n]}
        hit=0
        for c in cs:
            t=set(g(r,'show','--format=','--name-only',c).split('\n'))
            hit+=bool(t&named)
        print(r,'commits on the part',len(cs),'files',len(fs),'page names',n,'biggest -> commits seen',hit)
# noise: random pages of 5 files from one folder, thingsboard, one year
r='thingsboard-master-history'
t=time.time(); out=g(r,'log','--no-merges','--since=2025-12-25','--format=@%H %ct','--name-only'); print('log one year, names only: %.2f s, %d bytes'%(time.time()-t,len(out)))
com=[];cur=None
for l in out.splitlines():
    if l.startswith('@'): cur=(int(l.split()[1]),set()); com.append(cur)
    elif l: cur[1].add(l)
now=max(c[0] for c in com)
t=time.time(); tree=g(r,'ls-tree','-r','--name-only','HEAD').splitlines(); print('ls-tree %.2f s %d'%(time.time()-t,len(tree)))
d=collections.defaultdict(list)
for f in tree:
    if '/test/' in f or '.spec.' in f: continue
    if f.endswith('.java') or f.endswith('.component.ts') or f.endswith('.service.ts'): d['/'.join(f.split('/')[:-1])].append(f)
fold=[v for v in d.values() if len(v)>=5]
pages=[set(random.sample(random.choice(fold),5)) for _ in range(400)]
for days in (7,30,90,365):
    n=[sum(1 for c in com if c[0]>now-days*86400 and c[1]&pg) for pg in pages]
    big=[sum(1 for c in com if c[0]>now-days*86400 and c[1]&pg and len(c[1])<=100) for pg in pages]
    n.sort(); big.sort()
    print(days,'days: pages with a commit %.0f%%'%(100*sum(x>0 for x in n)/400),'median',n[200],'90%%: %d'%n[360],'| without commits over 100 files %.0f%%'%(100*sum(x>0 for x in big)/400))
y='application/src/main/resources/thingsboard.yml'
print('settings file commits, year',sum(1 for c in com if y in c[1]))
