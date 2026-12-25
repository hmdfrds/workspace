// node --test flow_tests.mjs
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'
import { newPulls } from './command.mjs'
import { answer, leftOver, read, tooMany } from './flow.mjs'

const pull = (number, more = {}) => ({ number, base: 'main', head: `${number}-x`, goes: true, ready: false, ...more })
const branch = (name, own = 1, old = 3) => ({ name, own, old })

// GitHub as these tests want it: `along` are the branches whose commits are all in the one that is handed in, `part` those of which it has one.
const github = ({ pulls = [], branches = [], along = [], part = [], issues = [] }) => query => ({ data: { repository: /issues\(/.test(query) ? { issues: { pageInfo: {}, nodes: issues }, pullRequests: { nodes: [] } } : /pullRequests/.test(query) ? {
  pullRequests: { nodes: pulls.map(p => ({ number: p.number, baseRefName: p.base, headRefName: p.head, autoMergeRequest: p.goes ? { enabledAt: 'x' } : null, commits: { nodes: [{ commit: { status: p.ready ? { context: { state: 'SUCCESS' } } : null } }] } })) },
  refs: { nodes: [{ name: 'main', compare: { behindBy: 0, aheadBy: 0 } }, ...branches.map(b => ({ name: b.name, compare: { behindBy: b.own, aheadBy: b.old } }))] },
} : { refs: { nodes: [{ name: 'main', compare: { behindBy: 0 } }, ...branches.map(b => ({ name: b.name, compare: { behindBy: along.includes(b.name) || query.includes(`own:compare(headRef:"${b.name}")`) ? 0 : 2 } }))] },
  ref: { own: { commits: { nodes: [{ oid: 'mine' }, { oid: 'old' }] } }, ...Object.fromEntries(pulls.map(p => [`p${p.number}`, { commits: { nodes: [{ oid: part.includes(p.head) ? 'old' : `of ${p.head}` }, { oid: 'repair' }] } }])) } } } })
const dead = () => { throw new Error('no network\nmore') }
const hook = (command, state) => answer('--hook', { tool_name: 'Bash', tool_input: { command } }, typeof state === 'function' ? state : github(state))
const HAND_IN = 'gh pr create --base main --head 9-new -F a.md'
const NEW = branch('9-new')

test('the mistake of 2026-12-25: finished pull requests on top of each other, and nobody merges', () => {
  const pile = { pulls: [pull(69, { ready: true, goes: false }), pull(70, { base: '69-x', ready: true, goes: false })], branches: [branch('69-x'), branch('70-x'), NEW] }
  const found = leftOver(pile)
  assert.equal(found.length, 3)
  assert.match(found[0], /#69 is finished and not in the main line/)
  assert.match(found[2], /#70 stands on top of "69-x"/)
  const { code, err } = hook(HAND_IN, pile)
  assert.equal(code, 2)
  assert.match(err, /REFUSED[^]*#69 is finished/)
})

test('one that is at the review and goes in by itself is in order', () => assert.deepEqual(leftOver({ pulls: [pull(1)], branches: [branch('1-x')] }), []))

test('one that would wait for somebody to merge it is not', () => assert.match(leftOver({ pulls: [pull(1, { goes: false })], branches: [] })[0], /#1 will not go in by itself/))

test('a branch that is in the main line has to go, and one that was only just made does not', () => {
  assert.match(leftOver({ pulls: [], branches: [branch('23-places', 0), branch('24-y'), branch('25-new', 0, 0)] }).join(), /^the branch "23-places"[^,]*$/)
})

test('a branch from the newest main line may be handed in', () => assert.deepEqual(hook(HAND_IN, { pulls: [pull(1), pull(2)], branches: [branch('1-x'), branch('2-x'), NEW] }), { code: 0 }))

test('work of another branch does not come along, whatever the pull request aims at', () => {
  const state = { branches: [branch('8-under'), NEW], along: ['8-under'] }
  assert.match(hook(HAND_IN, state).err, /it would bring "8-under" along/)
  assert.match(hook('gh pr create --base 8-under --head 9-new', state).err, /on top of "8-under"/)
  // The lower one went on after its review: only a part of it lies in the upper one.
  const moved = { pulls: [pull(8, { head: '8-under' })], branches: [branch('8-under'), NEW] }
  assert.match(hook(HAND_IN, { ...moved, part: ['8-under'] }).err, /^REFUSED[^\n]*\n- it would bring "8-under" along[^\n]*$/)
  assert.deepEqual(hook(HAND_IN, moved), { code: 0 })
  // The lower one itself is not held up by the one above it, which has no pull request.
  assert.deepEqual(hook('gh pr create -H 8-under', { branches: [branch('8-under'), branch('9-upper')] }), { code: 0 })
  // Merged meanwhile: it lies in both.
  assert.deepEqual(hook(HAND_IN, { branches: [branch('8-under', 0, 0), NEW], along: ['8-under'] }), { code: 0 })
})

test('three at the most', () => {
  const pulls = [pull(1), pull(2), pull(3)], branches = [branch('1-x'), branch('2-x'), branch('3-x')]
  assert.match(hook(HAND_IN, { pulls, branches: [...branches, NEW] }).err, /3 pull requests are open, and 3 are the most: #1, #2, #3/)
  assert.deepEqual(tooMany({ pulls, branches }), [])
  assert.match(tooMany({ pulls: pulls.slice(1), branches: [...branches, NEW] })[0], /4 pieces are open, and 3 are the most: #2, #3, "1-x", "9-new"/)
})

test('too many branches can still be handed in, or there would be no way out', () => assert.deepEqual(hook(HAND_IN, { branches: [branch('1-x'), branch('2-x'), branch('3-x'), branch('4-x'), NEW] }), { code: 0 }))

test('what cannot be looked at is refused', () => {
  assert.match(hook('gh pr create -F a.md', { branches: [NEW] }).err, /which branch: --head/)
  assert.match(hook('git push -u origin 9-new && gh pr create -H 9-new', { branches: [] }).err, /"9-new" is not on GitHub: push it first/)
  assert.match(hook('gh pr create -H "$b"', { branches: [NEW] }).err, /"\$b" is not on GitHub/)
  assert.match(hook(`${HAND_IN}; gh pr create -B 8-under -H 9-new`, { branches: [NEW] }).err, /one pull request in one command/)
  for (const c of ['gh api repos/o/r/pulls -f title=x -f base=main', 'gh api repos/o/r/pulls --input a.json', "gh api graphql -f query='mutation{createPullRequest(input:{})}'"]) assert.match(hook(c, { branches: [NEW] }).err, /cannot be read/, c)
  assert.match(hook(HAND_IN, dead).err, /could not run: no network$/)
  assert.equal(hook(HAND_IN, dead).code, 2)
})

test('the end of a turn is held up once for finished work, and never without GitHub', () => {
  const state = { pulls: [pull(1, { ready: true })], branches: [branch('1-x')] }
  assert.equal(answer('--stop', {}, github(state)).code, 2)
  assert.match(answer('--stop', {}, github(state)).err, /NOT DONE[^]*#1 is finished/)
  assert.deepEqual(answer('--stop', { stop_hook_active: true }, github(state)), { code: 0 })
  assert.equal(answer('--stop', {}, dead).code, 0)
  assert.equal(answer('--stop', {}, github({ branches: ['1', '2', '3', '4'].map(n => branch(n)) })).code, 0)
})

test('each message says what lies about, and nothing when all is well', () => {
  const said = state => answer('--say', {}, typeof state === 'function' ? state : github(state))
  assert.match(said({ branches: [branch('1-x', 0)] }).out, /the branch "1-x" is in the main line/)
  assert.match(said({ branches: ['1', '2', '3', '4'].map(n => branch(n)) }).out, /4 pieces are open/)
  assert.deepEqual(said({ branches: [NEW] }), { code: 0, out: '' })
  assert.match(said(dead).out, /could not be read: no network$/)
  assert.equal(answer(undefined, {}, github({ branches: [branch('1-x', 0)] })).code, 1)
  assert.equal(answer(undefined, {}, github({})).code, 0)
})

test('the open issues are looked at too, but they hold up no pull request', () => {
  const issues = [{ number: 7, body: '', milestone: null, comments: { nodes: [] } }], state = github({ branches: [NEW], issues })
  assert.match(answer('--stop', {}, state).err, /NOT DONE[^]*issue #7 has no step/)
  assert.match(answer('--say', {}, state).out, /issue #7 has no step/)
  assert.deepEqual(hook(HAND_IN, state), { code: 0 })
})

test('issues that cannot be read hide no finished pull request, and alone they send nobody back', () => {
  const half = state => query => /issues\(/.test(query) ? dead() : github(state)(query)
  const finished = half({ pulls: [pull(1, { ready: true })] })
  assert.match(answer('--stop', {}, finished).err, /#1 is finished/)
  assert.match(answer('--say', {}, finished).out, /#1 is finished[^]*the open issues could not be read: no network$/)
  assert.deepEqual(answer('--stop', {}, half({})), { code: 0 })
})

test('a new pull request is seen, with the branch it goes into and the one it comes from', () => {
  const of = command => newPulls('Bash', { command })
  for (const c of ['gh pr create -H 9-new', 'gh pr new --base main --head=9-new', 'gh pr create -B main -H9-new', 'x=$(gh pr create --base=main -dH 9-new -F a.md)', 'nohup gh pr create -H 9-new', 'cmd /c gh pr create -H 9-new', 'nohup bash -c "gh pr create -H 9-new"', "wsl -e bash -lc 'gh pr create -H 9-new'"]) assert.deepEqual(of(c), [{ base: 'main', head: '9-new' }], c)
  for (const c of ['gh pr create --base 90-today', 'cd x && gh -R o/r pr create -B90-today -F a.md', 'gh pr create -dB 90-today', 'gh pr create -dB90-today']) assert.deepEqual(of(c), [{ base: '90-today', head: '' }], c)
  for (const c of ['gh pr merge 1', 'gh pr list', 'gh pr create --help', 'git commit -m "gh pr create"', 'echo gh pr create', 'gh api --method GET repos/o/r/pulls -f state=all', '']) assert.deepEqual(of(c), [], c)
  assert.deepEqual(newPulls('mcp__claude_ai_github__create_pull_request', { base: 'x', head: 'hmdfrds:9-new' }), [{ base: 'x', head: '9-new' }])
})

test('as a hook it lets an ordinary command through without a word', () => {
  const r = spawnSync(process.execPath, [fileURLToPath(new URL('./flow.mjs', import.meta.url)), '--hook'], { input: JSON.stringify({ tool_name: 'Bash', tool_input: { command: 'git status' } }), encoding: 'utf8' })
  assert.deepEqual([r.status, r.stdout, r.stderr], [0, '', ''])
})

// The real script with a gh that is not there: its answer reaches Claude Code as an exit code and as text.
test('as a hook it refuses with code 2, and at the end of a turn it hears that it has spoken already', () => {
  const run = (how, input) => spawnSync(process.execPath, [fileURLToPath(new URL('./flow.mjs', import.meta.url)), how], { input: JSON.stringify(input), encoding: 'utf8', env: { PATH: '' } })
  const r = run('--hook', { tool_name: 'Bash', tool_input: { command: HAND_IN } })
  assert.equal(r.status, 2)
  assert.match(r.stderr, /REFUSED[^]*could not run/)
  assert.match(run('--stop', {}).stdout, /could not be read/)
  assert.equal(run('--stop', { stop_hook_active: true }).stdout, '')
})
