"""For quotes whose words stay but whose statement or way changed: prints the statement then and now."""
import subprocess, sys
sys.path.insert(0, sys.argv[1]); import look
T="C:/Users/Firda/src/thingsboard-master-history"; O="78beec0d75bfacfcd90100f49b8683314404b8d3"
g=lambda c,f: subprocess.run(["git","-C",T,"show",f"{c}:{f}"],capture_output=True).stdout.decode("utf8","replace")
rows={int(p[0]):(p[1],int(p[2]),p[3].strip()) for p in (l.split("|",3) for l in open("../q1-ships/tb.txt",encoding="utf8")) if len(p)==4}
for n,c in ((25,"31936b09d2~1"),(69,"31936b09d2~1"),(70,"31936b09d2~1"),(24,"HEAD"),(139,"HEAD"),(249,"HEAD")):
    f,no,t=rows[n]; a,b=look.bare(g(O,f)),look.bare(g(c,f)); s=look.spots(a,t); x,y=s[0]
    print("==",n,c,f.split("/")[-1],"line",no,"places then",len(s)); print("THEN",look.way(a,x),look.whole(a,x,y)[:700]); print("NOW places",len(look.spots(b,t)))
    for u,v in look.spots(b,t)[:2]: print("   ",look.way(b,u),look.whole(b,u,v)[:700])
