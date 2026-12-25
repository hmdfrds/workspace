import json,random
N=["Web","Api","Auth","Orders","Db","Queue"]
E=[("Web","Api"),("Api","Auth"),("Api","Orders"),("Orders","Db"),("Orders","Queue")]
f={}
f["mermaid"]="flowchart LR\n"+"".join(f"  {a} --> {b}\n" for a,b in E)
f["d2"]="".join(f"{a} -> {b}\n" for a,b in E)
f["dot"]="digraph {\n  rankdir=LR\n"+"".join(f"  {a} -> {b}\n" for a,b in E)+"}\n"
f["plantuml"]="@startuml\nleft to right direction\n"+"".join(f"[{a}] --> [{b}]\n" for a,b in E)+"@enduml\n"
f["structurizr"]="workspace {\n  model {\n    s = softwareSystem \"S\" {\n"+"".join(f'      {n.lower()} = container "{n}"\n' for n in N)+"    }\n"+"".join(f"    {a.lower()} -> {b.lower()}\n" for a,b in E)+"  }\n  views {\n    container s {\n      include *\n      autolayout lr\n    }\n  }\n}\n"
f["likec4"]="specification {\n  element container\n}\nmodel {\n"+"".join(f"  {n.lower()} = container '{n}'\n" for n in N)+"".join(f"  {a.lower()} -> {b.lower()}\n" for a,b in E)+"}\nviews {\n  view index {\n    include *\n    autoLayout LeftRight\n  }\n}\n"
f["own_json"]=json.dumps({"nodes":N,"edges":E},separators=(",",":"))
def base(i,t,x,y,w,h): return {"id":i,"type":t,"x":x,"y":y,"width":w,"height":h,"angle":0,"strokeColor":"#1e1e1e","backgroundColor":"transparent","fillStyle":"solid","strokeWidth":2,"strokeStyle":"solid","roughness":1,"opacity":100,"groupIds":[],"frameId":None,"roundness":None,"seed":123456789,"version":1,"versionNonce":123456789,"isDeleted":False,"boundElements":[],"updated":1,"link":None,"locked":False}
el=[]
for k,n in enumerate(N):
  el.append(base(n,"rectangle",k*200,0,120,60))
  t=base(n+"_t","text",k*200+40,20,40,20);t.update(text=n,fontSize=20,fontFamily=1,textAlign="center",verticalAlign="middle",containerId=n,originalText=n,lineHeight=1.25);el.append(t)
for k,(a,b) in enumerate(E):
  e=base(f"e{k}","arrow",0,0,80,0);e.update(points=[[0,0],[80,0]],startBinding={"elementId":a,"focus":0,"gap":4},endBinding={"elementId":b,"focus":0,"gap":4},startArrowhead=None,endArrowhead="arrow");el.append(e)
f["excalidraw_full"]=json.dumps({"type":"excalidraw","version":2,"elements":el},separators=(",",":"))
x='<mxfile><diagram name="p"><mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/>\n'
for k,n in enumerate(N): x+=f'<mxCell id="{n}" value="{n}" style="rounded=0;whiteSpace=wrap;html=1;" vertex="1" parent="1"><mxGeometry x="{k*200}" y="0" width="120" height="60" as="geometry"/></mxCell>\n'
for k,(a,b) in enumerate(E): x+=f'<mxCell id="e{k}" style="edgeStyle=orthogonalEdgeStyle;html=1;" edge="1" parent="1" source="{a}" target="{b}"><mxGeometry relative="1" as="geometry"/></mxCell>\n'
f["drawio"]=x+'</root></mxGraphModel></diagram></mxfile>\n'
s='<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 80">\n'
for k,n in enumerate(N): s+=f'<rect x="{k*200}" y="10" width="120" height="60" fill="none" stroke="#000"/><text x="{k*200+60}" y="45" text-anchor="middle">{n}</text>\n'
for k,_ in enumerate(E): s+=f'<line x1="{k*200+120}" y1="40" x2="{k*200+200}" y2="40" stroke="#000" marker-end="url(#a)"/>\n'
f["svg_bare"]=s+"</svg>\n"
for k,v in f.items(): print(k,len(v))
