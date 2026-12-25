"""Replay chosen proofs over a real history. Question: how often does each way of comparing speak, and at which commit?
Ways: block = the three lines around the proof, word for word; line = the line(s) of the proof, spaces trimmed;
      piece = only the chosen piece, spaces and line breaks ignored, anywhere in the same file (renames followed).
Usage: replay.py repo old new claims.txt"""
import re, subprocess, sys, collections
repo, old, new, claims = sys.argv[1:5]
def git(*a, ok=False):
    r = subprocess.run(["git", "-C", repo, *a], capture_output=True)
    if r.returncode and not ok: raise SystemExit(r.stderr.decode())
    return None if r.returncode else r.stdout.decode("utf8", "replace").replace("\r\n", "\n")
flat = lambda s: re.sub(r"\s+", "", s)
def find(text, piece):
    "line numbers (first, last) of the piece in text, spaces ignored"
    at, f = [], []
    for n, l in enumerate(text.split("\n")):
        for c in l:
            if not c.isspace(): f.append(c); at.append(n)
    f = "".join(f); p = flat(piece); i = f.find(p); return (at[i], at[i + len(p) - 1], f.count(p)) if i >= 0 else None
base, rows = {}, []
for l in open(claims, encoding="utf8"):
    l = l.strip()
    if not l or l[0] == "#": continue
    if m := re.fullmatch(r"([A-Z])=(\S+)", l): base[m[1]] = m[2]; continue
    f, p, s = l.split(" | "); f = base[f] if f in base else base[f[0]] + f[1:]; rows.append((f, p, s))
moved = {}
for l in git("diff", "-M", "--name-status", "--diff-filter=RD", old, new).split("\n"):
    c = l.split("\t")
    if len(c) == 3: moved[c[1]] = c[2]
    elif len(c) == 2: moved[c[1]] = None
count, tsv = collections.Counter(), []
for n, (f, p, s) in enumerate(rows, 1):
    a = git("show", f"{old}:{f}"); spot = find(a, p)
    if not spot: print(n, "NOT IN OLD FILE", f, p); continue
    al = a.split("\n"); x, y, many = spot
    line = [l.strip() for l in al[x:y + 1]]; block = [l.rstrip() for l in al[max(0, x - 1):max(y + 1, x + 2)]]
    g = moved.get(f, f); b = git("show", f"{new}:{g}", ok=True) if g else None
    if b is None: got = dict(block=0, line=0, piece=0, touched=1)
    else:
        bl = [l.strip() for l in b.split("\n")]
        got = dict(piece=int(find(b, p) is not None), line=int(all(l in bl for l in line)), block=int("\n".join(block) in "\n".join(l.rstrip() for l in b.split("\n"))), touched=int(a != b))
    for k, v in got.items(): count[k] += v
    count["n"] += 1; count["more than one place"] += many > 1
    tsv.append((n, got, f if g == f else f"{f} -> {g}", p, s))
print(old[:10], "->", new[:10], "proofs", count["n"], "| files changed", count["touched"], "| speaks: block", count["n"] - count["block"], "line", count["n"] - count["line"], "piece", count["n"] - count["piece"], "| piece in several places", count["more than one place"])
if "-v" in sys.argv:
    for n, g, f, p, s in tsv:
        if not (g["piece"] and g["line"] and g["block"]): print(f"{n:3} piece {'ok  ' if g['piece'] else 'GONE'} line {'ok  ' if g['line'] else 'GONE'} block {'ok  ' if g['block'] else 'GONE'} {f.split('/')[-1]} | {p} | {s}")
