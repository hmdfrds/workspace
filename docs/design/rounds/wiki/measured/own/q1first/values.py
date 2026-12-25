"""Settings: compare the text or the value? Value: quotes off, ${NAME:x} counts as x. Usage: values.py repo old new paths"""
import re, subprocess, sys
repo, old, new, *paths = sys.argv[1:]
def git(*a): return subprocess.run(["git", "-C", repo, *a], capture_output=True).stdout.decode("utf8", "replace")
def read(rev, f):
    way, out = [], {}
    for l in git("show", f"{rev}:{f}").split("\n"):
        m = re.match(r"( *)([\w.\-/]+): *(.*)$", l)
        if not m: continue
        d = len(m[1]); way = [w for w in way if w[0] < d] + [(d, m[2])]; v = re.sub(r"\s+#.*$", "", m[3]).strip()
        if v: k = ".".join(w[1] for w in way); out[k] = None if k in out else v
    return out
def val(v):
    v = v.strip("\"'"); m = re.fullmatch(r"\$\{[\w.]+:(.*)\}", v); return (m[1] if m else v).strip("\"'")
n = text = value = gone = num = 0; ex = []
for f in git("ls-tree", "-r", "--name-only", old, "--", *paths).split("\n"):
    if not re.search(r"\.ya?ml$", f) or "test" in f: continue
    a, b = read(old, f), read(new, f)
    if not b: continue
    for k, v in a.items():
        if v is None: continue
        n += 1; w = b.get(k)
        if w is None: gone += 1; continue
        text += v != w; value += val(v) != val(w)
        if val(v) != val(w): ex.append((f.split("/")[-1], k, val(v)[:50], val(w)[:50]))
print("settings", n, "text differs", text, "value differs", value, "key gone", gone); [print("  ", e) for e in ex]
