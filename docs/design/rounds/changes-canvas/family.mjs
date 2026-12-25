// A drawing of Changes as a family tree (issue #208): parents above, children below, with made-up changes. node family.mjs <out.html>
import fs from 'node:fs'
const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;')
const MENU = 208, CHAT = 336, WIDE = 1920, TALL = 1080, ROOM = WIDE - MENU - CHAT
const W = 232, H = 84, STEP = 266, DOWN = 146, LEFT = 40, TOP = 96
const X = c => LEFT + c * STEP, Y = r => TOP + r * DOWN, CX = c => X(c) + W / 2
const L = {
  r26: { col: 0, color: '#44cf6e', name: 'release/2026.11', far: 'cloud' },
  r27: { col: 1, color: '#53dfdd', name: 'release/2027.01', far: 'cloud' },
  develop: { col: 2, color: '#a882ff', name: 'develop', far: 'cloud' },
  paging: { col: 3, color: '#fa99cd', name: 'paging', far: 'cloud' },
  export: { col: 4, color: '#e0de71', name: 'export-csv', far: 'laptop' },
}
const PEOPLE = { Ana: '#e9973f', Ben: '#4c9be8', Mira: '#d16ba5', You: '#e0de71' }
// Simple outlines, drawn for this picture, in a square of 16.
const ICON = {
  laptop: 'M3 3.5h10v7H3zM1.5 13h13', cloud: 'M4.5 12.5a3 3 0 0 1-.3-6A4 4 0 0 1 12 6.6a3 3 0 0 1-.4 5.9z',
  data: 'M3 4c0-2 10-2 10 0v8c0 2-10 2-10 0zM3 4c0 2 10 2 10 0M3 8c0 2 10 2 10 0', shield: 'M8 1.8l5 2v4c0 3.5-2.5 5.5-5 6.5-2.5-1-5-3-5-6.5v-4z',
  plug: 'M5.5 2v3.5M10.5 2v3.5M3.5 5.5h9v2a4.5 4.5 0 0 1-9 0zM8 12v2.5', ai: 'M8 2l1.5 4.5L14 8l-4.5 1.5L8 14l-1.5-4.5L2 8l4.5-1.5z',
  pencil: 'M3 13l.6-2.8L11 2.8 13.2 5l-7.4 7.4z', merge: 'M4 2.5v3c0 3 4 2.500 4 5.500v3M12 2.500v3c0 3-4 2.500-4 5.500',
}
const icon = (n, x, y, color, s = 1) => `<path transform="translate(${x} ${y}) scale(${s})" d="${ICON[n]}" fill="none" stroke="${color}" stroke-width="${1.4 / s}" stroke-linejoin="round" stroke-linecap="round"/>`
const text = (x, y, s, size, color, weight = 400, more = '') => `<text x="${x}" y="${y}" font-size="${size}" font-weight="${weight}" fill="${color}" ${more}>${esc(s)}</text>`
const under = [], over = []

// From the foot of a parent to the head of a child; the corner is round. `at`: how high the line goes across.
const bond = (from, to, color, { at = null, dash = '' } = {}) => {
  const [a, r] = from, [b, q] = to, x1 = CX(a), y1 = Y(r) + H, x2 = CX(b), y2 = Y(q), m = at ?? y1 + 22, k = 12, s = Math.sign(x2 - x1)
  const d = s === 0 ? `M${x1} ${y1}V${y2}` : `M${x1} ${y1}V${m - k}q0 ${k} ${s * k} ${k}H${x2 - s * k}q${s * k} 0 ${s * k} ${k}V${y2}`
  under.push(`<path d="${d}" stroke="${color}" stroke-width="3" fill="none" ${dash}/>`)
}
const box = (l, r, title, who, when, { icons = [], here = false, open = false, fresh = false } = {}) => {
  const x = X(L[l].col), y = Y(r), color = L[l].color
  if (here) over.push(`<rect x="${x - 7}" y="${y - 7}" width="${W + 14}" height="${H + 14}" rx="16" fill="${color}" opacity=".16"/>`)
  over.push(`<rect x="${x}" y="${y}" width="${W}" height="${H}" rx="10" fill="${here ? '#33321f' : '#282828'}" stroke="${here ? color : open ? '#8a8a8a' : '#454545'}" stroke-width="${here ? 2 : 1}" ${open ? 'stroke-dasharray="5 4"' : ''}/>`)
  if (!open) over.push(`<path d="M${x + 10} ${y}H${x + W - 10}" stroke="${color}" stroke-width="4" stroke-linecap="round"/>`)
  const rows = ['']
  for (const w of title.split(' ')) { if ((rows.at(-1) + ' ' + w).length > 29) rows.push(w); else rows[rows.length - 1] = (rows.at(-1) + ' ' + w).trim() }
  rows.slice(0, 2).forEach((s, i) => over.push(text(x + 14, y + 25 + i * 18, s, 14, '#e6e6e6', 600)))
  over.push(`<circle cx="${x + 23}" cy="${y + H - 17}" r="9" fill="${PEOPLE[who]}"/>`, text(x + 23, y + H - 13, who[0], 11, '#1c1c1c', 700, 'text-anchor="middle"'))
  over.push(text(x + 38, y + H - 13, who, 12.5, '#c9c9c9'), text(x + 43 + who.length * 7.2, y + H - 13, when, 12.5, '#8f8f8f'))
  icons.forEach(([n, col], i) => over.push(icon(n, x + W - 28 - i * 22, y + H - 26, col)))
  if (fresh) over.push(`<circle cx="${x + W - 2}" cy="${y + 2}" r="6" fill="#a882ff" stroke="#1c1c1c" stroke-width="3"/>`)
}
// The same change on another branch: smaller, for it says nothing new.
const twin = (l, r, title) => {
  const x = X(L[l].col), y = Y(r), color = L[l].color
  over.push(`<rect x="${x}" y="${y}" width="${W}" height="46" rx="10" fill="#222" stroke="${color}" stroke-opacity=".6"/><circle cx="${x + 22}" cy="${y + 23}" r="10" fill="${color}"/><path d="M${x + 17.5} ${y + 23}l3 3.2 6-6.5" stroke="#1c1c1c" stroke-width="2.2" fill="none" stroke-linecap="round" stroke-linejoin="round"/>`, text(x + 40, y + 20, title, 12.5, '#c9c9c9'), text(x + 40, y + 36, 'same fix as in develop', 11.5, '#8f8f8f'))
}
const c = L, col = l => c[l].col
bond([2, 0], [2, 1], c.develop.color); bond([2, 0], [0, 3], c.r26.color)
bond([2, 1], [2, 2], c.develop.color); bond([2, 1], [1, 3], c.r27.color); bond([2, 1], [3, 2], c.paging.color)
bond([2, 2], [2, 3], c.develop.color); bond([2, 2], [4, 3], c.export.color)
bond([2, 3], [2, 4], c.develop.color); bond([2, 4], [2, 5], c.develop.color)
bond([4, 3], [4, 4], c.export.color); bond([4, 4], [4, 5], c.export.color, { dash: 'stroke-dasharray="2 8" stroke-linecap="round"' })
// A merge has two parents.
under.push(`<path d="M${CX(3)} ${Y(2) + H}V${Y(5) - 34}q0 12 -12 12H${CX(2) + 52}q-12 0 -12 12V${Y(5)}" stroke="${c.paging.color}" stroke-width="3" fill="none"/>`)
under.push(`<path d="M${CX(0)} ${Y(3) + 46}V${Y(4)}" stroke="${c.r26.color}" stroke-width="3"/><path d="M${CX(1)} ${Y(3) + 46}V${Y(4)}" stroke="${c.r27.color}" stroke-width="3"/>`)

box('develop', 0, 'Orders have a status', 'Ben', 'Tue 15:02')
box('develop', 1, 'Keep drafts for 30 days', 'Ana', 'Wed 16:20', { icons: [['data', '#e9973f']] })
box('develop', 2, 'Orders fail on an empty address', 'Ben', 'Wed 17:05')
box('paging', 2, 'Lists have pages of 50 rows', 'Mira', 'Wed 17:40')
twin('r26', 3, 'Orders fail on an empty…'); twin('r27', 3, 'Orders fail on an empty…')
box('develop', 3, 'Round prices per line', 'Ben', 'Thu 09:48', { fresh: true })
box('export', 3, 'Export for the order list', 'You', 'Thu 09:12', { icons: [['ai', '#a882ff'], ['plug', '#53dfdd']] })
box('r26', 4, 'Longer timeout for the export', 'Ana', 'Thu 10:05', { fresh: true })
twin('r27', 4, 'Round prices per line')
box('develop', 4, 'Only editors may delete an order', 'Ana', 'Thu 10:22', { icons: [['shield', '#fb464c']], fresh: true })
box('export', 4, 'Leave out empty columns', 'You', 'Thu 10:31', { icons: [['ai', '#a882ff']], here: true })
box('develop', 5, 'Paging is merged', 'Mira', 'Thu 10:40', { icons: [['merge', '#fa99cd']], fresh: true })
box('export', 5, '4 files not committed', 'You', 'Thu 10:50', { icons: [['pencil', '#c9c9c9']], open: true })

const chip = (l, r) => {
  const b = c[l], w = 38 + b.name.length * 7.4, x = CX(b.col) - w / 2, y = Y(r) - 34
  over.push(`<rect x="${x}" y="${y}" width="${w}" height="24" rx="12" fill="#1c1c1c" stroke="${b.color}"/>`, icon(b.far, x + 10, y + 5, b.color, 0.9), text(x + 29, y + 16.5, b.name, 13, b.color, 600))
}
chip('develop', 0); chip('r26', 3); chip('r27', 3); chip('paging', 2); chip('export', 3)
const hx = CX(4)
over.push(`<rect x="${hx - 52}" y="${Y(4) - 41}" width="104" height="25" rx="12.5" fill="${c.export.color}"/>`, text(hx, Y(4) - 24, 'You are here', 13, '#1c1c1c', 700, 'text-anchor="middle"'), `<path d="M${hx - 6} ${Y(4) - 17}h12l-6 8z" fill="${c.export.color}"/>`)
let px = 20
for (const [n, on, fresh] of [['backend', true, 0], ['ui', false, 3], ['e2e', false, 1]]) {
  const w = n.length * 8 + (fresh ? 46 : 28)
  over.push(`<rect x="${px}" y="12" width="${w}" height="30" rx="6" fill="${on ? '#3a3a3a' : 'none'}"/>`, text(px + 14, 32, n, 14, on ? '#fff' : '#a5a5a5', on ? 600 : 400))
  if (fresh) over.push(`<circle cx="${px + w - 18}" cy="27" r="9" fill="#a882ff"/>`, text(px + w - 18, 31, String(fresh), 11, '#1c1c1c', 700, 'text-anchor="middle"'))
  px += w + 8
}
over.push(text(ROOM - 24, 32, '4 new since yesterday', 13.5, '#c9c9c9', 400, 'text-anchor="end"'))
const fy = TALL - 56
over.push(`<rect x="20" y="${fy}" width="78" height="34" rx="7" fill="${c.export.color}"/>`, text(59, fy + 22, 'Here', 14, '#1c1c1c', 700, 'text-anchor="middle"'))
over.push(`<rect x="108" y="${fy}" width="116" height="34" rx="7" fill="#333"/>`, text(126, fy + 23, '−', 18, '#dadada'), text(166, fy + 22, '100 %', 12.5, '#dadada', 400, 'text-anchor="middle"'), text(200, fy + 23, '+', 18, '#dadada'))

const menu = ['Today', 'Tasks', 'Changes', 'Map', 'Wiki', 'Secrets'].map(n => `<div class="n${n === 'Changes' ? ' on' : ''}">${n}</div>`).join('')
fs.writeFileSync(process.argv[2], `<!doctype html><meta charset=utf-8><style>*{box-sizing:border-box}body{margin:0;width:${WIDE}px;height:${TALL}px;display:flex;overflow:hidden;background:#1c1c1c;color:#dadada;font:400 14px/20px "Segoe UI"}text{font-family:"Segoe UI"}
.m{width:${MENU}px;background:#282828;border-right:1px solid #3f3f3f;padding:8px;display:flex;flex-direction:column}.n{height:31px;line-height:31px;padding:0 8px 0 32px;border-radius:4px;color:#b3b3b3}.on{background:#3a3a3a;color:#fff}
.c{width:${CHAT}px;background:#282828;border-left:1px solid #3f3f3f;padding:12px;display:flex;flex-direction:column;justify-content:flex-end}.in{border:1px solid #3f3f3f;border-radius:6px;background:#1c1c1c;height:66px;padding:9px 11px;color:#999}
main{width:${ROOM}px;background:radial-gradient(#2b2b2b 1px,transparent 1.2px) 0 0/24px 24px}</style>
<div class=m><div class="n" style="background:#333;margin-bottom:12px">Search</div>${menu}<div class=n style=margin-top:auto>Settings</div></div>
<main><svg width=${ROOM} height=${TALL}>${under.join('')}${over.join('')}</svg></main><div class=c><div class=in>Write to the AI</div></div>`)
