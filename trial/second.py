"""Mistakes planted into the repairs of the second review of #1337."""
C = "pkg/talk/control.blood"
L = "pkg/chat/looked.blood"
O = "pkg/opencode/opencode.blood"
K = "pkg/opencode/control.blood"
U = "pkg/opencode/setup.blood"
G = "pkg/opencode/policy.blood"
ALL = [
    ("the guard takes the first line with its id, whatever the place", G, "x.chat === p.top && (x.linux ?? '') === p.linux)", "x.chat === p.top)"),
    ("an interrupt that opencode did not confirm is enough", G, "?.interrupted !== true) throw", "?.interrupted === null) throw"),
    ("the session does not say its place", O, ",\\\"linux\\\":${std.json.encode(door.linux)}}}\"", "}}\""),
    ("a session of another place keeps its words", O, "== f.name && word_in(m, \"workspace\", \"linux\") == door.linux)", "== f.name)"),
    ("a newer order leaves what stands in its turn", G, "for (const id of [...open, ...turn]) all.add(id); open = []; turn = [] }", "for (const id of open) all.add(id); open = [] }"),
    ("a correction ends what it corrects in its turn", G, "if (number(m) > last && !m.metadata?.workspaceCorrects) {", "if (number(m) > last) {"),
    ("an error counts as nothing there", O, "text = ask(door, .Get, \"${TOPS}&search=${TITLE}\", \"\")? }", "text = answer_to(door, \"${TOPS}&search=${TITLE}\")? }"),
    ("the titles are not looked through", O, "    if text == \"\" { text = ask(door, .Get, \"${TOPS}&search=${TITLE}\", \"\")? }\n", ""),
    ("a click counts as a chat", U, "known.talked = known.talked || j.named || old != \"\"", "known.talked = known.talked || j.talks || j.named || old != \"\""),
    ("a chat is not remembered", U, "${if known.talked { \"\\\"talked\\\":true,\" } else { \"\" }}", ""),
    ("the texts of a lost chat are left", U, "if j.talks || known.talked { j.papers }", "if j.talks || j.named || old != \"\" { j.papers }"),
    ("any order that waits takes Go on away", C, "if s.broken_off && !s.ours_waits &&", "if s.broken_off && !s.said.any(|x| x.echo && x.is_order()) &&"),
    ("an order of ours that waits does not count", C, "if s.broken_off && !s.ours_waits &&", "if s.broken_off &&"),
    ("one of Sent is not ours", L, "(given.contains(x.id) || s.posted.any(|p| p.id == x.id))", "s.posted.any(|p| p.id == x.id)"),
    ("one of the chat is not ours", L, "(given.contains(x.id) || s.posted.any(|p| p.id == x.id))", "given.contains(x.id)"),
    ("one that was typed elsewhere is ours", L, "x.is_order() && (given.contains(x.id) || s.posted.any(|p| p.id == x.id))", "x.is_order()"),
    ("a reason keeps its full stop", K, "talk.Guard { here: .Away, why: part_of_a_sentence(why) }", "talk.Guard { here: .Away, why: why.clone() }"),
]


def tested(file):
    return [["pkg/opencode", "-k", "(#1229"]] if file.startswith("pkg/opencode") else [["/".join(file.split("/")[:2])]]
