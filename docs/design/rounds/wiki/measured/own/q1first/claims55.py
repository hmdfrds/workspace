import sys; sys.path.insert(0, sys.argv.pop(1))
import re, subprocess, collections, look
repo, old, new = sys.argv[1:4]
def git(*a): return subprocess.run(["git", "-C", repo, *a], capture_output=True).stdout.decode("utf8", "replace")
base, c = {}, collections.Counter()
for l in open(sys.argv[4], encoding="utf8"):
    l = l.strip()
    if not l or l[0] == "#": continue
    if m := re.fullmatch(r"([A-Z])=(\S+)", l): base[m[1]] = m[2]; continue
    f, p, s = l.split(" | "); f = base[f] if f in base else base[f[0]] + f[1:]
    o, w = git("show", f"{old}:{f}"), git("show", f"{new}:{f}")
    if f.endswith("yml"): k = dict.fromkeys(("piece", "whole", "way", "both"), look.flat(p) in look.flat(w))
    else: k = look.still(o, w, p)
    c["n"] += 1
    for x, v in k.items(): c[x] += not v
    if not all(k.values()) and "-v" in sys.argv: print(" ".join(f"{x}:{'speaks' if not v else '-     '}" for x, v in k.items()), "|", s)
print(old[:8], new[:8], dict(c))
