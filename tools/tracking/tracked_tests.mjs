// node --test tracked_tests.mjs
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'
import { bodyOf, gate, untrackedIdeas, untrackedLimits } from './tracked.mjs'

const IDEAS = '# Today\n\n## Round 1\n\n### One key\n\nWhat it does.\n\n**held.** Why.\n\n### Picture\n\nText.\n\n**held, in a smaller form.** Why.\n\n### Bad one\n\nText.\n\n**struck.** Why.\n'
const at = (name, place, more = {}) => ({ name, place, where: 'pkg/x.blood:3', ...more })

test('the mistake of 2026-12-25: ideas held, and nothing says where they went', () => {
  assert.match(untrackedIdeas('today', IDEAS, null, new Set())[0], /2 ideas held/)
})

test('every idea that held needs a place, an open one an issue that exists, and each a reason', () => {
  const found = p => untrackedIdeas('today', IDEAS, { ideas: p }, new Set([107]))
  assert.deepEqual(found([at('One key', 'built'), at('Picture', 'open', { number: 107 })]), [])
  assert.match(found([at('One key', 'built')])[0], /"Picture" has no place/)
  assert.match(found([at('One key', 'built'), at('Picture', 'open')])[0], /no issue/)
  assert.match(found([at('One key', 'built'), at('Picture', 'open', { number: 999 })])[0], /no issue/)
  assert.match(found([at('One key', 'later'), at('Picture', 'left out')])[0], /"One key" has no place/)
  assert.match(found([at('One key', 'built'), { name: 'Picture', place: 'left out', where: ' ' }])[0], /without a proof/)
})

test('a list that cannot be read is no list without faults', () => assert.equal(untrackedIdeas('today', 'nothing', { ideas: [] }, new Set()).length, 1))

test('a limit without an issue is found, in its section and in a sentence', () => {
  const body = 'Closes #5.\n\n## Known limits\n\n- Slow with 10,000 files.\n- No Kustomize (#103).\n- Only on Windows. stays: the clipboard of Linux is another job.\n\nNot seen are:\n- one (#1)\n  - a detail of it\n\n## Tests\n\nAll passed. Not tried: a real mouse.\nIt was not tried in a hurry.\n'
  assert.deepEqual(untrackedLimits('x', body), ['x: "- Slow with 10,000 files." names no issue', 'x: "All passed. Not tried: a real mouse." names no issue'])
  assert.deepEqual(untrackedLimits('x', 'Part of #5.\n\n## Known limits (#6)\n\n- Slow.\n'), [])
  assert.deepEqual(untrackedLimits('x', 'No issue here.'), ['x: names no issue'])
})

test('what hands work in is checked, and other commands are not held up', () => {
  for (const c of ['gh pr create -F a.md', 'cd x && gh pr ready 90', 'gh  pr merge 69 --merge', 'gh api repos/a/statuses/1 -f context=review/independent']) assert.equal(gate('Bash', { command: c }), 'all', c)
  for (const c of ['gh pr list', 'gh pr edit 90 -F a.md', 'gh issue create', 'git push', '']) assert.equal(gate('Bash', { command: c }), '', c)
  assert.equal(gate('mcp__claude_ai_github__merge_pull_request', {}), 'all')
  assert.equal(gate('Workflow', { scriptPath: 'C:/x/module-council.js' }), 'councils')
  assert.equal(gate('Workflow', { scriptPath: 'C:/x/module-council.js', resumeFromRunId: 'wf_1' }), '')
  assert.equal(gate('Workflow', { name: 'idea-council' }), '')
})

test('the text of a new pull request is found', () => {
  assert.equal(bodyOf({ command: 'gh pr create --body "Closes #1"' }), 'gh pr create --body "Closes #1"')
  assert.match(bodyOf({ command: 'gh pr create -F /c/none/here.md' }), /could not be read/)
  assert.equal(bodyOf({ command: 'gh pr merge 1' }), null)
  assert.equal(bodyOf({ body: 'Closes #1' }), 'Closes #1')
})

test('as a hook it lets an ordinary command through without a word', () => {
  const r = spawnSync(process.execPath, [fileURLToPath(new URL('./tracked.mjs', import.meta.url)), '--hook'], { input: JSON.stringify({ tool_name: 'Bash', tool_input: { command: 'git status' } }), encoding: 'utf8' })
  assert.deepEqual([r.status, r.stdout, r.stderr], [0, '', ''])
})
