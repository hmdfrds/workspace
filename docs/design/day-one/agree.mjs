// Compares two independent placements of the same changes (issue #61). Usage: node agree.mjs <folder with changes.json, reader-1.json, reader-2.json>
import { readFileSync } from "node:fs";
const d = process.argv[2], j = f => JSON.parse(readFileSync(`${d}/${f}`, "utf8")), { changes } = j("changes.json"), a = j("reader-1.json"), b = j("reader-2.json"), U = "Under the hood";
for (const half of ["ui", "backend", "both"]) {
  const c = changes.filter(x => half === "both" || x.half === half), n = c.length, p = k => `${k} of ${n} (${Math.round(100 * k / n)} %)`;
  const first = c.filter(x => a[x.id][0] === b[x.id][0]).length, share = c.filter(x => a[x.id].some(y => b[x.id].includes(y))).length;
  // chance agreement on the first part (Cohen's kappa), because many changes fall into few parts
  const f = r => { const m = {}; for (const x of c) m[r[x.id][0]] = (m[r[x.id][0]] || 0) + 1 / n; return m; }, fa = f(a), fb = f(b), e = Object.keys(fa).reduce((s, k) => s + fa[k] * (fb[k] || 0), 0);
  console.log(`${half}: same first part ${p(first)}, kappa ${((first / n - e) / (1 - e)).toFixed(2)} | at least one part in common ${p(share)} | hood: ${c.filter(x => a[x.id][0] === U).length} and ${c.filter(x => b[x.id][0] === U).length}, both ${c.filter(x => a[x.id][0] === U && b[x.id][0] === U).length}`);
}
console.log("\nnothing in common:"); for (const x of changes) if (!a[x.id].some(y => b[x.id].includes(y))) console.log(" ", x.half, x.id, x.title, "|", a[x.id].join(", "), "|", b[x.id].join(", "));
const week = s => { const t = new Date(s + "T00:00Z"); t.setUTCDate(t.getUTCDate() - (t.getUTCDay() + 6) % 7); return t.toISOString().slice(0, 10); }, w = {};
for (const half of ["ui", "backend"]) for (const r of j(`placed-${half}.json`)) (w[week(r.day)] ??= []).push([half, r.h, r.title, b[r.h]]);
const top = Object.entries(w).sort((x, y) => y[1].length - x[1].length)[0]; console.log(`\nbusiest week over both projects: ${top[0]}, ${top[1].length} changes, parts: ${new Set(top[1].flatMap(x => x[3])).size}`); for (const x of top[1]) console.log("  ", x[0], x[1], x[2], "|", x[3].join(", "));
