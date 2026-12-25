"""How much code should a proof hold? The same places, four sizes: method = everything in the function around it; condition = the whole if(...);
atom = one part between && and ||; core = the shortest stretch of the atom that holds its value (number, text, CAPITALS name with its class) and a comparison sign beside it.
For each: share that is gone (spaces and comments ignored) from the file, and from the whole project. Usage: size.py repo old new ext paths..."""
import re, subprocess, sys, collections
repo, old, new, ext, *paths = sys.argv[1:]
def git(*a, inp=None): return subprocess.run(["git", "-C", repo, *a], input=inp, capture_output=True).stdout
def load(rev):
    names = [f for f in git("ls-tree", "-r", "--name-only", rev, "--", *paths).decode().split("\n") if f.endswith(ext) and not re.search(r"(^|/)tests?/|\.spec\.|/i18n/|mock|/test", f, re.I)]
    out, i, res = git("cat-file", "--batch", inp="".join(f"{rev}:{f}\n" for f in names).encode()), 0, {}
    for f in names:
        e = out.index(b"\n", i); n = int(out[i:e].split()[2]); res[f] = re.sub(r"/\*.*?\*/|(?<![:\"'])//[^\n]*", "", out[e+1:e+1+n].decode("utf8", "replace"), flags=re.S); i = e + 2 + n
    return res
flat = lambda s: re.sub(r"\s+", "", s)
VAL = r'(?:"[^"\n]*"|\'[^\'\n]*\'|(?:\w+\s*\.\s*)?\b[A-Z][A-Z0-9_]{2,}\b|-?\b\d[\w.]*\b)'
CMP = r"(?:[<>]=?|[!=]==?)"
def method(t, p):
    "text of the function around place p: the outermost block below the class"
    d, starts = 0, []
    for m in re.finditer(r"[{}]", t[:p]): 
        if m[0] == "{": starts.append(m.start())
        elif starts: starts.pop()
    if len(starts) < 2: return None
    s = starts[1]; d, i = 1, s + 1
    while d and i < len(t): d += {"{": 1, "}": -1}.get(t[i], 0); i += 1
    return t[max(t.rfind(";", 0, s), t.rfind("}", 0, s), 0) + 1:i]
A, B = load(old), load(new); FB = {f: flat(t) for f, t in B.items()}; everything = "\0".join(FB.values())
moved = {c[1]: c[2] for l in git("diff", "-M", "--name-status", "--diff-filter=R", old, new).decode().split("\n") if len(c := l.split("\t")) == 3}
n, gone, away = 0, collections.Counter(), collections.Counter(); show = []
for f, t in A.items():
    b = FB.get(moved.get(f, f), "")
    for m in re.finditer(r"\bif\s*\(", t):
        d, i = 1, m.end()
        while d and i < len(t): d += {"(": 1, ")": -1}.get(t[i], 0); i += 1
        c = t[m.end():i-1]; atoms = [a.strip() for a in re.split(r"&&|\|\|", c)]
        a = next((a for a in atoms if re.search(VAL, a) and not re.search(r"\bnull\b|\bundefined\b", a) and a.count("(") == a.count(")")), None)
        if not a or len(c) > 400: continue
        x = re.search(rf"{CMP}\s*{VAL}|{VAL}\s*{CMP}", a) or re.search(VAL, a); core = x[0]
        # the core alone may be short (">0"): then the word before it is taken along
        if len(flat(core)) < 6: y = re.search(r"[\w$]+(?:\(\))?\s*" + re.escape(core), a); core = y[0] if y else a
        M = method(t, m.start())
        if not M: continue
        n += 1
        for k, s in (("method", M), ("condition", "if(" + c + ")"), ("atom", a), ("core", core)):
            if flat(s) not in b:
                gone[k] += 1
                if flat(s) not in everything: away[k] += 1; k == "core" and show.append((f.split("/")[-1], " ".join(a.split())[:110], core))
print(repo.split("/")[-1], old[-12:], "->", new[-12:], "places", n, "| gone from the file:", {k: f"{gone[k]} ({100*gone[k]/n:.1f}%)" for k in ("method", "condition", "atom", "core")}, "| from the project:", {k: f"{away[k]} ({100*away[k]/n:.1f}%)" for k in ("method", "condition", "atom", "core")})
if "-v" in sys.argv or __import__("os").environ.get("SHOW"):
    import random; random.seed(5)
    for s in random.sample(show, min(40, len(show))): print("   ", s)
