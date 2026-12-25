// Finds what was agreed or is known and has no place on GitHub, and stops the work until it has one.
// Why: on 2026-12-25 the 88 ideas that held in the council of Today stood only in a file on this computer, although everything was to be
// tracked in GitHub issues (asked for on 2026-12-24 and again on 2026-12-25). A rule in a text did not prevent that, so this is a lock.
//
//   node tracked.mjs          lists everything that has no place; exit 1 when there is something
//   node tracked.mjs --hook   called by Claude Code before every command (PreToolUse in .claude/settings.json); exit 2 refuses it
//
// Kept in tools/tracking of the repository, and copied to .claude/hooks of the folder in which the work is done: there it reads
// docs/design/modules, where the councils write. The rule is step 8 of docs/PROCESS.md, the issue is #144.
//
// It cannot see a wish that was only said in the chat: for that remind.mjs speaks at every message. Tests: tracked_tests.mjs.
import { execFileSync } from 'node:child_process'
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const REPO = 'hmdfrds/tavern'
const MODULES = join(dirname(fileURLToPath(import.meta.url)), '..', '..', 'docs', 'design', 'modules')
const PLACES = ['built', 'planned', 'same as', 'replaced', 'left out', 'open']

// One council: `ideas` is its list as Markdown (a "### name" and below it "**held" or "**struck"), `places` says where each one went.
export function untrackedIdeas(module, ideas, places, issues) {
  const held = [...ideas.matchAll(/^### (.+)\n(?:(?!^### )[\s\S])*?^\*\*(held|struck)/gm)].filter(m => m[2] === 'held').map(m => m[1].trim())
  if (!held.length) return [`${module}: no idea that held was found in its list`]
  if (!places) return [`${module}: ${held.length} ideas held, and nothing says where they went (${module}-places.json)`]
  const all = []
  for (const name of held) {
    const p = places.ideas.find(i => i.name === name)
    if (!p || !PLACES.includes(p.place)) all.push(`${module}: "${name}" has no place`)
    else if (p.place === 'open' && !issues.has(p.number)) all.push(`${module}: "${name}" is open and has no issue`)
    else if (!String(p.where || '').trim()) all.push(`${module}: "${name}" is "${p.place}" without a proof or a reason`)
  }
  return all
}

// The text of a pull request: every known limit and everything that was not tried names an issue, or says "stays:" with the reason.
export function untrackedLimits(name, body) {
  const all = []
  const placed = s => /#\d+/.test(s) || /\bstays: \S/.test(s)
  if (!/\b(clos(e|es|ed)|fix(es|ed)?|resolves?|part of)\b[^\n]*#\d+/i.test(body)) all.push(`${name}: names no issue`)
  let inside = false
  for (const line of body.replace(/\r/g, '').split('\n')) {
    if (/^#+ /.test(line)) { inside = /limit|not (tried|tested|checked|run)|gaps?\b/i.test(line) && !placed(line); continue }
    const text = line.trim()
    const said = /\bnot (tried|tested|checked|run)( yet)?:/i.test(text) || /^known\b[^:]*:/i.test(text)
    // What stands further in belongs to the line above it.
    if ((inside && text && !/^\s/.test(line) && !text.endsWith(':') || said) && !placed(text)) all.push(`${name}: "${text.slice(0, 110)}" names no issue`)
  }
  return all
}

const gh = args => JSON.parse(execFileSync('gh', args, { encoding: 'utf8', maxBuffer: 64e6 }))

export function councils() {
  const issues = new Set(gh(['issue', 'list', '-R', REPO, '--state', 'all', '--limit', '1000', '--json', 'number']).map(i => i.number))
  if (!existsSync(MODULES)) throw Error(`the folder of the councils is not there: ${MODULES}`)
  const all = []
  for (const file of readdirSync(MODULES)) {
    const module = file.replace(/\.md$/, '')
    if (!file.endsWith('.md') || module === 'foundation' || module.endsWith('-ideas')) continue
    const [ideas, places] = [join(MODULES, `${module}-ideas.md`), join(MODULES, `${module}-places.json`)]
    if (!existsSync(ideas)) { all.push(`${module}: the design is there, and the list of its ideas is not (${module}-ideas.md)`); continue }
    all.push(...untrackedIdeas(module, readFileSync(ideas, 'utf8').replace(/\r/g, ''), existsSync(places) ? JSON.parse(readFileSync(places, 'utf8')) : null, issues))
  }
  return all
}

export const pulls = () => gh(['pr', 'list', '-R', REPO, '--state', 'open', '--limit', '200', '--json', 'number,body']).flatMap(p => untrackedLimits(`pull request #${p.number}`, p.body))

// Which check a tool call has to pass: none, only the councils (a new one starts), or everything (work is handed in or merged).
export function gate(tool, input) {
  if (tool === 'Workflow') return /module-council/.test(JSON.stringify(input)) && !input.resumeFromRunId ? 'councils' : ''
  if (/github.*__(create_pull_request|merge_pull_request)$/.test(tool)) return 'all'
  const command = String(input.command || '')
  return /\bgh(\.exe)?["']?\s+pr\s+(create|ready|merge)\b/.test(command) || /context=review\/independent/.test(command) ? 'all' : ''
}

// The text of a pull request that is about to be made stands in the command or in a file that it names.
export function bodyOf(input, cwd) {
  if (typeof input.body === 'string') return input.body
  const command = String(input.command || '')
  if (!/\bpr\s+create\b/.test(command)) return null
  const file = command.match(/(?:--body-file|-F)[ =]["']?([^"'\s]+)/)
  if (!file) return command
  const path = file[1].replace(/^\/([a-z])\//i, '$1:/')
  try { return readFileSync(resolve(cwd || '.', path), 'utf8') } catch { return `(${file[1]} could not be read: write the whole path)` }
}

function hook() {
  const { tool_name, tool_input = {}, cwd } = JSON.parse(readFileSync(0, 'utf8'))
  const kind = gate(tool_name, tool_input)
  if (!kind) return
  let found
  try {
    found = councils()
    if (kind === 'all') {
      found.push(...pulls())
      const body = bodyOf(tool_input, cwd)
      if (body !== null) found.push(...untrackedLimits('this pull request', body))
    }
  } catch (e) { found = [`The check could not run: ${e.message.split('\n')[0]}`] }
  if (!found.length) return
  console.error(`REFUSED. ${found.length} things have no place on GitHub. Give each one an issue, then try again:\n- ${found.slice(0, 40).join('\n- ')}${found.length > 40 ? `\n- and ${found.length - 40} more: node .claude/hooks/tracked.mjs` : ''}`)
  process.exitCode = 2
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  if (process.argv.includes('--hook')) hook()
  else {
    const found = [...councils(), ...pulls()]
    console.log(found.length ? `${found.length} without a place on GitHub:\n- ${found.join('\n- ')}` : 'Everything has a place on GitHub.')
    process.exitCode = found.length ? 1 : 0
  }
}
