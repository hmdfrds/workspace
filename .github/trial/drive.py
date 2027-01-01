"""drive.py <program folder> <work folder>: the built program on a desktop that nobody sees, steered by lines that come into <work folder>/do.txt, one after the other.
  shot NAME · watch NAME X Y W H SECONDS · click X Y · back X Y MS · move X Y · wheel X Y N · key CODE [CODE held] · text WORDS · focus in|out · wait SECONDS · front · end
Points are those of the picture. Each answer goes into <work folder>/said.txt.
`watch` looks at a part of the window again and again. NAME.csv has a row for each change, with the seconds and the number of what stands there then, and NAME-<number>.png shows it."""
import ctypes as c, ctypes.wintypes as w, os, sys, time
from pathlib import Path
u=c.WinDLL("user32",use_last_error=True); g=c.WinDLL("gdi32"); H=c.c_void_p
for f,a,r in [("GetDC",[H],H),("ReleaseDC",[H,H],c.c_int),("PrintWindow",[H,H,c.c_uint],c.c_int),("GetClientRect",[H,H],c.c_int),("PostMessageW",[H,c.c_uint,c.c_size_t,c.c_ssize_t],c.c_int),("GetWindowLongW",[H,c.c_int],c.c_long),("GetWindowThreadProcessId",[H,H],w.DWORD),("SetProcessDpiAwarenessContext",[H],c.c_int),("ShowWindow",[H,c.c_int],c.c_int),("ClientToScreen",[H,H],c.c_int)]:
    getattr(u,f).argtypes=a; getattr(u,f).restype=r
for f,a,r in [("CreateCompatibleDC",[H],H),("CreateCompatibleBitmap",[H,c.c_int,c.c_int],H),("SelectObject",[H,H],H),("DeleteObject",[H],c.c_int),("DeleteDC",[H],c.c_int),("GetDIBits",[H,H,c.c_uint,c.c_uint,H,H,c.c_uint],c.c_int)]:
    getattr(g,f).argtypes=a; getattr(g,f).restype=r
u.SetProcessDpiAwarenessContext(H(-4))
prog,work=Path(sys.argv[1]),Path(sys.argv[2]); do,said=work/"do.txt",work/"said.txt"; do.write_text(""); said.write_text("")
# Nothing of the person: a workspace of its own, a home of its own, no server of opencode.
home=work/"home"; env={k:v for k,v in os.environ.items() if k.upper() in ("SYSTEMROOT","WINDIR","COMSPEC","PATHEXT","SYSTEMDRIVE","PROGRAMFILES","PROGRAMDATA","NUMBER_OF_PROCESSORS","PROCESSOR_ARCHITECTURE")}
for n in ("roaming","local","tmp"): (home/n).mkdir(parents=True,exist_ok=True)
env.update(USERPROFILE=str(home),HOME=str(home),APPDATA=str(home/"roaming"),LOCALAPPDATA=str(home/"local"),TEMP=str(home/"tmp"),TMP=str(home/"tmp"),
 PATH=r"C:\Windows\System32;C:\Windows;C:\Program Files\Git\cmd",WORKSPACE_FOLDER=str(work/"space"))
# A desktop that nobody sees. Windows draws the windows there, which it does not on a window station of its own; but the clipboard is that of the person, so nothing here copies.
k=c.WinDLL("kernel32",use_last_error=True); label=f"trial{os.getpid()}"
u.CreateDesktopW.restype=H; u.CreateDesktopW.argtypes=[w.LPCWSTR,H,H,w.DWORD,w.DWORD,H]; u.SetThreadDesktop.argtypes=[H]
d=u.CreateDesktopW(label,None,None,0,0x1FF,None); assert d and u.SetThreadDesktop(d),c.get_last_error()
class SI(c.Structure): _fields_=[("cb",w.DWORD),("r",w.LPWSTR),("desk",w.LPWSTR),("title",w.LPWSTR)]+[(f"n{i}",w.DWORD) for i in range(8)]+[("show",w.WORD),("cb2",w.WORD),("r2",H),("i",H),("o",H),("e",H)]
class PI(c.Structure): _fields_=[("p",H),("t",H),("pid",w.DWORD),("tid",w.DWORD)]
class P:
    def __init__(s,exe):
        si=SI(); si.cb=c.sizeof(SI); si.desk=label; s.pi=PI(); s.returncode=None
        block=c.create_unicode_buffer("\0".join(f"{n}={env[n]}" for n in sorted(env,key=str.casefold))+"\0")
        assert k.CreateProcessW(exe,None,None,None,False,0x400,block,None,c.byref(si),c.byref(s.pi)),c.get_last_error()
        s.pid=s.pi.pid; k.WaitForSingleObject.argtypes=[H,w.DWORD]; k.GetExitCodeProcess.argtypes=[H,H]
    def poll(s):
        if k.WaitForSingleObject(s.pi.p,0)==0: x=w.DWORD(); k.GetExitCodeProcess(s.pi.p,c.byref(x)); s.returncode=x.value
        return s.returncode
p=P(str(prog/"workspace.exe"))
def find():
    out=[]
    @c.WINFUNCTYPE(c.c_int,H,H)
    def visit(h,_):
        pid=w.DWORD(); u.GetWindowThreadProcessId(h,c.byref(pid))
        if pid.value==p.pid and u.GetWindowLongW(h,-16)&0x10010000==0x10010000: out.append(h)
        return 1
    u.EnumWindows(visit,None); return out[0] if out else None
end=time.time()+60
while not (h:=find()):
    assert time.time()<end and p.poll() is None,"no window"; time.sleep(.05)
def post(m,a,b): assert u.PostMessageW(h,m,a,b),c.get_last_error()
def at(x,y,*_): return (int(y)<<16)|int(x)
def pixels(x=0,y=0,W=0,T=0):
    import struct
    r=w.RECT(); u.GetClientRect(h,c.byref(r)); W,T=W or r.right,T or r.bottom; dc=u.GetDC(h); m=g.CreateCompatibleDC(dc); b=g.CreateCompatibleBitmap(dc,r.right,r.bottom); o=g.SelectObject(m,b)
    ok=u.PrintWindow(h,m,3); g.SelectObject(m,o); info=struct.pack("<IiiHHIIiiII",40,r.right,-r.bottom,1,32,0,0,0,0,0,0); buf=c.create_string_buffer(r.right*T*4)
    # Windows counts the rows from below here, also for a picture that stands the right way up.
    g.GetDIBits(m,b,r.bottom-y-T,T,buf,c.create_string_buffer(info,64),0); g.DeleteObject(b); g.DeleteDC(m); u.ReleaseDC(h,dc)
    raw=buf.raw; return W,T,ok,raw if W==r.right else b"".join(raw[(n*r.right+x)*4:(n*r.right+x+W)*4] for n in range(T))
def save(name,W,T,raw):
    import struct,zlib
    raw=bytearray(raw); raw[0::4],raw[2::4]=raw[2::4],raw[0::4]; rows=bytearray()
    for y in range(T):
        rows.append(0); line=raw[y*W*4:(y+1)*W*4]; del line[3::4]; rows+=line
    ch=lambda k,d: struct.pack(">I",len(d))+k+d+struct.pack(">I",zlib.crc32(k+d))
    (work/f"{name}.png").write_bytes(b"\x89PNG\r\n\x1a\n"+ch(b"IHDR",struct.pack(">IIBBBBB",W,T,8,2,0,0,0))+ch(b"IDAT",zlib.compress(bytes(rows),6))+ch(b"IEND",b""))
def shot(name):
    W,T,ok,raw=pixels(); save(name,W,T,raw); return f"{W}x{T} printed {ok}"
def watch(name,x,y,W,T,seconds):
    seen,now,looks,worst,begin={},None,0,0,time.perf_counter(); last=begin
    with (work/f"{name}.csv").open("w") as f:
        f.write("seconds,what\n")
        while (t:=time.perf_counter())-begin<seconds and p.poll() is None:
            _,_,ok,raw=pixels(x,y,W,T); looks+=1; worst=max(worst,t-last); last=t
            if raw not in seen: seen[raw]=len(seen); save(f"{name}-{seen[raw]}",W,T,raw)
            if seen[raw]!=now: now=seen[raw]; f.write(f"{t-begin:.3f},{now}\n"); f.flush()
            time.sleep(.02)
        f.write(f"{time.perf_counter()-begin:.3f},end\n")
    return f"{looks} looks, the longest time between two {worst*1000:.0f} ms, {len(seen)} different"
done=0
while p.poll() is None:
    lines=do.read_text(encoding="utf-8").splitlines()
    if len(lines)<=done: time.sleep(.05); continue
    words=lines[done].split(); done+=1; what=words[0] if words else ""; a=words[1:]; ans="ok"
    if what=="shot": ans=shot(a[0])
    elif what=="watch": ans=watch(a[0],*map(int,a[1:5]),float(a[5]))
    elif what=="click": post(0x200,0,at(*a)); time.sleep(.05); post(0x201,1,at(*a)); time.sleep(.03); post(0x202,0,at(*a))
    elif what=="back":   # As a click on a window behind another one: the focus and the press come together, the release MS later.
        post(0x200,0,at(*a)); post(7,0,0); post(0x201,1,at(*a)); time.sleep(int(a[2])/1000); post(0x202,0,at(*a))
    elif what=="move": post(0x200,0,at(*a))
    elif what=="wheel":
        q=w.POINT(int(a[0]),int(a[1])); u.ClientToScreen(h,c.byref(q)); post(0x20A,(int(a[2])*120&0xffff)<<16,(q.y&0xffff)<<16|q.x&0xffff)
    elif what=="key": post(0x100,int(a[0]),1); post(0x101,int(a[0]),1)
    elif what=="text":
        for l in lines[done-1][5:]: post(0x102,ord(l),1)
    elif what=="focus": post(7 if a[0]=="in" else 8,0,0)
    elif what=="show": u.ShowWindow(h,int(a[0]))
    elif what=="wait": time.sleep(float(a[0]))
    elif what=="end": post(0x10,0,0)
    with said.open("a",encoding="utf-8") as f: f.write(f"{done} {lines[done-1]} -> {ans}\n")
with said.open("a",encoding="utf-8") as f: f.write(f"exit {p.returncode}\n")
