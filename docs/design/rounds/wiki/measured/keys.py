import subprocess,collections,re
g=lambda *a: subprocess.run(["git",*a],capture_output=True).stdout.decode("utf8","replace")
fs=[f for f in g("ls-tree","-r","origin/master","--name-only").split("\n") if "src/main/resources/" in f and f.endswith(".yml")]
d=collections.defaultdict(dict)
for f in fs:
    st=[]
    for l in g("show","origin/master:"+f).split("\n"):
        m=re.match(r'^( *)["\']?([A-Za-z0-9_.\-]+)["\']?:(?:\s+(.*))?$',l.rstrip("\r"))
        if not m: continue
        i=len(m[1])
        while st and st[-1][0]>=i: st.pop()
        st.append((i,m[2])); v=re.sub(r'\s+#.*$','',m[3] or '').strip().strip('"\'')
        if v and not v.startswith('#'): d[".".join(k for _,k in st)][f]=v
m=[k for k in d if len(d[k])>1]; df=[k for k in m if len(set(d[k].values()))>1]
print(len(fs),"files",len(d),"keys",len(m),"in several files",len(df),"with different values")
print("env form",sum(any(v.startswith("${") for v in x.values()) for x in d.values()))
for k in df[:200:20]: print(k,sorted(set(d[k].values()))[:3])
