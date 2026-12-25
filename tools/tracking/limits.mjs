// Reads the text of a pull request: which known limits, and which things that were not tried, name no issue. Issue #144, step 8 of
// docs/PROCESS.md. Tests: tracked_tests.mjs, one for each way in which the review of 2026-12-25 got a gap through.
const VERBS = '(tried|tested|checked|run|verified|done|built)'
const TITLE = new RegExp(`\\bknown\\b|\\blimits\\b|\\blimitations?\\b|\\bgaps?\\b|\\buntested\\b|\\bstill open\\b|\\bnot( yet)? ${VERBS}\\b`, 'i')
const BEGINS = new RegExp(`^(\\*\\*)?(untested|not( yet)? ${VERBS})\\b`, 'i')
const SAYS = new RegExp(`\\bnot( yet)? ${VERBS}( yet)?:|^known\\b[^:]*:`, 'i')

// `issues` are the numbers that exist: "#99999", a colour or the number of a pull request is no place.
export const names = (text, issues) => [...text.matchAll(/(?:#|\/issues\/)(\d+)\b/g)].some(m => issues.has(Number(m[1])))
const placed = (text, issues) => names(text, issues) || /\bstays: \S+ \S+/.test(text)

// A heading is "## Title", a line that is wholly bold, or a line that is underlined. Bold stands below every other one.
function heading(line, next) {
  const hash = line.match(/^(#+) +(.+)/)
  if (hash) return { level: hash[1].length, title: hash[2] }
  if (/^\*\*[^*]+\*\*:?$/.test(line.trim())) return { level: 7, title: line.trim() }
  // A line below a point of a list or a table is a rule, and no heading is made of it.
  if (/^\s*[^\s|*+-]/.test(line) && !/^\s*\d+[.)] /.test(line) && /^(=+|-{3,})$/.test(next ?? '')) return { level: next[0] === '=' ? 1 : 2, title: line }
  return null
}

// The text as items: { text, inside, children }. What is wrapped is one item, what stands further in belongs to the item above it.
function items(body) {
  const lines = body.replace(/\r/g, '').replace(/<!--[\s\S]*?-->/g, '').replace(/^ *(```|~~~)[\s\S]*?^ *\1 *$/gm, '').split('\n')
  const all = []
  let inside = 0, open = null, top = 0
  lines.forEach((line, at) => {
    const h = heading(line, lines[at + 1])
    if (h) {
      if (!inside || h.level <= inside) inside = TITLE.test(h.title) ? h.level : 0
      open = null
      return
    }
    const text = line.trim()
    if (!text || /^(=+|-{3,}|\|[\s:|-]+\|?)$/.test(text)) { open = null; return }
    const bullet = line.match(/^(\s*)([-*+]|\d+[.)]) +(.*)/)
    const indent = bullet ? bullet[1].length : 0
    const row = text.startsWith('|')
    if (row && /^\|[\s:|-]+\|?$/.test((lines[at + 1] ?? '').trim())) return
    if (!bullet && !row && open) { open.text += ` ${text}`; return }
    const item = { text: bullet ? bullet[3] : text, inside: inside > 0, bullet: !!bullet, children: [] }
    const parent = all.at(-1)
    if (bullet && parent?.bullet && indent > top) parent.children.push(item)
    else { all.push(item); top = indent }
    open = row ? null : item
  })
  return all
}

export function untrackedLimits(name, body, issues) {
  const all = []
  if (!body.split('\n').some(l => /\b(clos(e|es|ed)|fix(es|ed)?|resolves?|part of)\b/i.test(l) && names(l, issues))) all.push(`${name}: names no issue`)
  const list = items(body)
  list.forEach((item, at) => {
    const meant = i => item.inside || BEGINS.test(i.text) || SAYS.test(i.text)
    // "These are known:" above a list is no limit of its own. "None" says that there is none.
    if (!item.bullet && item.text.endsWith(':') && list[at + 1]?.bullet || /^none( so far| known| yet)?[.!]?$/i.test(item.text)) return
    if (placed(item.text, issues)) return
    const left = item.children.filter(c => meant(c) && !placed(c.text, issues))
    if (item.children.length && !left.length && item.children.some(meant)) return
    for (const i of left.length ? left : [item]) if (meant(i)) all.push(`${name}: "${i.text.slice(0, 110)}" names no issue`)
  })
  return all
}
