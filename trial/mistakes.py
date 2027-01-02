"""Mistakes planted into #1229: shares.py puts them in one after the other."""
C = "pkg/talk/control.blood"
K = "pkg/chat/kept.blood"
H = "pkg/chat/chat.blood"
L = "pkg/chat/looked.blood"
S = "pkg/chat/sending.blood"
O = "pkg/opencode/orders.blood"
P = "pkg/opencode/policy.blood"
T = "pkg/opencode/stop.blood"
U = "pkg/opencode/setup.blood"
G = "pkg/opencode/control.blood"
A = "app/host.blood"


def tested(file):
    if file == A:
        return [["app", "-k", "chat"]]
    return {"pkg/talk": [["pkg/talk"], ["pkg/chat"]], "pkg/chat": [["pkg/chat"]], "pkg/opencode": [["pkg/opencode"]]}["/".join(file.split("/")[:2])]


ALL = [
    ("a number goes down when the clock is set back", C, "let nr = std.num.max(now, std.num.max(p.stop, std.num.max(p.pause, p.go)) + 1)", "let nr = now"),
    ("the file's number is taken over the later one", C, "let all = s.places[ix].pressed().later(p.pressed())", "let all = p.pressed()"),
    ("a Stop that only the guard has is forgotten", C, "    s.guard = move g\n    s.set_pressed(s.pressed())", "    s.guard = move g"),
    ("a late answer of the guard counts", C, "g.instance == than.instance && g.serial <= than.serial", "g.instance == than.instance && g.serial < 0"),
    ("a click that got no answer is not told again", C, "s.clicked is .Some(_) || run == Run.Stopping || s.guard.here == Here.There && s.place().pressed() != s.guard.pressed", "s.clicked is .Some(_)"),
    ("nothing goes out while a Stop ends the old work", C, ".Open | .Stopping | .Waiting | .Gone => true, .Paused", ".Open | .Waiting | .Gone => true, .Stopping | .Paused"),
    ("words go out in a pause", C, ".Gone => true, .Paused | .Loading", ".Gone | .Paused => true, .Loading"),
    ("a file that is gone is not said", C, ".Gone => return .Gone, ", ".Gone => {}, "),
    ("a lost connection at work offers no Stop", C, "return act == Action.Stop && s.fell", "return false"),
    ("the numbers are not written when nothing else changes", K, "s.talk.places != s.offered.at || ", ""),
    ("a file with only the session counts as empty", K, " && k.given == \"\" && k.at.len() == 0", ""),
    ("the numbers are not read", K, "    for p in all.at { s.talk.know_place(p) }\n", ""),
    ("the word of the owner is not read", K, "    if s.given == \"\" { s.given = all.given.clone() }\n", ""),
    ("the word of the owner stays when its order goes nowhere", S, "    s.given = one.given.clone()\n", ""),
    ("an order carries no number", S, "original: draft.original.clone(), again, stop, goes_on", "original: draft.original.clone(), again, goes_on"),
    ("Go on wakes nobody", H, "return if out is .Some(_) { out } else { s.wake() }", "return out"),
    ("Go on wakes before the guard has heard of it", H, "if s.talk.guard.pressed.go < s.go_on || !s.talk.can_send()", "if !s.talk.can_send()"),
    ("a Pause keeps a correction", H, "for ix in 0..s.posted.len() { s.posted[ix].correction = false }", ""),
    ("no look after a Stop", L, " || heard && !s.after_stop.contains(id)", ""),
    ("a look before the guard has the Stop", L, "stop > 0 && s.talk.guard.pressed.stop == stop", "stop > 0"),
    ("a correction is given again with its old number", O, "Lying { stop: held.pressed.stop, corrects: true, ..x.clone() }", "Lying { corrects: true, ..x.clone() }"),
    ("every order of before is given again", O, "for x in old if !corrects.contains(x.id)]", "for x in old if false]"),
    ("the guard does not read the file", P, "const h = await hold(p.top), f = await written(p), now = later(h, f)\n      return", "const h = await hold(p.top), f = {ours:true}, now = later(h, f)\n      return"),
    ("a file that cannot be read stops nobody", P, "stop:f.why ? Infinity : now.stop", "stop:now.stop"),
    ("a copy of ours counts as ours", P, "{ours:at.some(x => x.chat === p.top), ", "{ours:true, "),
    ("an order that has only arrived is enough for a request", P, "if (n.works < w.stop) { await prevent(n, n.due >= w.stop); return }", "if (n.due < w.stop) { await prevent(n); return }"),
    ("the window ends what is newer", P, "if (n.works >= nr || n.due >= nr && !n.flies) return {ok:true, spared:true}", ""),
    ("an order does not wait for our interrupt", P, "      if (first && !p.parent) await tell(p.top)\n      await still(n)", "      if (first && !p.parent) await tell(p.top)"),
    ("a cancelled helper of before holds an order back", P, " && !turnOf(rows).messages.length)", ")"),
    ("helpers are not ended", T, "        if w.top == chat { all.push(id.clone()) }", ""),
    ("without the guard nothing is ended", T, "if click == .Some(talk.Action.Stop) && now.here != talk.Here.There { end_all(door, chat) }", ""),
    ("the session of before is forgotten", U, "old: if named { \"\" } else { word(doc.root(), \"chat\") }", "old: \"\""),
    ("an old version of the guard is believed", G, "number_in(doc.root(), \"output\", \"version\") != .Some(GUARD_VERSION) || ", ""),
    ("the chat connects before its file was read", A, "        .Waiting => {}\n", "        .Waiting => s.join_chat()\n"),
    ("a click makes a chat without its texts", A, "if up.held || !s.chat.is_named() && up.old == \"\" && (up.why != \"\" || !s.finding.click)", "if up.held || !s.chat.is_named() && up.old == \"\" && !s.finding.click"),
]
# Those of the guard are planted in node (guard_plants.py), those of the app and the first here stand in mends.py.
ALL = [m for m in ALL if m[1] not in (A, P) and m[0] != "nothing goes out while a Stop ends the old work"]
