import re,sys
p='C:/Users/Firda/AppData/Local/Temp/claude/d0ebd83e83fa642a/a0cf692b-7368-4437-923d-065e73db418f/scratchpad/r10def/lag.py'
s=open(p,encoding='utf8').read().split("D=datetime")[0]
exec(s)
new=chg=0;nc=cc=0
for c,d,*p in line:
    a,b=at(p[0]),at(c)
    n=[k for k in b if k not in a]; m=[k for k in b if k in a and a[k]!=b[k]]
    new+=len(n);chg+=len(m);nc+=bool(n);cc+=bool(m)
print('new keys',new,'in',nc,'commits; changed',chg,'in',cc)
