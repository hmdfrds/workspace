"""rows.py <folder of the program> <scale> <rounds>: how long what somebody does waits for the disk while the program reads its files, a row for each kind: a letter on the page of the day, on a
page of the wiki and on a task, and a box that is ticked on the day. Each right after a start with files that nobody has read since they were written (a folder of its own for each), and later,
`rounds` times. The workspace is that of first_search.py. Below `../built-program/station.py`, and never below the guard of the computer. (hmdfrds/workspace#1158, docs/design/rounds/saving/round-2.md, section 7)

The page of the day has links to one page and to one task, and a click opens them also before the wiki or the tasks are read. The time runs from the letter or the click to the changed file.
About 0.3 s of a letter is the pause behind it (editor/pace.blood). At the end each file has what was typed, or the run is worth nothing."""
import datetime, os, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '938-disk')); from window import Window, clear, folder
program, scale, rounds = sys.argv[1], float(sys.argv[2]), int(sys.argv[3]); only = sys.argv[4:]
WORDS = ['plain words about the shop and how it is paid', 'a line with **bold** words and `code` in it', 'see [the page](p00001.md) for the #shop', 'the parcel is counted before it is sent']
def page(n, lines): return f'# Page {n}\n' + ''.join(f'{WORDS[(n + i) % 4]}, {n} {i}\n' for i in range(lines))
pages, days, tasks = (max(1, int(x * scale)) for x in (5000, 1100, 2000)); today = datetime.date.today()
name = lambda n: f"{(datetime.datetime(2024, 1, 1) + datetime.timedelta(hours=n)).strftime('%Y%m%d-%H%M%S')}.md"
files = {f'Wiki/a{n // 100:02}/p{n:05}.md': page(n, 60) for n in range(pages)}
files |= {f'Today/{today - datetime.timedelta(days=n)}.md': page(n, 12) for n in range(1, days)}
files |= {f'Tasks/{name(n)}': f'# Task {n}\n\nwhat has to be done\n' for n in range(tasks)}
# The last one that is read of each, so a look at all of them has the most before it.
WIKI, TASK = f'Wiki/a{(pages - 1) // 100:02}/p{pages - 1:05}.md', f'Tasks/{name(tasks - 1)}'
DAY = f'[a page of the wiki](../{WIKI})\n[one of the tasks](../{TASK})\n- [ ] the parcel is packed\nwords\n'
# In points, in the window of ../938-disk/window.py: the two links on the page of the day, the sign of the box, and its last line (read from a picture of 3 January 2027).
TODAY, LINE, BOX, WORD = (43, 24), {'wiki': (398, 115), 'task': (392, 145)}, (344, 174), (370, 205)
class Lost(Exception): pass
def until(what, why, longest=40):
    a = time.perf_counter()
    while not what():
        if time.perf_counter() - a > longest: raise Lost(why)
        time.sleep(.001)
def does(p, f, day, kind, typed):
    """Milliseconds from the letter or the click to the file."""
    p.front(); p.click(TODAY); time.sleep(.3)
    path = {'day': day, 'box': day, 'wiki': f'{f}/{WIKI}', 'task': f'{f}/{TASK}'}[kind]
    if kind in LINE: p.click(LINE[kind]); time.sleep(.7)
    if kind == 'day': p.click(WORD); time.sleep(.2)
    # Only its time and its length are asked for. Who opens the file holds it, and then Windows does not let the program put the new one in its place: a box took up to 2.3 s that way.
    stamp = lambda: (os.stat(path).st_mtime_ns, os.stat(path).st_size); was = stamp(); a = time.perf_counter()
    if kind == 'box': p.click(BOX)
    else: p.key('~'); typed[path] = typed.get(path, 0) + 1
    until(lambda: stamp() != was, f'{kind} never came to the file')
    return (time.perf_counter() - a) * 1000
def say(what, all): ms = sorted(all); print(f'{what:<30} middle {ms[len(ms) // 2]:5.0f} ms, longest {ms[-1]:5.0f} ms, of {len(ms)}: {" ".join(str(round(x)) for x in all)}', flush=True)
def right(typed): return all(open(path, encoding='utf8').read().count('~') == n for path, n in typed.items())
print(f'pages {pages}, days {days}, tasks {tasks}', flush=True); bad = 0
KINDS = only or ['day', 'wiki', 'task', 'box']
def where(f):
    """In which files the letter is, or that it is nowhere."""
    there = [os.path.relpath(os.path.join(d, n), f).replace(os.sep, '/') for d, _, names in os.walk(f) for n in names if '~' in open(os.path.join(d, n), encoding='utf8', errors='replace').read()]
    return ', '.join(there) or 'nowhere'
if rounds < 0:
    # Only first starts, so many for each kind, and the kinds one after the other, so that a slow minute hits all of them.
    first, lost = {k: [] for k in KINDS}, 0
    for _ in range(-rounds):
        for kind in KINDS:
            f, day = folder('rows', {**files, 'Today/DAY.md': DAY}); typed = {}; p = Window(program, f)
            try:
                time.sleep(.5)
                try: first[kind].append(does(p, f, day, kind, typed))
                except Lost as why: lost += 1; p.close(); print(f'{why}. The letter is in: {where(f)}', flush=True); continue
                p.close(); bad += not right(typed)
            finally: p.kill(); clear(f)
    for k in KINDS:
        if first[k]: say(f'{k}, at the first start', first[k])
    print(f'{lost} lost, {bad} wrong'); sys.exit(bad + lost > 0)
for kind in KINDS:
    f, day = folder('rows', {**files, 'Today/DAY.md': DAY}); typed = {}; p = Window(program, f)
    try:
        time.sleep(.5); say(f'{kind}, at the first start', [does(p, f, day, kind, typed)])
        if kind == KINDS[-1]:
            time.sleep(30); later = {k: [] for k in KINDS}
            for _ in range(rounds):
                for k in KINDS: later[k].append(does(p, f, day, k, typed)); time.sleep(2)
            for k in KINDS: say(f'{k}, later', later[k])
        code, took = p.close(); ok = right(typed); bad += not ok
        print(f"closed with {code} after {took:.1f} s, {sum(typed.values())} letters {'right' if ok else 'WRONG'}", flush=True)
    finally: p.kill(); clear(f)
sys.exit(bad > 0)
