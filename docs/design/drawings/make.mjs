import {writeFileSync} from "node:fs";import {page,draft,coll,filt,lic} from "./parts.mjs";
// A: the council's screen, one list of requests
writeFileSync(new URL("a.html",import.meta.url),page("A",`
.wrap{width:720px;margin:26px auto 0}.field{height:64px;background:var(--field);border:1px solid var(--line);border-radius:10px;padding:0 20px;font-size:23px}
.r{padding:20px 0;border-bottom:1px solid var(--line);display:grid;grid-template-columns:1fr 60px;gap:20px}.r:last-child{border:0}.t{font-size:12.5px;color:var(--quiet);text-align:right;padding-top:2px}`,
`<div class="wrap"><div class="field">What should be different?</div><div style="height:10px"></div>
<div class="r"><div>${coll}</div><div class="t">10:42</div></div><div class="r"><div>${lic}</div><div class="t"></div></div>
<div class="r"><div>${draft}</div><div class="t">10:15</div></div><div class="r"><div>${filt}</div><div class="t">9:15</div></div></div>`));
// B: the same answers, standing where they happened in the software. Name size follows the number of code files (square root).
// counted with git ls-tree on the project: search-page + search-navbar + shared/search, shared/menu, admin/admin-reports
const [SEARCH,MENU,REPORTS]=process.argv.slice(2).map(Number);
const px=n=>Math.round(15+Math.min(27,Math.sqrt(n)*1.75));
const q=(name,n)=>`<div class="q" style="font-size:${px(n)}px">${name}</div>`;
const o=(name,n,inner)=>`<div class="o"><div class="n" style="font-size:${px(n)}px">${name}</div><div class="in">${inner}</div></div>`;
const g=(name,...x)=>`<section><h3>${name}</h3>${x.join("")}</section>`;
writeFileSync(new URL("b.html",import.meta.url),page("B",`
.top{padding:14px 56px 0;display:flex;align-items:baseline;justify-content:space-between}.field{height:56px}.sum{font-size:14px;color:var(--mid)}.sum b{color:var(--you);font-weight:600}
.sheet{display:grid;grid-template-columns:250px 540px 1fr;column-gap:58px;padding:30px 56px 0}
h3{font-size:12.5px;font-weight:400;color:var(--quiet);margin:0 0 6px}section{margin-bottom:30px}
.q,.n{font-family:"Segoe UI Variable Display","Segoe UI",sans-serif;letter-spacing:-.015em;line-height:1.3}.q{color:#a9afb6;font-weight:400}.n{color:var(--ink);font-weight:600}
.o{margin:4px 0 16px}.in{margin-top:6px;padding-left:14px;border-left:2px solid var(--ink)}.o.wait .in{border-color:var(--you)}`,
`<div class="top"><div class="field">What should be different?</div><div class="sum">Three things are different since yesterday. <b>Two did more than you asked.</b></div></div>
<div class="sheet"><div>${g("Finding",q("Home",14),q("Search",SEARCH),q("Browse",16))}${g("People",q("Log in",40),q("Profile",14),q("Groups and rights",30),q("Register",13))}</div>
<div>${g("Reading",o("Item page",192,draft).replace('class="o"','class="o wait"'),q("Collections",36),q("Communities",46),q("Files",17),q("Statistics",22),q("Request a copy",14))}</div>
<div>${g("Submitting",o("Submission",100,lic),q("My DSpace",17),q("Workflow",30))}${g("Running it",o("Menu",MENU,coll).replace('class="o"','class="o wait"'),o("Reports",REPORTS,filt),q("Processes",41),q("Notifications",61),q("Health",14))}</div></div>`));
