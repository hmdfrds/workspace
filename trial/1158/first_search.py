"""first_search.py <folder of the program> <scale> <rounds>: how long a letter on the page of the day waits for the disk when Search is opened right behind it, and without that.
Search and the saves stand in one line (`.Find`, app/behind.blood), so a save waits until Search has read everything. Scale 1 is the workspace of `../921-three-years`: 5,000 pages,
1,100 days and 2,000 tasks. Below `../built-program/station.py`, and never below the guard of the computer. (hmdfrds/workspace#1158)

`start 1`: a letter 1 s after the window is there, without Search, when nobody has read the files since they were written. The program itself reads all of them then, in the same line.
`start 2`: the same once more, when the files have been read before. `start 3`: that, with Search right behind the letter. `later`: when the program has rested, `rounds` times with Search, in turn
with a letter without it. The words of each round stand in the file in the end, or the run is worth nothing."""
import datetime, os, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '938-disk')); from window import Window, clear, folder, TEXT
program, scale, rounds = sys.argv[1], float(sys.argv[2]), int(sys.argv[3]); SHIFT, CTRL, ESC = 16, 17, 27
WORDS = ['plain words about the shop and how it is paid', 'a line with **bold** words and `code` in it', 'see [the page](p00001.md) for the #shop', 'the parcel is counted before it is sent']
def page(n, lines): return f'# Page {n}\n' + ''.join(f'{WORDS[(n + i) % 4]}, {n} {i}\n' for i in range(lines))
pages, days, tasks = (max(1, int(x * scale)) for x in (5000, 1100, 2000)); today = datetime.date.today()
files = {f'Wiki/a{n // 100:02}/p{n:05}.md': page(n, 60) for n in range(pages)}
files |= {f'Today/{today - datetime.timedelta(days=n)}.md': page(n, 12) for n in range(1, days)}
files |= {f"Tasks/{(datetime.datetime(2024, 1, 1) + datetime.timedelta(hours=n)).strftime('%Y%m%d-%H%M%S')}.md": f'# Task {n}\n\nwhat has to be done\n' for n in range(tasks)}
f, day = folder('search', {**files, 'Today/DAY.md': '# Day\n0123456789 \n0123456789\n'})
print(f'pages {pages}, days {days}, tasks {tasks}: {sum(len(t) for t in files.values()) / 1e6:.0f} MB', flush=True)
typed = 0
def kept(search):
    """Seconds from the letter to the file. The window asks for the file at every look, so its length is all that is read here."""
    global typed
    long = os.path.getsize(day); a = time.perf_counter(); p.key('x'); typed += 1
    # The window asks Windows which keys are down when it takes the letter, so Ctrl may go down only after that. The save is asked for 300 ms after the letter (editor/pace.blood), so Search still stands before it.
    time.sleep(.1)
    if search: p.press(ord('F'), CTRL, SHIFT)
    while os.path.getsize(day) == long:
        assert time.perf_counter() - a < 400, 'the letter never came to the file'
        time.sleep(.001)
    took = time.perf_counter() - a
    # A q that reaches the day says that Search was not open.
    if search: time.sleep(1); p.key('q'); time.sleep(.3); p.press(ESC); time.sleep(.5); p.front(); p.click(TEXT)
    time.sleep(2); return took * 1000
def say(name, ms): ms = sorted(ms); print(f'{name:<26} median {ms[len(ms) // 2]:.0f} ms, longest {ms[-1]:.0f} ms, of {len(ms)}', flush=True)
try:
    for n, search in ((1, False), (2, False), (3, True)):
        p = Window(program, f); time.sleep(1); p.front(); p.click(TEXT); time.sleep(.2); say(f'start {n}, {"with" if search else "without"} Search', [kept(search)])
        if n < 3: code, took = p.close(); print(f'closed with {code} after {took:.1f} s', flush=True)
    time.sleep(30); pairs = [(kept(False), kept(True)) for _ in range(rounds)]
    say('later, without Search', [a for a, _ in pairs]); say('later, with Search', [b for _, b in pairs])
    code, took = p.close(); print(f'closed with {code} after {took:.1f} s')
finally:
    if p.p.poll() is None: p.p.kill(); p.p.wait()
    text = open(day, encoding='utf8').read(); got = text.count('x'); right = got == typed and 'q' not in text
    print(f"{got} of {typed} letters in the file, {text.count('q')} from Search", 'right' if right else 'WRONG'); clear(f)
sys.exit(not right)
