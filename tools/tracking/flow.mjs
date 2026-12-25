// Lets no finished work lie about: it goes into the main line by itself, its branch goes, and nothing new begins before that. Issue #155.
// Why: on 2026-12-25 eighteen finished pull requests, each on top of the one before, waited for a word that nobody had to give. The rule
// "the main session merges" stood in docs/PROCESS.md, and nothing counted what was waiting. So GitHub merges now, and this counts.
//
//   node flow.mjs          says what lies about; exit 1 when there is something
//   node flow.mjs --hook   called by Claude Code before every command (PreToolUse): refuses a new pull request that would pile up
//   node flow.mjs --stop   called when the AI wants to end its turn (Stop): sends it back once while finished work lies about
//   node flow.mjs --say    called at every message (UserPromptSubmit): says it, and nothing when all is well
//
// The way of a piece: a branch from the newest main line, one pull request to it, `gh pr merge <n> --auto --merge` at once, one review. With
// the mark "ready" GitHub merges it and deletes the branch. The rules are steps 2 to 6 of docs/PROCESS.md. Tests: flow_tests.mjs.
import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { newPull } from './command.mjs'

const [OWNER, NAME] = ['hmdfrds', 'workspace']
// One at the review, one that is written and one that waits for a computer. More was only a pile.
const MOST = 3

const QUERY = `{repository(owner:"${OWNER}",name:"${NAME}"){
  pullRequests(states:OPEN,first:100){nodes{number baseRefName headRefName autoMergeRequest{enabledAt} commits(last:1){nodes{commit{status{context(name:"review/independent"){state}}}}}}}
  refs(refPrefix:"refs/heads/",first:100){nodes{name compare(headRef:"main"){behindBy}}}}}`

// What GitHub answered, as { pulls, branches }. `own`: how many commits of a branch are not in the main line.
export function read({ data: { repository: r } }) {
  return {
    pulls: r.pullRequests.nodes.map(p => ({ number: p.number, base: p.baseRefName, head: p.headRefName, goes: !!p.autoMergeRequest, ready: p.commits.nodes[0]?.commit.status?.context?.state === 'SUCCESS' })),
    branches: r.refs.nodes.filter(b => b.name !== 'main').map(b => ({ name: b.name, own: b.compare.behindBy })),
  }
}

// What is done and lies about, or cannot go in by itself.
export function leftOver({ pulls, branches }) {
  const all = []
  for (const p of pulls) {
    if (p.ready) all.push(`#${p.number} is finished and not in the main line: gh pr merge ${p.number} --merge`)
    else if (!p.goes) all.push(`#${p.number} will not go in by itself: gh pr merge ${p.number} --auto --merge`)
    if (p.base !== 'main') all.push(`#${p.number} stands on top of "${p.base}" and not on the main line`)
  }
  for (const b of branches) if (b.own === 0) all.push(`the branch "${b.name}" is in the main line and still there: git push origin --delete ${b.name}`)
  return all
}

// What speaks against one more pull request to `base`.
export function against(state, base) {
  const heads = new Set(state.pulls.map(p => p.head))
  const open = [...state.pulls.map(p => `#${p.number}`), ...state.branches.filter(b => b.own > 0 && !heads.has(b.name)).map(b => `"${b.name}"`)]
  const all = leftOver(state)
  if (base !== 'main') all.unshift(`it would stand on top of "${base}": wait until that is in, and begin from the main line`)
  // Its own branch is on GitHub already.
  if (open.length > MOST) all.push(`${open.length} pieces are open, and ${MOST} are the most: ${open.join(', ')}`)
  return all
}

const ask = () => read(JSON.parse(execFileSync('gh', ['api', 'graphql', '-f', `query=${QUERY}`], { encoding: 'utf8', maxBuffer: 64e6 })))
const list = all => all.map(a => `\n- ${a}`).join('')

function refuse(all, words) { if (all.length) { console.error(`${words}${list(all)}`); process.exitCode = 2 } }

function main(how) {
  const input = how === '--hook' || how === '--stop' ? JSON.parse(readFileSync(0, 'utf8')) : {}
  if (how === '--hook') {
    const pull = newPull(input.tool_name, input.tool_input ?? {})
    if (!pull) return
    let all
    try { all = against(ask(), pull.base) } catch (e) { all = [`the check could not run: ${e.message.split('\n')[0]}`] }
    return refuse(all, 'REFUSED. No new pull request before this is in order:')
  }
  // Without GitHub nobody can merge, so nobody is held up either.
  let all
  try { all = leftOver(ask()) } catch (e) { return console.log(`What is open on GitHub could not be read: ${e.message.split('\n')[0]}`) }
  // Once for each turn: what cannot be put in order must not hold the AI for ever.
  if (how === '--stop') return input.stop_hook_active ? undefined : refuse(all, 'NOT DONE. Finished work lies about. Put it in order now, without asking anybody:')
  if (how === '--say') { if (all.length) console.log(`Finished work lies about (put it in order in this turn, without asking anybody):${list(all)}`); return }
  console.log(all.length ? `This lies about:${list(all)}` : 'Nothing finished lies about.')
  process.exitCode = all.length ? 1 : 0
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main(process.argv[2])
