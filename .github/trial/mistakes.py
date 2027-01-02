"""One deliberate mistake at a time in the code of #1352; the tests of its package have to fail for each. usage, in a checkout: mistakes.py [NUMBER ...]"""
import os,re,subprocess,sys
K='pkg/pages/keeper.blood'; I='pkg/pages/icons.blood'; R='pkg/pages/run.blood'; N='pkg/pages/version.blood'
C='pkg/custom/custom.blood'; V='pkg/custom/view.blood'; H='pkg/custom/shelf.blood'; L='pkg/custom/list.blood'; Z='pkg/custom/line.blood'
A='app/menu.blood'; W='app/window.blood'; U='app/custom.blood'; B='app/behind.blood'; O='app/commands.blood'
P=['pkg/pages']; X=['pkg/custom']; G=['app','-k','#1352','-k','#669','-k','#1057','-k','three lines','-k','#19)']
# Only on Windows, and the first with WORKSPACE_LIVE.
D=['pkg/script','-k','is sealed']; Y=['app','-k','#1153']
M=[
(P,K,'if !names_in(w.folder).contains(w.page) {','if false {'),
(P,K,'if is_out(w.folder, w.page) != w.shown {','if false {'),
(P,K,'/menu-entry.json" }','/menu.json" }'),
(P,K,'if w.shown { std.sys.Fs.remove(file_of(w.folder, w.page))? } else {','if false { } else {'),
(P,K,'?.shown } catch { std.json.Bad { .. } => false }','?.shown } catch { std.json.Bad { .. } => true }'),
(P,K,'?? return false } catch { std.sys.IoError { .. } => return false }','?? return false } catch { std.sys.IoError { .. } => return true }'),
(P,K,'let out = is_out(folder, name)','let out = false'),
(P,K,'said.why = "${files.reason(kind, "its menu-entry.json could not be written")}."','said.same = false'),
(P,K,'priv struct Entry { shown: bool = true }','priv struct Entry { shown: bool = false }'),
(P,I,'("bell", "bell")','("bell", "book.closed")'),
(P,I,'}; PLAIN.clone() }','}; "" }'),
(P,R,'if offer.icon != "" && !is_icon(offer.icon) {','if !is_icon(offer.icon) {'),
(P,R,'if offer.icon != "" && !is_icon(offer.icon) {','if false {'),
(P,N,'u.about == o.about && u.icon == o.icon &&','u.about == o.about &&'),
(P,N,'about: o.about.trim().clone(), icon: o.icon,','about: o.about.trim().clone(),'),
(X,C,'if p.seen && !p.out]','if !p.out]'),
(X,C,'if p.seen && !p.out]','if p.seen]'),
(X,C,'known: s.shelf.clone() }) }','known: [] }) }'),
(X,C,'s.shelf[ix].out = !shown } }','} }'),
(X,C,'if s.shelf[ix].name == page { s.shelf[ix].out','if true { s.shelf[ix].out'),
(X,V,'if why == "" { s.shelf = all }','s.shelf = all'),
(X,V,'; s.wrong = why }',' }'),
(X,V,'        .Entry(e) => {\n            s.look()','        .Entry(e) => {'),
(X,V,'if e.from != 0 { return }',''),
(X,V,'s.undone.retain { u => u.page != e.page || u.act != MENU }',''),
(X,V,'u.page != e.page || u.act != MENU }','u.page != e.page }'),
(X,V,'u.page != e.page || u.act != MENU }','u.act != MENU }'),
(X,H,'if kind == std.sys.IoKind.NotFound { "" } else {','if true { "" } else {'),
(X,H,'if kind == std.sys.IoKind.NotFound { "" } else {','if false { "" } else {'),
(X,H,'&& k.stamp == stamp {','{'),
(X,H,'return Shelf { out: pages.is_out(folder, name), ..k.clone() }','return k.clone()'),
(X,H,'if stamp is .Some(s) && read.wrong == "" {','if stamp is .Some(s) {'),
(X,H,'young: !s.settled(now)','young: false'),
(X,H,'young: !s.settled(now)','young: true'),
(X,H,'out: p.out, wrong','wrong'),
(X,H,'icon: u.icon.clone(), ',''),
(X,L,'if p.seen { look.act','if true { look.act'),
(X,L,'shown: p.out }','shown: !p.out }'),
(X,L,'used: .Some(!p.out)','used: .Some(p.out)'),
(X,L,'"branch" => look.sign(mut v, key, .Branch, size, color)',''),
(X,L,'"robot" => look.sign(mut v, key, .Robot, size, color)',''),
(X,Z,'priv fn icon_of(s: State) -> str { (s.shelf.find(|p| p.name == s.here)','priv fn icon_of(s: State) -> str { (s.shelf.find(|p| p.name != s.here)'),
(G,A,'if place == Place.Custom { .OpenPage("") } else { .Go(place) }','.Go(place)'),
(G,A,'if e.page is .Some(_) { "pages" } else { "wiki" }','"wiki"'),
(G,A,'open: s.place == Place.Custom && s.custom.here == p.name','open: s.custom.here == p.name'),
(G,A,'open: s.place == Place.Custom && s.custom.here == p.name','open: false'),
(G,A,'page: .Some(p.icon.clone())','page: .Some("")'),
(G,A,'for p in s.custom.in_menu()]','for p in s.custom.shelf]'),
(G,A,'custom.icon(mut v, "i", word, look.ICON, color)','look.icon(mut v, "i", e.symbol, look.ICON, color)'),
(G,W,'if page == "" { cmds.send(.Custom(.List)) } else if','if'),
(G,W,'else if s.custom.here != page {','else {'),
(G,W,'            cmds.send(.Go(.Custom))\n',''),
(G,W,'if m is .Found(.Entry(e)) { s.entry_said(e) }',''),
(G,U,'if e.from == 0 { return }',''),
(G,U,'if e.why != "" { s.reply(e.from, .Refused, e.why); return }',''),
(G,U,'if e.same { .Already } else { .Done }','.Done'),
(G,B,'.Custom(.Look { .. }) | .Open','.Open'),
(G,B,'custom.do_job(j, std.sys.Clock.wall().ns / 1_000_000)','custom.do_job(j, 0)'),
(G,O,'shown: words[n + 1] == "yes"','shown: true'),
(G,O,'.PagesStop | .PagesMenu | .RequestSecret => true','.PagesStop | .RequestSecret => true'),
(D,'pkg/script/hand.blood',"icon: String(page.icon ?? '')","icon: ''"),
(Y,'app/pages.blood','.Custom => s.custom.measure(scene, custom_home())','.Custom => false'),
(Y,W,'let ground = if s.shows_custom() {','let ground = if false {'),
(Y,W,'let ground = if s.shows_custom() {','let ground = if true {'),
(X,H,'if many > WHOLE {','if many > WHOLE * 9 {'),
]
WHICH=[int(a) for a in sys.argv[1:]] or range(len(M))
def test(words):
    r=subprocess.run(['blood','test',*words,'--timeout','120'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,encoding='utf8',errors='replace').stdout
    t=re.search(r'listed=.*',r); return r,t[0] if t else ''
for words in (P,X,G,D,Y):
    if not any(M[n][0] is words for n in WHICH): continue
    r,t=test(words); print('RIGHT',' '.join(words),t,flush=True)
    if 'failed=0' not in t or 'refused=0' not in t: print(r[-3000:]); sys.exit(1)
left=0
for n in WHICH:
    words,f,a,b=M[n]; raw=open(f,encoding='utf8',newline='').read()
    nl='\r\n' if '\r\n' in raw else '\n'; old,new=a.replace('\n',nl),b.replace('\n',nl)
    if raw.count(old)!=1: print('NOT PLANTED',n,f,repr(a[:70]),raw.count(old),flush=True); left+=1; continue
    open(f,'w',encoding='utf8',newline='').write(raw.replace(old,new))
    try: r,t=test(words)
    finally: open(f,'w',encoding='utf8',newline='').write(raw)
    names=[x[:70] for x in re.findall(r'^\w+\.(.*?) \(depth.*\) native\n  fail',r,re.M)][:3]
    if 'refused=0' not in t: word='DOES NOT COMPILE'; names=[l for l in r.splitlines() if 'error' in l][:2]
    else: word='MISSED' if 'failed=0' in t else 'CAUGHT'
    left+=word!='CAUGHT'; print(word,n,f.split('/')[-1],repr(a[:60]),'->',repr(b[:30]),t[:60],names,flush=True)
print('left',left)
sys.exit(1 if left else 0)
