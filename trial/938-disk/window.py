"""The window of the program for the trials here: a made-up workspace, the start, keys and clicks for that window only, and how long it does not answer. Below station.py."""
import ctypes as c, ctypes.wintypes as w, datetime, json, os, shutil, stat, subprocess, tempfile, threading, time
u = c.WinDLL('user32', use_last_error=True); u.SetProcessDpiAwarenessContext(c.c_void_p(-4))
k32 = c.WinDLL('kernel32'); u.GetWindowThreadProcessId.argtypes = [w.HWND, c.c_void_p]
u.PostMessageW.argtypes = [w.HWND, w.UINT, c.c_size_t, c.c_ssize_t]; E = c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
u.SendMessageTimeoutW.argtypes = [w.HWND, w.UINT, c.c_size_t, c.c_ssize_t, w.UINT, w.UINT, c.c_void_p]
# Places in points, as on a screen with a scale of 100 %.
TODAY, WIKI, TEXT = (60, 63), (60, 218), (500, 150)
# The window with its frame, in points.
SIZE = (1466.7, 933.3)

def folder(name, files):
    """`files`: path to text. The page of the day is `Today/DAY.md`."""
    f = tempfile.mkdtemp(prefix=name).replace('\\', '/'); day = str(datetime.date.today())
    # Always as large in points, for places from the right or the bottom are only true for one size. The scale of the screen can change between two runs, and did (1 January 2027).
    k = u.GetDpiForSystem() / 96
    files = {**files, 'settings.json': json.dumps(dict(window=dict(left=100, top=100, right=100 + round(SIZE[0] * k), bottom=100 + round(SIZE[1] * k), maximised=False)))}
    for p, t in files.items():
        p = f + '/' + p.replace('DAY', day); os.makedirs(os.path.dirname(p), exist_ok=True); open(p, 'w', encoding='utf8', newline='\n').write(t)
    return f, f'{f}/Today/{day}.md'

def clear(f):
    """The workspace goes. git writes its objects read-only, and Windows deletes no such file (WinError 5), so `rmtree` alone left all of them behind."""
    def free(again, p, _): os.chmod(p, stat.S_IWRITE); again(p)
    shutil.rmtree(f, onexc=free)

class Window:
    def __init__(s, program, f, **more):
        """`more`: further variables of the environment. SLOW_LOG: the file for what slow.patch tells of each call. `shown`: seconds from the start of the program to its window."""
        s.p = subprocess.Popen([program + '/workspace.exe'], env={**{k: v for k, v in os.environ.items() if k != 'BLOOD_THREADS'}, 'WORKSPACE_FOLDER': f, 'WORKSPACE_OPENCODE_URL': 'http://127.0.0.1:1', **more}, stdout=open(more['SLOW_LOG'], 'w') if 'SLOW_LOG' in more else None)
        s.h = None; a = time.perf_counter()
        while not s.h: assert s.p.poll() is None; time.sleep(.01); s.h = s.find()
        s.shown = time.perf_counter() - a; s.thread = u.GetWindowThreadProcessId(s.h, None); s.held = ()
    def find(s):
        got = []
        def one(h, _):
            p = w.DWORD(); u.GetWindowThreadProcessId(h, c.byref(p))
            # By its own style bit: on a hidden desktop none is visible.
            if p.value == s.p.pid and u.GetWindowLongW(h, -16) & 0x10010000 == 0x10010000: got.append(h)
            return True
        u.EnumWindows(E(one), 0); return got[0] if got else None
    def free(s):
        """Only the keys in `held` are down for this window, and that is none. It asks Windows for Shift and Ctrl also when a letter or a click was only posted. Without this a few runs of a
        hundred were wrong, exactly as with a held key (mods.py): Shift and a click mark everything to the end, and the next letter replaces it. It was probably the real keyboard."""
        u.AttachThreadInput(k32.GetCurrentThreadId(), s.thread, True)
        b = (c.c_ubyte * 256)()
        for x in s.held: b[x] = 0x80
        assert u.SetKeyboardState(b)
    def front(s): s.free(); u.PostMessageW(s.h, 7, 0, 0)
    def key(s, letter): s.free(); u.PostMessageW(s.h, 0x102, ord(letter), 1)
    def press(s, code, *held):
        """A key by its number, with others held (16 Shift, 17 Ctrl). They stay down until the window took the key from its line."""
        s.held = held; s.free(); u.PostMessageW(s.h, 0x100, code, 1); u.PostMessageW(s.h, 0x101, code, 1)
        if held: time.sleep(.15); s.held = (); s.free()
    def click(s, at):
        s.free()
        k = u.GetDpiForWindow(w.HWND(s.h)) / 96
        for m, x in ((0x200, 0), (0x201, 1), (0x202, 0)): u.PostMessageW(s.h, m, x, int(at[1] * k) << 16 | int(at[0] * k))
    def inside(s): r = w.RECT(); u.GetClientRect(w.HWND(s.h), c.byref(r)); k = u.GetDpiForWindow(w.HWND(s.h)) / 96; return r.right / k, r.bottom / k
    def close(s): u.PostMessageW(s.h, 0x10, 0, 0); a = time.perf_counter(); return s.p.wait(300), time.perf_counter() - a
    def kill(s):
        if s.p.poll() is None: s.p.kill(); s.p.wait()

class Watch:
    """Every 2 ms the window gets a message that does nothing. How long it takes to answer is how long it was busy. In a thread of its own, so that keys come at their time."""
    def __init__(s, window): s.w = window; s.all = []; s.on = True; s.t = threading.Thread(target=s.run); s.t.start()
    def run(s):
        while s.on:
            r = c.c_size_t(); a = time.perf_counter(); ok = u.SendMessageTimeoutW(s.w.h, 0, 0, 0, 0, 60000, c.byref(r)); s.all.append((time.perf_counter() - a) * 1000 if ok else 60000.); time.sleep(.002)
    def end(s): s.on = False; s.t.join(); s.all.sort(reverse=True); return s.all
