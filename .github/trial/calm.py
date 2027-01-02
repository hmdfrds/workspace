"""calm.py <program folder> <work folder> <folder with projects> <minutes>: how often the line below the Map changes, and how long each of its words stands there, in the built program on
a desktop that nobody sees (../built-program/drive.py). First the minutes at rest, then as many beside somebody who writes a file every 5 s and commits every 30 s in one of the projects."""
import json,os,subprocess,sys,time
from pathlib import Path
prog,work,code,minutes=Path(sys.argv[1]).resolve(),Path(sys.argv[2]).resolve(),Path(sys.argv[3]).resolve(),float(sys.argv[4])
(work/'space').mkdir(parents=True,exist_ok=True)
(work/'space'/'settings.json').write_text(json.dumps({'projects':[code.as_posix()],'theme':'Dark','window':dict(zip(('left','top','right','bottom'),map(int,os.environ.get('WINDOW','100 100 2020 1180').split())),maximised=False)}))
drive=subprocess.Popen([sys.executable,str(Path(os.environ['DRIVE'])),str(prog),str(work)])
say,said=work/'do.txt',work/'said.txt'; n=0
def do(line,wait=60):
    global n
    with say.open('a',encoding='utf-8') as f: f.write(line+'\n')
    n+=1; end=time.time()+wait
    while time.time()<end:
        if said.exists() and len(said.read_text(encoding='utf-8').splitlines())>=n: return said.read_text(encoding='utf-8').splitlines()[n-1]
        assert drive.poll() is None,'the program is gone'; time.sleep(.1)
    raise SystemExit('no answer to '+line)
def begin(line):
    with say.open('a',encoding='utf-8') as f: f.write(line+'\n')
time.sleep(6)
LINE=os.environ.get('LINE','280 985 700 40')   # below the map, in the picture that `shot` makes of this window (1902 x 1033)
print(do('focus in')); print(do('click '+os.environ.get('CLICK','66 234'))); print(do('wait 60',90)); print(do('shot map'))
print(do(f'watch rest {LINE} {minutes*60}',minutes*60+60))
at=next(d for d in sorted(code.iterdir()) if d.name.startswith('podinfo')); k=n+1
begin(f'watch work {LINE} {minutes*60}'); start=time.time(); step=0
while time.time()-start<minutes*60-3:
    (at/f'notes-{step%4}.md').write_text(f'step {step}\n'); step+=1
    if step%6==0:
        for a in (['add','-A'],['-c','user.name=Ana','-c','user.email=ana@example.org','commit','-qm',f'Step {step}']): subprocess.run(['git','-C',str(at),*a],check=True,capture_output=True,creationflags=0x08000000)
    time.sleep(5)
n=k-1; n+=1; end=time.time()+90
while len(said.read_text(encoding='utf-8').splitlines())<n: assert time.time()<end; time.sleep(.2)
print(said.read_text(encoding='utf-8').splitlines()[n-1]); begin('end'); drive.wait(60); print('ended',drive.returncode)
for name in ('rest','work'):
    rows=[l.split(',') for l in (work/f'{name}.csv').read_text().splitlines()[1:]]; took={}
    for a,b in zip(rows,rows[1:]): took.setdefault(a[1],[]).append(float(b[0])-float(a[0]))
    print(name,'changes:',max(0,len(rows)-2)); [print(f'  {w}: {len(v)} times, {sum(v):.1f} s, the longest {max(v):.2f}, median {sorted(v)[len(v)//2]:.2f}') for w,v in took.items()]
