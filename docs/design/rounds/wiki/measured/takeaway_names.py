# how many boxes/parties in real Mermaid diagrams are named like exactly one source file
import re,subprocess,collections,sys
R=['thingsboard-master-history','dspace-main-history','dspace-angular-main-history','prometheus-charts-main-history','mermaid-mermaid-13.0.0','d2-v0.12.0','likec4-v1.62.0','blood-v0.0.21']
import os
for r in sorted(os.listdir('C:/Users/Firda/src')):
    p='C:/Users/Firda/src/'+r
    if not os.path.exists(p+'/.git'): continue
    try: files=subprocess.run(['git','-C',p,'ls-tree','-r','--name-only','HEAD'],capture_output=True,text=True,encoding='utf8',errors='replace',timeout=60).stdout.split('\n')
    except Exception as e: print(r,e); continue
    stems=collections.Counter(re.sub(r'[^a-z0-9]','',f.rsplit('/',1)[-1].rsplit('.',1)[0].lower()) for f in files if re.search(r'\.(java|ts|tsx|js|go|rs|blood|py|kt|cs|c|cc|cpp|h)$',f) and 'test' not in f.lower())
    g=subprocess.run(['git','-C',p,'grep','-l','-F','```mermaid','HEAD','--','*.md','*.mdx'],capture_output=True,text=True,encoding='utf8',errors='replace').stdout.split('\n')
    n=0;one=0;party=0;dg=0;ex=[]
    for f in g:
        if not f: continue
        t=subprocess.run(['git','-C',p,'show',f],capture_output=True,text=True,encoding='utf8',errors='replace').stdout
        for b in re.findall(r'```mermaid\s*\n(.*?)```',t,re.S):
            s=set()
            if re.match(r'\s*sequenceDiagram',b):
                for m in re.finditer(r'^\s*(?:participant|actor)\s+(\S+)(?:\s+as\s+(.+))?',b,re.M): s.add((m[1],(m[2] or '').strip()))
            elif re.match(r'\s*(flowchart|graph)\b',b):
                for m in re.finditer(r'\b([A-Za-z_][\w]*)\s*[\[\(\{]+"?([^"\]\)\}]+)',b): s.add((m[1],m[2].strip()))
            else: continue
            dg+=1
            for a,l in s:
                n+=1
                k=[re.sub(r'[^a-z0-9]','',x.lower()) for x in (a,l)]
                if any(len(x)>3 and stems.get(x)==1 for x in k): one+=1; ex.append(l or a)
    if dg: print(r,'diagrams',dg,'boxes',n,'named like exactly one file',one,ex[:8])
