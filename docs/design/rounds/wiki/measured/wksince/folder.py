# The page names the place it is about (a folder). How often has such a place a commit, and what does asking cost?
import subprocess,random,time,collections
random.seed(3)
S='C:/Users/Firda/src/'
def g(r,*a): return subprocess.run(['git','-C',S+r,*a],capture_output=True,text=True,encoding='utf8',errors='replace').stdout
for r,days in (('thingsboard-master-history',(7,30,90,365)),('dspace-main-history',(7,30,90)),('dspace-angular-main-history',(7,30,90))):
    com=[]
    for l in g(r,'log','--no-merges','--since=2025-12-25','--format=@%H %ct','--name-only').splitlines():
        if l.startswith('@'): com.append((int(l.split()[1]),set()))
        elif l: com[-1][1].add(l)
    now=max(c[0] for c in com)
    d=collections.Counter()
    for f in g(r,'ls-tree','-r','--name-only','HEAD').splitlines():
        if '/test/' in f or '.spec.' in f or not f.endswith(('.java','.ts')): continue
        p=f.split('/')
        for i in range(3,len(p)): d['/'.join(p[:i])]+=1
    fold=[k for k,v in d.items() if 10<=v<=80]
    fold=random.sample(fold,min(300,len(fold)))
    for n in days:
        c=[x for t,x in com if t>now-n*86400 and len(x)<=100]
        k=sorted(sum(1 for x in c if any(f.startswith(p+'/') for f in x)) for p in fold)
        print(r,'folders of 10-80 files',len(fold),n,'days: with a commit %.0f%%'%(100*sum(x>0 for x in k)/len(k)),'median',k[len(k)//2],'90%%: %d'%k[int(len(k)*.9)])
    big=[len(x) for t,x in com if len(x)>100]; print('commits',len(com),'over 100 files',len(big))
r='thingsboard-master-history'; p='application/src/main/java/org/thingsboard/server/service/security/auth'
b=g(r,'log','-1','--before=2026-09-25','--format=%H').strip()
for _ in range(2):
    t=time.time(); o=g(r,'log','--no-merges','--format=%h %ad %an %s','--date=short',b+'..HEAD','--',p); print('3 months, one place: %.2f s'%(time.time()-t))
for r,p in (('dspace-main-history','dspace-api/src/main/java/org/dspace/authenticate'),('thingsboard-master-history',p)):
    print(g(r,'log','--no-merges','-20','--shortstat','--format=%h %ad %s','--date=short','--',p))
