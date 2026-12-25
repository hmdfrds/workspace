"""Question 2: how often is a proof taken on main another one in a release branch?
Part A: settings (every key of the .cfg files on main). Part B: rule lines, one by lot for each file (guard with throw/return, constant, route
guard, permission). Part C: 40 pages of 5 rule lines, each page from one folder. Part D: proofs chosen by hand (chosen.txt).
A proof is looked for in the same file, or where git says the file was renamed, then in that file only."""
import collections, os, random, re, subprocess, sys
base = sys.argv[1]; here = os.path.dirname(os.path.abspath(__file__))
os.environ["GIT_NO_LAZY_FETCH"] = "1"
RELEASES = ["dspace-10_x", "dspace-9_x", "dspace-8_x"]
class Repo:
    def __init__(s, name):
        s.name, s.path, s.cache, s.moved = name, f"{base}/{name}.git", {}, {}
        s.files = {b: set(s.git("ls-tree", "-r", "--name-only", b).decode().split("\n")) for b in ["main"] + RELEASES}
        for b in RELEASES:
            rows = s.git("diff", "-M", "--diff-filter=R", "--name-status", "main", b).decode().split("\n")
            s.moved[b] = {r.split("\t")[1]: r.split("\t")[2] for r in rows if r.count("\t") == 2}
    def git(s, *a, inp=None): return subprocess.run(["git", "-C", s.path, *a], input=inp, capture_output=True, check=True).stdout
    def load(s, names):
        names = [n for n in dict.fromkeys(names) if n not in s.cache]
        if not names: return
        out, i = s.git("cat-file", "--batch", inp="\n".join(names).encode() + b"\n"), 0
        for n in names:
            e = out.index(b"\n", i); head = out[i:e].split()
            if head[-1] == b"missing": s.cache[n] = None; i = e + 1; continue
            k = int(head[2]); s.cache[n] = out[e+1:e+1+k].decode("utf8", "replace").replace("\r\n", "\n"); i = e + 2 + k
    def text(s, b, f): return s.cache.get(f"{b}:{s.moved[b].get(f, f) if b != 'main' else f}")
    def need(s, fs): s.load([f"{b}:{s.moved[b].get(f, f) if b != 'main' else f}" for f in fs for b in ["main"] + RELEASES])
squeeze = lambda t: re.sub(r"\s+", "", t)
def fate(repo, b, f, block):
    t = repo.text(b, f)
    if t is None: return "file gone"
    lines = [l.strip() for l in t.split("\n")]; want = [l.strip() for l in block]
    if any(lines[i:i+len(want)] == want for i in range(len(lines))): return "same"
    return "same but for spaces" if squeeze("".join(block)) in squeeze(t) else "other words"
def show(title, rows):
    print(f"\n## {title}: {len(rows)}")
    for b in RELEASES:
        c = collections.Counter(r[b] for r in rows); n = len(rows)
        print(f"  {b:12}", ", ".join(f"{k} {v} ({100*v/n:.1f}%)" for k, v in c.most_common()))
    print("   not the same in at least one:", sum(any(not r[b].startswith("same") for b in RELEASES) for r in rows))
RULE = {".java": re.compile(r"^\s*(if \(.*\{$|.*static final (?!.*Logger).*=.*|@PreAuthorize.*|.*[Cc]onfigurationService\.get\w*Property\(.*)"),
        ".ts": re.compile(r"^\s*(if \(.*\{$|(export )?const [A-Z_]{4,}.*=.*|canActivate.*|path: .*|.*Validators\.\w+.*)")}
def rules(f, t):
    lines, pat, out = t.split("\n"), RULE[f[f.rindex("."):]], []
    for i, l in enumerate(lines):
        if not pat.match(l): continue
        if l.strip().startswith("if"):
            nxt = lines[i+1].strip() if i + 1 < len(lines) else ""
            if not re.match(r"(throw|return)\b", nxt): continue
            block = lines[i:i+2]
        else: block = [l]
        if len(squeeze(block[0])) > 14: out.append(block)
    return out
rng = random.Random(7)
for name in ["DSpace", "dspace-angular"]:
    r = Repo(name); print("\n=====", name)
    if name == "DSpace":
        cfg = [f for f in r.files["main"] if f.startswith("dspace/config/") and f.endswith(".cfg")]; r.need(cfg)
        pairs = lambda t: {m[1]: m[2].strip() for m in re.finditer(r"^([\w.\-]+)[ \t]*=[ \t]*(.*)$", t or "", re.M)}
        rows = []; diffs = collections.defaultdict(list)
        for f in cfg:
            now = pairs(r.text("main", f)); then = {b: pairs(r.text(b, f)) for b in RELEASES}
            for k, v in now.items():
                row = {b: "same" if then[b].get(k) == v else "no such key" if k not in then[b] else "other value" for b in RELEASES}; rows.append(row)
                for b in RELEASES:
                    if row[b] == "other value": diffs[b].append((k, then[b][k][:50], v[:50]))
        show("A settings", rows)
        for b in RELEASES: print("   ", b, diffs[b][:14])
    ext = ".java" if name == "DSpace" else ".ts"
    pool = sorted(f for f in r.files["main"] if f.endswith(ext) and "/src/test" not in f and "test" not in f.lower() and ".spec." not in f and "mock" not in f.lower() and "stub" not in f.lower())
    r.need(pool)
    found = {f: rules(f, r.text("main", f)) for f in pool}; found = {f: v for f, v in found.items() if v}
    one = [(f, rng.choice(v)) for f, v in found.items()]
    rows = [{b: fate(r, b, f, bl) for b in RELEASES} | {"f": f, "bl": bl} for f, bl in one]
    show("B rule lines, one for each file", rows)
    odd = [(w, b) for w in rows for b in RELEASES[1:2] if w[b] == "other words"]
    with open(f"{here}/odd-{name}.txt", "w", encoding="utf8") as o:
        for w, b in rng.sample(odd, min(30, len(odd))):
            print("###", b, w["f"], "\nMAIN   ", " / ".join(x.strip() for x in w["bl"]), file=o)
            word = max(re.findall(r"\w+", w["bl"][0]), key=len)
            print("RELEASE", " | ".join(x.strip() for x in r.text(b, w["f"]).split("\n") if word in x)[:330] or "(word gone: " + word + ")", file=o)
    folders = collections.defaultdict(list)
    for f, v in found.items(): folders[os.path.dirname(f)] += [(f, bl) for bl in v]
    big = [d for d, v in sorted(folders.items()) if len(v) >= 5 and len({f for f, _ in v}) >= 3]
    print("\n## C pages of 5 proofs from one folder; folders to choose from:", len(big))
    size = min(40, len(big)); marks = {b: [] for b in RELEASES}; anyp = []
    for _ in range(25):
        for d in rng.sample(big, size):
            p = rng.sample(folders[d], 5)
            c = {b: sum(not fate(r, b, f, bl).startswith("same") for f, bl in p) for b in RELEASES}
            for b in RELEASES: marks[b].append(c[b])
            anyp.append(any(c.values()))
    for b in RELEASES: print(f"  {b:12} of {size} pages {size*sum(m > 0 for m in marks[b])/len(anyp):.1f} have a differing proof; {size*sum(marks[b])/len(anyp):.1f} proofs of {5*size}")
    print(f"  at least one release: {size*sum(anyp)/len(anyp):.1f} of {size}")
    lst = [l.rstrip("\n").split("\t") for l in open(f"{here}/chosen.txt", encoding="utf8") if l.startswith(name + "\t")] if os.path.exists(f"{here}/chosen.txt") else []
    rows = []
    for _, f, start, n, what in lst:
        r.need([f]); t = (r.text("main", f) or "").split("\n"); at = [i for i, l in enumerate(t) if start in l]
        if not at: print("NOT FOUND", f, start); continue
        rows.append({b: fate(r, b, f, t[at[0]:at[0]+int(n)]) for b in RELEASES} | {"what": what})
    if rows:
        show("D chosen by hand", rows)
        for w in rows:
            if any(not w[b].startswith("same") for b in RELEASES): print("   -", w["what"], "|", *[w[b] + ";" for b in RELEASES])
