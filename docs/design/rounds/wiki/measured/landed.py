# When a branch was taken in, does the main line have the same files in the places the branch changed? Merges are the known answer (they did land);
# the comparison uses no ancestry, so it says what would be seen after a squash. File = the changed files only; folder = the whole folder.
import subprocess,collections,os
os.environ['GIT_NO_LAZY_FETCH']='1'
def g(r,*a): return subprocess.run(['git','-C','C:/Users/Firda/src/'+r,*a],capture_output=True).stdout.decode('utf8','replace')
for r in ('thingsboard-master-history','dspace-main-history','dspace-angular-main-history'):
    ms=[l.split() for l in g(r,'log','--first-parent','--merges','--since=2026-01-01','-250','--format=%H %P').splitlines()]
    n=ff=fo=0
    for m,p1,p2,*_ in ms:
        b=g(r,'merge-base',p1,p2).strip()
        if not b: continue
        fs=[x for x in g(r,'diff','--name-only','--no-renames',b,p2).split('\n') if x]
        if not fs or len(fs)>60: continue
        n+=1
        d=[x for x in g(r,'diff','--name-only','--no-renames',m,p2,'--',*fs).split('\n') if x]
        ff+=not d
        f=collections.Counter(x.rsplit('/',1)[0] for x in fs if '/' in x).most_common(1)
        if f: fo+=not g(r,'diff','--name-only',m,p2,'--',f[0][0]).strip()
        else: fo+=not d
    print(r,'merges',n,'same in the changed files %d (%.0f%%)'%(ff,100*ff/n),'same in the most changed folder %d (%.0f%%)'%(fo,100*fo/n))
