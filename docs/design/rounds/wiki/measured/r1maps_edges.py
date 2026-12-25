# How often would a line of a picture (part A uses part B, from Java imports) be wrong after one year?
import subprocess,re,collections
R='C:/Users/Firda/src/thingsboard-master-history';A='78beec0d75bfacfcd90100f49b8683314404b8d3'
def g(*a,inp=None): return subprocess.run(['git','-C',R,*a],input=inp,capture_output=True).stdout
def edges(rev,depth):
    fs=[l for l in g('ls-tree','-r','--name-only',rev).decode('utf8','replace').split('\n') if re.search(r'src/main/java/org/thingsboard/.*\.java$',l)]
    out=g('cat-file','--batch',inp=''.join(f'{rev}:{f}\n' for f in fs).encode());i=0;c=collections.Counter()
    for f in fs:
        j=out.index(b'\n',i);n=int(out[i:j].split()[2]);t=out[j+1:j+1+n].decode('utf8','replace');i=j+n+2
        p=re.search(r'^package ([\w.]+);',t,re.M)
        if not p: continue
        a='.'.join(p[1].split('.')[:depth])
        for q in set('.'.join([x for x in m.split('.') if x[:1].islower()][:depth]) for m in re.findall(r'^import (?:static )?(org\.thingsboard[\w.]+)',t,re.M)):
            if q!=a: c[a,q]+=1
    return c
for d in (4,5):
    a=edges(A,d);b=edges('HEAD',d)
    for mn in (1,3):
        x={k for k,v in a.items() if v>=mn}
        print('depth',d,'lines carried by >=',mn,'files:',len(x),'gone after a year',sum(k not in b for k in x),f'{sum(k not in b for k in x)/len(x):.1%}','| new lines between boxes that were there',sum(1 for k,v in b.items() if v>=mn and k not in a and any(k[0] in e for e in a) and any(k[1] in e for e in a)))
