# the sequence diagrams in the Markdown of the clones (without diagram software): parties, letters of a label, forms used
import subprocess,re,os,statistics as st,collections
S='C:/Users/Firda/src'; skip=('mermaid','d2-','likec4','blood-','chromium','firefox','webkit','android','zed','codemirror')
env=dict(os.environ,GIT_NO_LAZY_FETCH='1',GIT_OPTIONAL_LOCKS='0'); seen=set(); P=[];L=[];K=collections.Counter()
for d in sorted(os.listdir(S)):
    if d.startswith(skip) or not os.path.exists(f'{S}/{d}/.git'): continue
    try:o=subprocess.run(['git','-C',f'{S}/{d}','grep','-l','-I','sequenceDiagram','HEAD','--','*.md','*.mdx'],capture_output=True,env=env,timeout=60).stdout.decode('utf8','replace').split('\n')
    except subprocess.TimeoutExpired: continue
    for f in filter(None,o):
        t=subprocess.run(['git','-C',f'{S}/{d}','show',f],capture_output=True,env=env).stdout.decode('utf8','replace')
        for b in re.findall(r'^[ \t]*```+ *mermaid[^\n]*\n(.*?)^[ \t]*```',t,re.S|re.M):
            if 'sequenceDiagram' not in b or b in seen: continue
            seen.add(b); p=[]
            for l in b.split('\n'):
                l=l.strip(); m=re.match(r'(?:participant|actor) +(\S+)',l)
                if m and m[1] not in p: p.append(m[1])
                m=re.match(r'([\w. ]+?) *(<<)?--?(>>|>|x|\))[+-]? *([\w. ]+?) *: *(.*)',l)
                if m:
                    for x in (m[1],m[4]):
                        if x not in p: p.append(x)
                    L.append(len(m[5]))
            P.append(len(p))
            for w in ('alt ','opt ','loop ','par ','note ','rect ','activate ','autonumber','box '): K[w.strip()]+=bool(re.search(r'(?mi)^\s*'+w.strip()+r'\b',b))
P.sort(); print(len(P),'diagrams; parties',P,'up to 6:',sum(x<=6 for x in P)); print('labels',len(L),'median letters',st.median(L),'over 20: %.0f%%'%(100*sum(x>20 for x in L)/len(L)),'over 32: %.0f%%'%(100*sum(x>32 for x in L)/len(L)),'over 64 (two rows of 32): %.0f%%'%(100*sum(x>64 for x in L)/len(L)),'over 48 (three rows of 16): %.0f%%'%(100*sum(x>48 for x in L)/len(L))); print('forms used in how many diagrams',K.most_common())
