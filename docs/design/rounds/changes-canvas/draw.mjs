// Draws two pictures of a real repository, to look at before anything is built (issue #208):
//   tree.html   every commit of the time as a box, with the usual lanes of a git graph
//   lanes.html  each long-lived branch is a line, each change on it a box, and the same change on several lines is joined
// node draw.mjs <repository> <out folder> <from> <to>
import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
const [, , repo, out, from, to] = process.argv
const git = (...a) => execFileSync('git', ['-C', repo, ...a], { maxBuffer: 1 << 28 }).toString()
const esc = s => s.replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])
const cut = (s, n) => (s.length > n ? s.slice(0, n - 1).trimEnd() + '…' : s)
const start = Date.parse(from) / 1000, end = Date.parse(to) / 1000

const LINES = ['origin/main', 'origin/dspace-10_x', 'origin/dspace-9_x', 'origin/dspace-8_x']
const all = new Map()
for (const row of git('log', '--all', `--since=@${start - 60 * 86400}`, '--format=%H%x00%P%x00%an%x00%at%x00%ct%x00%s%x00%b%x01').split('\x01')) {
  const [sha, parents, who, at, ct, title, body] = row.trimStart().split('\0')
  if (sha) all.set(sha, { sha, parents: parents.split(' ').filter(Boolean), who, at: +at, ct: +ct, title, body })
}
const inTime = c => c.ct >= start && c.ct <= end
const tips = git('for-each-ref', '--format=%(objectname) %(refname:short)', 'refs/remotes').trim().split('\n').map(l => l.split(' ')).filter(x => x[1] !== 'origin')
const DARK = `body{margin:0;overflow:hidden;background:#1c1c1c;color:#dadada;font:400 13px "Segoe UI"}text{font-family:"Segoe UI";fill:#dadada}`
const COLORS = ['#a882ff', '#53dfdd', '#e0de71', '#44cf6e', '#fa99cd', '#e9973f', '#027aff', '#fb464c']
const page = (w, h, body) => `<!doctype html><meta charset=utf-8><style>${DARK}</style><svg width=${w} height=${h} xmlns="http://www.w3.org/2000/svg">${body}</svg>`

// 1. The usual graph: newest on top, a new lane for every open line of parents.
{
  const rows = [...all.values()].filter(inTime).sort((a, b) => b.ct - a.ct)
  const lanes = [], place = new Map(), lines = []
  rows.forEach((c, y) => {
    let x = lanes.indexOf(c.sha)
    if (x < 0) { x = lanes.indexOf(null); if (x < 0) x = lanes.length }
    place.set(c.sha, { x, y })
    lanes.forEach((s, i) => { if (s === c.sha) lanes[i] = null })
    c.parents.forEach((p, i) => { if (lanes.includes(p)) return; if (i === 0) lanes[x] = p; else { const free = lanes.indexOf(null); lanes[free < 0 ? lanes.length : free] = p } })
  })
  const most = Math.max(...[...place.values()].map(p => p.x)) + 1
  const X = x => 20 + x * 16, Y = y => 24 + y * 30
  for (const c of rows) for (const p of c.parents) {
    const a = place.get(c.sha), b = place.get(p) ?? { x: a.x, y: rows.length + 1 }
    lines.push(`<path d="M${X(a.x)} ${Y(a.y)}C${X(a.x)} ${Y(a.y) + 18} ${X(b.x)} ${Y(b.y) - 18} ${X(b.x)} ${Y(b.y)}" fill=none stroke="${COLORS[Math.max(a.x, b.x) % 8]}" stroke-width=1.5 />`)
  }
  const left = X(most) + 10
  const boxes = rows.map(c => { const p = place.get(c.sha); return `<circle cx=${X(p.x)} cy=${Y(p.y)} r=4 fill="${COLORS[p.x % 8]}"/><rect x=${left} y=${Y(p.y) - 12} width=560 height=24 rx=4 fill="#2a2a2a"/><text x=${left + 10} y=${Y(p.y) + 4} font-size=13>${esc(cut(c.title, 70))}</text><text x=${left + 575} y=${Y(p.y) + 4} font-size=12 style="fill:#999">${esc(c.who)}</text>` })
  fs.writeFileSync(`${out}/tree.html`, page(left + 760, Y(rows.length) + 20, lines.join('') + boxes.join('')))
  console.log('tree', rows.length, 'commits', most, 'lanes')
}

// 2. Lanes. What a commit on a line brought: itself, or what is reached from its other parents and not from its first.
{
  const known = new Set()
  const reach = (sha, stop) => { const got = [], todo = [sha]; const seen = new Set(); while (todo.length) { const s = todo.pop(); if (seen.has(s) || stop.has(s) || !all.has(s)) continue; seen.add(s); got.push(all.get(s)); todo.push(...all.get(s).parents) } return got }
  const nodes = []
  for (const [row, name] of LINES.entries()) {
    const chain = []
    let at = tips.find(t => t[1] === name)[0]
    while (all.has(at)) { chain.push(all.get(at)); at = all.get(at).parents[0] }
    const had = new Set(chain.map(c => c.sha))
    for (const c of chain.reverse()) {
      const brought = c.parents.slice(1).flatMap(p => reach(p, had))
      for (const b of brought) had.add(b.sha)
      // A release that is merged back brings hundreds of old commits; it is not a change of its own.
      if (/^Merge (tag|branch|remote)/.test(c.title) && c.parents.length > 1) continue
      if (!inTime(c)) continue
      const own = (brought.length ? brought.filter(b => b.parents.length < 2) : [c])
      const keys = own.map(b => `${b.at} ${b.title}`)
      const said = c.parents.length > 1 ? (c.body.trim().split('\n')[0] || c.title) : c.title
      nodes.push({ row, c, keys, title: said.replace(/^\[Port [^\]]+\] */i, '').replace(/^\[[^\]]*\d_x\] */, ''), who: own.at(-1)?.who ?? c.who, size: own.length })
    }
  }
  // The same change on another line: one of its commits has the same author time and title, or the pull request says the same words.
  const groups = []
  for (const n of nodes) {
    const g = groups.find(g => !g.some(m => m.row === n.row) && g.some(m => m.keys.some(k => n.keys.includes(k)) || m.title === n.title))
    if (g) g.push(n); else groups.push([n])
  }
  const sizes = [1, 2, 3, 4].map(k => groups.filter(g => g.length === k).length)
  console.log('lanes', nodes.length, 'changes on lines,', groups.length, 'different ones; on 1,2,3,4 lines:', sizes.join(' '))
  // One column for each change, in the order it first arrived; the days stand above.
  groups.sort((a, b) => Math.min(...a.map(n => n.c.ct)) - Math.min(...b.map(n => n.c.ct)))
  const W = 196, H = 58, GAP = 14, LEFT = 150, TOP = 64, STEP = 104
  const X = i => LEFT + i * (W + GAP), Y = r => TOP + r * STEP
  const parts = []
  const wide = X(groups.length) + 40
  LINES.forEach((name, r) => parts.push(`<line x1=${LEFT - 20} x2=${wide} y1=${Y(r) + H / 2} y2=${Y(r) + H / 2} stroke="${COLORS[r]}" stroke-width=3 opacity=.55 />`))
  let day = ''
  groups.forEach((g, i) => {
    const first = Math.min(...g.map(n => n.c.ct)), d = new Date(first * 1000).toUTCString().slice(5, 11)
    if (d !== day) { parts.push(`<text x=${X(i)} y=36 font-size=13 style="fill:#999">${d}</text><line x1=${X(i) - GAP / 2} x2=${X(i) - GAP / 2} y1=44 y2=${Y(LINES.length)} stroke="#333"/>`); day = d }
    const rows = g.map(n => n.row).sort()
    if (g.length > 1) parts.push(`<line x1=${X(i) + 14} x2=${X(i) + 14} y1=${Y(rows[0])} y2=${Y(rows.at(-1)) + H / 2} stroke="#dadada" stroke-width=2 />`)
    const main = g.reduce((a, b) => (a.row < b.row ? a : b))
    for (const n of g) {
      const words = cut(main.title, 58), half = words.length > 29 ? words.lastIndexOf(' ', 29) : words.length
      const lines = half < words.length && half > 0 ? [words.slice(0, half), words.slice(half + 1)] : [words]
      if (n === main) parts.push(`<rect x=${X(i)} y=${Y(n.row)} width=${W} height=${H} rx=6 fill="#2a2a2a" stroke="${COLORS[n.row]}"/>` + lines.map((l, k) => `<text x=${X(i) + 10} y=${Y(n.row) + 18 + k * 16} font-size=12.5>${esc(l)}</text>`).join('') + `<text x=${X(i) + 10} y=${Y(n.row) + 51} font-size=11 style="fill:#999">${esc(cut(n.who, 28))}</text>`)
      else parts.push(`<circle cx=${X(i) + 14} cy=${Y(n.row) + H / 2} r=9 fill="${COLORS[n.row]}" stroke="#1c1c1c" stroke-width=3 />`)
    }
  })
  LINES.forEach((name, r) => parts.push(`<rect x=0 y=${Y(r)} width=${LEFT - 24} height=${H} fill="#1c1c1c"/><text x=16 y=${Y(r) + 34} font-size=14 style="fill:${COLORS[r]};font-weight:600">${name.replace('origin/', '')}</text>`))
  fs.writeFileSync(`${out}/lanes.html`, page(wide, Y(LINES.length) + 20, parts.join('')))
}
