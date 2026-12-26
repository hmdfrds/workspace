"""The same question for decided values in code: 'static final' numbers, strings and booleans whose value was changed on main."""
import re,subprocess,sys,collections
main,rel,since=sys.argv[1:4]
def git(r,*a,ok=True):
    p=subprocess.run(['git','-C',r,*a],capture_output=True); return p.stdout.decode('utf-8','replace') if p.returncode==0 else None
K=re.compile(r'\b(?:static\s+final|final\s+static|readonly|const)\s+(?:[\w<>\[\], ]+\s+)?(\w+)\s*(?::\s*\w+\s*)?=\s*([-\w."\'+ *]+);')
log=git(main,'log','--first-parent','-m',f'--since={since}','--format=@%H','-p','-U0','HEAD','--','*.java','*.ts',':!*Test.java',':!*IT.java',':!*.spec.ts')
f=None;minus={};plus={};ch=set()
def close():
    for k in minus:
        if k in plus and minus[k]!=plus[k] and f: ch.add((f,k))
for l in log.splitlines():
    if l.startswith('diff --git') or l.startswith('@@'): 
        close(); minus,plus={},{}
    if l.startswith('+++ b/'): f=l[6:]; continue
    if l.startswith('--- '): continue
    if l[:1] in '+-':
        for m in K.finditer(l): (plus if l[0]=='+' else minus)[m[1]]=m[2].strip()
close()
def val(r,ref,f,k):
    t=git(r,'show',f'{ref}:{f}')
    if t is None: return None
    for m in K.finditer(t):
        if m[1]==k: return m[2].strip()
live=[(f,k,v) for f,k in sorted(ch) if (v:=val(main,'HEAD',f,k)) is not None]
print('constants changed',len(ch),'still on main',len(live))
for b in git(rel,'for-each-ref','--format=%(refname)').split():
    if not re.search(r'\d+_x$',b): continue
    c=collections.Counter('not there' if (v:=val(rel,b,f,k)) is None else 'same' if v==w else 'other' for f,k,w in live); print(b.split('/')[-1],dict(c))
