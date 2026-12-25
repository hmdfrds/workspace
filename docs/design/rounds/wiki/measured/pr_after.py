import subprocess,collections
R='C:/Users/Firda/src/thingsboard-master-history'
def g(*a): return subprocess.run(['git','-C',R,*a],capture_output=True).stdout.decode('utf8','replace')
tot=multi=late=same=0
for l in g('log','--first-parent','--merges','--grep=^Merge pull request','--since=2025-12-25','--format=%H %P').splitlines():
    p=l.split()
    if len(p)<3: continue
    cs=[]
    for b in g('log','--no-merges','--reverse','--name-only','--format=%x01%at',p[1]+'..'+p[2]).split(chr(1))[1:]:
        x=b.split('\n'); cs.append((int(x[0]),{f for f in x[1:] if f.endswith(('.java','.ts','.yml','.html')) and '/test/' not in f}))
    if not cs: continue
    tot+=1; multi+=len(cs)>1
    last=cs[-1]; 
    # a commit at least one day after the one before it, changing a file the branch had changed already
    ok=False; seen=set(); prev=None
    for t,f in cs:
        if prev and t-prev>86400 and f&seen: ok=True
        seen|=f; prev=t
    same+=ok
print('PR merges',tot,'more than one commit',multi,'touched same source file again after a pause of a day',same)
