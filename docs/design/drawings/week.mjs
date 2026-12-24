// Draws the busiest real week (issue #61) on the map that was made without knowing any change.
// Usage: node week.mjs <folders.tsv> <map.json>   Names and groups come from map.json, sizes from the number of code files.
import { readFileSync, writeFileSync } from "node:fs"; import { page } from "./parts.mjs";
const { groups, map } = JSON.parse(readFileSync(process.argv[3], "utf8")), files = {};
for (const l of readFileSync(process.argv[2], "utf8").trim().split("\n")) { const [k, n] = l.split("\t"); if (map[k]) files[map[k]] = (files[map[k]] || 0) + +n; }
const px = p => Math.round(14 + Math.min(16, Math.sqrt(files[p]) * 0.62));
const T = { // one line per change: the wish in plain words; "tell" only where the change does something a person must know
  "Account and login": [["Accept only confirmed e-mail addresses at OIDC login", "Done. <em>If your login provider does not say that an address is confirmed, nobody can log in that way any more.</em> A setting turns the check off.", "Turn the check off"], ["Send the login cookie over secure connections only"], ["Answer OIDC and Shibboleth only when they are switched on"]],
  "Search and results": [["Reject manipulated search queries"], ["Clean the labels on the map"]],
  "Access rights": [["Check the user name given to the bulk access script"]],
  "Processes and curation": [["Limit where the search index can be exported to", "Done. <em>It works only inside two folders now, and only on the server itself.</em> The folders are a setting.", "Choose the folders"], ["Show a process’s log without a token in the address"], ["Fix how the curation script reads its input"]],
  "Suggestions and corrections": [["Protect the deletion of suggestions"]], "Files and images": [["Clean up “Request a copy”"]],
  "Harvesting and crawlers": [["Check every address that harvesting loads from"]], "Submission": [["Protect moving a submission to another collection"]],
};
const part = p => { const c = T[p]; if (!c) return `<div class="q" style="font-size:${px(p)}px">${p}</div>`;
  const row = ([w, a, b]) => a ? `<div class="x tell"><div class="wish">${w}</div><div class="ans">${a}</div><div class="btns"><button class="btn">${b}</button></div></div>` : `<div class="x">${w}</div>`;
  return `<div class="o"><div class="n" style="font-size:${px(p)}px">${p}</div>${c.map(row).join("")}</div>`; };
const g = i => `<section><h3>${groups[i].name}</h3>${groups[i].parts.map(part).join("")}</section>`, at = n => groups.findIndex(x => x.name === n);
const cols = [["Find and read", "Add and review"], ["People and access", "Organise the content"], ["Run the site", "Other systems"]];
writeFileSync(new URL("c.html", import.meta.url), page("C", `
.top{padding:10px 56px 0;display:flex;align-items:baseline;justify-content:space-between}.field{height:52px}.sum{font-size:14px;color:var(--mid)}.sum b{color:var(--you);font-weight:600}
.sheet{display:grid;grid-template-columns:350px 440px 1fr;column-gap:58px;padding:20px 56px 0}
h3{font-size:12.5px;font-weight:400;color:var(--quiet);margin:0 0 4px}section{margin-bottom:20px}
.q,.n{font-family:"Segoe UI Variable Display","Segoe UI",sans-serif;letter-spacing:-.012em;line-height:1.32}.q{color:#a9afb6}.n{font-weight:600}
.o{margin:3px 0 11px}.x{font-size:13.5px;line-height:1.4;color:var(--mid);padding:1px 0 1px 12px;border-left:2px solid #c3c8ce}
.x.tell{border-color:var(--you);color:var(--ink);padding:2px 0 6px 12px}.x .wish{font-size:14px}.x .ans{font-size:14px;margin-top:1px}.x .btns{margin-top:7px}.x .btn{font-size:12.5px;padding:4px 11px}`,
`<div class="top"><div class="field">What should be different?</div><div class="sum">14 things are different this week. <b>Two you should know about.</b></div></div>
<div class="sheet">${cols.map(c => `<div>${c.map(n => g(at(n))).join("")}${c[0] === "Run the site" ? `<section><h3>Under the hood</h3><div class="x">Tidy up how proxy headers are read</div></section>` : ""}</div>`).join("")}</div>`));
console.log(Object.entries(files).sort((a, b) => b[1] - a[1]).map(x => x.join(" ")).join(", "), "| changes drawn:", Object.values(T).flat().length + 1);
