"""Mistakes planted into the part of #1229 about a chat that was deleted in opencode."""
O = "pkg/opencode/opencode.blood"
T = "pkg/talk/talk.blood"
C = "pkg/talk/control.blood"
K = "pkg/chat/posted.blood"
H = "pkg/chat/chat.blood"
ALL = [
    ("a session that is gone is made again", O, "catch { NoAnswer { gone: true, .. } => return (chat, .None), _ => ? } }", "catch { NoAnswer { gone: true, .. } => ask(door, .Post, \"/api/session\", \"{}\")?, _ => ? } }"),
    ("any trouble counts as gone", O, "catch { NoAnswer { gone: true, .. } => return (chat, .None), _ => ? } }", "catch { NoAnswer { .. } => return (chat, .None) } }"),
    ("the click is forgotten", O, "let begins = known == \"\" || known == f.anew", "let begins = known == \"\""),
    ("the old one stays beside the new one in the same connection", O, "    f.places.retain(|p| p.linux != door.linux)\n", ""),
    ("the session from before #1229 is used beside one of another opencode", O, ".None => if f.places.len() == 0 { f.old.clone() } else { \"\" } }", ".None => f.old.clone() }"),
    ("the old one stays in the file", C, "s.places.retain(|p| p.linux != at.linux); ", ""),
    ("one from before #1229 is not remembered", T, "            s.know_place(Place { chat: at.chat.clone(), linux: at.linux.clone() })\n            s.chat = at", "            s.chat = at"),
    ("the Stop for cut work is still offered", T, "            s.link = .Off\n            s.fell = false\n", "            s.link = .Off\n"),
    ("what was sent keeps its id", K, "s.posted[ix].id = \"\"; s.posted[ix].unsure = false;", "s.posted[ix].unsure = false;"),
    ("what was on its way is lost from sight", K, "                .Deleted => s.line_says(.Down { why: \"\" })\n", "                .Deleted => {}\n"),
    ("orders of another opencode are taken along", K, "p.source.linux == at.linux && p.source.chat != at.chat", "p.source != at"),
    ("the click does not say what it is for", H, "s.anew = s.talk.gone.clone(); ", ""),
]
def tested(file): return {"opencode": [["pkg/opencode"]], "talk": [["pkg/talk"]], "chat": [["pkg/chat"]]}[file.split("/")[1]]
