// node --test tracked_tests.mjs
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'
import { bodyOf, gate } from './command.mjs'
import { untrackedLimits } from './limits.mjs'
import { councils, untrackedIdeas } from './tracked.mjs'

const IDEAS = '# Today\n\n## Round 1\n\n### One key\n\nWhat it does.\n\n**held.** Why.\n\n### Picture\n\nText.\n\n**held, in a smaller form.** Why.\n\n### Bad one\n\nText.\n\n**struck.** Why.\n'
const at = (name, place, more = {}) => ({ name, place, where: 'pkg/x.blood:3', ...more })
const THERE = new Set([1, 5, 6, 103])
const limits = body => untrackedLimits('x', `Closes #5.\n\n${body}`, THERE)
const bash = command => gate('Bash', { command })
const text = command => bodyOf('Bash', { command }, '.')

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
  assert.match(untrackedIdeas('x', IDEAS + IDEAS, { ideas: [at('One key', 'built'), at('Picture', 'built')] }, THERE)[0], /only one for 2 ideas/)
})

test('a list that cannot be read is no list without faults', () => assert.equal(untrackedIdeas('today', 'nothing', { ideas: [] }, new Set()).length, 1))

test('one file of a council is enough to miss the others', () => {
  const folder = mkdtempSync(join(tmpdir(), 'tracked-'))
  try {
    writeFileSync(join(folder, 'foundation.md'), 'x')
    assert.deepEqual(councils(folder, THERE), [])
    writeFileSync(join(folder, 'map-ideas.md'), IDEAS.replaceAll('\n', '\r\n'))
    writeFileSync(join(folder, 'wiki-places.json'), '{"ideas":[]}')
    writeFileSync(join(folder, 'tasks.md'), 'x')
    assert.deepEqual(councils(folder, THERE).map(f => f.slice(0, 22)).sort(), ['map: 2 ideas held, and', 'tasks: there was a cou', 'wiki: there was a coun'])
    assert.throws(() => councils(join(folder, 'none'), THERE), /not there/)
  } finally { rmSync(folder, { recursive: true }) }
})

test('a limit without an issue is found, in its section and in a sentence', () => {
  assert.deepEqual(limits('## Known limits\n\n- Slow with 10,000 files.\n- No Kustomize (#103).\n- Only on Windows. stays: the clipboard of Linux is another job.\n\nNot seen are:\n- one (#1)\n  - a detail of it\n\n## Tests\n\nAll passed. Not tried: a real mouse.\n\nIt was not tried in a hurry.'),
    ['x: "Slow with 10,000 files." names no issue', 'x: "All passed. Not tried: a real mouse." names no issue'])
  assert.deepEqual(untrackedLimits('x', 'No issue here.', THERE), ['x: names no issue'])
  assert.deepEqual(untrackedLimits('x', 'Closes https://github.com/a/b/issues/5', THERE), [])
})

test('a limit is found however its section is written', () => {
  for (const title of ['## Known limits (see #6)', '**Known limits**', 'Known limits\n---', '## Still open', '## Untested', '## Not done', '## Known issues', '## Limitations', '## Not yet tested', '## Not verified', '## What is not checked', '## Known limits\r\n\r\n### On Windows', '## Known limits\n\n```\n# a comment\n```'])
    assert.equal(limits(`${title}\n\n- Slow.`).length, 1, title)
  for (const line of ['  - Slow.', '- These two:\n  - slow\n  - heavy (#1)', '- Slow:', '1. Slow.', '| Slow | yes |', 'Slow, and it\ngoes on.', '- Slow.\n---', '- None of it was tried.', '- None works on Linux.']) assert.equal(limits(`## Known limits\n\n${line}`).length, 1, line)
  for (const line of ['- Slow (#99999).', '- Slow, colour #000000.', '- Slow. stays: -']) assert.equal(limits(`## Known limits\n\n${line}`).length, 1, line)
  assert.equal(limits('## Tests\n\n- Not tried with a real mouse.').length, 1)
})

test('what is no limit is let through', () => {
  for (const body of ['## Known limits\n\nNone.', '## Known limits\n\n<!-- What is slow? -->\n\nNone known.', '## Known limits\n\n- Slow, and the reason\n  stands in #6.', '## Known limits\n\n| What | Where |\n|---|---|\n| Slow | #6 |', '## Known limits\n\n- Two, both in #6:\n  - slow\n  - heavy',
    '## The limit of 100 rows is gone\n\n- It is fast.', '## Known limits\n\n- Slow (#6).\n\n## Decision\n\nNone', '## Known limits\n\n### On Windows\n\n- Slow (#6).\n\n## Proof\n\n- All of it.']) assert.deepEqual(limits(body), [], body)
})

test('what hands work in is checked', () => {
  for (const c of ['gh pr create -F a.md', 'cd x && gh pr ready 90', 'gh  pr merge 69 --merge', 'gh api repos/a/statuses/1 -f context=review/independent', 'gh -R o/r pr merge 9', 'gh pr -R o/r merge 9', 'gh pr --repo=o/r merge 9', 'gh api -X PUT repos/o/r/pulls/9/merge',
    'gh.cmd pr merge 9', '"C:/Program Files/gh.exe" pr merge 9', 'gh pr new', 'gh api repos/a/statuses/1 -f context="review/independent"', 'for n in 1 2; do gh pr merge $n; done', 'GH_TOKEN=x gh pr merge 1', 'bash -c "cd x; gh pr merge 1"', 'gh \\\n  pr merge 1', 'x=$(gh pr create -F a.md)', 'gh api repos/o/r/pulls -f title=x', "# it's ready\ngh pr merge 9", 'timeout 600 gh pr merge 9', '$r = gh pr merge 9', 'URL="$(gh pr create --fill)"']) assert.equal(bash(c), 'all', c)
  assert.equal(gate('mcp__claude_ai_github__merge_pull_request', {}), 'all')
  assert.equal(gate('Workflow', { scriptPath: 'C:/x/module-council.js' }), 'councils')
})

test('other commands are not held up, also when they only speak of it', () => {
  for (const c of ['gh pr list', 'gh pr edit 90 -F a.md', 'gh pr view 9 --json body', 'gh issue create', 'gh api repos/o/r/pulls', 'git push', '', 'grep "gh pr merge" a.md', 'git commit -m "it stops gh pr create; gh pr merge too"', "cat > a.md <<'E'\ngh pr create\ncontext=review/independent\nE", 'echo gh pr merge 1', '# gh pr merge 1', "git commit -m '$(gh pr merge 1)'"]) assert.equal(bash(c), '', c)
  assert.equal(gate('Workflow', { scriptPath: 'C:/x/module-council.js', resumeFromRunId: 'wf_1' }), '')
  assert.equal(gate('Workflow', { name: 'idea-council' }), '')
})

test('the text of a new pull request is found', () => {
  const folder = mkdtempSync(join(tmpdir(), 'tracked '))
  try {
    const file = join(folder, 'my body.md').replaceAll('\\', '/')
    writeFileSync(file, 'Closes #1')
    assert.deepEqual(text(`git commit -F other.md && gh pr create --title "the -F flag" -F "${file}"`), { text: 'Closes #1' })
    assert.deepEqual(text(`gh pr create --body-file="${file}"`), { text: 'Closes #1' })
  } finally { rmSync(folder, { recursive: true }) }
  assert.deepEqual(text('gh pr create --body "Closes #1"'), { text: 'Closes #1' })
  assert.match(text("gh pr create --body \"$(cat <<'E'\nCloses #1\nE\n)\"").text, /Closes #1/)
  assert.match(text("gh pr create --body-file - <<'E'\nCloses #1\nE").text, /Closes #1/)
  assert.deepEqual(text("gh pr create --body @'\nCloses #1\nIt doesn't matter.\n'@ --draft"), { text: "Closes #1\nIt doesn't matter." })
  assert.deepEqual(text('gh pr create --body "$(cat body.md)"'), { unreadable: '$(cat body.md)' })
  assert.deepEqual(text('gh pr create --body $body'), { unreadable: '$body' })
  assert.deepEqual(text('gh pr create --fill'), { text: '' })
  assert.deepEqual(text('gh pr create -F /c/none/here.md'), { unreadable: '/c/none/here.md' })
  assert.deepEqual(text('gh pr create -F $F'), { unreadable: '$F' })
  assert.equal(text('gh pr merge 1'), null)
  assert.deepEqual(bodyOf('mcp__github__create_pull_request', { body: 'Closes #1' }), { text: 'Closes #1' })
  assert.deepEqual(bodyOf('mcp__github__create_pull_request', {}), { text: '' })
})

test('as a hook it lets an ordinary command through without a word', () => {
  const r = spawnSync(process.execPath, [fileURLToPath(new URL('./tracked.mjs', import.meta.url)), '--hook'], { input: JSON.stringify({ tool_name: 'Bash', tool_input: { command: 'git status' } }), encoding: 'utf8' })
  assert.deepEqual([r.status, r.stdout, r.stderr], [0, '', ''])
})
