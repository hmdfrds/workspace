import subprocess,re
def g(r,*a): return subprocess.run(['git','-C','C:/Users/Firda/src/'+r,*a],capture_output=True).stdout.decode('utf8','replace')
r='thingsboard-master-history'
t=g(r,'show','HEAD:application/src/main/resources/thingsboard.yml')
v=[m[1].strip() for m in re.finditer(r'(?m)^\s*(?!#)[\w.\-"\[\]]+:\s+([^#\n]+)',t)]
print('values',len(v),'of the form ${NAME:value}',sum(bool(re.match(r'^"?\$\{[A-Z_0-9a-z.]+:',x)) for x in v))
