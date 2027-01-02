# The right code first, then one mistake at a time; git puts the file back after each.
import subprocess,re,sys
print('Blood', subprocess.run(['blood','--version'],capture_output=True,text=True).stdout.strip(), *sys.argv[1:], flush=True)
T=['blood','test','app','-k','(#969','--timeout','300']
M=[('app/agents.blood', 'Connect opencode is the old button', 'look.act(mut v, "connect", "Connect opencode", .Chat(.Connect), weight: .Strong)', 'look.button(mut v, "connect", "Connect opencode", true, .Chat(.Connect))'),
('app/agents.blood', 'Open again is the old button', 'look.act(mut v, "again", "Open again", .Agents(.Again), weight: .Strong)', 'look.button(mut v, "again", "Open again", true, .Agents(.Again))'),
('app/entrance.blood', 'Try again is the old button', 'look.act(mut v, "retry", "Try again", .Try, weight: .Strong)', 'look.button(mut v, "retry", "Try again", true, .Try)'),
('app/entrance.blood', 'Close while it waits is the old button', 'look.act(mut v, "close", "Close", .Close, weight: if w.entry == Entrance.Wait { .Strong } else { .Plain })', 'look.button(mut v, "close", "Close", w.entry == Entrance.Wait, .Close)'),
('app/leaving.blood', 'Close anyway while it saves is the old button', 'if saving { look.act(mut v, "now", "Close anyway", .LeaveNow) }', 'if saving { look.button(mut v, "now", "Close anyway", false, .LeaveNow) }'),
('app/leaving.blood', 'Go to line is the old button', 'look.act(mut v, "edit", s.finish_action(), .FinishPassword)', 'look.button(mut v, "edit", s.finish_action(), false, .FinishPassword)'),
('app/leaving.blood', 'Keep editing is the old button', 'look.act(mut v, "edit", "Keep editing", .KeepEditing)', 'look.button(mut v, "edit", "Keep editing", false, .KeepEditing)'),
('app/leaving.blood', 'Close anyway while it opens is the old button', 'if l.step == .Opening { look.act(mut v, "now", "Close anyway", .LeaveNow)', 'if l.step == .Opening { look.button(mut v, "now", "Close anyway", false, .LeaveNow)'),
('app/lines.blood', 'the buttons of two lines are called the same', ', name: "${word}: ${l.text}")', ')'),
('app/lines.blood', 'a line leaves no room for its buttons', 'room -= GAP + look.act_width(mut v, word)', 'room -= 0.0 * look.act_width(mut v, word)'),
('app/middle.blood', 'Copy as picture is the old button', 'look.act(mut v, "copy", "Copy as picture", .CopyBoard { path: board })', 'look.button(mut v, "copy", "Copy as picture", false, .CopyBoard { path: board })'),
('app/opening.blood', 'Only my pages is the old button', 'look.act(mut v, "pages", "Only my pages", .Open(.Pages), weight: .Strong)', 'look.button(mut v, "pages", "Only my pages", true, .Open(.Pages))'),
('app/opening.blood', 'Show the report is the old button', 'look.act(mut v, "report", "Show the report", .Report)', 'look.button(mut v, "report", "Show the report", false, .Report)'),
('app/quick.blood', 'the cross at the link has no name', '"xmark", "Remove the link", .Quick(.Unlink)', '"xmark", "", .Quick(.Unlink)'),
('app/quick.blood', 'the words of the link leave no room for the cross', 'std.num.max(room - 56.0, 0.0)', 'std.num.max(room + 56.0, 0.0)'),
('app/shown.blood', 'Back from what Lead shows is the old button', 'look.act(mut v, "back", "Back", .Hide)', 'look.button(mut v, "back", "Back", false, .Hide)'),
('app/shown.blood', 'Open is the old button', 'look.act(mut v, "open", "Open", .Stay)', 'look.button(mut v, "open", "Open", false, .Stay)'),
('pkg/editor/show.blood', 'Back from a large board is the old button', 'look.act(mut v, "back", "Back", .Close)', 'look.button(mut v, "back", "Back", false, .Close)')]
def run(): r=subprocess.run(T,capture_output=True,text=True,errors='replace'); return r.stdout+r.stderr
o=run(); print('RIGHT',re.findall(r'.*picked=.*',o)[-1:] or o[-900:],flush=True)
for f,n,x,y in M:
    t=open(f,encoding='utf-8',newline='').read()
    if t.count(x)!=1: print('NOT UNIQUE',n,t.count(x)); continue
    open(f,'w',encoding='utf-8',newline='').write(t.replace(x,y,1)); r=run(); subprocess.run(['git','checkout','-q','--',f])
    m=re.findall(r'fail cases=\d+:.*\n.*',r)
    if not m and re.search(r'\[(check|access)\]',r): print('NOT COMPILED',n,re.findall(r'\[check\].*',r)[:2]); continue
    print('CAUGHT' if m else 'MISSED',n,'|',' || '.join(q.replace('\n',' ')[90:420] for q in m[:3]) or r[-300:],flush=True)
