# The right code first, then one mistake at a time; git puts the file back after each.
import subprocess,re,sys
print('Blood', subprocess.run(['blood','--version'],capture_output=True,text=True).stdout.strip(), *sys.argv[1:], flush=True)
def of(where): return ['blood','test',where,'-k','(#969','-k','(#816)','--timeout','300']
# Where each file's mistakes have to be noticed; the wiki's own tests for all others.
WHERE={'app/leaving.blood':'app','pkg/desk/walk.blood':'pkg/desk','pkg/search/results.blood':'pkg/search','pkg/look/roll.blood':'pkg/settings','pkg/chat/said.blood':'pkg/chat'}
L='pkg/look/look.blood'; T_='pkg/wiki/tree.blood'; B='pkg/wiki/below.blood'; C='pkg/wiki/changed.blood'; P='pkg/wiki/page.blood'
M=[(T_,'nobody hears which page is open','"${w.title(l)}, ${note}" }, open)','"${w.title(l)}, ${note}" }, false)'),
(T_,'nobody hears that a page is missing','if note == "" { w.title(l) } else { "${w.title(l)}, ${note}" }, open)','w.title(l), open)'),
(B,'nobody hears which row is marked','look.choice_said(mut v, e.words, marked)','look.choice_said(mut v, e.words, false)'),
(B,'a word that is cut is said with a hole','look.choice_said(mut v, e.words, marked)','look.choice_said(mut v, std.text.join(e.lines, " "), marked)'),
(P,'the bin has no name','sign_button(mut v, d.key, d.sign, d.long, d.act.clone())','sign_button(mut v, d.key, d.sign, "", d.act.clone())'),
(P,'a short word is all that the button is called','sign: d.sign.clone(), name: d.long.clone()) }','sign: d.sign.clone()) }'),
(P,'the width of a button is counted without its sign','look.act_width(mut v, d.long, weight: d.weight, sign: d.sign.clone())','look.act_width(mut v, d.long, weight: d.weight)'),
(C,'the button at a change has no room for its ring','priv const AROUND_IT: f32 = 4.0','priv const AROUND_IT: f32 = 0.0'),
(C,'the room of that button does not follow its words','look.act_width(mut v, PUT) + AROUND_IT','72.0 + AROUND_IT'),
(C,'the page with its changes has no name','    v.describe_label("The page with its changes")\n',''),
(T_,'the tree has no name beside the page','        act(to ?? top, .Bar { hand, mouse })\n    }\n    v.describe_label(PAGES)\n','        act(to ?? top, .Bar { hand, mouse })\n    }\n'),
(T_,'the tree has no name while it is away','{ .Pass } }\n        v.describe_label(PAGES)\n','{ .Pass } }\n'),
(B,'the pages that link here are called headings','if list == List.Links { "Pages that link to this one" }','if list == List.Closed { "Pages that link to this one" }'),
(B,'nobody hears which list is open','if on { "${text}, open" } else { text }, .Below','text, .Below'),
(T_,'the row below the tree is written too weakly','look.say(mut v, "t", "Old versions", look.SMALL, ui.FACE_REGULAR, look.soft())','look.say(mut v, "t", "Old versions", look.SMALL, ui.FACE_REGULAR, look.line())'),
(T_,'an old button in the empty wiki','look.act(mut v, "old", "Old versions", .Old)','look.button(mut v, "old", "Old versions", false, .Old)'),
(T_,'the open page has no bar','look.choice_mark(mut v, open, ROW - 10.0, BAR)','look.choice_mark(mut v, false, ROW - 10.0, BAR)'),
(T_,'the bar stands at the words of the page','v.row("at", ui.Box { w: .Fixed(left(l.depth) - 4.0) })','v.row("at", ui.Box { w: .Fixed(left(l.depth) - 4.0), justify: .End })'),
(L,'a click beside the list does not close it','    v.on_click(move close)\n    v.describe_label("Close")\n    leaves(mut v)\n}\n\n/// The window that lies there.','    let _ = move close\n    v.describe_label("Close")\n    leaves(mut v)\n}\n\n/// The window that lies there.'),
(L,'what lies around is hidden as before','    v.describe_label("Close")\n','    v.decorative()\n'),
(L,'what lies around shows no ring','{ mut v => ring_inside(mut v, id) }','{ mut _v => let _ = id }'),
('pkg/editor/editor.blood','the page has no name','    v.describe_label(called)\n','    let _ = called\n'),
('pkg/search/results.blood','the list of Search has no name','    v.describe_label("What was found")\n',''),
('pkg/look/roll.blood','what scrolls has no name','    v.describe_label(name)\n','    let _ = name\n'),
('pkg/chat/said.blood','what was said has no name','    v.describe_label("What was said")\n',''),
('pkg/desk/walk.blood','the walk passes over what has no name','if d.name(id) == ""','if called == ""'),
('pkg/desk/walk.blood','the walk presses every button at its right','if r.h > all.h / 2.0 {','if all.w > 0.0 {'),
('app/leaving.blood','the closing window has a Close that does nothing','look.above(mut v, look.veil(), .None)','look.above(mut v, look.veil(), .Some(.Left))')]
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
