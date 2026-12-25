"""One place for the comparing. A proof is a piece of code in a file. Three ways to ask "is it still so?":
piece: the words stand in the file, spaces and comments ignored. whole: the statement or condition the piece stands in stands in the file.
way: as piece, and under the same conditions (the if/else/while/switch headers around it, up to the function)."""
import re
def bare(t): return re.sub(r"\"(?:[^\"\\\n]|\\.)*\"|'(?:[^'\\\n]|\\.)*'|/\*.*?\*/|//[^\n]*", lambda m: m[0] if m[0][0] in "\"'" else " " * len(m[0]), t, flags=re.S)   # texts are read first: "/api/**" is no comment
def index(t):
    f, at = [], []
    for i, c in enumerate(t):
        if not c.isspace(): f.append(c); at.append(i)
    return "".join(f), at
flat = lambda s: re.sub(r"\s+", "", s)
def spots(t, piece):
    f, at = index(t); p = flat(piece); i, out = f.find(p), []
    while i >= 0: out.append((at[i], at[i + len(p) - 1] + 1)); i = f.find(p, i + 1)
    return out
def whole(t, a, b):
    "from the last ; { } before to the next ; or { after, outside of round brackets; for a condition this is if(...)"
    s = max(t.rfind(c, 0, a) for c in ";{}") + 1; d, i = 0, s
    while i < len(t):
        c = t[i]; d += {"(": 1, ")": -1}.get(c, 0)
        if i >= b - 1 and d <= 0 and c in ";{}": break
        i += 1
    return t[s:i + 1].strip()
def way(t, a):
    stack, last = [], 0
    for m in re.finditer(r"[{};]", t[:a]):
        if m[0] == "{":
            h = t[last:m.start()].strip(); stack.append(flat(h) if re.match(r"(else\b|if\b|while\b|switch\b|case\b)", h) else "")
        elif m[0] == "}" and stack: stack.pop()
        last = m.end()
    return tuple(h for h in stack if h)
def still(old, new, piece):
    "None when the piece is not in the old text"
    old, new = bare(old), bare(new or ""); s = spots(old, piece)
    if not s: return None
    a, b = s[0]; now = spots(new, piece); w = whole(old, a, b); g = way(old, a)
    return dict(piece=bool(now), whole=bool(spots(new, w)), way=any(way(new, x) == g for x, _ in now), both=any(way(new, x) == g for x, _ in spots(new, w)))
