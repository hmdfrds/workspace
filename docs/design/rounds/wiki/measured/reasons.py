import subprocess,re,random
W=re.compile(r"\b(because|so that|otherwise|to avoid|to prevent|workaround|due to|in order to|the reason|caused by|since the|which (caused|leads|led))\b",re.I)
def g(r,*a): return subprocess.run(['git','-C','C:/Users/Firda/src/'+r,*a],capture_output=True).stdout.decode('utf8','replace')
for r in ('thingsboard-master-history','dspace-main-history','dspace-angular-main-history'):
    t=[x.strip() for x in g(r,'log','--no-merges','--since=2024-12-25','--format=%B%x00').split('\0') if x.strip()]
    body=[x for x in t if '\n' in x and re.sub(r'(?m)^(Co-authored-by|Signed-off-by|\(cherry picked).*$','',x.split('\n',1)[1]).strip()]
    w=[x for x in t if W.search(x)]
    print(r,'commits',len(t),'with text below the title',len(body),'%.0f%%'%(100*len(body)/len(t)),'with a word of reason',len(w),'%.0f%%'%(100*len(w)/len(t)))
