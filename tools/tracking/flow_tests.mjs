// node --test flow_tests.mjs
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'
import { newPull } from './command.mjs'
import { against, leftOver, read } from './flow.mjs'

const pull = (number, more = {}) => ({ number, base: 'main', head: `${number}-x`, goes: true, ready: false, ...more })
const branch = (name, own = 1) => ({ name, own })
const base = command => newPull('Bash', { command })?.base

test('the mistake of 2026-12-25: finished pull requests on top of each other, and nobody merges', () => {
  const pile = { pulls: [pull(69, { ready: true, goes: false }), pull(70, { base: '69-x', ready: true, goes: false })], branches: [branch('69-x'), branch('70-x')] }
  const found = leftOver(pile)
  assert.equal(found.length, 3)
  assert.match(found[0], /#69 is finished and not in the main line/)
  assert.match(found[2], /#70 stands on top of "69-x"/)
  assert.match(against(pile, '70-x')[0], /on top of "70-x"/)
})

test('one that is at the review and goes in by itself is in order', () => assert.deepEqual(leftOver({ pulls: [pull(1)], branches: [branch('1-x')] }), []))

test('one that would wait for somebody to merge it is not', () => assert.match(leftOver({ pulls: [pull(1, { goes: false })], branches: [] })[0], /#1 will not go in by itself/))

test('a branch that is in the main line has to go', () => assert.match(leftOver({ pulls: [], branches: [branch('23-places', 0), branch('24-y')] }).join(), /^the branch "23-places"[^,]*$/))

test('three pieces at the most, with or without a pull request', () => {
  const state = { pulls: [pull(1), pull(2)], branches: [branch('1-x'), branch('2-x'), branch('3-x')] }
  assert.deepEqual(against(state, 'main'), [])
  state.branches.push(branch('4-x'))
  assert.match(against(state, 'main')[0], /4 pieces are open, and 3 are the most: #1, #2, "3-x", "4-x"/)
})

test('what GitHub answers is read', () => {
  const node = (state, auto) => ({ number: 7, baseRefName: 'main', headRefName: '7-x', autoMergeRequest: auto, commits: { nodes: [{ commit: { status: state && { context: state === 'none' ? null : { state } } } }] } })
  const of = (...nodes) => read({ data: { repository: { pullRequests: { nodes }, refs: { nodes: [{ name: 'main', compare: { behindBy: 0 } }, { name: '7-x', compare: { behindBy: 2 } }] } } } })
  assert.deepEqual(of(node('SUCCESS', { enabledAt: 'x' })), { pulls: [pull(7, { ready: true })], branches: [branch('7-x', 2)] })
  for (const state of [null, 'none', 'FAILURE', 'PENDING']) assert.deepEqual(of(node(state, null)).pulls, [pull(7, { goes: false })])
})

test('a new pull request is seen, with the branch it wants to go into', () => {
  for (const c of ['gh pr create -F a.md', 'gh pr new --base main', 'gh pr create -B main', 'x=$(gh pr create --base=main -F a.md)', 'gh api repos/o/r/pulls -f title=x -f base=main']) assert.equal(base(c), 'main', c)
  for (const c of ['gh pr create --base 90-today', 'cd x && gh -R o/r pr create -B 90-today -F a.md', 'gh api repos/o/r/pulls -f title=x -f base=90-today']) assert.equal(base(c), '90-today', c)
  for (const c of ['gh pr merge 1', 'gh pr list', 'git commit -m "gh pr create"', '']) assert.equal(base(c), undefined, c)
  assert.equal(newPull('mcp__claude_ai_github__create_pull_request', { base: 'x' }).base, 'x')
})

test('as a hook it lets an ordinary command through without a word', () => {
  const r = spawnSync(process.execPath, [fileURLToPath(new URL('./flow.mjs', import.meta.url)), '--hook'], { input: JSON.stringify({ tool_name: 'Bash', tool_input: { command: 'git status' } }), encoding: 'utf8' })
  assert.deepEqual([r.status, r.stdout, r.stderr], [0, '', ''])
})
