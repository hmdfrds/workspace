import os,subprocess,sys,time,shutil
d=sys.argv[1]; n=int(sys.argv[2])
env={k:v for k,v in os.environ.items() if not k.lower().startswith('git_')}; env.update(GIT_CONFIG_NOSYSTEM='1',GIT_CONFIG_GLOBAL='/dev/null')
g=['git',f'--git-dir={d}']
subprocess.run(g+['init','-q','--bare','--template=',d],env=env,check=True)
out=[]
for i in range(n):
    p=i%300; b=('\n'.join(f'line {k} of page {p}' for k in range(80))+f'\nentry {i}\n').encode()
    out.append(f'commit refs/heads/pages\nauthor you <you> {1700000000+i*60} +0000\ncommitter you <you> {1700000000+i*60} +0000\ndata 0\nM 100644 inline "Wiki/{p}.md"\ndata {len(b)}\n'.encode()+b+b'\n')
subprocess.run(g+['fast-import','--quiet','--done'],input=b''.join(out)+b'done\n',env=env,check=True)
def t(*a):
    s=time.perf_counter(); o=subprocess.run(g+list(a),env=env,capture_output=True,check=True).stdout; return round((time.perf_counter()-s)*1000),o
for _ in range(2):
    a,_o=t('for-each-ref','--format=%(objectname)','refs/heads/pages'); b,o=t('log','--max-count=201','--no-renames','--name-status','--format=%H %at %an','refs/heads/pages','--','Wiki/7.md')
    h=o.decode().split()[0]; c,_o=t('diff-tree','-p','-U3','--root','--no-commit-id','--no-renames','--no-ext-diff','--no-textconv',h,'--','Wiki/7.md'); e,_o=t('cat-file','blob',f'{h}:Wiki/7.md')
    print(n,'entries: ref',a,'ms, list',b,'ms, difference',c,'ms, text',e,'ms; versions listed',o.count(b'\t'))
