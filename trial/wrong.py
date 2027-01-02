# The right code first, then one mistake at a time; git puts the file back after each.
import subprocess,re,sys
print('Blood', subprocess.run(['blood','--version'],capture_output=True,text=True).stdout.strip(), *sys.argv[1:], flush=True)
def of(where): return ['blood','test',where,'-k','(#1358)','-k','(#816)','-k','wiki title','-k','another wiki page','-k','unfinished title','--timeout','300']
WHERE={'':'app'}
W='pkg/wiki/wiki.blood'
M=[(W,'a click on another page takes the words','.Hold { id, y } => { s.hide_title();','.Hold { id, y } => { s.drop_title();'),
(W,'a link takes the words','            s.hide_title()\n            s.beside','            s.drop_title()\n            s.beside'),
(W,'closing the list takes the words','if !on { s.hide_title() }','if !on { s.drop_title() }'),
(W,'Esc leaves the words','.Leave => { s.drop_title();','.Leave => { s.hide_title();'),
(W,'Esc in the tree takes what was put aside','priv fn State.drop_title(mut s: State) {\n    if !s.adding { return }\n','priv fn State.drop_title(mut s: State) {\n'),
(W,'the field stands where it was begun','s.wants.retain(|w| !(w is .New { .. })); s.under = under }','if s.draft == "" { s.under = under } }'),
('pkg/wiki/given.blood','a page that was made leaves its name','    s.adding = false\n    s.draft = ""\n','    s.adding = false\n')]
def run(where): r=subprocess.run(of(where),capture_output=True,text=True,errors='replace'); return r.stdout+r.stderr
red=False
for w in ['pkg/wiki',*WHERE.values()]:
    o=run(w); ok=re.findall(r'.*picked=.* failed=0 .*',o)[-1:]; red=red or not ok; print('RIGHT',w,ok or o[-3000:],flush=True)
if red: sys.exit('the right code is red, so the mistakes would prove nothing')
for f,n,x,y in M:
    t=open(f,encoding='utf-8',newline='').read()
    if t.count(x)!=1: print('NOT UNIQUE',n,t.count(x)); continue
    open(f,'w',encoding='utf-8',newline='').write(t.replace(x,y,1)); r=run(WHERE.get(f,'pkg/wiki')); subprocess.run(['git','checkout','-q','--',f])
    m=re.findall(r'fail cases=\d+:.*\n.*',r)
    if not m and re.search(r'\[(check|access)\]',r): print('NOT COMPILED',n,re.findall(r'\[check\].*',r)[:2]); continue
    print('CAUGHT' if m else 'MISSED',n,'|',' || '.join(q.replace('\n',' ')[90:420] for q in m[:3]) or r[-300:],flush=True)
