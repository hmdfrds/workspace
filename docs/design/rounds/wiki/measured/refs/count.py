"""How do 3-line quotes of code fare between two states of a repository?
Sample: blocks of 3 lines of code, unique in their file, from non-test Java, TypeScript, HTML and YAML files.
Fates: same place / only moved in the file / file moved, text same / text changed or gone. Also: was the file touched at all?"""
import random, subprocess, sys, collections
repo, old, new, count = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
def git(*a, inp=None): return subprocess.run(["git", "-C", repo, *a], input=inp, capture_output=True, check=True).stdout
def blobs(names):
    out, i, res = git("cat-file", "--batch", inp="\n".join(names).encode() + b"\n"), 0, []
    for _ in names:
        e = out.index(b"\n", i); head = out[i:e].split()
        if head[-1] == b"missing": res.append(None); i = e + 1; continue
        n = int(head[2]); res.append(out[e+1:e+1+n].decode("utf8", "replace").replace("\r\n", "\n").split("\n")); i = e + 2 + n
    return res
def solid(l): s = l.strip(); return len(s) > 12 and not s.startswith(("import ", "//", "*", "/*", "package ", "#"))
def places(lines, block): return [i for i in range(len(lines) - 2) if lines[i] == block[0] and lines[i:i+3] == block]
random.seed(7)
files = [f for f in git("ls-tree", "-r", "--name-only", old).decode().split("\n") if f.endswith((".java", ".ts", ".html", ".yml", ".yaml")) and "test" not in f.lower() and ".spec." not in f and "i18n" not in f]
pick = random.sample(files, min(len(files), count * 2))
moved, touched = {}, set()
for l in git("diff", "-M", "--name-status", old, new).decode().split("\n"):
    p = l.split("\t")
    if len(p) > 1: touched.add(p[1])
    if len(p) == 3: moved[p[1]] = p[2]
before = blobs([f"{old}:{f}" for f in pick]); after = blobs([f"{new}:{moved.get(f, f)}" for f in pick])
fate, touch_same, n = collections.Counter(), 0, 0
for f, a, b in zip(pick, before, after):
    if n >= count: break
    spots = [i for i in range(len(a) - 2) if all(map(solid, a[i:i+3]))]
    random.shuffle(spots)
    spot = next((i for i in spots[:20] if len(places(a, a[i:i+3])) == 1), None)
    if spot is None: continue
    n += 1; hit = places(b, a[spot:spot+3]) if b else []
    k = "file gone" if b is None else "text changed" if not hit else "file renamed, text same" if f in moved else "same line" if hit[0] == spot else "only moved"
    fate[k] += 1
    if f in touched and hit: touch_same += 1
print(repo.split("/")[-1], old[:10], "->", new[:10], "blocks", n, {k: f"{v} ({100*v/n:.0f}%)" for k, v in fate.most_common()}, "| file touched but quote intact:", touch_same)
