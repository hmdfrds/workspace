"""How often does each way speak for many pieces? Population: from every function by lot one statement or condition that holds a value or a call. Usage: noise.py . repo old new ext count paths"""
import sys; sys.path.insert(0, sys.argv.pop(1))
import re, subprocess, collections, random, look
repo, old, new, ext, count, *paths = sys.argv[1:]
def git(*a, inp=None): return subprocess.run(["git", "-C", repo, *a], input=inp, capture_output=True).stdout
names = [f for f in git("ls-tree", "-r", "--name-only", old, "--", *paths).decode().split("\n") if f.endswith(ext) and not re.search(r"(^|/)tests?/|\.spec\.|/i18n/|mock|/test", f, re.I)]
moved = {c[1]: c[2] for l in git("diff", "-M", "--name-status", "--diff-filter=R", old, new).decode().split("\n") if len(c := l.split("\t")) == 3}
def blobs(rev, fs):
    out, i, res = git("cat-file", "--batch", inp="".join(f"{rev}:{f}\n" for f in fs).encode()), 0, []
    for f in fs:
        e = out.index(b"\n", i); h = out[i:e].split()
        if h[-1] == b"missing": res.append(""); i = e + 1; continue
        n = int(h[2]); res.append(out[e+1:e+1+n].decode("utf8", "replace")); i = e + 2 + n
    return res
random.seed(4); random.shuffle(names); names = names[:int(count)]
c = collections.Counter()
for f, a, b in zip(names, blobs(old, names), blobs(new, [moved.get(f, f) for f in names])):
    t = look.bare(a)
    m = [m for m in re.finditer(r"(?:if\s*\(|return |= |\.)([^;{}\n]{12,90}\([^;{}\n]*\)|[^;{}\n]*\b\d+[^;{}\n]*)", t) if m[1].count("(") == m[1].count(")") and len(look.spots(t, m[1])) == 1 and not re.search(r"log\.|import", t[t.rfind("\n", 0, m.start()) + 1:m.end()])]
    for x in random.sample(m, min(3, len(m))):
        k = look.still(a, b, x[1])
        if not k: continue
        c["n"] += 1
        for y, v in k.items(): c[y] += not v
n = c["n"]; print(repo.split("/")[-1], old[-12:], new[-12:], "pieces", n, {x: f"{c[x]} ({100*c[x]/n:.1f}%)" for x in ("piece", "whole", "way", "both")})
