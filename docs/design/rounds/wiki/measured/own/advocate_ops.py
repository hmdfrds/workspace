# Question 3c: what do small changes by hand cost in the TEXT of real Mermaid diagrams?
# Reads the Markdown of the clones (same choice of clones as final/seqs.py). Prints counts only.
import subprocess, re, os, collections, statistics as st
S = 'C:/Users/Firda/src'
SKIP = ('mermaid', 'd2-', 'likec4', 'blood-', 'chromium', 'firefox', 'webkit', 'android', 'zed', 'codemirror')
env = dict(os.environ, GIT_NO_LAZY_FETCH='1', GIT_OPTIONAL_LOCKS='0')
seen = set(); seqs = []; flows = []; perproj = collections.Counter()
for d in sorted(os.listdir(S)):
    if d.startswith(SKIP) or not os.path.exists(f'{S}/{d}/.git'): continue
    try: o = subprocess.run(['git', '-C', f'{S}/{d}', 'grep', '-l', '-I', '-E', '```+ *mermaid', 'HEAD', '--', '*.md', '*.mdx'], capture_output=True, env=env, timeout=50).stdout.decode('utf8', 'replace').split('\n')
    except subprocess.TimeoutExpired: continue
    for f in filter(None, o):
        t = subprocess.run(['git', '-C', f'{S}/{d}', 'show', f], capture_output=True, env=env).stdout.decode('utf8', 'replace')
        for b in re.findall(r'^[ \t]*```+ *mermaid[^\n]*\n(.*?)^[ \t]*```', t, re.S | re.M):
            if b in seen: continue
            seen.add(b)
            if 'sequenceDiagram' in b: seqs.append(b); perproj['seq ' + d] += 1
            elif re.search(r'(?m)^\s*(flowchart|graph)\b', b): flows.append(b); perproj['flow ' + d] += 1
MSG = re.compile(r'^\s*([^\s:].*?)\s*(<<)?--?(>>|>|x|\))\s*[+-]?\s*([^:]+?)\s*:\s*(.*)$')
PART = re.compile(r'^\s*(?:create\s+)?(participant|actor)\s+(\S+?)(?:\s+as\s+(.*))?\s*$')
FRAME = re.compile(r'^\s*(alt|else|opt|loop|par|and|rect|critical|option|break|box|end)\b', re.I)
n = collections.Counter(); per = []; delparty = []; moveok = moveall = 0; decl = 0; parties = 0; named = 0
for b in seqs:
    L = [l for l in b.split('\n') if l.strip()]
    msgs = [i for i, l in enumerate(L) if MSG.match(l) and not re.match(r'\s*(note|participant|actor)\b', l, re.I)]
    n['steps'] += len(msgs); n['multi on a line'] += sum(';' in L[i] for i in msgs); per.append(len(msgs))
    p = collections.OrderedDict()
    for l in L:
        m = PART.match(l)
        if m: p[m[2]] = m[3]
    d0 = set(p)
    for i in msgs:
        m = MSG.match(L[i])
        for x in (m[1], m[4]): p.setdefault(x.strip(), None)
    for x in p:
        parties += 1; decl += x in d0; named += p[x] is not None
        delparty.append(sum(bool(re.search(r'(?<![\w])' + re.escape(x) + r'(?![\w])', l)) for l in L))
    # a step swapped with the step below it: is that two neighbouring lines, or is a frame, note or activation between?
    for a, c in zip(msgs, msgs[1:]):
        moveall += 1; moveok += (c == a + 1)
print('step diagrams', len(seqs), 'steps', n['steps'], 'median per diagram', st.median(per), 'two steps on one line', n['multi on a line'])
print('step and next step on neighbouring lines: %d of %d' % (moveok, moveall))
print('parties', parties, 'declared', decl, 'with "as" words of their own', named, '| lines that name a party: median', st.median(delparty), 'max', max(delparty))
# flowcharts: lines that hold more than one thing
A = re.compile(r'(-->|---|-\.->|==>|--[^->\n]+-->|--x|--o|<-->|-\.[^\n]*?\.->)')
BOX = re.compile(r'(?<![\w])([A-Za-z_][\w-]*)\s*(\[\[|\[\(|\(\[|\(\(|\[/|\[\\|\{\{|\[|\(|\{|>)')
c = collections.Counter(); boxes = 0; inedge = 0; touch = []
for b in flows:
    L = [l for l in b.split('\n') if l.strip() and not l.strip().startswith('%%')]
    ids = {}
    for l in L:
        if re.match(r'\s*(subgraph|style|class|classDef|linkStyle|click|flowchart|graph|direction|end)\b', l): continue
        q = re.sub(r'"[^"]*"', '""', l)
        k = len(A.findall(q)); c['lines'] += 1
        if k: c['arrow lines'] += 1
        if k > 1: c['chains'] += 1
        if k and re.search(r'\s&\s', q): c['with &'] += 1
        q2 = re.sub(r'\|[^|]*\|', ' ', q)
        for m in BOX.finditer(q2):
            if m[1] not in ids: ids[m[1]] = k > 0
    boxes += len(ids); inedge += sum(ids.values())
    for x in ids: touch.append(sum(bool(re.search(r'(?<![\w])' + re.escape(x) + r'(?![\w])', re.sub(r'"[^"]*"', '""', l))) for l in L))
print('flowcharts', len(flows), dict(c), '| boxes with words', boxes, 'first written inside an arrow line', inedge, '| lines naming a box: median', st.median(touch), 'more than 2:', sum(x > 2 for x in touch))
print(perproj.most_common(30))
