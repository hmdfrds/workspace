"""Parties of step diagrams: on how many lines does the name that is drawn stand? Markdown of the clones."""
import subprocess,re,os
S='C:/Users/Firda/src'; skip=('mermaid','d2-','likec4','blood-','chromium','firefox','webkit','android','zed','codemirror')
env=dict(os.environ,GIT_NO_LAZY_FETCH='1'); seen=set(); n=many=0; dia=0
for d in sorted(os.listdir(S)):
    if d.startswith(skip) or not os.path.exists(f'{S}/{d}/.git'): continue
    o=subprocess.run(['git','-C',f'{S}/{d}','grep','-l','-I','sequenceDiagram','HEAD','--','*.md','*.mdx'],capture_output=True,env=env).stdout.decode('utf8','replace').split('\n')
    for f in filter(None,o):
        t=subprocess.run(['git','-C',f'{S}/{d}','show',f],capture_output=True,env=env).stdout.decode('utf8','replace')
        for b in re.findall(r'^[ \t]*```+ *mermaid[^\n]*\n(.*?)^[ \t]*```',t,re.S|re.M):
            if 'sequenceDiagram' not in b or b in seen: continue
            seen.add(b); alias=set(); use={}
            for l in b.split('\n'):
                l=l.strip(); m=re.match(r'(?:participant|actor) +(\S+)( +as +)?',l)
                if m:
                    use.setdefault(m[1],0); use[m[1]]+=1
                    if m[2]: alias.add(m[1])
                m=re.match(r'([\w. ]+?) *(<<)?--?(>>|>|x|\))[+-]? *([\w. ]+?) *: *(.*)',l)
                if m:
                    for x in {m[1],m[4]}: use.setdefault(x,0); use[x]+=1
            k=[x for x in use if x not in alias and use[x]>1]; n+=len(use); many+=len(k); dia+=bool(k)
print(len(seen),'diagrams,',n,'parties; drawn name is also the key and stands on several lines:',many,'in',dia,'diagrams')
