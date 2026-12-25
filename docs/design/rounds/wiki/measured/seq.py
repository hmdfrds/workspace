import os,re,collections
root="C:/Users/Firda/src"; c=collections.Counter(); kinds=collections.Counter(); seen=set(); repos=collections.Counter()
for d in os.listdir(root):
    if d.startswith(("mermaid","chromium","firefox")): continue
    for p,ds,fs in os.walk(os.path.join(root,d)):
        ds[:]=[x for x in ds if x not in(".git","node_modules")]
        for f in fs:
            if not f.endswith((".md",".mdx")): continue
            try: t=open(os.path.join(p,f),encoding="utf8",errors="replace").read()
            except OSError: continue
            for m in re.finditer(r'```mermaid\s*\n(.*?)```',t,re.S):
                b=m[1]
                if b in seen: continue
                seen.add(b)
                h=next((l.strip() for l in b.split("\n") if l.strip() and not l.strip().startswith("%%") and l.strip()!="---"),"")
                k=h.split()[0] if h else ""
                kinds[k]+=1
                if k=="sequenceDiagram":
                    repos[d]+=1
                    if re.search(r'^\s*(alt|opt|loop|par|critical|break|rect)\b',b,re.M): c["blocks"]+=1
                    if re.search(r'^\s*(activate|deactivate)\b|->>\s*[+-]|>>[+-]',b,re.M): c["activation"]+=1
                    if re.search(r'^\s*(actor|box|create|destroy)\b',b,re.M): c["actor/box"]+=1
                    if re.search(r'^\s*(alt|opt|loop|par|critical|break|rect|activate|deactivate|actor|box|create|destroy)\b|>>[+-]',b,re.M): c["any"]+=1
print(kinds.most_common(12)); print(c); print(repos.most_common(8))
