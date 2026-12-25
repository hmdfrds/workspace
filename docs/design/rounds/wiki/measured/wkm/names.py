# How stable and how unique are the names a wiki page would carry? Class names = names of tracked .java/.ts files.
import subprocess,random,re,time,collections,sys
def git(r,*a,inp=None):
    return subprocess.run(['git','-C',r,*a],capture_output=True,input=inp).stdout.decode('utf8','replace')
def names(r,rev):
    d=collections.defaultdict(list)
    for p in git(r,'ls-tree','-r','--name-only',rev).splitlines():
        m=re.search(r'([^/]+)\.(java|ts)$',p)
        if m and not re.search(r'/test/|\.spec\.ts$|Test\.java$|node_modules',p): d[m[1]].append(p)
    return d
for n in ['thingsboard-master-history','dspace-main-history','dspace-angular-main-history']:
    r='C:/Users/Firda/src/'+n
    # oldest first-parent commit within one year (or oldest there is)
    revs=git(r,'log','--first-parent','--since=2025-12-25','--format=%H %cs').split('\n')
    old,day=[l for l in revs if l][-1].split()
    a,b=names(r,old),names(r,'HEAD')
    one=sum(len(v)==1 for v in b.values())
    fgone=[x for x in a if x not in b]
    random.seed(1)
    f='\n'.join(fgone)+'\n'
    t=time.time()
    out=git(r,'grep','-h','-o','-w','-F','-f','-','HEAD','--','*.java','*.ts','*.html','*.yml','*.xml',inp=f.encode()) if fgone else ''
    dt=time.time()-t
    still=set(re.sub(r'^HEAD:[^:]*:','',l) for l in out.splitlines())
    gone=[x for x in fgone if x not in still]
    ren=dict()
    for l in git(r,'diff','--name-status','-M','--diff-filter=R',old,'HEAD').splitlines():
        p=l.split('\t'); ren[p[1]]=p[2]
    rn=[x for x in gone if any(p in ren for p in a[x])]
    s=random.sample(sorted(b),40)
    t=time.time(); git(r,'grep','-h','-o','-w','-F','-f','-','HEAD','--','*.java','*.ts','*.html','*.yml',inp=('\n'.join(s)).encode()); d40=time.time()-t
    print(f'{n} from {day}: names then {len(a)}, now {len(b)}, now unique {one} = {100*one/len(b):.1f}% | file name gone {len(fgone)}, word gone everywhere {len(gone)} = {100*len(gone)/len(a):.2f}%, of these git knows the new name {len(rn)} | grep of 40 names {d40:.1f}s')
    if gone:
        t=time.time(); o=git(r,'log','-1','--format=%h %cs %s','--diff-filter=DR','--name-only','--',a[gone[0]][0]); print('   who removed',gone[0],'->',o[:120].strip().replace('\n',' | '),f'{time.time()-t:.1f}s')
