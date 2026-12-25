// Lets no finished work lie about: it goes into the main line by itself, its branch goes, and nothing new begins before that. Issue #155.
// Why: on 2026-12-25 eighteen finished pull requests, each on top of the one before, waited for a word that nobody had to give. The rule
// "the main session merges" stood in docs/PROCESS.md, and nothing counted what was waiting. So GitHub merges now, and this counts.
//
//   node flow.mjs          says what lies about; exit 1 when there is something
//   node flow.mjs --hook   called by Claude Code before every command (PreToolUse): refuses a new pull request that would pile up
//   node flow.mjs --stop   called when the AI wants to end its turn (Stop): sends it back once while finished work lies about
//   node flow.mjs --say    called at every message (UserPromptSubmit): says it, and nothing when all is well
// The last two and the first one also look at the open issues (issues.mjs, #157).
//
// The way of a piece: a branch from the newest main line, one pull request to it, `gh pr merge <n> --auto --merge` at once, one review. With
// the mark "ready" GitHub merges it and deletes the branch. The rules are steps 2 to 6 of docs/PROCESS.md. Tests: flow_tests.mjs.
import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { newPulls } from './command.mjs'
import { readIssues, untidy } from './issues.mjs'

const [OWNER, NAME] = ['hmdfrds', 'workspace']
// One at the review, one that is written and one that waits for a computer. More was only a pile.
const MOST = 3
// Longer than a slow answer (2 s on 2026-12-25), shorter than anybody waits. Without it a dead network held the command for ever.
const WAIT = 20_000

const QUERY = `{repository(owner:"${OWNER}",name:"${NAME}"){
  pullRequests(states:OPEN,first:100){nodes{number baseRefName headRefName autoMergeRequest{enabledAt} commits(last:1){nodes{commit{status{context(name:"review/independent"){state}}}}}}}
  refs(refPrefix:"refs/heads/",first:100){nodes{name compare(headRef:"main"){behindBy aheadBy}}}}}`
// Which branches lie in `head`, and the commits of it and of the pull requests that the main line does not have.
const INSIDE = (head, pulls) => `{repository(owner:"${OWNER}",name:"${NAME}"){refs(refPrefix:"refs/heads/",first:100){nodes{name compare(headRef:"${head}"){behindBy}}}
  ref(qualifiedName:"refs/heads/main"){${[['own', head], ...pulls.map(p => [`p${p.number}`, p.head])].map(([as, name]) => `${as}:compare(headRef:"${name}"){commits(first:100){nodes{oid}}}`).join(' ')}}}}`

// What GitHub answered, as { pulls, branches }. `own`: how many commits of a branch are not in the main line; `old`: how many of the
// main line are not in the branch. A branch without both was only just made.
export function read({ data: { repository: r } }) {
  return {
    pulls: r.pullRequests.nodes.map(p => ({ number: p.number, base: p.baseRefName, head: p.headRefName, goes: !!p.autoMergeRequest, ready: p.commits.nodes[0]?.commit.status?.context?.state === 'SUCCESS' })),
    branches: r.refs.nodes.filter(b => b.name !== 'main').map(b => ({ name: b.name, own: b.compare.behindBy, old: b.compare.aheadBy })),
  }
}

// The branches whose work a branch would bring along, although it is not in the main line: all of a branch lies in it, or a part of a pull
// request does. The part, because the lower one goes on after a review, and then not all of it lies in the upper one (seen on 2026-12-25).
export function inside({ data: { repository: { refs, ref } } }, head, { branches, pulls }) {
  const commits = as => ref[as].commits.nodes.map(c => c.oid), own = new Set(commits('own'))
  const whole = refs.nodes.filter(b => b.compare.behindBy === 0 && branches.some(a => a.name === b.name && a.own > 0)).map(b => b.name)
  const parts = pulls.filter(p => commits(`p${p.number}`).some(c => own.has(c))).map(p => p.head)
  return [...new Set([...whole, ...parts])].filter(name => name !== head)
}

// What is done and lies about, or cannot go in by itself.
export function leftOver({ pulls, branches }) {
  const all = []
  for (const p of pulls) {
    if (p.ready) all.push(`#${p.number} is finished and not in the main line: gh pr merge ${p.number} --merge`)
    else if (!p.goes) all.push(`#${p.number} will not go in by itself: gh pr merge ${p.number} --auto --merge`)
    if (p.base !== 'main') all.push(`#${p.number} stands on top of "${p.base}" and not on the main line`)
  }
  for (const b of branches) if (b.own === 0 && b.old > 0) all.push(`the branch "${b.name}" is in the main line and still there: git push origin --delete ${b.name}`)
  return all
}

// More pieces at once than there may be: the pull requests, and the branches without one.
export function tooMany({ pulls, branches }) {
  const heads = new Set(pulls.map(p => p.head))
  const open = [...pulls.map(p => `#${p.number}`), ...branches.filter(b => b.own > 0 && !heads.has(b.name)).map(b => `"${b.name}"`)]
  return open.length > MOST ? [`${open.length} pieces are open, and ${MOST} are the most: ${open.join(', ')}. Bring one in before anything new begins`] : []
}

// What speaks against these new pull requests. `ask` gets a query and gives what GitHub answers.
function against(pulls, ask) {
  if (pulls.length > 1) return ['one pull request in one command, or only the first could be looked at']
  const { base, head, unread } = pulls[0]
  if (unread) return ['this way cannot be read: gh pr create --base main --head <branch> --body-file <file>']
  if (base !== 'main') return [`it would stand on top of "${base}" and not on the main line: wait until that is in`]
  if (!head) return ['it does not say which branch: --head <branch>']
  const state = read(ask(QUERY))
  if (!state.branches.some(b => b.name === head)) return [`the branch "${head}" is not on GitHub: push it first, in a command of its own`]
  const all = leftOver(state)
  for (const b of inside(ask(INSIDE(head, state.pulls)), head, state)) all.unshift(`it would bring "${b}" along, which is not in the main line: wait until that is in`)
  // Only pull requests count here: handing a branch in is the way out when there are too many.
  if (state.pulls.length >= MOST) all.push(`${state.pulls.length} pull requests are open, and ${MOST} are the most: ${state.pulls.map(p => `#${p.number}`).join(', ')}`)
  return all
}

const github = query => JSON.parse(execFileSync('gh', ['api', 'graphql', '-f', `query=${query}`], { encoding: 'utf8', maxBuffer: 64e6, timeout: WAIT }))
const list = all => all.map(a => `\n- ${a}`).join('')
const why = e => e.message.split('\n')[0]

// What this script says and with which code it ends. Claude Code refuses the command, or goes on with the turn, at code 2.
export function answer(how, input, ask) {
  const refuse = (all, words) => all.length ? { code: 2, err: words + list(all) } : { code: 0 }
  if (how === '--hook') {
    const pulls = newPulls(input.tool_name, input.tool_input ?? {})
    if (!pulls.length) return { code: 0 }
    let all
    try { all = against(pulls, ask) } catch (e) { all = [`the check could not run: ${why(e)}`] }
    return refuse(all, 'REFUSED. No new pull request before this is in order:')
  }
  // Once for each turn: what cannot be put in order must not hold the AI for ever.
  if (how === '--stop' && input.stop_hook_active) return { code: 0 }
  // Without GitHub nobody can merge, so nobody is held up either.
  let state, issues = [], unread = []
  try { state = read(ask(QUERY)) } catch (e) { return { code: 0, out: `What is open on GitHub could not be read: ${why(e)}` } }
  // Asked on its own, so that a finished pull request is still named when the issues cannot be read. That alone holds nobody up.
  try { issues = untidy(readIssues(ask, OWNER, NAME)) } catch (e) { unread = [`the open issues could not be read: ${why(e)}`] }
  if (how === '--stop') return refuse([...leftOver(state), ...issues], 'NOT DONE. Finished work lies about. Put it in order now, without asking anybody:')
  const all = [...leftOver(state), ...tooMany(state), ...issues, ...unread]
  if (how === '--say') return { code: 0, out: all.length ? `Finished work lies about (put it in order in this turn, without asking anybody):${list(all)}` : '' }
  return { code: all.length ? 1 : 0, out: all.length ? `This lies about:${list(all)}` : 'Nothing finished lies about.' }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const how = process.argv[2]
  const { code, out, err } = answer(how, how === '--hook' || how === '--stop' ? JSON.parse(readFileSync(0, 'utf8')) : {}, github)
  if (out) console.log(out)
  if (err) console.error(err)
  process.exitCode = code
}
