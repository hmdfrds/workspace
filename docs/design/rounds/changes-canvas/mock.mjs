// A drawing of how Changes could look as a canvas (issue #208), with made-up changes: node mock.mjs <out.html>
import fs from 'node:fs'
const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;')
const MENU = 208, CHAT = 336, WIDE = 1920, TALL = 1080, ROOM = WIDE - MENU - CHAT
const W = 226, H = 84, STEP = 252, LEFT = 128
const X = c => LEFT + c * STEP
// The lines, from the top: work, then develop, then the releases.
const L = {
  export: { y: 150, color: '#e0de71', name: 'export-csv', far: 'laptop' },
  paging: { y: 290, color: '#fa99cd', name: 'paging', far: 'cloud' },
  develop: { y: 440, color: '#a882ff', name: 'develop', far: 'cloud' },
  r27: { y: 600, color: '#53dfdd', name: 'release/2027.01', far: 'cloud' },
  r26: { y: 740, color: '#44cf6e', name: 'release/2026.11', far: 'cloud' },
}
const PEOPLE = { Ana: '#e9973f', Ben: '#4c9be8', Mira: '#d16ba5', You: '#e0de71' }
// Simple outlines, drawn for this picture, in a square of 16.
const ICON = {
  laptop: 'M3 3.5h10v7H3zM1.5 13h13', cloud: 'M4.5 12.5a3 3 0 0 1-.3-6A4 4 0 0 1 12 6.6a3 3 0 0 1-.4 5.9z',
  data: 'M3 4c0-2 10-2 10 0v8c0 2-10 2-10 0zM3 4c0 2 10 2 10 0M3 8c0 2 10 2 10 0', shield: 'M8 1.8l5 2v4c0 3.500-2.500 5.500-5 6.500-2.500-1-5-3-5-6.500v-4z',
  plug: 'M5.500 2v3.500M10.500 2v3.500M3.500 5.500h9v2a4.500 4.500 0 0 1-9 0zM8 12v2.500', ai: 'M8 2l1.500 4.500L14 8l-4.500 1.500L8 14l-1.500-4.500L2 8l4.500-1.500z',
  pencil: 'M3 13l.6-2.800L11 2.800 13.200 5l-7.400 7.400z',
}
const icon = (n, x, y, color, s = 1) => `<path transform="translate(${x} ${y}) scale(${s})" d="${ICON[n]}" fill="none" stroke="${color}" stroke-width="${1.4 / s}" stroke-linejoin="round" stroke-linecap="round"/>`
const text = (x, y, s, size, color, weight = 400, more = '') => `<text x="${x}" y="${y}" font-size="${size}" font-weight="${weight}" fill="${color}" ${more}>${esc(s)}</text>`
const out = []
const mid = l => L[l].y + H / 2

const line = (l, from, to, dash = '') => out.push(`<path d="M${from} ${mid(l)}H${to}" stroke="${L[l].color}" stroke-width="3.500" ${dash} fill="none"/>`)
const fork = (a, b, x) => out.push(`<path d="M${x} ${mid(a)}C${x + 34} ${mid(a)} ${x - 8} ${mid(b)} ${x + 34} ${mid(b)}" stroke="${L[b].color}" stroke-width="3.500" fill="none"/>`)
line('develop', 0, ROOM); line('r27', 0, ROOM); line('r26', 0, ROOM)
fork('develop', 'paging', X(1) - 30); line('paging', X(1) + 4, X(1) + W)
fork('develop', 'export', X(2) - 30); line('export', X(2) + 4, X(4) + 40, 'stroke-dasharray="2 8" stroke-linecap="round"')
// The same change on other lines.
const port = (c, lines) => {
  out.push(`<path d="M${X(c) + 22} ${L.develop.y + H}V${mid(lines.at(-1))}" stroke="#dadada" stroke-width="2" opacity=".75"/>`)
  for (const l of lines) out.push(`<circle cx="${X(c) + 22}" cy="${mid(l)}" r="11" fill="${L[l].color}" stroke="#1c1c1c" stroke-width="4"/><path d="M${X(c) + 17.5} ${mid(l)}l3 3.200 6-6.500" stroke="#1c1c1c" stroke-width="2.200" fill="none" stroke-linecap="round" stroke-linejoin="round"/>`)
}
port(1, ['r27', 'r26']); port(3, ['r27'])

const box = (c, l, title, who, when, { icons = [], here = false, open = false, fresh = false } = {}) => {
  const x = X(c), y = L[l].y, color = L[l].color
  if (here) out.push(`<rect x="${x - 7}" y="${y - 7}" width="${W + 14}" height="${H + 14}" rx="15" fill="${color}" opacity=".16"/>`)
  out.push(`<rect x="${x}" y="${y}" width="${W}" height="${H}" rx="9" fill="${here ? '#33321f' : '#282828'}" stroke="${here ? color : open ? '#777' : '#454545'}" stroke-width="${here ? 2 : 1}" ${open ? 'stroke-dasharray="5 4"' : ''}/>`)
  if (!open) out.push(`<path d="M${x + 1} ${y + 9}a8 8 0 0 1 4 -7.500v${H - 3}a8 8 0 0 1 -4 -7.500z" fill="${color}"/>`)
  const words = title.split(' '), rows = ['']
  for (const w of words) { if ((rows.at(-1) + ' ' + w).length > 28) rows.push(w); else rows[rows.length - 1] = (rows.at(-1) + ' ' + w).trim() }
  rows.slice(0, 2).forEach((r, i) => out.push(text(x + 16, y + 22 + i * 18, r, 14, '#e6e6e6', 600)))
  out.push(`<circle cx="${x + 25}" cy="${y + H - 18}" r="9" fill="${PEOPLE[who]}"/>`, text(x + 25, y + H - 14, who[0], 11, '#1c1c1c', 700, 'text-anchor="middle"'))
  out.push(text(x + 40, y + H - 14, who, 12.5, '#c9c9c9'), text(x + 44 + who.length * 7.200, y + H - 14, when, 12.5, '#8f8f8f'))
  icons.forEach(([n, col], i) => out.push(icon(n, x + W - 28 - i * 22, y + H - 27, col)))
  if (fresh) out.push(`<circle cx="${x + W - 2}" cy="${y + 2}" r="6" fill="#a882ff" stroke="#1c1c1c" stroke-width="3"/>`)
}
box(0, 'develop', 'Keep drafts for 30 days', 'Ana', 'Wed 16:20', { icons: [['data', '#e9973f']] })
box(1, 'develop', 'Orders fail on an empty address', 'Ben', 'Wed 17:05')
box(1, 'paging', 'Lists have pages of 50 rows', 'Mira', 'Wed 17:40', { fresh: true })
box(2, 'export', 'Export for the order list', 'You', 'Thu 09:12', { icons: [['ai', '#a882ff'], ['plug', '#53dfdd']] })
box(3, 'export', 'Leave out empty columns', 'You', 'Thu 10:31', { icons: [['ai', '#a882ff']], here: true })
box(4, 'export', '4 files not committed', 'You', 'Thu 10:50', { icons: [['pencil', '#c9c9c9']], open: true })
box(2, 'r26', 'Longer timeout for the export', 'Ana', 'Thu 08:55', { fresh: true })
box(3, 'develop', 'Round prices per line', 'Ben', 'Thu 09:48', { fresh: true })
box(4, 'develop', 'Only editors may delete an order', 'Ana', 'Thu 10:22', { icons: [['shield', '#fb464c']], fresh: true })
// You are here.
const hx = X(3) + W / 2
out.push(`<rect x="${hx - 52}" y="${L.export.y - 44}" width="104" height="25" rx="12.500" fill="${L.export.color}"/>`, text(hx, L.export.y - 27, 'You are here', 13, '#1c1c1c', 700, 'text-anchor="middle"'), `<path d="M${hx - 6} ${L.export.y - 20}h12l-6 8z" fill="${L.export.color}"/>`)
// Days above, names of the lines on the left. They stay at the edge while one travels.
out.push(`<rect x="0" y="52" width="${ROOM}" height="30" fill="#1c1c1c" opacity=".92"/>`, text(X(0), 72, 'Wednesday', 13, '#8f8f8f'), text(X(2), 72, 'Today', 13, '#dadada', 600), `<path d="M${X(2) - 40} 82V${L.r26.y + 110}" stroke="#333"/>`)
const names = { export: X(2) - 4, paging: X(1) - 4 }
for (const [k, l] of Object.entries(L)) {
  const w = 34 + l.name.length * 7.400, x = names[k] ?? 12, y = names[k] ? l.y - 34 : l.y - 32
  out.push(`<rect x="${x}" y="${y}" width="${w}" height="24" rx="12" fill="#1c1c1c" stroke="${l.color}"/>`, icon(l.far, x + 9, y + 5, l.color, 0.9), text(x + 28, y + 16.500, l.name, 13, l.color, 600))
}
// Projects on top, ways to move at the foot.
let px = 20
for (const [n, on, fresh] of [['backend', true, 0], ['ui', false, 3], ['e2e', false, 1]]) {
  const w = n.length * 8 + (fresh ? 46 : 28)
  out.push(`<rect x="${px}" y="12" width="${w}" height="30" rx="6" fill="${on ? '#3a3a3a' : 'none'}"/>`, text(px + 14, 32, n, 14, on ? '#fff' : '#a5a5a5', on ? 600 : 400))
  if (fresh) out.push(`<circle cx="${px + w - 18}" cy="27" r="9" fill="#a882ff"/>`, text(px + w - 18, 31, String(fresh), 11, '#1c1c1c', 700, 'text-anchor="middle"'))
  px += w + 8
}
out.push(text(ROOM - 24, 32, '4 new since yesterday', 13.5, '#c9c9c9', 400, 'text-anchor="end"'))
const fy = TALL - 56
out.push(`<rect x="20" y="${fy}" width="78" height="34" rx="7" fill="${L.export.color}"/>`, text(59, fy + 22, 'Here', 14, '#1c1c1c', 700, 'text-anchor="middle"'))
out.push(`<rect x="108" y="${fy}" width="116" height="34" rx="7" fill="#333"/>`, text(126, fy + 23, '−', 18, '#dadada'), text(166, fy + 22, '100 %', 12.5, '#dadada', 400, 'text-anchor="middle"'), text(200, fy + 23, '+', 18, '#dadada'))
// The whole of it, small.
const mx = ROOM - 330, my = TALL - 142
out.push(`<rect x="${mx}" y="${my}" width="310" height="122" rx="8" fill="#232323" stroke="#3f3f3f"/>`)
const small = [['paging', 200, 250], ['export', 226, 286], ['develop', 12, 298], ['r27', 90, 298], ['r26', 30, 298]]
small.forEach(([k, a, b], i) => { const y = my + 20 + i * 20; out.push(`<path d="M${mx + a} ${y}H${mx + b}" stroke="${L[k].color}" stroke-width="2.500"/>`); for (let q = a + 8; q < b; q += 13 + ((q * 7 + i * 5) % 17)) out.push(`<circle cx="${mx + q}" cy="${y}" r="3.200" fill="${L[k].color}"/>`) })
out.push(`<rect x="${mx + 196}" y="${my + 8}" width="104" height="104" rx="4" fill="#fff" opacity=".07"/><rect x="${mx + 196}" y="${my + 8}" width="104" height="104" rx="4" fill="none" stroke="#dadada"/>`)

const menu = ['Today', 'Tasks', 'Changes', 'Map', 'Wiki', 'Secrets'].map((n, i) => `<div class="n${n === 'Changes' ? ' on' : ''}">${n}</div>`).join('')
fs.writeFileSync(process.argv[2], `<!doctype html><meta charset=utf-8><style>*{box-sizing:border-box}body{margin:0;width:${WIDE}px;height:${TALL}px;display:flex;overflow:hidden;background:#1c1c1c;color:#dadada;font:400 14px/20px "Segoe UI"}text{font-family:"Segoe UI"}
.m{width:${MENU}px;background:#282828;border-right:1px solid #3f3f3f;padding:8px;display:flex;flex-direction:column}.n{height:31px;line-height:31px;padding:0 8px 0 32px;border-radius:4px;color:#b3b3b3}.on{background:#3a3a3a;color:#fff}
.c{width:${CHAT}px;background:#282828;border-left:1px solid #3f3f3f;padding:12px;display:flex;flex-direction:column;justify-content:flex-end}.in{border:1px solid #3f3f3f;border-radius:6px;background:#1c1c1c;height:66px;padding:9px 11px;color:#999}
main{width:${ROOM}px;background:radial-gradient(#2b2b2b 1px,transparent 1.200px) 0 0/24px 24px}</style>
<div class=m><div class="n" style="background:#333;margin-bottom:12px">Search</div>${menu}<div class=n style=margin-top:auto>Settings</div></div>
<main><svg width=${ROOM} height=${TALL}>${out.join('')}</svg></main><div class=c><div class=in>Write to the AI</div></div>`)
