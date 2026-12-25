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
// limits.mjs reads the texts of the pull requests, command.mjs the commands. A wish that was only said in the chat is not seen: for that
// remind.mjs speaks at every message. Tests: tracked_tests.mjs.
import { execFileSync } from 'node:child_process'
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { bodyOf, gate } from './command.mjs'
import { untrackedLimits } from './limits.mjs'

const REPO = 'hmdfrds/workspace'
const MODULES = join(dirname(fileURLToPath(import.meta.url)), '..', '..', 'docs', 'design', 'modules')
const PLACES = ['built', 'planned', 'same as', 'replaced', 'left out', 'open']

// One council: `ideas` is its list as Markdown (a "### name" and below it "**held" or "**struck"), `places` says where each one went.
export function untrackedIdeas(module, ideas, places, issues) {
  const held = [...ideas.matchAll(/^### (.+)\n(?:(?!^### )[\s\S])*?^\*\*(held|struck)/gm)].filter(m => m[2] === 'held').map(m => m[1].trim())
  if (!held.length) return [`${module}: no idea that held was found in its list`]
  if (!places) return [`${module}: ${held.length} ideas held, and nothing says where they went (${module}-places.json)`]
  const all = []
  for (const name of new Set(held)) {
    const of = places.ideas.filter(i => i.name === name), many = held.filter(h => h === name).length
    if (of.length < many) all.push(`${module}: "${name}" has no place${many > 1 ? `, or only one for ${many} ideas of this name` : ''}`)
    for (const p of of) {
      if (!PLACES.includes(p.place)) all.push(`${module}: "${name}" has no place that is known: "${p.place}"`)
      else if (p.place === 'open' && !issues.has(p.number)) all.push(`${module}: "${name}" is open and has no issue`)
      else if (!String(p.where || '').trim()) all.push(`${module}: "${name}" is "${p.place}" without a proof or a reason`)
    }
  }
  return all
}

// All councils of a folder. One of the three files of a module is enough to miss the others: on 2026-12-25 only the design was there.
export function councils(folder, issues) {
  if (!existsSync(folder)) throw Error(`the folder of the councils is not there: ${folder}`)
  const files = readdirSync(folder)
  const modules = new Set(files.map(f => f.match(/^(.+?)(-ideas\.md|-places\.json|\.md)$/)?.[1]).filter(m => m && m !== 'foundation'))
  const read = file => files.includes(file) ? readFileSync(join(folder, file), 'utf8').replace(/\r/g, '') : null
  return [...modules].flatMap(module => {
    const [ideas, places] = [read(`${module}-ideas.md`), read(`${module}-places.json`)]
    return ideas === null ? [`${module}: there was a council, and the list of its ideas is not there (${module}-ideas.md)`] : untrackedIdeas(module, ideas, places && JSON.parse(places), issues)
  })
}

const gh = args => JSON.parse(execFileSync('gh', args, { encoding: 'utf8', maxBuffer: 64e6 }))
const issuesThere = () => new Set(gh(['issue', 'list', '-R', REPO, '--state', 'all', '--limit', '5000', '--json', 'number']).map(i => i.number))
const pulls = issues => gh(['pr', 'list', '-R', REPO, '--state', 'open', '--limit', '500', '--json', 'number,body']).flatMap(p => untrackedLimits(`pull request #${p.number}`, p.body, issues))

function hook() {
  const { tool_name, tool_input = {}, cwd } = JSON.parse(readFileSync(0, 'utf8'))
  const kind = gate(tool_name, tool_input)
  if (!kind) return
  let found
  try {
    const issues = issuesThere()
    found = councils(MODULES, issues)
    if (kind === 'all') {
      found.push(...pulls(issues))
      const body = bodyOf(tool_name, tool_input, cwd)
      if (body?.unreadable !== undefined) found.push(`this pull request: its text could not be read (${body.unreadable}). Write the file in a command before this one, and give its whole path`)
      else if (body) found.push(...untrackedLimits('this pull request', body.text, issues))
    }
  } catch (e) { found = [`The check could not run: ${e.message.split('\n')[0]}`] }
  if (!found.length) return
  console.error(`REFUSED. ${found.length} without a place on GitHub. Give each one an issue, then try again:\n- ${found.slice(0, 40).join('\n- ')}${found.length > 40 ? `\n- and ${found.length - 40} more: node tracked.mjs` : ''}`)
  process.exitCode = 2
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  if (process.argv.includes('--hook')) hook()
  else {
    const issues = issuesThere(), found = [...councils(MODULES, issues), ...pulls(issues)]
    console.log(found.length ? `${found.length} without a place on GitHub:\n- ${found.join('\n- ')}` : 'Everything has a place on GitHub.')
    process.exitCode = found.length ? 1 : 0
  }
}
