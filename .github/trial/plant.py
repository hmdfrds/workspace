"""Does a test see each deliberate mistake (#1235)? plant.py ROOT [SHARE OF]: the right code first, then one mistake at a time, each file put back. The last number says how many stayed unseen."""
import subprocess
import sys
from pathlib import Path

root = Path(sys.argv[1])
P, H, W = "pkg/history/plan.blood", "pkg/history/history.blood", "app/work.blood"
A, C, N, R = "pkg/files/acts.blood", "pkg/files/create.blood", "pkg/files/changed.blood", "pkg/files/replace.blood"
M = "pkg/secrets/moving.blood"
ALL = [
    ("a confirmed write is joined to the typing before it", P, " || d.stage == .Alone { break }", " { break }"),
    ("an unanswered write is joined to the typing before it", P, " || d.stage == .Unconfirmed || ", " || "),
    ("what ended goes on", P, "all[ix].stage != .More || ", ""),
    ("every unknown writer in a new store was before", P, "if first && known is .None { .Before }", "if first { .Before }"),
    ("nobody was before", P, "if first && known is .None { .Before }", "if false && first && known is .None { .Before }"),
    ("who took a page away in a new store was before", P, 'whose(marks, path, was, "", .Other)', 'whose(marks, path, was, "", if first { .Before } else { .Other })'),
    ("a write that never came counts", P, "    if all[ix].now != now { all[ix].now = all[ix].was.clone() }\n", ""),
    ("a write that came does not count", P, "if all[ix].now != now { all", "if all[ix].now == now { all"),
    ("a decided write stays open", P, "    all[ix].stage = .Alone\n", ""),
    ("the next writer does not decide", P, "{ decide(mut all, ix, d.was); break }", "{ break }"),
    ("a page written during the reading is decided", P, " || own.contains(all[ix].path) { continue }", " { continue }"),
    ("an open write counts at once", P, "if d.stage == .Unconfirmed { was.clone() }", "if false { was.clone() }"),
    ("what git refuses comes back open for more", H, "                if s.ended { end_all(mut s.done) }\n", ""),
    ("git is not told that a change ended", H, "{ s.ended = true; end_all(mut s.done) }", "{ end_all(mut s.done) }"),
    ("an end counts for ever", H, "    s.ended = false\n", ""),
    ("an end takes the border of a confirmed write", H, "if all[ix].stage == .More { all", "if all[ix].stage != .Unconfirmed { all"),
    ("an end ends nothing that waits", H, "s.ended = true; end_all(mut s.done) }", "s.ended = true }"),
    ("an open write gets a mark", H, "if !uncertain {", "if true {"),
    ("an open write is forgotten after a look", H, "[d.clone() for d in done if d.stage == .Unconfirmed]", "[]"),
    ("a reading decides what was written during it", H, "observed(mut done, read.disk, own)", "observed(mut done, read.disk, [])"),
    ("the writer forgets what it could not see", A, "    u.keep(a.clone())\n", ""),
    ("a failed look ends the question", A, "catch { std.sys.IoError { .. } => return .None }\n    if found == a.was", "catch { std.sys.IoError { .. } => { u.told(a.path); return .None } }\n    if found == a.was"),
    ("a name that was never offered counts", C, "if step == .Before { return .Unknown }", "if step == .Before { u.keep(Act { path: path.clone(), now: .Some(bytes.clone()), ai }); return .Unknown }"),
    ("a new page without an answer is forgotten", C, "            u.keep(Act { path: path.clone(), now: .Some(move bytes), ai })\n", ""),
    ("a taken name is unknown", C, "            if e.kind is .Exists { return .Taken }\n", ""),
    ("a name without its flush is unknown", C, "if flushed { .Saved } else { .NotFlushed }", "if flushed { .Saved } else { .Unknown }"),
    ("a page with the same stamp is not read again", N, "k == stamp && !pending", "k == stamp"),
    ("a page that is gone stays open", N, "    if u.acts.len() > 0 {\n", "    if false {\n"),
    ("the writer loses its name", R, "now: .Some(next), ai }", "now: .Some(next) }"),
    ("an unconfirmed note is called unwritten", M, "else if done == files.Replaced.Unknown {", "else if false {"),
    ("a note that cannot be read leaves the list", M, "catch { std.sys.IoError { .. } => return }", "catch { std.sys.IoError { .. } => .None }"),
    ("the keeper of the tasks asks with nobody's question", "pkg/tasks/disk.blood", 'k.unsure.changed("${k.folder}/Tasks", k.stamps, now, mut k.acts)', 'files.changed("${k.folder}/Tasks", k.stamps, now)'),
    ("the answer of a task leaves the question behind", "pkg/tasks/keeper.blood", "    r.unsure = std.mem.replace(mut k.unsure, files.Unsure {})\n", ""),
    ("the window does not hear the question of a task", W, ".Tasks(.Done(r)) => s.doubt = r.unsure.clone()", ".Tasks(.Done(_)) => {}"),
    ("the window does not hear the question of a note", W, ".Secrets(.Moved(m)) => s.doubt = m.unsure.clone()", ".Secrets(.Moved(_)) => {}"),
    ("the answers are not kept apart", W, "    s.collect_writes()\n    match msg {", "    match msg {"),
    ("history never hears the question", W, "    if batch.unsure.acts.len() > 0 { s.history.doubt(batch.unsure, now) }\n", ""),
    ("the answers lose their order at Close", "app/leaving.blood", "        s.before_receipt(msg)\n", ""),
    ("the answers lose their order in the window", "app/window.blood", "    s.before_receipt(msg)\n", ""),
]
for name, file, was, _ in ALL:
    n = (root / file).read_text(encoding="utf-8").count(was)
    assert n == 1, (name, n)
print(len(ALL), "mistakes", flush=True)
if len(sys.argv) < 3:
    sys.exit()


def tested(file):
    """A mistake in files is for everybody who stands on it."""
    if file.startswith("app/"):
        return [["app", "-k", "#1235"]]
    own = [["/".join(file.split("/")[:2])]]
    return own + [["pkg/tasks", "-k", "#1235"], ["pkg/secrets", "-k", "#1235"], ["app", "-k", "#1235"]] if "history" not in file else own + [["app", "-k", "#1235"]]


def run(what):
    r = subprocess.run(["blood", "test", *what, "--timeout", "300"], cwd=root, capture_output=True, text=True, encoding="utf-8", errors="replace")
    lines = (r.stdout + r.stderr).splitlines()
    return r.returncode, [x[:300] for x in lines if "assert failed" in x or "listed=" in x or "rejected" in x or x.startswith("error")][:4], r.stdout


mine = ALL[int(sys.argv[2])::int(sys.argv[3])]
for what in sorted({tuple(w) for m in mine for w in tested(m[1])}):
    code, said, out = run(what)
    print("right", what, code, said, flush=True)
    if code:
        sys.exit(out[-3000:])
unseen = 0
for name, file, was, now in mine:
    path = root / file
    raw = path.read_bytes()
    try:
        path.write_bytes(raw.decode("utf-8").replace(was, now).encode("utf-8"))
        for what in tested(file):
            code, said, _ = run(what)
            if code:
                break
        # Code that does not compile proves nothing about a test.
        seen = bool(code) and any("failed=" in x and "failed=0" not in x for x in said)
        unseen += not seen
        print("SEEN" if seen else "NOT SEEN", "|", name, "|", what, said, flush=True)
    finally:
        path.write_bytes(raw)
sys.exit(1 if unseen else 0)
