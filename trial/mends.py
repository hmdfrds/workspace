"""Mistakes planted into the repairs of the review of #1337."""
C = "pkg/talk/control.blood"
T = "pkg/talk/talk.blood"
O = "pkg/opencode/opencode.blood"
S = "pkg/opencode/sessions.blood"
U = "pkg/opencode/setup.blood"
D = "pkg/chat/doing.blood"
A = "app/host.blood"
ALL = [
    ("nothing goes out while a Stop ends the old work", C, ".Open | .Stopping | .Waiting | .Unfinished | .Gone => true, .Paused", ".Open | .Waiting | .Unfinished | .Gone => true, .Stopping | .Paused"),
    ("words do not go out after broken work", C, ".Waiting | .Unfinished | .Gone => true, .Paused", ".Waiting | .Gone => true, .Unfinished | .Paused"),
    ("broken work has no Go on", C, ".Waiting | .Unfinished => act == Action.Go", ".Waiting => act == Action.Go\n        .Unfinished => false"),
    ("a Stop offers Go on for what it ended", C, "if s.broken_off && !waits && s.guard.works >= p.stop {", "if s.broken_off && !waits {"),
    ("the report of a helper counts as an order", C, "s.said.any(|x| x.echo && x.is_order())", "s.said.any(|x| x.echo)"),
    ("an order on its way does not count", C, "if s.broken_off && !waits && s.guard.works >= p.stop {", "if s.broken_off && s.guard.works >= p.stop {"),
    ("who works is still called broken off", C, "if !s.guard.lies && !s.broken_off || s.working() || s.looking { return .Open }", "if !s.guard.lies && !s.broken_off || s.looking { return .Open }"),
    ("broken off while the program still looks", C, "if !s.guard.lies && !s.broken_off || s.working() || s.looking { return .Open }", "if !s.guard.lies && !s.broken_off || s.working() { return .Open }"),
    ("a clock set back makes the rest long", C, "now < s.rests && s.rests - now <= AGAIN_LATER", "now < s.rests"),
    ("an order that waited and begins is no news", T, "    if news && said.leaves_off() is .Some(off)", "    if at is .None && said.leaves_off() is .Some(off)"),
    ("a newer version of an old one is news", T, "    let news = match at { .Some(ix) => s.said[ix].echo, .None => true }", "    let news = true"),
    ("what waits has begun", T, "    if x.echo || x.who == Who.Note && !x.cut", "    if x.who == Who.Note && !x.cut"),
    ("a card of ours is work", T, "    if x.echo || x.who == Who.Note && !x.cut && !x.goes_on { return .None }", "    if x.echo { return .None }"),
    ("Go on is no work", T, "!x.cut && !x.goes_on { return .None }", "!x.cut { return .None }"),
    ("a failure counts as an interruption", T, "x.who == Who.Note && x.cut && x.trouble == \"\")", "x.who == Who.Note && x.cut)"),
    ("an interruption is not read with a connection", T, "            for x in s.said { if x.leaves_off() is .Some(off) { s.broken_off = off } }\n", ""),
    ("what was before the connection still counts", T, "            s.broken_off = false\n            for x", "            for x"),
    ("the place is forgotten without a door", T, "State { chat: s.chat.clone(), linux: s.origin().linux, link: .Joining", "State { chat: s.chat.clone(), link: .Joining"),
    ("the place of a deleted one is forgotten", T, "            s.linux = at.linux.clone()\n", ""),
    ("opencode is not asked before one is made", O, "    if known == \"\" { known = f.found(door)? }\n", ""),
    ("each try makes another one", O, "if begins && f.fresh == \"\" { f.fresh", "if begins { f.fresh"),
    ("the one of another place is not tried", O, "    for p in f.places { try { let _ = ask(door, .Get, \"/api/session/${p.chat}\", \"\")?; return p.chat.clone() } catch { NoAnswer { gone: true, .. } => {}, _ => ? } }\n", ""),
    ("the newest is ours", O, "made < first.1", "made > first.1"),
    ("one that cannot be read ends the search", O, "for which in [\"/api/session?parentID=null&limit=1000000\", \"/api/session?parentID=null&limit=100\"] {", "for which in [\"/api/session?parentID=null&limit=1000000\"] {"),
    ("a copy is ours", O, "named && here && !has(n, \"fork\", \"sessionID\")", "named && here"),
    ("that of another workspace is ours", O, "named && here && !has", "named && !has"),
    ("any in the folder is ours", O, "named && here && !has", "here && !has"),
    ("a lost chat is not said", U, "let lost = !j.named", "let lost = false && !j.named"),
    ("a first start counts as a lost chat", U, " && known.wrote.contains(p.path)", ""),
    ("the field does not say why it waits", D, "        .Unfinished => return .Held(\"Stopped before it was done\")\n", "        .Unfinished => {}\n"),
    ("a guard that does not answer is not said", "pkg/chat/panel.blood", "        .Away => \"${t.guard.why}.\"\n", "        .Away => t.deaf.clone()\n"),
    ("a file that is gone is not said above the field", "pkg/chat/panel.blood", "        .Gone => \"The file of this chat is gone. Your next message brings it back.\"\n", "        .Gone => t.deaf.clone()\n"),
    ("the loss is not said in the chat", A, "if up.why == \"\" && up.lost { LOST.clone() } else { up.why.clone() }", "up.why.clone()"),
    ("the chat connects before its file was read", A, "        .Waiting => {}\n", "        .Waiting => s.join_chat()\n"),
    ("a click makes a chat without its texts", A, "if up.held || !s.chat.is_named() && up.old == \"\" && (up.why != \"\" || !s.finding.click)", "if up.held || !s.chat.is_named() && up.old == \"\" && !s.finding.click"),
]


def tested(file):
    if file == A:
        return [["app", "-k", "chat"]]
    return {"opencode": [["pkg/opencode"]], "talk": [["pkg/talk"], ["pkg/chat"]], "chat": [["pkg/chat"]]}[file.split("/")[1]]
