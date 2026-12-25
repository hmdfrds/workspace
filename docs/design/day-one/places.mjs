// Question of the issue "Does the view from above hold with real changes?" (#55): which part of the software does a real change touch?
// A part is a folder that the project's own authors made. Shared folders are kept apart, because their name says nothing to a person.
// Read only. Usage: node places.mjs <ui clone> <backend clone>              folder names only
//                   node places.mjs <ui clone> <backend clone> --folders    the folders, for whoever makes the map
//                   node places.mjs <ui clone> <backend clone> map.json     with a map from folder to part
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
const mode = process.argv[4], map = mode && mode !== "--folders" ? JSON.parse(readFileSync(mode, "utf8")).map : null;
const git = (r, ...a) => execFileSync("git", ["-C", r, ...a], { encoding: "utf8", maxBuffer: 1 << 30 });
const test = f => /(^|\/)src\/test\/|\.spec\.ts$|(^|\/)cypress\//.test(f);
const ui = f => { let m;
  if ((m = f.match(/^src\/(?:app|themes\/[^/]+\/app)\/([^/]+)\/(.+)/))) return ["shared", "core", "utils"].includes(m[1]) ? "~" + m[1] + "/" + (m[2].includes("/") ? m[2].split("/")[0] : "") : m[1];
  if (/^src\/assets\/i18n\//.test(f)) return "+words"; if (/^config\/|^src\/(config|environments)\//.test(f)) return "+settings"; return null; };
const be = f => { let m;
  if ((m = f.match(/^(dspace-[^/]+)\/src\/main\/java\/org\/dspace\/(.+)/))) { const p = m[2].split("/"); if (p.length < 2) return "~" + m[1];
    if (p[0] === "app" && p.length > 2) return p[1] === "rest" ? (p.length > 3 ? "~rest/" + p[2] : "~rest") : p[1]; return ["core", "util", "utils", "services", "servicemanager"].includes(p[0]) ? "~" + p[0] : p[0]; }
  if (/^dspace\/config\//.test(f)) return "+settings"; if (/\.sql$/.test(f)) return "+stored data"; return null; };
for (const [name, repo, place] of [["ui", process.argv[2], ui], ["backend", process.argv[3], be]]) {
  if (mode === "--folders") {
    const c = {};
    for (const f of git(repo, "ls-tree", "-r", "--name-only", "HEAD").trim().split("\n")) { const p = !test(f) && place(f); if (p) { (c[p] ??= []).push(f.split("/").pop()); } }
    for (const [k, v] of Object.entries(c).sort()) console.log(`${name}:${k}\t${v.length}\t${v.slice(0, 6).join(" ")}`);
    continue;
  }
  const rows = [];
  for (const l of git(repo, "log", "--first-parent", "--merges", "--format=%H%x09%cs%x09%b%x00").split("\0")) {
    const [h, day, body] = l.trim().split("\t"); if (!h) continue;
    const files = git(repo, "diff", "--name-only", h + "^1", h).trim().split("\n").filter(f => f && !test(f));
    const p = new Set(files.map(place).filter(Boolean).map(k => { if (!map) return k; const to = map[`${name}:${k}`]; if (to === undefined) return "~not in the map: " + k; return to === null ? "~" + k : k.startsWith("+") ? "+" + to : to; })); if (![...p].some(x => !x.startsWith("+"))) continue;
    const named = [...p].filter(x => !/^[~+]/.test(x));
    rows.push({ h: h.slice(0, 9), day, title: (body || "").split("\n")[0].slice(0, 80), named, shared: [...p].filter(x => x.startsWith("~")), extra: [...p].filter(x => x.startsWith("+")) });
  }
  if (map) writeFileSync(`placed-${name}.json`, JSON.stringify(rows, null, 1));
  const n = rows.length, pc = k => `${k} of ${n} (${Math.round(100 * k / n)} %)`;
  console.log(`\n${name}: ${rows.at(-1).day} to ${rows[0].day}, changes to the program: ${n}`);
  console.log("  exactly one named part:", pc(rows.filter(r => r.named.length === 1).length), "| two or three:", pc(rows.filter(r => r.named.length > 1 && r.named.length < 4).length), "| more:", pc(rows.filter(r => r.named.length > 3).length));
  console.log("  only shared code:", pc(rows.filter(r => !r.named.length).length));
  const week = d => { const t = new Date(d + "T00:00Z"); t.setUTCDate(t.getUTCDate() - (t.getUTCDay() + 6) % 7); return t.toISOString().slice(0, 10); };
  const w = {}; for (const r of rows) (w[week(r.day)] ??= []).push(r);
  const top = Object.entries(w).sort((a, b) => b[1].length - a[1].length); console.log("  changes per week, most first:", top.slice(0, 6).map(([k, v]) => k + ": " + v.length).join(", "));
  for (const r of top[0][1]) console.log("   ", r.h, r.day, "|", r.title, "|", r.named.join(", ") || "-", "|", r.shared.join(", "));
}
