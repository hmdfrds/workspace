# What do vanished names catch? For the last non-merge commits on a part: does any class/method/endpoint/key name in the part vanish from the repo?
import subprocess,re,sys
def g(r,*a):
    return subprocess.run(['git','-C','C:/Users/Firda/src/'+r,*a],capture_output=True,text=True,encoding='utf8',errors='replace').stdout
DEF=re.compile(r'(?:class|interface|enum|record)\s+(\w+)|(?:public|protected|private)\s+(?:static\s+|final\s+|async\s+|abstract\s+)*(?:[\w<>\[\], ?.]+\s+)?(\w+)\s*\(|Mapping\([^)]*"([^"]+)"|^\s*([\w.-]+)\s*[:=]\s*\S')
def run(r,path,n=20):
    cs=g(r,'log','--no-merges','--format=%H|%s','-%d'%n,'--',path).splitlines()
    caught=0;code=0
    for l in cs:
        h,s=l.split('|',1)
        d=g(r,'show','--format=','-U0','-w',h,'--',path)
        rem=[x[1:] for x in d.splitlines() if x.startswith('-') and not x.startswith('---')]
        add=[x[1:] for x in d.splitlines() if x.startswith('+') and not x.startswith('+++')]
        rem=[x for x in rem if x.strip() and not re.match(r'\s*(\*|//|/\*|import |\*/)',x)]
        ad=[x for x in add if x.strip() and not re.match(r'\s*(\*|//|/\*|import |\*/)',x)]
        names=set()
        for x in rem:
            for m in DEF.finditer(x):
                names.update(t for t in m.groups()[:3] if t and len(t)>3)
        gone=[]
        for t in list(names)[:25]:
            if subprocess.run(['git','-C','C:/Users/Firda/src/'+r,'grep','-qwF',t,h,'--','*.java','*.ts'],capture_output=True).returncode==1: gone.append(t)
        real=bool(rem or ad)
        code+=real; caught+=bool(gone)
        print(h[:9],'code' if real else 'only comments/imports',f'-{len(rem)} +{len(ad)}','GONE '+','.join(gone[:4]) if gone else '-',s[:70])
    print('==',r,path,'commits',len(cs),'with code',code,'a name vanished in',caught,'\n')
run('dspace-main-history','dspace-api/src/main/java/org/dspace/authenticate')
run('dspace-angular-main-history','src/app/core/auth')
run('thingsboard-master-history','application/src/main/java/org/thingsboard/server/service/security/auth')
