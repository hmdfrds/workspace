"""For the trial branch only, never merged: puts each mistake into the page alone and says which tests fail (#1083). python mistakes.py check | run PART PARTS"""
import pathlib, re, subprocess, sys
P = pathlib.Path('pkg/brainstorm')
M = [
 ('1 a password goes by its words alone', 'typed.blood', 'found.all.len() > 0 || found.unfinished is .Some(_) || t.text.halfway() || markdown.needs_name(t.text.page.text)\n', 'markdown.needs_name(t.text.page.text)\n'),
 ('2 a refusal is not drawn', 'draw.blood', 's.report().strip(mut v, "said", room.w - 2.0 * look.BETWEEN)', 'let _ = s.report()'),
 ('3 left over words are not shown', 'left_over.blood', 'if gone { all.push(ix) }', 'if gone && false { all.push(ix) }'),
 ('4 the field before keeps the keys', 'typed.blood', 's.typed[ix].text.rest(); s.typed[ix].text.keys = false', 's.typed[ix].text.rest()'),
 ('5 what goes now is not saved first', 'brainstorm.blood', '    if going.len() > 0 { s.due = true }\n', ''),
 ('6 saves pile up', 'brainstorm.blood', 'if s.due && (s.keeping == 0 || going.len() > 0) {', 'if s.due {'),
 ('7a the question of the brainstorm that is open', 'given.blood', 'if r.page is .Some((name, page)) { if name == of { if page.question(id) is .Some(q) { t.to = q.words.clone() } } }', 't.to = s.question_words(id)'),
 ('7b an empty field keeps the old question', 'typed.blood', '    s.typed[ix].to = to\n', '    let _ = to\n'),
 ('8 the second click answers', 'brainstorm.blood', '    s.fresh = true\n', '    s.fresh = false\n'),
 ('8b an old clock ends the wait of a new question', 'brainstorm.blood', 'if turn == s.turns { s.fresh = false }', '{ let _ = turn; s.fresh = false }'),
 ('9a a beginning once more is another one', 'brainstorm.blood', 'at: mark.tried })', 'at: .None })'),
 ('9b a press once more is another one', 'brainstorm.blood', '.Some(m) => Mark { ready: ready.clone(), ..m.clone() }', '.Some(_) => Mark { seen, ready: ready.clone() }'),
 ('9c other words are the same press', 'typed.blood', 's.typed[ix].pressed = false; s.typed[ix].mark = .None;', 's.typed[ix].pressed = false;'),
 ('10 no save after a name', 'typed.blood', 's.strokes += 1; s.due = true; return } }', 's.strokes += 1; return } }'),
 ('11a no reason on the page', 'draw.blood', 'look.tell(mut v, "why", x.wrong, look.TEXT, look.soft())', 'let _ = x'),
 ('11b no name for who hears', 'list.blood', 'if x.title == "" { x.name.clone() }', 'if x.title == "" { "" }'),
 ('11c the list does not say it', 'list.blood', 'return "Cannot be read"', 'return ""'),
 ('12 any answer clears the folder', 'given.blood', 'if r.nr == s.looking { s.looking = 0; s.unread = look.Notice { trouble: r.wrong.clone(), note: "" } }', 's.unread = look.Notice { trouble: r.wrong.clone(), note: "" }\n    if r.nr == s.looking { s.looking = 0 }'),
 ('12b the folder is never told', 'given.blood', 's.unread = look.Notice { trouble: r.wrong.clone(), note: "" }', 's.unread = look.Notice {}'),
 ('13 the next question stands scrolled', 'brainstorm.blood', '    s.rolls.side = look.Roll {}\n', ''),
 ('14 the keys are lost after an answer', 'brainstorm.blood', '{ s.side = .At(id.clone()); cmds.focus(s.keys_beside()) }\n        // Its', '{ s.side = .At(id.clone()) }\n        // Its'),
 ('15 Esc forgets a change', 'brainstorm.blood', 't.of == s.opened && t.is_same()) { s.close_same() }', 't.of == s.opened && t.is_change()) { s.typed.retain(|t| !t.is_change()) }'),
 ('17 every answer draws', 'given.blood', '    if !(r.became is .Done) ||', '    if true || !(r.became is .Done) ||'),
 ('17b a new page is not drawn', 'given.blood', 'if !s.rows.contains(listed(name, page)) || name == s.opened && s.now != .Some(page.clone()) { return false }', 'if false && !s.rows.contains(listed(name, page)) { return false }'),
 ('18 typing alone never saves', 'brainstorm.blood', '        s.pace.typed(mut cmds, s.strokes, |stroke| .Keep { stroke })\n', ''),
 ('19 what is on its way is not in the file', 'typed.blood', 'if t.safe.trim() != "" { all.push(', 'if t.safe.trim() != "" && false { all.push('),
 ('20 paste does nothing', 'brainstorm.blood', 'if s.typed[ix].text.keys { s.means(ix);', 'if s.typed[ix].text.keys && false { s.means(ix);'),
 ('21 a mark is not let go', 'brainstorm.blood', 's.typed[ix].text.let_go()', 'let _ = ix'),
 ('22 a mark is not known', 'brainstorm.blood', 's.typed.any(|t| t.text.holds()) ||', 'false ||'),
 ('23 what it is about stays', 'brainstorm.blood', '{ s.typed[ix].to = "" }', '{ let _ = ix }'),
 ('24 a link does nothing', 'brainstorm.blood', '{ .Some(o) => .Some(.Page(move o)), .None => .None } }', '{ .Some(_) => .None, .None => .None } }'),
 ('25 numbers as wide as they are', 'questions.blood', 'v.row("no", ui.Box { w: .Fixed(wide) })', 'let _ = wide\n    v.row("no", ui.Box { w: .Hug })'),
 ('26 the first sentence is not shown', 'brainstorm.blood', 'if x.nr == s.begins && x.back is', 'if x.nr == s.begins && false && x.back is'),
 ('27 left over stands last', 'page.blood', '', ''),
 ('28 the side does not scroll', 'questions.blood', 's.rolls.side', 'look.Roll {}'),
 ('29 a hidden password is shown', 'left_over.blood', 'if hidden { t.safe.clone() } else { t.words() }', 't.words()'),
 ('30 a refused press keeps its old number', 'given.blood', 'if r.page is .Some(_) { .None } else { .Some(m.clone()) }', '.Some(m.clone())'),
 ('31 a press goes into the one that is open', 'brainstorm.blood', 's.hand(t.of.clone(), mark.seen, deed.clone(), .Some(t.clone()))', 's.hand(s.opened.clone(), mark.seen, deed.clone(), .Some(t.clone()))'),
 ('32 what the disk did not say is never settled', 'given.blood', '        settled = s.settle(name, page)\n', ''),
 ('32b it is settled as lost though it is there', 'given.blood', 'let there = x.deed is .Some(d) && did(page, x.seen, d, s.day) is .Nothing', 'let there = false'),
 ('32c it is settled as there though it is lost', 'given.blood', 'let there = x.deed is .Some(d) && did(page, x.seen, d, s.day) is .Nothing', 'let there = true'),
 ('32d words typed meanwhile keep the sent ones before them', 'given.blood', 'if there && text.starts_with(', 'if false && text.starts_with('),
 ('32e somebody who typed on loses it', 'given.blood', 's.typed[ix].mark is .Some(_)', 'true'),
 ('33 whoever writes is taken away', 'given.blood', 'let busy = s.writes_elsewhere(field)', 'let busy = false'),
 ('33b words bring the keys with them', 'typed.blood', 't.text.keys = false; s.typed.push(move t); return', 's.typed.push(move t); return'),
 ('34 the side is not worked out', 'brainstorm.blood', '            for x in waits { if number_in(x) > number_in(id) { return .Some(x.clone()) } }\n            .Some(if waits.len() > 0 { waits[0].clone() } else { "" })', '            for x in waits { if number_in(x) > number_in(id) { return .Some(x.clone()) } }\n            .Some("")'),
 ('34b an answer that waits for the vault is asked again', 'brainstorm.blood', 'if !s.typed.any(|t| t.pressed && t.of', 'if !s.typed.any(|t| false && t.pressed && t.of'),
 ('35 a narrow window takes the second click', 'brainstorm.blood', '"${wide} ${s.asked(false) ?? ""} ${s.question_words(wide)}"', '"${wide} ${s.question_words(wide)}"'),
 ('35b new words under a number take the second click', 'brainstorm.blood', '"${wide} ${s.asked(false) ?? ""} ${s.question_words(wide)}"', '"${wide} ${s.asked(false) ?? ""}"'),
 ('35c the first letter makes it a new question', 'brainstorm.blood', '; s.beside = s.in_sight() }', ' }'),
 ('35d the row waits for the disk', 'given.blood', '{ s.rows[ix] = listed(s.opened, r) }', '{ let _ = ix }'),
 ('36 two halves of a password are joined', 'brainstorm.blood', 'if left && right {', 'if left && right && false {'),
 ('36b the text that knows of it does not stay', 'typed.blood', '    t.text.now("${before}\\n${t.text.page.text}")\n', '    t.text = editor.State { field: true, ..editor.State.of("", "${before}\\n${t.text.page.text}") }\n'),
 ('37 the old reason stays', 'given.blood', '    s.said = look.Notice {}\n    s.hand(name', '    s.hand(name'),
 ('38 any beginning opens its page', 'given.blood', 'if s.opened == "" && s.begins == r.nr {', 'if s.opened == "" {'),
 ('39 the day is not known', 'given.blood', 'if did(r, x.seen, d, s.day) is .Done(next)', 'if did(r, x.seen, d, "") is .Done(next)'),
 ('40 the mark is not in the file', 'typed.blood', 'words: t.safe.clone(), mark: t.mark.clone() }', 'words: t.safe.clone() }'),
 ('41 a row stays unread', 'keeper.blood', ' && !seen.bad.contains(x.name))', ')'),
 ('42 a second password without an end does not say where it is', 'brainstorm.blood', '    let _ = s.waits_again(s.typed[ix].of.clone(), s.typed[ix].field.clone(), PASSWORD)\n', '    s.said.trouble = PASSWORD.clone()\n'),
 ('43 a reason from elsewhere does not say from where', 'given.blood', 'if of != s.opened {', 'if of != s.opened && false {'),
 ('43b it is settled, and the reason stays', 'given.blood', 's.said.trouble.ends_with(NOT_SURE)', 's.said.trouble == NOT_SURE'),
]
ONLY = ('7a', '19', '32b', '32c', '33', '42', '43', '43b')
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
    r = subprocess.run('blood test pkg/brainstorm -k "area:" -k "draw:" -k "given:" -k "typed:" -k "left over:" -k "keeper: one that could not be read" --timeout 120', shell=True, capture_output=True, text=True, encoding='utf8', errors='replace')
    o = r.stdout + r.stderr; n = re.search(r'picked=(\d+) executed=(\d+) passed=(\d+) failed=(\d+) skipped=\d+ refused=(\d+)', o)
    return o, n.groups() if n else None, re.findall(r'assert failed in brainstorm:(.*?) \(pkg/brainstorm/(\w+\.blood:\d+)\)', o)
o, n, _ = tests(); print('RIGHT CODE', n, flush=True)
for i, m in enumerate(M):
    if i % parts != part or ONLY and m[0].split()[0] not in ONLY: continue
    p, old, new = put(m); p.write_text(new, encoding='utf8', newline='\n'); o, n, f = tests(); p.write_text(old, encoding='utf8', newline='\n')
    seen = 'SEEN' if n and int(n[3]) > 0 and n[4] == '0' else 'NOT COMPILED' if not n or n[4] != '0' else 'NOT SEEN'
    print(f'MISTAKE {m[0]}: {seen} {n}', '; '.join(f'{a[:70]} [{b}]' for a, b in f), flush=True)
    if seen == 'NOT COMPILED': print('   ', '\n    '.join(re.findall(r'rejected.*|unsupported.*', o)[:2])[:500], flush=True)
