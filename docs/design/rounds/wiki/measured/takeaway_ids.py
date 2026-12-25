import re,subprocess,collections,os
# only repositories with a real source tree; working-tree files read directly
tot=collections.Counter()
import sys
root='C:/Users/Firda/src/'
for r in sorted(os.listdir(root)):
    if re.match(r'mermaid|d2-|blood',r) or not os.path.exists(root+r+'/.git'): continue
    try: out=subprocess.run(['git','-C',root+r,'ls-files'],capture_output=True,text=True,encoding='utf8',errors='replace',timeout=20).stdout.split('\n')
    except Exception: continue
    md=[f for f in out if re.search(r'\.mdx?$',f)]
    if len(md)>3000: continue
    texts=[]
    for f in md:
        try: t=open(root+r+'/'+f,encoding='utf8',errors='replace').read()
        except Exception: continue
        if '```mermaid' in t: texts.append(t)
    if not texts: continue
    norm=lambda s:re.sub(r'[^a-z0-9]','',s.lower())
    st=collections.Counter(norm(f.rsplit('/',1)[-1].rsplit('.',1)[0]) for f in out if re.search(r'\.(java|ts|tsx|js|go|rs|py|kt|cs|c|cc|cpp|h|zig)$',f) and 'test' not in f.lower())
    c=collections.Counter()
    for t in texts:
        for b in re.findall(r'```mermaid\s*\n(.*?)```',t,re.S):
            if re.match(r'\s*sequenceDiagram',b): s={(m[1],(m[2] or m[1]).strip()) for m in re.finditer(r'^\s*(?:participant|actor)\s+(\S+)(?:\s+as\s+(.+))?',b,re.M)};k='seq'
            elif re.match(r'\s*(flowchart|graph)\b',b): s=set(re.findall(r'\b([A-Za-z_]\w*)\s*[\[\(\{]+"?([^"\]\)\}\n]+)',b));k='flow'
            else: continue
            c[k]+=1
            for a,l in s:
                c[k+'box']+=1
                if any(len(norm(x))>3 and st.get(norm(x))==1 for x in (a,l)): c[k+'one']+=1
    print(r,dict(c),flush=True); tot+=c
print('ALL',dict(tot))
