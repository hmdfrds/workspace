"""Holds the two proposals for question 1 against each other. Reads git only.
1. the 94 quotes of the first proposal, compared the way of the second. 2. how many quotes hold both kinds of quote signs; how long the raw links are.
3. the hole in "stands once in the file, or inside that member": rights whose method changed while the old words still stand once, on another method."""
import re, subprocess, sys, collections
sys.path.insert(0, sys.argv[1]); import look
T = "C:/Users/Firda/src/thingsboard-master-history"; O = "78beec0d75bfacfcd90100f49b8683314404b8d3"; B = "31936b09d2~1"
def git(*a, inp=None): return subprocess.run(["git", "-C", T, *a], input=inp, capture_output=True).stdout
def many(specs):
    out = git("cat-file", "--batch", inp="\n".join(specs).encode() + b"\n"); at, res = 0, []
    for s in specs:
        e = out.index(b"\n", at); h = out[at:e].split()
        if h[-1] == b"missing": res.append(None); at = e + 1; continue
        n = int(h[-1]); res.append(out[e + 1:e + 1 + n].decode("utf8", "replace")); at = e + 2 + n
    return res
sq = look.flat
rows = {int(p[0]): (p[1], int(p[2]), p[3].strip()) for p in (l.split("|", 3) for l in open("../q1-ships/tb.txt", encoding="utf8")) if len(p) == 4}
picks = [int(x) for x in open("../q1-ships/tb.pick").read().split(",")]
P = [(n, *rows[n]) for n in picks]
old, mid, new = (many([f"{c}:{f}" for _, f, _, _ in P]) for c in (O, B, "HEAD"))
for name, now in (("before the big commit", mid), ("today", new)):
    c = collections.Counter(); extra = []
    for (n, f, no, t), a, b in zip(P, old, now):
        k = look.still(a, b, t)
        if k is None: c["quote not found"] += 1; continue
        c["n"] += 1
        for x, v in k.items(): c[x] += not v
        if k["piece"] and not k["both"]: extra.append((n, t[:80]))
    print(name, dict(c)); print("   only the second way speaks:", extra)
both = sum('"' in t and "'" in t for _, _, _, t in P); print("quotes with both signs", both, "with a \" ", sum('"' in t for _, _, _, t in P), "of", len(P))
L = [len(f"](../Map/{f.split('/')[-1] and 'thingsboard/' + f} \"{t}\")") for _, f, _, t in P]; print("signs that a link adds to the sentence when its text is open: middle", sorted(L)[len(L)//2], "longest", max(L))
files = [f for f in git("ls-tree", "-r", "--name-only", O).decode().split("\n") if f.endswith("Controller.java")]
def rights(t):
    out = collections.defaultdict(list)
    for m in re.finditer(r"(@PreAuthorize\(\"[^\n]*\"\))(.*?)\n    public [^\n(]*?(\w+)\s*\(", t, re.S):
        if "@PreAuthorize" not in m[2]: out[m[3]].append(sq(m[1]))
    return out
c = collections.Counter(); ex = []
for f, a, b in zip(files, many([f"{O}:{f}" for f in files]), many([f"HEAD:{f}" for f in files])):
    if not a or not b: continue
    ra, rb = rights(a), rights(b)
    for m, q in ra.items():
        if len(q) > 1 or m not in rb or len(rb[m]) > 1: continue
        c["methods with a right"] += 1
        if rb[m] == q: continue
        c["right changed"] += 1; k = sq(b).count(q[0])
        c["old words now stand %s in the file" % ("nowhere" if k == 0 else "once" if k == 1 else "several times")] += 1
        if k == 1: ex.append((f.split("/")[-1], m, q[0], rb[m][0]))
print(dict(c)); [print("  ", *e) for e in ex[:12]]
