# Runs on the other computer, in the tree there: plants each mistake, runs the tests, puts the file back.
import subprocess,re,json,sys
P,RUNS=json.load(open(sys.argv[1])); P=P[int(sys.argv[2])::int(sys.argv[3])]
for name,f,a,b in P:
    raw=open(f,'rb').read(); t=raw.decode('utf-8').replace('\r\n','\n')
    if t.count(a)!=1: print('NOT PLANTED',name,t.count(a),flush=True); continue
    try:
        open(f,'wb').write(t.replace(a,b).encode('utf-8')); out=''
        for cmd in RUNS:
            r=subprocess.run(cmd,capture_output=True,text=True,encoding='utf-8',errors='replace'); out+=r.stdout+r.stderr
    finally: open(f,'wb').write(raw)
    fails=re.findall(r'(?m)^(\S[^\n]*)\(depth[^\n]*\n\s+fail[^\n]*\n([^\n]*)',out)
    print(('CAUGHT ' if fails else 'MISSED ')+name,[(x[0][:100],x[1][:160]) for x in fails][:3],re.findall(r'picked=\d+ executed=\d+ passed=\d+ failed=\d+',out),flush=True)
    if not fails: print(out[-500:],flush=True)
