"""One deliberate mistake at a time; the tests have to fail for each. usage: mutX.py . PART   (ten in each part)"""
import subprocess,sys,re
FAILED=[]
import atexit,os
atexit.register(lambda: FAILED and (sys.stdout.flush(), os._exit(1)))
def run(M, words):
    part=int(sys.argv[2])*10; missed=0
    # The right code first: a red for another reason would look like a catch.
    r=subprocess.run(['blood','test',words[0]]+words[1:],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,encoding='utf8',errors='replace')
    print('RIGHT CODE',words[0],'exit',r.returncode,re.findall(r'listed=.*',r.stdout),flush=True)
    if r.returncode: print(r.stdout[-3000:]); sys.exit(1)
    for f,a,b in M[part:part+10]:
        raw=open(f,encoding='utf8',newline='').read()
        if raw.count(a)!=1: print('NOT PLANTED',f,repr(a[:60]),raw.count(a),flush=True); missed+=1; continue
        open(f,'w',encoding='utf8',newline='').write(raw.replace(a,b))
        try: r=subprocess.run(['blood','test',words[0]]+words[1:],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,encoding='utf8',errors='replace').stdout
        finally: open(f,'w',encoding='utf8',newline='').write(raw)
        t=re.search(r'listed=.*',r); failed=int(re.search(r'failed=(\d+)',t[0])[1]) if t else -1; refused=int(re.search(r'refused=(\d+)',t[0])[1]) if t else -1
        names=re.findall(r'^\w+\.(.*?) \(depth.*\) native\n  fail',r,re.M)
        word='CAUGHT' if failed>0 and refused==0 else 'MISSED'; missed+=word=='MISSED'
        print(word,f.split('/')[-1],repr(a[:60]),'->',repr(b[:30]),'|',t[0] if t else r[-400:],'|',[n[:60] for n in names][:3],flush=True)
    print('missed or not planted:',missed)
    if missed: FAILED.append(missed)
