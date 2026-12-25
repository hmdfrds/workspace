# How many quoted "deciding lines" (if/return with a condition) disappear in N months, and does the meaning change?
import subprocess,re,random
random.seed(7)
def g(r,*a):
    return subprocess.run(['git','-C','C:/Users/Firda/src/'+r,*a],capture_output=True,text=True,encoding='utf8',errors='replace').stdout
def lines(r,rev,path,ext):
    s=set()
    for l in g(r,'grep','-hE',r'^\s*(if \(|return .*(==|!=|&&|\|\||\()|@PreAuthorize|throw new)',rev,'--',path+ext).splitlines():
        t=re.sub(r'\s+',' ',l.strip())
        if len(t)>30: s.add(t)
    return s
def run(r,path,ext,date):
    old=g(r,'rev-list','-1','--before='+date,'HEAD').strip()
    a=lines(r,old,path,ext)
    allnow=set(re.sub(r'\s+',' ',l.strip()) for l in g(r,'grep','-hE',r'^\s*(if \(|return |@PreAuthorize|throw new)','HEAD','--',ext).splitlines())
    gone=[x for x in a if x not in allnow]
    print('==',r,path,'since',date,'quoted lines',len(a),'gone now',len(gone),'%.0f%%'%(100*len(gone)/max(1,len(a))))
    for x in random.sample(gone,min(14,len(gone))): print('   ',x[:150])
run('thingsboard-master-history','application/src/main/java/org/thingsboard/server/','*.java','2025-12-24')
run('thingsboard-master-history','application/src/main/java/org/thingsboard/server/','*.java','2026-06-24')
run('dspace-angular-main-history','src/app/','*.ts','2026-06-24')
run('dspace-main-history','dspace-server-webapp/src/main/java/','*.java','2026-06-24')
