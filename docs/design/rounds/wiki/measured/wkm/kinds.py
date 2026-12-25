# counts mermaid blocks by kind, and steps/boxes, in tracked markdown at HEAD; tools that ARE diagram software are left out
import subprocess,re,os,collections
S='C:/Users/Firda/src'; skip=('mermaid','d2-','likec4','blood-','chromium','firefox','webkit','android','zed','codemirror')
env=dict(os.environ,GIT_NO_LAZY_FETCH='1',GIT_OPTIONAL_LOCKS='0')
K=collections.Counter();R=collections.defaultdict(collections.Counter);steps=[];boxes=[];seen=set()
for d in sorted(os.listdir(S)):
    if d.startswith(skip) or not os.path.exists(f'{S}/{d}/.git'): continue
    try: o=subprocess.run(['git','-C',f'{S}/{d}','grep','-l','-I','-E','^[ \t]*```+ *mermaid','HEAD','--','*.md','*.mdx'],capture_output=True,env=env,timeout=60).stdout.decode('utf8','replace').split('\n')
    except subprocess.TimeoutExpired: print('timeout',d); continue
    for f in filter(None,o):
        t=subprocess.run(['git','-C',f'{S}/{d}','show',f],capture_output=True,env=env).stdout.decode('utf8','replace')
        for m in re.finditer(r'^[ \t]*```+ *mermaid[^\n]*\n(.*?)^[ \t]*```',t,re.S|re.M):
            b=m.group(1)
            if b in seen: continue
            seen.add(b)
            l=[x.strip() for x in re.sub(r'^\s*---.*?---\s*','',b,flags=re.S).split('\n') if x.strip() and not x.strip().startswith('%%')]
            k=(l or ['?'])[0].split()[0].lower(); k='flowchart' if k in('graph','flowchart') else k
            K[k]+=1;R[k][d.split('-history')[0]]+=1
            if k=='sequencediagram': steps.append(sum(bool(re.search(r'--?>>?|--?x|--?\)',x)) for x in l[1:]))
print(K.most_common());
for k in R: print(k,R[k].most_common(8))
steps.sort();print('steps',steps)
