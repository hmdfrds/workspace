"""For the trial branch only, never merged: puts each mistake into the page alone and says which tests fail (#1083). python mistakes.py check | run PART PARTS"""
import pathlib, re, subprocess, sys
P = pathlib.Path('pkg/brainstorm')
M = [
 ('1 a password goes by its words alone', 'typed.blood', 'found.all.len() > 0 || found.unfinished is .Some(_) || t.text.halfway() || markdown.needs_name(t.text.page.text)\n', 'markdown.needs_name(t.text.page.text)\n'),
 ('2 a refusal is not drawn', 'draw.blood', 's.report().strip(mut v, "said", room.w - 2.0 * look.BETWEEN)', 'let _ = s.report()'),
 ('3 left over words are not shown', 'left_over.blood', 'if gone { all.push(ix) }', 'if gone && false { all.push(ix) }'),
 ('4 the field before keeps the keys', 'typed.blood', 's.typed[ix].text.rest(); s.typed[ix].text.keys = false', 's.typed[ix].text.rest()'),
 ('5 pressed words are not brought up to date', 'brainstorm.blood', '    s.typed[ix].keep_safe()\n    let t = s.typed.remove', '    let t = s.typed.remove'),
 ('6 saves pile up', 'brainstorm.blood', 'if s.due && s.keeping == 0 {', 'if s.due {'),
 ('7a the question of the brainstorm that is open', 'given.blood', 'if r.page is .Some((name, page)) { if name == t.of { if page.question(id) is .Some(q) { t.to = q.words.clone() } } }', 't.to = s.question_words(id)'),
 ('7b an empty field keeps the old question', 'typed.blood', '    s.typed[ix].to = to\n', '    let _ = to\n'),
 ('8 the second click answers', 'brainstorm.blood', '    s.fresh = true\n', '    s.fresh = false\n'),
 ('8b an old clock ends the wait of a new question', 'brainstorm.blood', 'if turn == s.turns { s.fresh = false }', '{ let _ = turn; s.fresh = false }'),
 ('9a a beginning once more is another one', 'brainstorm.blood', '.Some(x) => .Some(x.at), .None => .None', '.Some(_) => .None, .None => .None'),
 ('9b a press once more is another one', 'given.blood', 'match tried { .Some(x) => x.seen, .None => r.rev }', 'match tried { .Some(_) => r.rev, .None => r.rev }'),
 ('9c other words are the same press', 'typed.blood', 's.typed[ix].pressed = .None; s.typed[ix].tried = .None;', 's.typed[ix].pressed = .None;'),
 ('10 no save after a name', 'typed.blood', 's.strokes += 1; s.due = true; return } }', 's.strokes += 1; return } }'),
 ('11a no reason on the page', 'draw.blood', 'look.tell(mut v, "why", x.wrong, look.TEXT, look.soft())', 'let _ = x'),
 ('11b no name for who hears', 'list.blood', 'if x.title == "" { x.name.clone() }', 'if x.title == "" { "" }'),
 ('11c the list does not say it', 'list.blood', 'return "Cannot be read"', 'return ""'),
 ('12 any answer clears the folder', 'given.blood', 'if r.nr == s.looking { s.looking = 0; s.unread = look.Notice { trouble: r.wrong.clone(), note: "" } }', 's.unread = look.Notice { trouble: r.wrong.clone(), note: "" }\n    if r.nr == s.looking { s.looking = 0 }'),
 ('12b the folder is never told', 'given.blood', 's.unread = look.Notice { trouble: r.wrong.clone(), note: "" }', 's.unread = look.Notice {}'),
 ('13 the next question stands scrolled', 'brainstorm.blood', '    s.rolls.side = look.Roll {}\n', ''),
 ('14 the keys are lost after an answer', 'brainstorm.blood', '{ s.next_question(id); cmds.focus(s.keys_beside()) }\n}', '{ s.next_question(id) }\n}'),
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
 ('26 the first sentence is not shown', 'brainstorm.blood', '    if !s.begins { return .None }\n', '    if true { return .None }\n'),
 ('27 left over stands last', 'page.blood', '', ''),
 ('28 the side does not scroll', 'questions.blood', 's.rolls.side', 'look.Roll {}'),
 ('29 a hidden password is shown', 'left_over.blood', 'if hidden { t.safe.clone() } else { t.words() }', 't.words()'),
 ('30 a refused press keeps its old number', 'given.blood', 'if r.page is .Some(_) { t.tried = .None }', ''),
]
ONLY = ('9c', '17b', '25', '30')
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
    r = subprocess.run('blood test pkg/brainstorm -k "area:" -k "draw:" -k "given:" -k "typed:" -k "left over:" --timeout 120', shell=True, capture_output=True, text=True, encoding='utf8', errors='replace')
    o = r.stdout + r.stderr; n = re.search(r'picked=(\d+) executed=(\d+) passed=(\d+) failed=(\d+) skipped=\d+ refused=(\d+)', o)
    return o, n.groups() if n else None, re.findall(r'assert failed in brainstorm:(.*?) \(pkg/brainstorm/(\w+\.blood:\d+)\)', o)
o, n, _ = tests(); print('RIGHT CODE', n, flush=True)
for i, m in enumerate(M):
    if i % parts != part or m[0].split()[0] not in ONLY: continue
    p, old, new = put(m); p.write_text(new, encoding='utf8', newline='\n'); o, n, f = tests(); p.write_text(old, encoding='utf8', newline='\n')
    seen = 'SEEN' if n and int(n[3]) > 0 and n[4] == '0' else 'NOT COMPILED' if not n or n[4] != '0' else 'NOT SEEN'
    print(f'MISTAKE {m[0]}: {seen} {n}', '; '.join(f'{a[:70]} [{b}]' for a, b in f), flush=True)
    if seen == 'NOT COMPILED': print('   ', '\n    '.join(re.findall(r'rejected.*|unsupported.*', o)[:2])[:500], flush=True)
