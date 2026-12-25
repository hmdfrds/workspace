import re,glob,os,sys
seen=set();tot=named=0;files=0;ex=[]
for p in glob.glob('C:/Users/Firda/src/*/AGENTS.md')+glob.glob('C:/Users/Firda/src/*/CLAUDE.md')+glob.glob('C:/Users/Firda/src/*/.github/copilot-instructions.md'):
    if '-history' in p and 0: continue
    t=open(p,encoding='utf-8',errors='replace').read()
    if len(t)<300: continue
    files+=1
    for l in t.splitlines():
        if l in seen: continue
        seen.add(l)
        m=re.search(r"\b(never|do not|don't|must not|avoid|no longer)\b",l,re.I)
        if not m: continue
        tot+=1
        n=re.search(r"\b(never|do not|don't|must not|avoid)\b\s+(?:\w+\s+){0,3}`([^`]+)`",l,re.I)
        if n: named+=1; ex.append((os.path.basename(os.path.dirname(p)),l.strip()[:170]))
print(files,'files',tot,'forbidding lines',named,'name the forbidden thing in code signs')
for e in ex: print(e)
