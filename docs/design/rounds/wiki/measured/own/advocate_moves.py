# Question 3c: every move of one step by one drawn row, in the 23 real step diagrams, done as "take the line, put it elsewhere".
# Counts moves that stay one moved line and keep the text valid, and names what breaks the others.
import subprocess, re, os, collections
S = 'C:/Users/Firda/src'
SKIP = ('mermaid', 'd2-', 'likec4', 'blood-', 'chromium', 'firefox', 'webkit', 'android', 'zed', 'codemirror')
env = dict(os.environ, GIT_NO_LAZY_FETCH='1', GIT_OPTIONAL_LOCKS='0'); seen = set(); D = []
for d in sorted(os.listdir(S)):
    if d.startswith(SKIP) or not os.path.exists(f'{S}/{d}/.git'): continue
    try: o = subprocess.run(['git', '-C', f'{S}/{d}', 'grep', '-l', '-I', 'sequenceDiagram', 'HEAD', '--', '*.md', '*.mdx'], capture_output=True, env=env, timeout=50).stdout.decode('utf8', 'replace').split('\n')
    except subprocess.TimeoutExpired: continue
    for f in filter(None, o):
        t = subprocess.run(['git', '-C', f'{S}/{d}', 'show', f], capture_output=True, env=env).stdout.decode('utf8', 'replace')
        for b in re.findall(r'^[ \t]*```+ *mermaid[^\n]*\n(.*?)^[ \t]*```', t, re.S | re.M):
            if 'sequenceDiagram' in b and b not in seen: seen.add(b); D.append(b)
MSG = re.compile(r'^\s*([^\s:].*?)\s*(<<)?--?(>>|>|x|\))\s*([+-]?)\s*([^:]+?)\s*:\s*(.*)$')
NOTMSG = re.compile(r'\s*(note|participant|actor|alt|else|opt|loop|par|and|rect|critical|option|break|box|end)\b', re.I)
FRAME = re.compile(r'\s*(alt|else|opt|loop|par|and|rect|critical|option|break|end|note)\b', re.I)
HIDDEN = re.compile(r'\s*(activate|deactivate|%%|autonumber|$)', re.I)
def step(l): return None if NOTMSG.match(l) else MSG.match(l)
def valid(L):
    # What Mermaid refuses and a moved step could cause: an activation taken off that is not on.
    on = collections.Counter()
    for l in L:
        m = step(l)
        a = re.match(r'\s*(de)?activate\s+(\S+)', l)
        if a:
            if a[1]:
                if on[a[2]] <= 0: return False
                on[a[2]] -= 1
            else: on[a[2]] += 1
        if m and m[4] == '+': on[m[5].strip()] += 1
        if m and m[4] == '-':
            x = m[1].strip()
            if on[x] <= 0: return False
            on[x] -= 1
    return True
moves = ok = crossing = 0; signs = act = semi = 0; rowkinds = collections.Counter()
for b in D:
    L = b.rstrip('\n').split('\n')
    assert valid(L)
    rows = [i for i, l in enumerate(L) if step(l) or FRAME.match(l)]
    act += any(re.match(r'\s*(de)?activate\b', l) for l in L)
    signs += any((m := step(l)) and m[4] for l in L)
    semi += sum(';' in l for l in L if step(l))
    for l in L:
        if ';' in l and step(l): print('  ;', l.strip()[:110])
    for k, i in enumerate(rows):
        if not step(L[i]): continue
        for way in (-1, 1):
            if not 0 <= k + way < len(rows): continue
            j = rows[k + way]; N = L[:i] + L[i + 1:]
            N.insert(j, L[i])       # upwards: before row j. downwards: behind it (the list is one shorter)
            moves += 1; good = valid(N); ok += good; crossing += bool(FRAME.match(L[j]))
print('diagrams', len(D), '| with activate lines', act, '| with + or - on arrows', signs, '| steps with ;', semi)
print('moves by one row', moves, 'valid after', ok, '| of them over a frame or note row', crossing)
