"""Measure one synthetic shortcut on a fresh GitHub-hosted Windows VM.
No listener, built-in shortcut, clipboard, desktop switching or existing editor.
"""
import ctypes as C
from ctypes import wintypes as W
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
import time

JOB = dict(GITHUB_ACTIONS="true", RUNNER_OS="Windows", RUNNER_ENVIRONMENT="github-hosted",
           GITHUB_REPOSITORY="hmdfrds/workspace", GITHUB_EVENT_NAME="pull_request",
           GITHUB_ACTOR="hmdfrds", GITHUB_TRIGGERING_ACTOR="hmdfrds",
           GITHUB_HEAD_REF="127-first-letter")
if __name__ != "__main__" or os.name!="nt" or not __debug__ or not all(os.environ.get(k)==v for k,v in JOB.items()):
    raise SystemExit("This input trial runs only on a fresh hosted test machine.")

TEMP = Path(os.environ["RUNNER_TEMP"]).resolve(strict=True)
assert TEMP.is_dir()
HERE = Path(__file__).resolve().parent
USER = C.WinDLL("user32", use_last_error=True)
K = C.WinDLL("kernel32", use_last_error=True)
HW, DW, WP, LP = W.HWND, W.DWORD, W.WPARAM, W.LPARAM
P = C.c_void_p


def api(lib, symbol, result, *args):
    fn = getattr(lib, symbol)
    fn.restype, fn.argtypes = result, list(args)
    return fn



input_desktop = api(USER, "OpenInputDesktop", P, DW, W.BOOL, DW)
desk_for = api(USER, "GetThreadDesktop", P, DW)
name_of = api(USER, "GetUserObjectInformationW", W.BOOL, P, C.c_int, P, DW, P)
close_desk = api(USER, "CloseDesktop", W.BOOL, P)
thread_id = api(K, "GetCurrentThreadId", DW)
create = api(USER, "CreateWindowExW", HW, DW, W.LPCWSTR, W.LPCWSTR, DW, C.c_int, C.c_int,
             C.c_int, C.c_int, HW, P, P, P)
destroy = api(USER, "DestroyWindow", W.BOOL, HW)
size = api(USER, "GetSystemMetrics", C.c_int, C.c_int)
register = api(USER, "RegisterHotKey", W.BOOL, HW, C.c_int, DW, DW)
unregister = api(USER, "UnregisterHotKey", W.BOOL, HW, C.c_int)
find = api(USER, "FindWindowExW", HW, HW, HW, W.LPCWSTR, W.LPCWSTR)
owner = api(USER, "GetWindowThreadProcessId", DW, HW, P)
visible = api(USER, "IsWindowVisible", W.BOOL, HW)
front = api(USER, "GetForegroundWindow", HW)
activate = api(USER, "SetForegroundWindow", W.BOOL, HW)
focus = api(USER, "SetFocus", HW, HW)
peek = api(USER, "PeekMessageW", W.BOOL, P, HW, DW, DW, DW)
translate = api(USER, "TranslateMessage", W.BOOL, P)
dispatch = api(USER, "DispatchMessageW", LP, P)
text_of = api(USER, "GetWindowTextW", C.c_int, HW, W.LPWSTR, C.c_int)


def checked(x):
    if not x:
        raise C.WinError(C.get_last_error())
    return x


def name(desk):
    v = C.create_unicode_buffer(128)
    checked(name_of(checked(desk), 2, v, C.sizeof(v), None))
    return v.value



def pump():
    event = W.MSG()
    while peek(C.byref(event), None, 0, 0, 1):
        translate(C.byref(event))
        dispatch(C.byref(event))


def until(predicate, timeout=2.0):
    deadline = time.perf_counter() + timeout
    while True:
        pump()
        value = predicate()
        if value or time.perf_counter() >= deadline:
            return value
        time.sleep(.004)


def delay(seconds):
    until(lambda: False, timeout=seconds)



def read(folder, key="status"):
    try:
        return (folder/key).read_text(encoding="utf-8")
    except (FileNotFoundError, PermissionError):
        return ""


def content(edit):
    value = C.create_unicode_buffer(64)
    text_of(edit, value, len(value))
    return value.value


def handle(panel):
    hwnd = None
    while True:
        hwnd = find(None, hwnd, None, "One line trial")
        if not hwnd:
            return None
        pid = DW()
        if owner(hwnd, C.byref(pid)) and pid.value == panel.pid:
            return hwnd



set_text = api(USER, "SetWindowTextW", W.BOOL, HW, W.LPCWSTR)
get_focus = api(USER, "GetFocus", HW)


class Key(C.Structure):
    _fields_=[("vk",W.WORD),("scan",W.WORD),("flags",DW),("time",DW),("extra",WP)]


class Mouse(C.Structure):
    _fields_=[("x",W.LONG),("y",W.LONG),("data",DW),("flags",DW),("time",DW),("extra",WP)]


class Value(C.Union):
    _fields_=[("key",Key),("mouse",Mouse)]


class Input(C.Structure):
    _fields_=[("kind",DW),("value",Value)]


insert = api(USER, "SendInput", W.UINT, W.UINT, C.POINTER(Input), C.c_int)


def on_input():
    active=checked(input_desktop(0,False,1))
    try:
        if name(active) != name(desk_for(thread_id())):
            raise RuntimeError("No input desktop")
    finally:
        checked(close_desk(active))


def verify(allowed):
    """Only the editor or the exact panel this test started is ever an input target."""
    hwnd=front()
    pid=DW()
    if not hwnd or hwnd not in allowed or not owner(hwnd,C.byref(pid)) or pid.value!=allowed[hwnd] or not visible(hwnd):
        raise RuntimeError("Lost the foreground. Stopping without sending another key.")
    return hwnd


def key(allowed,*vkeys):
    # A complete keystroke, including release of all its modifiers, in one call.
    batch=(Input*(len(vkeys)*2))()
    for i,vk in enumerate(vkeys):
        batch[i].kind=batch[-1-i].kind=1
        batch[i].value.key.vk=vk
        batch[-1-i].value.key.vk=vk
        batch[-1-i].value.key.flags=2
    on_input()
    target=verify(allowed)
    at=time.perf_counter()
    if insert(len(batch),batch,C.sizeof(Input))!=len(batch):
        raise RuntimeError("Incomplete key sequence")
    return target,at


def tell(**data):
    print("Line trial",json.dumps(data,separators=(",",":")),flush=True)



def direct():
    """A stock window and EDIT. Ask for activation inside WM_HOTKEY."""
    folder=Path.cwd().resolve()
    assert folder.name=="direct" and folder.parent.parent==TEMP
    assert folder.parent.name.startswith("line127-") and folder==Path(os.environ["TRIAL_FOLDER"])
    on_input()
    show=api(USER,"ShowWindow",W.BOOL,HW,C.c_int)
    wait=api(USER,"MsgWaitForMultipleObjects",DW,DW,P,W.BOOL,DW,DW)
    window=checked(create(0x88,"STATIC","One line trial",0x80800000,160,150,520,64,None,None,None,None))
    try:
        field=checked(create(0,"EDIT","",0x50000080,10,10,500,42,window,None,None,None))
        assert not register(window,1,0x4006,0x86)
        checked(register(window,2,0x4006,0x87))
        (folder/"ready").write_bytes(b"conflict=false next=true")
        deadline=time.perf_counter()+60
        count=0
        last=""
        while time.perf_counter()<deadline and not (folder/"quit").exists():
            wait(0,None,False,8,0x04ff)
            event=W.MSG()
            close=False
            while peek(C.byref(event),None,0,0,1):
                if event.hWnd==window and event.message==0x312 and event.wParam==2:  # WM_HOTKEY
                    assert not visible(window)
                    count+=1
                    show(window,5)  # SW_SHOW
                    activate(window)
                    focus(field)
                elif event.hWnd==field and event.message==0x100 and event.wParam in (13,27):
                    if event.wParam==13:
                        assert content(field).lower()=="x"
                        with (folder/"today.md").open("ab") as out:
                            out.write(content(field).encode("ascii")+b"\n")
                    close=True
                else:
                    translate(C.byref(event))
                    dispatch(C.byref(event))
            if visible(window) and (close or (folder/("discard-"+str(count))).exists()):
                checked(set_text(field,""))
                show(window,0)
            flags=["open="+str(bool(visible(window))).lower(),"focused="+str(front()==window).lower(),
                   "field="+str(get_focus()==field).lower(),"text="+content(field)]
            current=str(count)+" "+" ".join(flags)
            if last!=current:
                (folder/"status").write_bytes(current.encode("ascii"))
                last=current
        assert (folder/"quit").exists()
    finally:
        unregister(window,2)
        destroy(window)


def play(binary,folder,edit,kind):
    folder.mkdir()
    if kind=="prepared":
        (folder/"prepare").touch()
    env={k:v for k,v in os.environ.items() if k.upper() in {"WINDIR","SYSTEMROOT","TEMP","TMP","PATH","PATHEXT","SYSTEMDRIVE"}}
    env.update(JOB,RUNNER_TEMP=str(TEMP),TRIAL_FOLDER=str(folder),HOME=str(folder),USERPROFILE=str(folder))
    command=[sys.executable,"-I","-B",str(HERE/"hosted.py"),"direct"] if kind=="direct" else [binary]
    with subprocess.Popen(command,env=env,cwd=folder,creationflags=subprocess.CREATE_NO_WINDOW,stdin=subprocess.DEVNULL) as child:
        try:
            assert until(lambda: read(folder,"ready") or child.poll() is not None,10), "Panel unavailable"
            assert read(folder,"ready")=="conflict=false next=true", "Registration check failed"
            panel=checked(until(lambda: handle(child)))
            assert not visible(panel)
            editor={edit:os.getpid()}
            line={panel:child.pid}
            both={**editor,**line}
            # Only this initial setup can give the test editor focus.
            if front()!=edit:
                activate(edit)
            focus(edit)
            assert until(lambda: front()==edit and get_focus()==edit)
            def clear_editor():
                assert front()==edit and get_focus()==edit
                checked(set_text(edit,""))
                assert not content(edit)

            # A preceding set can finish with X in the editor. Check and clear it
            # before the independent Z control, just as before every shortcut.
            carried=content(edit).lower()
            assert carried in ("","x")
            clear_editor()
            key(editor,0x5a)
            assert until(lambda:content(edit).lower()=="z"),"Editor control failed"
            saved=""
            target=folder/"today.md"
            results=[]
            settings=[0,16,50,125,None]
            # Rotate which interval gets the first opening on each fresh runner.
            start=[0,4,1][(int(os.environ["GITHUB_RUN_ATTEMPT"])-1)%3]
            schedule=[settings[(start+i%5+i//5)%5] for i in range(30)]
            deadline=time.perf_counter()+48
            for turn,ms in enumerate(schedule,1):
                if time.perf_counter()>deadline:
                    raise RuntimeError("Trial exceeded its deadline")
                assert child.poll() is None and not visible(panel)
                clear_editor()
                key(editor,0x11,0x10,0x87)  # Ctrl+Shift+F24
                after=time.perf_counter()
                def opened():
                    return read(folder).startswith(str(turn)+" open=true") and visible(panel)
                def ready():
                    return opened() and front()==panel and "focused=true field=true" in read(folder)

                if ms is None:
                    # Never send the control letter unless both the window and the field have focus.
                    send=bool(until(ready,.8))
                else:
                    if ms:
                        delay(ms/1000)
                    send=True
                if send:
                    sent,at=key(both,0x58)
                    dispatch="panel" if sent==panel else "editor"
                    elapsed=round(1000*(at-after),2)
                else:
                    dispatch="none"
                    elapsed=None
                assert until(opened),"Windows did not deliver the shortcut"
                if send:
                    until(lambda: content(edit) or "text=x" in read(folder).lower(),.25)
                    until(ready,.6)
                delay(.05)
                observed=verify(both)
                state=read(folder)
                assert state.startswith(str(turn)+" open=true") and "text=" in state
                got=state.split("text=",1)[1]
                there=content(edit)
                if not send:
                    assert not got and not there
                    landed="not-sent"
                elif got.lower()=="x" and not there:
                    landed="panel"
                elif there.lower()=="x" and not got:
                    landed="editor"
                else:
                    landed="neither" if not got and not there else "other"
                # If activation failed, do not send Enter or Esc into the original editor.
                # Ask our test process to hide itself with no key and count this separately.
                save=turn%2==0 and landed=="panel" and ready()
                if ready():
                    action="save" if save else "cancel"
                    key(line,0x0d if save else 0x1b)
                else:
                    action="reset"
                    (folder/("discard-"+str(turn))).touch()
                returned=bool(until(lambda:not visible(panel) and front()==edit and get_focus()==edit))
                if action=="save":
                    saved+=got+"\n"
                disk=read(folder,"today.md")==saved and (bool(saved) or not target.exists())
                tell(mode=kind,turn=turn,delay=ms,elapsed=elapsed,foreground=dispatch,
                     window="panel" if observed==panel else "editor",reported="focused=true" in state,
                     field="field=true" in state,letter=landed,action=action,back=returned,correct=disk)
                assert returned and disk,"Check focus or the file"
                results.append(landed)
            tell(mode=kind,tries=len(results),saved=saved.count("\n"),carried=bool(carried),
                 counts={role:results.count(role) for role in ("panel","editor","neither","other","not-sent")})
        finally:
            (folder/"quit").touch()
            try:
                child.wait(timeout=4)
            except subprocess.TimeoutExpired:
                child.terminate()
                child.wait(timeout=4)
    assert child.returncode==0,"Test panel failed"
    checked(register(edit,2,0x4006,0x87))
    checked(unregister(edit,2))


def main():
    on_input()
    assert C.sizeof(Input)==40
    with TemporaryDirectory(prefix="line127-",dir=TEMP) as temp:
        folder=Path(temp).resolve()
        assert folder.parent==TEMP
        package=folder/"quick"
        package.mkdir()
        (folder/"workspace.blood").write_text('Workspace { members: ["quick"], toolchain: "0.0.25" }\n',encoding="utf8")
        for before,after in [("trial.sample","package.blood"),("panel.sample","panel.blood"),("hosted.c","hosted.c")]:
            shutil.copyfile(HERE/before,package/after)
        binary=folder/"panel.exe"
        for args in [["pkg","lock"],["build","quick.main","-o",str(binary)]]:
            subprocess.run(["blood",*args],cwd=folder,stdin=subprocess.DEVNULL,check=True,timeout=240)
        on_input()
        edit=checked(create(0,"EDIT","",0x90000004,0,0,size(0),size(1),None,None,None,None))
        try:
            checked(register(edit,1,0x4006,0x86))
            try:
                modes=["cold","prepared","direct"]
                first=(int(os.environ["GITHUB_RUN_ATTEMPT"])-1)%3
                for mode in modes[first:]+modes[:first]:
                    play(binary,folder/mode,edit,mode)
            finally:
                unregister(edit,1)
        finally:
            destroy(edit)


if sys.argv[1:]==["direct"]:
    direct()
else:
    main()
