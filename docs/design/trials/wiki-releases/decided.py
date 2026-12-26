"""How often does a setting that somebody changed on main have ANOTHER value in a release? (#94, releases)
A 'decided' setting: a key in dspace/config/**/*.cfg whose value was changed (not only added) on main since a date.
Compared: value on main now against the value in each release branch, in the same file."""
import re,subprocess,sys,collections
main,rel=sys.argv[1:3]; since=sys.argv[3]
def git(r,*a): return subprocess.run(['git','-C',r,*a],capture_output=True,check=True).stdout.decode('utf-8','replace')
KEY=re.compile(r'^\s*([A-Za-z0-9_.\-]+)\s*=\s*(.*?)\s*$')
def keys(t):
    d={}; t=re.sub(r'\\\r?\n\s*','',t)
    for l in t.splitlines():
        if l.lstrip().startswith('#'): continue
        m=KEY.match(l)
        if m: d.setdefault(m[1],[]).append(m[2])
    return d
def tree(r,ref):
    out={}
    for f in git(r,'ls-tree','-r','--name-only',ref,'--','dspace/config').splitlines():
        if f.endswith('.cfg'): out[f]=keys(git(r,'show',f'{ref}:{f}'))
    return out
log=git(main,'log','--no-merges','--first-parent','-m',f'--since={since}','--format=@%H','-p','-U0','HEAD','--','dspace/config')
# --no-merges with first-parent would lose merged work: ask again with the merges
log=git(main,'log','--first-parent','-m',f'--since={since}','--format=@%H','-p','-U0','HEAD','--','dspace/config')
changed=set(); f=None; minus={}; plus={}
def close():
    for k in minus:
        if k in plus and minus[k]!=plus[k] and f and f.endswith('.cfg'): changed.add((f,k))
for l in log.splitlines():
    if l.startswith('@') and re.match(r'^@[0-9a-f]{40}$',l) or l.startswith('diff --git'): close(); minus,plus={},{}; 
    if l.startswith('+++ b/'): f=l[6:]; continue
    if l.startswith('--- ') : continue
    m=KEY.match(l[1:]) if l[:1] in '+-' else None
    if m and not l[1:].lstrip().startswith('#'): (plus if l[0]=='+' else minus).setdefault(m[1],[]).append(m[2])
close()
now=tree(main,'HEAD'); live={(f,k) for f,k in changed if k in now.get(f,{})}
allk={(f,k) for f in now for k in now[f]}
print(f'since {since}: changed {len(changed)}, still on main {len(live)}; all keys {len(allk)}')
for b in git(rel,'for-each-ref','--format=%(refname)').split():
    if not re.search(r'\d+_x$',b): continue
    t=tree(rel,b)
    for name,s in (('all',allk),('decided',live)):
        c=collections.Counter(); ex=[]
        for f,k in sorted(s):
            v=t.get(f,{}).get(k); st='not there' if v is None else 'same' if v==now[f][k] else 'other'
            c[st]+=1
            if st=='other': ex.append(f"{f.split('config/')[1]} {k}: {now[f][k]} | {v}"[:170])
        n=sum(c.values()); print(f"{b.split('/')[-1]:12} {name:8} n={n:4} same={c['same']} other={c['other']} ({100*c['other']/max(n,1):.1f} %) not there={c['not there']}")
        if name=='decided':
            for e in ex[:12]: print('     ',e)
