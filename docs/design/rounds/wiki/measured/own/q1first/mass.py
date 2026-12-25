"""What becomes of deciding pieces of code between two states? Pieces: conditions of if(...) that hold a number, a text, a constant in capitals or a comparison;
constants with a literal value; values in YAML settings. No tests. Each piece must be unique in its file (as somebody would choose it).
Fate, first that fits: same (same file, spaces ignored) / elsewhere (same words in another file) / names (same shape, only names differ) /
value (same names, a number, text, constant or operator differs) / rewritten (nothing alike, or file gone).
Usage: mass.py repo old new kind(java|ts|yml) paths..."""
import re, subprocess, sys, collections, random, difflib
repo, old, new, kind, *paths = sys.argv[1:]
def git(*a, inp=None): return subprocess.run(["git", "-C", repo, *a], input=inp, capture_output=True).stdout
def load(rev):
    ext = {"java": ".java", "ts": ".ts", "yml": (".yml", ".yaml")}[kind]
    names = [f for f in git("ls-tree", "-r", "--name-only", rev, "--", *paths).decode().split("\n") if f.endswith(ext) and not re.search(r"(^|/)tests?/|\.spec\.|/i18n/|mock|/test", f, re.I)]
    out, i, res = git("cat-file", "--batch", inp="".join(f"{rev}:{f}\n" for f in names).encode()), 0, {}
    for f in names:
        e = out.index(b"\n", i); n = int(out[i:e].split()[2]); res[f] = out[e + 1:e + 1 + n].decode("utf8", "replace"); i = e + 2 + n
    return res
TOK = re.compile(r'"(?:[^"\\\n]|\\.)*"|\'(?:[^\'\\\n]|\\.)*\'|`[^`]*`|\d[\w.]*|[A-Za-z_$][\w$]*|[<>=!]=+|&&|\|\||->|=>|\S')
def toks(s): return TOK.findall(s)
def bare(t): return re.sub(r"/\*.*?\*/|(?<![:\"'])//[^\n]*", "", t, flags=re.S)
def kindof(t):
    if t[0] in "\"'`" or t[0].isdigit() or t in ("true", "false", "null", "undefined"): return "V"
    if re.fullmatch(r"[A-Z][A-Z0-9_]+", t): return "V"
    if re.match(r"[A-Za-z_$]", t): return "N"
    return "O"
def pieces(text):
    "list of (label, tokens)"
    out = []
    if kind == "yml":
        way = []
        for l in text.split("\n"):
            m = re.match(r"( *)(?:- )?([\w.\-/]+): *(.*)$", l)
            if not m or l.lstrip().startswith("#"): continue
            d = len(m[1]); way = [w for w in way if w[0] < d] + [(d, m[2])]; v = re.sub(r"\s+#.*$", "", m[3]).strip()
            if v and v not in ("|", ">", "{}", "[]"): out.append((".".join(w[1] for w in way), [v]))
        return out
    text = bare(text)
    for m in re.finditer(r"\b(?:else )?if\s*\(", text):
        d, i = 1, m.end()
        while d and i < len(text): d += {"(": 1, ")": -1}.get(text[i], 0); i += 1
        t = toks(text[m.end():i - 1])
        if 3 <= len(t) <= 60 and (any(kindof(x) == "V" and x not in ("null", "undefined") for x in t) or any(x in "<>" or x in ("<=", ">=") for x in t)): out.append(("if", t))
    for m in re.finditer(r"\b(?:static final|final static|const|readonly)\s+(?:[\w<>\[\], ]+\s+)?(\w+)(?:\s*:\s*[\w\[\]<>| ]+)?\s*=\s*((?:\"[^\"\n]*\"|'[^'\n]*'|-?\d[\w.]*|true|false)(?:\s*\*\s*\d+)*)\s*;", text): out.append((m[1], toks(m[2])))
    return out
A, B = load(old), load(new)
moved = {c[1]: c[2] for l in git("diff", "-M", "--name-status", "--diff-filter=R", old, new).decode().split("\n") if len(c := l.split("\t")) == 3}
PB = {f: pieces(t) for f, t in B.items()}
where = collections.defaultdict(int)
for f, ps in PB.items():
    for lab, t in ps: where[(lab, " ".join(t))] += 1
fate, show = collections.Counter(), collections.defaultdict(list)
def shape(t): return tuple("N" if kindof(x) == "N" else x for x in t)
def names(t): return tuple("V" if kindof(x) == "V" else "O" if x in ("<", ">", "<=", ">=", "==", "!=", "===", "!==", "&&", "||", "!") else x for x in t)
for f, text in A.items():
    ps = pieces(text); seen = collections.Counter((l, " ".join(t)) for l, t in ps)
    if kind == "yml": seen = collections.Counter(l for l, t in ps)
    g = moved.get(f, f); now = PB.get(g); have = {(l, " ".join(t)) for l, t in now or []}
    for lab, t in ps:
        key = (lab, " ".join(t))
        if (seen[lab] if kind == "yml" else seen[key]) > 1: continue
        if key in have: k = "same"
        elif where.get(key) and kind != "yml": k = "elsewhere"
        elif now is None: k = "rewritten"
        else:
            k, best, s = "rewritten", None, 0
            for l2, t2 in now:
                if (l2, " ".join(t2)) in seen: continue            # it was there before too, so it is not the successor
                if lab != "if" and l2 == lab: k, best = "value", t2; break
                if lab == "if" == l2:
                    r = difflib.SequenceMatcher(None, t, t2, autojunk=False).ratio()
                    if r > s and r >= .6: s, best = r, t2
                elif lab != "if" and l2 != "if" and t2 == t and difflib.SequenceMatcher(None, lab, l2).ratio() > .5: k, best = "names", [l2]
            if lab == "if" and best: k = "names" if shape(best) == shape(t) else "value" if names(best) == names(t) else "part"
            show[k].append((f.split("/")[-1], lab, " ".join(t)[:150], " ".join(best)[:190] if best else "-"))
        fate[k] += 1
n = sum(fate.values()); print(repo.split("/")[-1], old[:12], "->", new[:12], kind, "pieces", n, {k: f"{v} ({100*v/n:.1f}%)" for k, v in fate.most_common()})
random.seed(3)
want = int(sys.argv[0] and __import__("os").environ.get("SHOW", 0))
for k in ("value", "part", "names", "rewritten"):
    for x in random.sample(show[k], min(want, len(show[k]))): print(f"  {k:9} {x[0]} [{x[1]}]\n      - {x[2]}\n      + {x[3]}")
