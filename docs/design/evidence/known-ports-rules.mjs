// Cases with a known answer for "is this change on that branch": right after its port landed it is there, right before it is not.
// usage: node known.mjs <bare repo> <main> <branch,branch> <from> <to> [most]
import { execFileSync } from 'node:child_process'
const [dir, main, brs, from, to, most = '400'] = process.argv.slice(2), F = Date.parse(from) / 1e3, T = Date.parse(to) / 1e3
const env = { ...process.env, GIT_NO_LAZY_FETCH: '1' }, run = (a, input) => execFileSync('git', ['-C', dir, ...a], { input, maxBuffer: 1 << 30, env })
const refs = [main, ...brs.split(',')], C = new Map()
for (const r of run(['log', '--format=%H%x1f%P%x1f%an%x1f%at%x1f%ct%x1f%B%x1e', ...refs]).toString().split('\x1e')) {
  const [h, p, an, at, ct, body] = r.trimStart().split('\x1f'); if (!body && body !== '') continue
  C.set(h, { h, p: p ? p.split(' ') : [], an, at: +at, ct: +ct, title: body.split('\n')[0], picked: [...body.matchAll(/cherry[ -]picked from commit ([0-9a-f]{40})/g)].map(x => x[1]) })
}
function landings(ref) { // each first parent commit with what it brought
  const chain = []; let h = run(['rev-parse', ref]).toString().trim(); while (h && C.has(h)) { chain.push(h); h = C.get(h).p[0] } chain.reverse()
  const seen = new Set(), out = []; for (const h of chain) { const own = [], todo = [h]; while (todo.length) { const x = todo.pop(); if (seen.has(x) || !C.has(x)) continue; seen.add(x); own.push(x); todo.push(...C.get(x).p) } out.push({ h, own: own.filter(x => C.get(x).p.length < 2) }) }
  return { out, seen, chain: new Set(chain), of: new Map(out.map(l => [l.h, l.own.length])) }
}
const key = c => `${c.an}|${c.at}|${c.title}`, M = landings(main), cases = []
for (const b of brs.split(',')) {
  const B = landings(b), step = new Map(); for (const l of B.out) for (const x of l.own) { step.set(key(C.get(x)), l.h); for (const o of C.get(x).picked) step.set(o, l.h) }
  for (const l of M.out) { const c = C.get(l.h); if (c.ct < F || c.ct > T || !l.own.length || l.own.length > 60 || B.seen.has(l.h)) continue
    const at = new Set(l.own.map(x => step.get(key(C.get(x))) ?? step.get(x))); if (at.size !== 1 || at.has(undefined)) continue
    const L = [...at][0]; if (!C.get(L).p[0] || M.chain.has(L) || B.of.get(L) > 60) continue; cases.push({ b, c: l.h, L, title: c.title }) }
}
const pick = cases.filter((_, i) => i % Math.max(1, Math.ceil(cases.length / +most)) === 0)
const solid = s => (s.match(/[\p{L}\p{N}]/gu) ?? []).length >= 6, set = t => t === null ? null : new Set(t.split('\n').map(x => x.trim()).filter(solid)), ZERO = new Set()
function texts(want) { const buf = run(['cat-file', '--batch'], want.join('\n') + '\n'), m = new Map(); let at = 0; for (const w of want) { const nl = buf.indexOf(10, at), h = buf.toString('utf8', at, nl).split(' '); at = nl + 1; if (h.at(-1) === 'missing' || h[1] !== 'blob') { m.set(w, null); if (h.at(-1) !== 'missing') at += +h[2] + 1; continue } m.set(w, set(buf.toString('utf8', at, at + +h[2]))); at += +h[2] + 1 } return m }
const RULES = ['now', 'comeFirst', 'comeOnly'], res = Object.fromEntries(RULES.map(r => [r, []])), bad = []
const share = (r, n) => { const [cf, ca, gf, ga] = n, all = ca + ga; if (!all) return null; if (r !== 'now' && ca && (r === 'comeOnly' || cf / ca < .25)) return cf / ca; return (cf + gf) / all }
for (const k of pick) {
  const files = run(['diff', '--name-only', '--no-renames', k.c + '^1', k.c]).toString().split('\n').filter(Boolean); if (files.length > 300) continue
  const v = [k.c + '^1', k.c, k.L + '^1', k.L], t = texts(v.flatMap(x => files.map(f => `${x}:${f}`)))
  for (const [state, w] of [['before', 2], ['after', 3]]) { const n = [0, 0, 0, 0]
    for (const f of files) { const [b, a, th] = [t.get(`${v[0]}:${f}`), t.get(`${v[1]}:${f}`), t.get(`${v[w]}:${f}`)]
      for (const x of a ?? ZERO) if (!b?.has(x)) { n[1]++; n[0] += +!!th?.has(x) }
      for (const x of b ?? ZERO) if (!a?.has(x)) { if (th || !a) { n[3]++; n[2] += +!th?.has(x) } } }
    for (const r of RULES) res[r].push({ state, s: share(r, n) })
    const [x, y] = [share('now', n), share('comeFirst', n)].map(s => s === null ? '' : s >= .85 ? 'there' : s >= .25 ? 'check' : 'not'); if (x !== y) bad.push(`${state} ${x} -> ${y} ${n.join('/')} ${k.b} ${k.c.slice(0, 10)} ${k.title.slice(0, 60)}`) }
}
console.log(dir.split('/').at(-1), 'known ports', cases.length, 'measured', res.now.length / 2)
const B = s => s === null ? 'no lines' : s >= .85 ? 'there' : s >= .25 ? 'check' : 'not'
for (const r of RULES) { const T = {}; for (const x of res[r]) { T[x.state] ??= { there: 0, check: 0, not: 0, 'no lines': 0 }; T[x.state][B(x.s)]++ } console.log(r); console.table(T) }
console.log(bad.slice(0, 40).join('\n'))
