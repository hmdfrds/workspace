import subprocess,re,statistics as st
S='C:/Users/Firda/src/'
def g(d,*a): return subprocess.run(['git','-C',S+d,*a],capture_output=True).stdout.decode('utf8','replace')
L=[];n=0
for d in ['EveryInc-compound-engineering-plugin-2797c4f','beads-v0.50.0','d2-v0.12.0','dependabot-core-v0.409.0','mattpocock-skills-349eb10','maven-surefire-3.7.0','opencode-v2.6.4','sccache-v0.21.0','trailofbits-skills-c8b8821']:
    for f in g(d,'grep','-l','sequenceDiagram','HEAD','--','*.md').split():
        t=g(d,'show',f)
        for b in re.findall(r'```mermaid\s*\n(\s*sequenceDiagram.*?)```',t,re.S):
            n+=1; L+=[m.strip() for m in re.findall(r'^\s*[^\n:%]+?-{1,2}(?:>>|>|x|\))[+-]?[^\n:]+:(.+)$',b,re.M)]
q=[len(x) for x in L]; print('diagrams',n,'labels',len(q),'median',st.median(q),'>13',sum(x>13 for x in q),'>18',sum(x>18 for x in q))
T='thingsboard-master-history'
log=g(T,'log','--since=2025-12-25','--no-merges','--min-parents=1','-M','-U0','-p','--format=@@C %h %s','HEAD','--','*.java')
both=ch=0;ex=[]
for c in log.split('@@C ')[1:]:
    main=test=False;hit=0
    for f in c.split('\ndiff --git ')[1:]:
        p=f.split('\n',1)[0]
        if '/src/main/' in p: main=True
        if '/src/test/' in p and '\nnew file' not in f and '\ndeleted file' not in f:
            test=True
            for h in re.split(r'\n@@ ',f)[1:]:
                r=[x for x in h.split('\n') if re.match(r'-.*(assert|verify\(|status\(\)|andExpect)',x)]
                a=[x for x in h.split('\n') if re.match(r'\+.*(assert|verify\(|status\(\)|andExpect)',x)]
                if r and a: hit+=1
    if main and test: both+=1
    if main and hit: ch+=1; ex.append(c.split('\n',1)[0][:110])
print('commits main+existing test',both,'of which replace an assertion',ch); print('\n'.join(ex[:12]))
