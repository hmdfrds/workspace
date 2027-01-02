import subprocess,re
M=[('shelf.blood','(std.sys.Clock.now() / 1_000_000).to_i64()','0'),('custom.blood','|| !s.on ||','||'),('custom.blood','s.now = std.num.max(s.now, now); s.clock','s.now = now; s.clock'),('custom.blood','s.calls.retain { c => c.act || c.view != view }; s.wants.push(.Anew','s.calls = []; s.wants.push(.Anew'),
('custom.blood','            s.turns { mut v => v.no = .None }\n            s.wants','            s.wants'),('custom.blood','if s.calls.any(|c| !c.act && c.view == view) {','if true {'),
('view.blood','            s.now = std.num.max(s.now, now)\n',''),('view.blood','s.now = std.num.max(s.now, now)','s.now = now'),('view.blood','            s.clock(mut cmds)\n',''),
('line.blood','if !(v.stage is .Reading) && now','if now'),('line.blood','if !(v.stage is .Reading) && now','if v.version != 0 && now'),
('answers.blood','if kind.contains("xml") || kind.contains("html") {','if false {'),('answers.blood','if kind.contains("xml") || kind.contains("html") {','if true {'),('shelf.blood','let all = folder_heads(kind)','let all = heads(kind)')]
def test():
    r=subprocess.run(['blood','test','pkg/custom','--timeout','120'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace').stdout
    t=re.search(r'listed=.*',r); return r,t[0] if t else ''
r,t=test(); print('RIGHT',t,flush=True)
if 'failed=0' not in t or 'refused=0' not in t: print(r[-6000:]); raise SystemExit(1)
for f,a,b in M:
    p='pkg/custom/'+f; raw=open(p,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in raw else '\n'; x=a.replace('\n',nl)
    if raw.count(x)!=1: print('NOT PLANTED',f,repr(a[:60]),raw.count(x),flush=True); continue
    open(p,'w',encoding='utf8',newline='').write(raw.replace(x,b.replace('\n',nl)))
    try: r,t=test()
    finally: open(p,'w',encoding='utf8',newline='').write(raw)
    print('DOES NOT COMPILE' if 'refused=0' not in t else 'MISSED' if 'failed=0' in t else 'CAUGHT',f,repr(a[:60]),'->',repr(b[:30]),re.findall(r'^\w+\.(.*?) \(depth.*\) native\n  fail',r,re.M)[:2],flush=True)
