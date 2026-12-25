import sys; sys.path.insert(0, sys.argv.pop(1))
import subprocess, sys, collections, look
R = {"T": "C:/Users/Firda/src/thingsboard-master-history", "D": "C:/Users/Firda/src/dspace-main-history"}
def git(r, *a): return subprocess.run(["git", "-C", R[r], *a], capture_output=True).stdout.decode("utf8", "replace")
c = collections.Counter()
for l in open("known.txt", encoding="utf8"):
    if l[0] == "#" or not l.strip(): continue
    h, f, p, s = l.strip().split(" | "); r, h = h.split()
    path = next(x for x in git(r, "show", "--format=", "--name-only", h).split("\n") if x.endswith("/" + f))
    k = look.still(git(r, "show", f"{h}~1:{path}"), git(r, "show", f"{h}:{path}"), p)
    if k is None: print("NOT FOUND", f, p); continue
    c["n"] += 1
    for x, v in k.items(): c[x] += not v
    print(" ".join(f"{x}:{'seen' if not v else '-   '}" for x, v in k.items()), "|", s)
print(dict(c))
