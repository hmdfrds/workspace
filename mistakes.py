"""For the trial branch only, never merged: puts each mistake into the page alone and says which tests fail (#1083). python mistakes.py check | run PART PARTS"""
import pathlib, re, subprocess, sys
P = pathlib.Path('pkg/brainstorm')
M = [
 ('1 a password goes by its words alone', 'typed.blood', 'found.all.len() > 0 || found.unfinished is .Some(_) || t.text.halfway() || markdown.needs_name(t.text.page.text)\n', 'markdown.needs_name(t.text.page.text)\n'),
 ('2 a refusal is not drawn', 'draw.blood', 's.report().strip(mut v, "said", room.w - 2.0 * look.BETWEEN)', 'let _ = s.report()'),
 ('3 left over words are not shown', 'left_over.blood', 'if gone { all.push(ix) }', 'if gone && false { all.push(ix) }'),
 ('4 the field before keeps the keys', 'typed.blood', 's.typed[ix].text.rest(); s.typed[ix].text.keys = false', 's.typed[ix].text.rest()'),
 ('5 what goes now is not saved first', 'brainstorm.blood', 'if going || s.due && s.keeping == 0 {', 'if s.due && s.keeping == 0 {'),
 ('6 saves pile up', 'brainstorm.blood', 'if going || s.due && s.keeping == 0 {', 'if going || s.due {'),
 ('7a the question of the brainstorm that is open', 'given.blood', 'if name == x.name && page.question(id) is .Some(q) { t.to = q.words.clone() }', 'if name == x.name { t.to = s.question_words(id) } else { let _ = page }'),
 ('7b an empty field keeps the old question', 'typed.blood', '    s.typed[ix].to = to\n', '    let _ = to\n'),
 ('8 the second click answers', 'brainstorm.blood', '    s.came = .Some(s.time.ms)\n    true\n}\n\n/// A press', '    s.came = .None\n    true\n}\n\n/// A press'),
 ('8b words that stood there before answer a new question', 'brainstorm.blood', 'if field is .Answer { .. } && s.is_new() { return }', 'if field is .Answer { .. } && ready != "" && s.is_new() { return }'),
 ('8c whoever clicks on answers it after half a second', 'brainstorm.blood', '{ return false }\n    s.came = .Some(s.time.ms)\n    true', '{ return false }\n    true'),
 ('8d a clock that was set back holds everybody up', 'brainstorm.blood', 'if s.time.ms < at || s.time.ms - at >= SECOND_CLICK { return false }', 'if s.time.ms >= at && s.time.ms - at >= SECOND_CLICK { return false }'),
 ('8e a question that comes back between two messages is not new', 'brainstorm.blood', 'let other = s.look_beside()', 'let other = false'),
 ('8f whoever types has not read it', 'typed.blood', 's.beside = s.in_sight(); s.came = .None }', 's.beside = s.in_sight() }'),
 ('9a a beginning once more is another one', 'given.blood', 'given: [], at: x.press.at.clone()', 'given: [], at: s.time.clone()'),
 ('9b a press once more is another one', 'person.blood', 'if before.presses.any(|x| x.ms == p.at.ms) { return .Nothing }', 'if false { return .Nothing }'),
 ('9c whoever types on has pressed it still', 'typed.blood', '    s.typed[ix].press = .None\n    s.typed[ix].back = false\n', '    s.typed[ix].back = false\n'),
 ('10 no save after a name', 'typed.blood', 's.strokes += 1; s.due = true; return } }', 's.strokes += 1; return } }'),
 ('11a no reason on the page', 'draw.blood', 'look.tell(mut v, "why", x.wrong, look.TEXT, look.soft())', 'let _ = x'),
 ('11b no name for who hears', 'list.blood', 'if x.title == "" { x.name.clone() }', 'if x.title == "" { "" }'),
 ('11c the list does not say it', 'list.blood', 'return "Cannot be read"', 'return ""'),
 ('12 any answer clears the folder', 'given.blood', 'if r.nr == s.looking { s.looking = 0; s.unread = r.wrong.clone() }', 'if r.nr == s.looking { s.looking = 0 }; s.unread = r.wrong.clone()'),
 ('12b the folder is never told', 'given.blood', 's.looking = 0; s.unread = r.wrong.clone()', 's.looking = 0'),
 ('13 the next question stands scrolled', 'brainstorm.blood', '    s.rolls.side = look.Roll {}\n', ''),
 ('14 the keys are lost after an answer', 'brainstorm.blood', '{ s.side = .At(id.clone()); cmds.focus(s.keys_beside()) }\n        // Its', '{ s.side = .At(id.clone()) }\n        // Its'),
 ('15 Esc forgets a change', 'brainstorm.blood', 't.of == s.opened && t.is_same()) { s.close_same() }', 't.of == s.opened && t.is_change()) { s.typed.retain(|t| !t.is_change()) }'),
 ('17 every answer draws', 'given.blood', 'next.sight() == s.sight()', 'next.sight() == s.sight() && false'),
 ('17b a new page is not drawn', 'given.blood', 'now: s.now.clone(), own', 'now: .None, own'),
 ('18 typing alone never saves', 'brainstorm.blood', '        s.pace.typed(mut cmds, s.strokes, |stroke| .Keep { stroke })\n', ''),
 ('19 what is on its way is not in the file', 'typed.blood', 'if x.words is .Some(t) { all.push(', 'if x.words is .Some(t) && false { all.push('),
 ('20 paste does nothing', 'brainstorm.blood', 'if s.typed[ix].text.keys { s.means(ix);', 'if s.typed[ix].text.keys && false { s.means(ix);'),
 ('21 a mark is not let go', 'brainstorm.blood', 's.typed[ix].text.let_go()', 'let _ = ix'),
 ('22 a mark is not known', 'brainstorm.blood', 's.typed.any(|t| t.text.holds()) ||', 'false ||'),
 ('23 what it is about stays', 'brainstorm.blood', '{ s.typed[ix].to = "" }', '{ let _ = ix }'),
 ('24 a link does nothing', 'brainstorm.blood', '{ .Some(o) => .Some(.Page(move o)), .None => .None } }', '{ .Some(_) => .None, .None => .None } }'),
 ('25 numbers as wide as they are', 'questions.blood', 'v.row("no", ui.Box { w: .Fixed(wide) })', 'let _ = wide\n    v.row("no", ui.Box { w: .Hug })'),
 ('26 the first sentence is not shown', 'brainstorm.blood', 'if x.nr == s.begins && x.words is', 'if x.nr == s.begins && false && x.words is'),
 ('27 left over stands last', 'page.blood', '', ''),
 ('28 the side does not scroll', 'questions.blood', 's.rolls.side', 'look.Roll {}'),
 ('29 a hidden password is shown', 'left_over.blood', 'if hidden { t.safe.clone() } else { t.words() }', 't.words()'),
 ('30 a refused press stays pressed', 'typed.blood', '    t.press = .None\n    t.text.keys = false', '    t.text.keys = false'),
 ('31 a press goes into the one that is open', 'brainstorm.blood', 's.line_up(of, deed, press,', 's.line_up(s.opened.clone(), deed, press,'),
 ('32 what the disk did not say is never asked again', 'given.blood', '    for ix in 0..s.sent.len() { s.sent[ix].rests = false }\n', ''),
 ('32b the disk is asked without a pause', 'given.blood', 's.sent[ix].again = true; s.sent[ix].rests = true;', 's.sent[ix].again = true;'),
 ('32c it goes out of the line though nobody knows', 'given.blood', 's.sent[ix].unsure = true; return .None }', 's.sent[ix].unsure = true }'),
 ('32d nobody is told', 'given.blood', 's.sent[ix].unsure = true; return .None', 'return .None'),
 ('32e it is given again as a new one', 'given.blood', 's.sent[ix].job = 0; s.sent[ix].again = true;', 's.sent[ix].job = 0;'),
 ('33 whoever writes is taken away', 'given.blood', 'let busy = s.writes_elsewhere(field)', 'let busy = false'),
 ('33b words bring the keys with them', 'typed.blood', '    t.press = .None\n    t.text.keys = false\n', '    t.press = .None\n'),
 ('34 the side is not worked out', 'brainstorm.blood', '            for x in waits { if number_in(x) > number_in(id) { return .Some(x.clone()) } }\n            .Some(if waits.len() > 0 { waits[0].clone() } else { "" })', '            for x in waits { if number_in(x) > number_in(id) { return .Some(x.clone()) } }\n            .Some("")'),
 ('34b an answer that waits for the vault is asked again', 'brainstorm.blood', 'if !s.typed.any(|t| t.press is .Some(_) && t.of', 'if !s.typed.any(|t| false && t.press is .Some(_) && t.of'),
 ('35 a narrow window takes the second click', 'brainstorm.blood', '"${wide} ${s.asked(false) ?? ""} ${s.question_words(wide)}"', '"${wide} ${s.question_words(wide)}"'),
 ('35b new words under a number take the second click', 'brainstorm.blood', '"${wide} ${s.asked(false) ?? ""} ${s.question_words(wide)}"', '"${wide} ${s.asked(false) ?? ""}"'),
 ('35c the first letter makes it a new question', 'typed.blood', '; s.beside = s.in_sight(); s.came = .None }', '; s.came = .None }'),
 ('35d the row waits for the disk', 'given.blood', '{ s.rows[ix] = listed(s.opened, r) }', '{ let _ = ix }'),
 ('36 two halves of a password are joined', 'brainstorm.blood', 'if left && right {', 'if left && right && false {'),
 ('36b the text that knows of it does not stay', 'typed.blood', '    t.text.now(below(below(before, t.text.page.text), after))\n', '    t.text = editor.State { field: true, ..editor.State.of("", below(below(before, t.text.page.text), after)) }\n'),
 ('37 the old reason stays', 'given.blood', '    s.goes_on()\n    let at = s.moment()\n    let _ = s.line_up', '    let at = s.moment()\n    let _ = s.line_up'),
 ('38 any beginning opens its page', 'given.blood', 'over is .Some(x) && x.nr == s.begins {', 'over is .Some(_) && s.opened == "" {'),
 ('39 the day is not known', 'person.blood', 'match did(before, p.seen, d, p.at.day) {', 'match did(before, p.seen, d, "") {'),
 ('40 the press is not in the file', 'typed.blood', 'words: t.safe.clone(), press: press.clone() }', 'words: t.safe.clone(), press: if false { press.clone() } else { .None } }'),
 ('41 a row stays unread', 'keeper.blood', ' && !seen.bad.contains(x.name))', ')'),
 ('42 a second password without an end does not say where it is', 'brainstorm.blood', '[Reason { why, password: true }]', '[Reason { why: if why == "" { why } else { PASSWORD.clone() }, password: true }]'),
 ('43 a reason from elsewhere does not say from where', 'given.blood', '{ if here { why.clone() }', '{ if here || true { why.clone() }'),
 ('43b a press without words does not say why', 'given.blood', 'else { s.tells(about(here, x.press, why)); return .None }', 'else { return .None }'),
 ('5b the newest letters of a press are not in the file', 'brainstorm.blood', '    t.safe = t.text.page.text.clone()\n', ''),
 ('32f the next one overtakes it', 'given.blood', '        met.push(x.name.clone())\n        if x.job != 0 || x.rests { continue }\n', '        if x.job != 0 || x.rests { continue }\n        met.push(x.name.clone())\n'),
 ('32g a press does not wake what rests', 'given.blood', 'if s.sent[ix].name == name { s.sent[ix].rests = false }', 'if s.sent[ix].name == name && false { s.sent[ix].rests = false }'),
 ('32h the window waits for what rests', 'given.blood', '!s.sent.any(|y| y.name == x.name && y.rests))', 'true)'),
 ('33c two refused ones stand the wrong way round', 'typed.blood', 'if t.back && s.typed[ix].back {', 'if false {'),
 ('36c what stood in the file before is lost', 'typed.blood', '    t.safe = below(below(before, t.safe), after)\n', ''),
 ('44 a save that is refused goes over the reason', 'given.blood', '        if s.unkept { s.kept = .None }', '        if s.unkept { s.kept = .None; s.troubles = [NOT_KEPT.clone()] }'),
 ('45 an open page that cannot be read is silent', 'given.blood', '{ all.push(x.wrong.clone()) }', '{ let _ = x }'),
 ('46 the piece of the empty field is taken over', 'typed.blood', '|| s.typed[ix].is_same() { t.text.keys', '|| s.typed[ix].is_same() { t.to = s.typed[ix].to.clone(); t.text.keys'),
 ('47 a password lies in what the press is about', 'brainstorm.blood', 'about: s.called(), at })\n    match', 'about: if field is .First { s.typed[ix].words() } else { s.called() }, at })\n    match'),
 ('48 a file that cannot be read says that it has nothing', 'keeper.blood', 'let bytes = try { files.raw(path)? } catch { std.sys.IoError { .. } => return if again { .Unknown } else { .Not } }', 'let _ = again\n        let bytes = try { files.raw(path)? } catch { std.sys.IoError { .. } => return .Not }'),
 ('48b a folder that cannot be made says that there is none', 'keeper.blood', 'catch { std.sys.IoError { .. } => return if again { .Unknown } else { .Not } }\n    let r = Record', 'catch { std.sys.IoError { .. } => { let _ = again; return .Not } }\n    let r = Record'),
 ('49 one that the agent has written in is another one', 'keeper.blood', '&& x.presses.any(|p| p.ms == at.ms)', '&& x.presses.any(|p| p.ms == at.ms) && x.rev == 1'),
 ('50 an older answer goes over a newer one', 'person.blood', '    if before.said_since(p.at.ms, d) { return .Refused(SINCE.clone()) }\n', ''),
 ('50b an old press stands behind the new ones', 'given.blood', '&& x.press.at.ms > press.at.ms && x.job == 0 && !x.again', '&& false'),
 ('50c an old press goes before the one that is out', 'given.blood', '&& x.press.at.ms > press.at.ms && x.job == 0 && !x.again', '&& x.press.at.ms > press.at.ms'),
 ('51 two presses have one moment', 'given.blood', 's.latest = std.num.max(s.time.ms, s.latest + 1)', 's.latest = std.num.max(s.time.ms, s.latest)'),
 ('51b a moment can be older than the page', 'given.blood', 'for x in r.presses { s.latest = std.num.max(s.latest, x.ms + 1) }', '{ let _ = r }'),
 ('52 an old version forgets what was taken', 'person.blood', 'presses: before.presses.clone(), ', ''),
 ('53 a field that was opened again has the words twice', 'typed.blood', ' || s.typed[ix].is_same() { t.text.keys', ' { t.text.keys'),
 ('54 a number of the window is used', 'brainstorm.blood', '            if field is .Change { id } && !s.has_number(id) { return .None }\n', ''),
 ('55 the second reason goes over the first', 'given.blood', '{ for why in t.reasons() { all.push(why.clone()) } }', '{ for why in t.reasons() { all = [why.clone()] } }'),
 ('55b a finished password is still a reason', 'typed.blood', 'if !x.password || open]', 'if !x.password || open || true]'),
 ('55c pressed once more the reason stays', 'brainstorm.blood', '    s.typed[ix].why = []\n    s.typed[ix].press', '    s.typed[ix].press'),
 ('56 the window closes over a press that is in no file', 'given.blood', 'x.words is .None || ', ''),
 ('56b and over words that the disk refused', 'given.blood', ' || s.keeping != 0 || s.unkept }', ' || s.keeping != 0 }'),
 ('57 the next page stands scrolled', 'brainstorm.blood', '    s.rolls.page = look.Roll {}\n', ''),
 ('58 all wait for the one that rests', 'given.blood', 'if met.contains(x.name) { continue }', 'if met.len() > 0 { continue }'),
 ('59 a reason outlives its words', 'typed.blood', '    if s.typed[ix].words() == "" { s.typed[ix].why = [] }\n', ''),
 ('59b a reason outlives its question', 'brainstorm.blood', 'is .Some(ix) { s.typed[ix].why = [] }', 'is .Some(ix) { let _ = ix }'),
 ('59c the reason for a ready answer lies with words that are not there', 'given.blood', 'if t.words() == "" { if here', 'if t.words() == "never" { if here'),
 ('60 a button that wakes is not drawn', 'given.blood', 'if !s.has_number(e.id)]', 'if !s.has_number(e.id) && false]'),
 ('60b an answer that changes the list is not drawn', 'given.blood', 'rows: s.rows.clone(), typed', 'rows: [], typed'),
 ('60c a reason is not drawn', 'given.blood', 'trouble: n.trouble.clone(), note: n', 'trouble: "", note: n'),
 ('61 a reason hides in another one', 'given.blood', '!each.contains(why)', '!each.any(|x| x.contains(why))'),
 ('61b the same sentence twice', 'given.blood', 'if why != "" && !each.contains(why)', 'if why != ""'),
 ('62 short words hide in longer ones', 'typed.blood', '"\\n${s.typed[ix].words()}\\n".contains("\\n${u.words.trim()}\\n")', 's.typed[ix].words().contains(u.words)'),
 ('63 a change in which nobody typed is left over', 'left_over.blood', '|| t.is_same() ||', '|| false && t.is_same() ||'),
 ('64 the reason about a password takes the place of the others', 'brainstorm.blood', 's.typed[ix].why.retain(|x| !x.password); s', 's.typed[ix].why = []; s'),
]
ONLY = ('8e',)
def put(m):
    name, file, a, b = m; p = P / file; t = p.read_text(encoding='utf8')
    if name.startswith('27'):
        u = t.replace('    left_over(mut v, s)\n', '', 1).replace('    decided(mut v, s, r, wide)\n', '    left_over(mut v, s)\n    decided(mut v, s, r, wide)\n', 1)
        assert u != t; return p, t, u
    assert t.count(a) == 1, (name, t.count(a)); return p, t, t.replace(a, b)
if sys.argv[1] == 'check':
    bad = 0
    for m in M:
        try: put(m)
        except AssertionError as e: bad += 1; print('NO PLACE', e)
    print(len(M), 'mistakes,', bad, 'without a place'); sys.exit(bad > 0)
part, parts = int(sys.argv[2]), int(sys.argv[3])
def tests():
    r = subprocess.run('blood test pkg/brainstorm -k "area:" -k "draw:" -k "given:" -k "typed:" -k "left over:" -k "keeper: one that could not be read" -k "keeper: a press that" -k "keeper: a new one takes" -k "a press that is given again" -k "what was typed the last time" --timeout 120', shell=True, capture_output=True, text=True, encoding='utf8', errors='replace')
    o = r.stdout + r.stderr; n = re.search(r'picked=(\d+) executed=(\d+) passed=(\d+) failed=(\d+) skipped=\d+ refused=(\d+)', o)
    return o, n.groups() if n else None, sorted({(x, 'seen') for x in re.findall(r"rerun: blood test '(?:brainstorm\.)?(.*?)' --engine", o)})
o, n, _ = tests(); print('RIGHT CODE', n, flush=True)
for i, m in enumerate(M):
    if i % parts != part or ONLY and m[0].split()[0] not in ONLY: continue
    p, old, new = put(m); p.write_text(new, encoding='utf8', newline='\n'); o, n, f = tests(); p.write_text(old, encoding='utf8', newline='\n')
    seen = 'SEEN' if n and int(n[3]) > 0 and n[4] == '0' else 'NOT COMPILED' if not n or n[4] != '0' else 'NOT SEEN'
    print(f'MISTAKE {m[0]}: {seen} {n}', '; '.join(f'{a[:70]} [{b}]' for a, b in f), flush=True)
    if seen == 'NOT COMPILED': print('   ', '\n    '.join(re.findall(r'rejected.*|unsupported.*', o)[:2])[:500], flush=True)
