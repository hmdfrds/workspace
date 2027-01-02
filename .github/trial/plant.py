import sys,subprocess
from pathlib import Path
root=Path(sys.argv[1])
K,D,G,M_,C,A,H,F='pkg/map/marks.blood','pkg/map/draw.blood','pkg/map/ground.blood','pkg/map/map.blood','pkg/changes/guest.blood','pkg/changes/answers.blood','pkg/changes/changes.blood','pkg/vcs/files.blood'
W,E='app/window.blood','app/edits.blood'
M=[
 ('1 the line does not wait for Changes',K,'    if c.busy() { return (1, []) }\n',''),
 ('1 a round for another page is waited for',C,'.Git { pictures: some, stories: all } => (some || !pictures) && (all || !stories)','.Git { .. } => true'),
 ('1 stories for a page that wants pictures are enough',C,'(some || !pictures) && (all || !stories)','(all || !stories)'),
 ('1 pictures for the map are enough',C,'(some || !pictures) && (all || !stories)','(some || !pictures)'),
 ('1 pictures that were thrown away count as new',A,'if s.waiting == 0 && s.asking is .Git { pictures: true, .. } { s.pictured_at','if s.asking is .Git { pictures: true, .. } { s.pictured_at'),
 ('2 old files count while they are asked for',K,'        if s.owed.contains(p.path) { out += 1 }\n',''),
 ('3 a project that has not come is no gap',K,'let .Some(ix) = s.grounds.find_index(|g| g.project.store == p.store) else { out += 1; continue }','let .Some(ix) = s.grounds.find_index(|g| g.project.store == p.store) else { continue }'),
 ('4 a history that failed is silent',K,'        if c.stories[at].wrong != "" { reading.add(mut gaps, reading.failed(p.name, c.stories[at].wrong)) }\n',''),
 ('5 what has no answer is not lost',G,'lost: [sha.clone() for sha in shas if !files.any(|f| f.0 == sha)], files','lost: if own.lacks() { shas.clone() } else { [] }, files'),
 ('5 a lost commit is no gap',K,'.Some(.Refused) => reading.add(mut gaps, reading.failed("some changes of ${g.project.name}", "git could not read them"))','.Some(.Refused) => {}'),
 ('5 a silence is no gap',K,'.Some(.Silent) => reading.add(mut gaps, reading.failed("some changes of ${g.project.name}", repo.NO_ANSWER))','.Some(.Silent) => {}'),
 ('5 a silence is called a refusal',G,'files, silent: own.lacks() }','files }'),
 ('5 a silent git is never asked again',M_,'.Some(.Silent) => if s.hushed.lookup(path) is .Some(h) { h.looks == 0 } else { true }','.Some(.Silent) => false'),
 ('5 a silent git is asked in each look',M_,'looks: 1 << std.num.min(was.times, LONGEST)','looks: 1'),
 ('5 the wait grows for ever',M_,'std.num.min(was.times, LONGEST)','was.times'),
 ('5 the wait never ends',M_,'Hush { looks: h.looks - 1, ..h }','h'),
 ('5 an answer does not end the silence',M_,'if !silent { let _ = s.hushed.remove(path) } else if','if !silent {} else if'),
 ('5 what was refused waits for the map to be opened',M_,'.Some(.Refused) => again','.Some(.Refused) => false'),
 ('5 what was refused is asked in each look where nobody listens',M_,'s.ask_newest(x, x.asked != "")','s.ask_newest(x, true)'),
 ('5 an old change shown alone is not asked again',M_,'        for o in s.only.clone() { if o.path == x.path { s.ask_only(o, x.asked != "") } }\n',''),
 ('5 whoever opens the map does not ask again',M_,'    s.asked = once(s.asked)\n',''),
 ('5 whoever opens the map waits with a silent git',M_,'    s.hushed = std.Map.new<str, Hush>()\n',''),
 ('5 what another clone told is lost again',M_,'if !s.touched.contains(sha) { s.asked.insert(sha.clone(), if silent','if true { s.asked.insert(sha.clone(), if silent'),
 ('7 a history that came meanwhile is told to nobody',M_,'so that no list of projects comes either (#1127).\n    s.touch(c)\n','so that no list of projects comes either (#1127).\n'),
 ('12 a history counts for its own project only',K,'if moved || of == store {','let _ = moved; if of == store {'),
 ('13 a worktree goes to the map by its own name',H,'path: s.project_at(p.path)','path: p.path.clone()'),
 ('13 a change without a project is nothing',K,'if s.only.any(|o| !all.any(|p| p.path == o.path)) {','if false && all.len() > 0 {'),
 ('5 a commit that is out is nothing',K,'.Some(.Once) => out += 1','.Some(.Once) => {}'),
 ('5 marks of a project say nothing of what is out',K,'        out += s.grounds[ix].out\n',''),
 ('6 a commit that was never asked for is silent',K,'.None => unasked.push(sha.clone())','.None => {}'),
 ('6 a cut clone is a long history',K,'if ends.contains(sha) {','if false {'),
 ('6 the 5,000 of Changes are silent',K,'        if c.stories[at].more { reading.add(mut gaps, oldest(p)) }\n',''),
 ('7 a history of another page is never asked about',M_,'    s.touch(c)\n    if s.guest { return }','    if s.guest { return }'),
 ('7 the newest are counted among those that are new',M_,'for e in x.entries[0..std.num.min(x.entries.len(), COMMITS)] if','for e in x.entries if'),
 ('8 a visit asks once more for what is on its way',M_,'asked: s.asked.clone(), page','asked: std.Map.new<str, Asked>(), page'),
 ('8 a visit to all projects says nothing of a damaged one',K,'(!s.guest || s.all)','(!s.guest || s.sought.len() > 0)'),
 ('8 a visit without a project has read all',K,'    if s.guest && s.grounds.len() == 0 { return (1, []) }\n',''),
 ('9 a damaged project is silent',K,'{ for g in repo.unread_of(c.facts.found) { reading.add(mut gaps, g) } }','{}'),
 ('9 one change alone asks of the others too',K,'if s.only.len() == 0 && (!s.guest || s.all) { for g','if true { for g'),
 ('10 what git refused is not asked once more',F,'if moves == "-M" { moves = "-M100%" } else {','if false { moves = "" } else {'),
 ('10 git opens all commits first',F,'["diff-tree", "--root", "-r", "--always"]','["log", "--no-walk=unsorted", "--ignore-missing"]'),
 ('10 a damaged index takes all of them',F,', own: ["GIT_INDEX_FILE="]',''),
 ('10 a short name hides the next commit',F,'if !p.contains("\\t") && p.contains(','if false && p.contains('),
 ('10 the list counts by another rule than the lines',F,'["log", "--no-walk=unsorted", "--ignore-missing"]','["diff-tree", "--root", "-r", "--always"]'),
 ('10 a commit without files is not told',F,'"-r", "--always"]','"-r"]'),
 ('10 the first commit has no files',F,'"--root", "-r",','"-r",'),
 ('10 folders are told and not files',F,'"--root", "-r",','"--root",'),
 ('10 git is asked for the exact moves only',F,'(0u64, 0u64, "-M")','(0u64, 0u64, "-M100%")'),
 ('10 what git told before it stopped does not count',F,'        for f in some { all.push(f.clone()) }\n        if r.status is .Code(0) { break }','        if r.status is .Code(0) { for f in some { all.push(f.clone()) }; break }'),
 ('10 git does not go on behind it',F,'{ from += 1; stops += 1 }','{ break }'),
 ('10 nobody stops asking',F,'stops < STOPS','stops < STOPS * 9'),
 ('10 the one that stopped it is taken for the next one',F,'from += 1 }; from += 1 }','from += 1 } }'),
 ('11 what is not committed is silent',K,'        if g.unknown is .Some(x) { gaps.push(x.clone()) }\n',''),
 ('11 a project that is known forgets what is unknown',M_,'            s.grounds[ix].unknown = ground.unknown.clone()\n',''),
 ('the mouse says a bare number while it reads',D,'} else if t.out > 0 { ", ${repo.thousands(t.n)} changed so far" }','}'),
 ('the mouse says a bare number beside a gap',D,'${if t.gaps.len() > 0 { "at least " } else { "" }}',''),
 ('an answer is for the first project only',M_,'for n in 0..s.grounds.len() { if s.has_one(','for n in 0..1 { if s.has_one('),
 ('a new history is not counted',M_,'    s.mark_moved(c, store)\n}','}'),
 ('a project that was read anew is not counted',M_,'    if new is .Some(store) && s.grounds.find_index(|g| g.project.store == store) is .Some(n) { s.mark_one(c, n) }\n','    let _ = new\n'),
 ('one change alone waits for the history',K,'        if s.only.len() > 0 { continue }\n',''),
 ('one change alone is about all projects',K,'    if s.only.len() > 0 { return s.only.any(|o| o.path == p.path) }\n',''),
 ('14 the last answer never stays',K,'if t.out > 0 && s.held is','if false && s.held is'),
 ('14 the last answer stays until the new one',M_,'        .Late => s.held = .None\n','        .Late => {}\n'),
 ('14 nobody ends the second',K,'    if s.held is .Some(_) { cmds.after(CALM, .Late) }\n','    let _ = cmds\n'),
 ('14 whoever opens the map gets the old answer',M_,'    s.wants_new()\n    // A history that came','    // A history that came'),
 ('14 an answer that was not whole stays',K,'s.held = if t.out > 0 {','s.held = if false {'),
 ('14 every question gets the old answer',K,' && h.about == s.about(c, spot) {',' {'),
 ('14 another box gets the old answer',K,'"${place}\\n${c.person}','"${if false { place } else { "" }}\\n${c.person}'),
 ('14 another time or person gets the old answer',K,'\\n${c.person}\\n${c.since()}\\n','\\n\\n'),
 ('14 an older answer comes back in another look',K,'c.turn == h.turn + 1 && ',''),
 ('14 a project of the same name gets the old answer',K,'"${s.grounds[x.ground].project.store}\\n${s.address(x)}"','s.address(x)'),
 ('14 whoever comes back to the window gets the old answer','app/work.blood','    s.map.wants_new()\n',''),
 ('14 one change alone gets the old answer',K,'for o in s.only], "\\n")}','for o in s.only[0..0]], "\\n")}'),
 ('14 the old answer loses its reasons',K,'n: h.n, gaps: h.gaps.clone() }','n: h.n, gaps: [] }'),
 ('14 the clock does not tell the map',W,'            if s.place == Place.Map {\n                let own','            if false {\n                let own'),
 ('14 the end of the second counts as an act',E,'m is .Drawn || m is .Late || m is .Beside || m is .Over','m is .Drawn || m is .Beside || m is .Over'),
]
for n,f,a,b in M: assert (root/f).read_text(encoding='utf-8').count(a)==1,(n,(root/f).read_text(encoding='utf-8').count(a))
print(len(M))
if len(sys.argv)>2:
  # The right code first: a red for another reason would look like a catch.
  for pkg in ['pkg/map','pkg/changes','pkg/vcs'] + (['app'] if any(x[1].startswith('app/') for x in M[int(sys.argv[2]):int(sys.argv[3])]) else []):
    r=subprocess.run(['blood','test',pkg,'-k','#1127','--timeout','300'],cwd=root,capture_output=True,text=True,encoding='utf-8',errors='replace')
    print('## right code |',pkg,'| exit',r.returncode,[l for l in r.stdout.splitlines() if 'listed=' in l],flush=True)
    if r.returncode: print(r.stdout[-1500:]); sys.exit(1)
  for n,f,a,b in M[int(sys.argv[2]):int(sys.argv[3])]:
    p=root/f; raw=p.read_bytes()
    try:
        p.write_bytes(raw.decode('utf-8').replace(a,b).encode('utf-8'))
        for pkg in (['pkg/changes','pkg/map'] if f.startswith('pkg/changes') else ['pkg/vcs','pkg/map'] if f.startswith('pkg/vcs') else ['app'] if f.startswith('app/') else ['pkg/map']):
            r=subprocess.run(['blood','test',pkg,'-k','#1127','--timeout','300'],cwd=root,capture_output=True,text=True,encoding='utf-8',errors='replace')
            print('##',n,'|',pkg,'| exit',r.returncode); print('\n'.join([l[:330] for l in (r.stdout+r.stderr).splitlines() if 'assert failed' in l or 'listed=' in l or 'refused' in l or 'error' in l][:4]),flush=True)
            if r.returncode: break
    finally: p.write_bytes(raw)
