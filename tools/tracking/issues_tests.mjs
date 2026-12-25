// node --test issues_tests.mjs
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { readIssues, untidy } from './issues.mjs'

const issue = (number, more = {}) => ({ number, body: '- [ ] a\n- [x] b', lastEditedAt: null, milestone: { title: '1 Today' }, comments: { nodes: [] }, ...more })
const part = { number: 160, body: 'Part of #90 (step 1)', mergedAt: '2026-12-25T10:00:00Z' }

test('an issue with a step and something to do is in order', () => assert.deepEqual(untidy({ issues: [issue(90), issue(91, { body: 'no boxes' })], merged: [] }), []))

test('the 70 of 2026-12-25: an issue without a step is named', () => assert.match(untidy({ issues: [issue(90, { milestone: null })], merged: [] }).join(), /^issue #90 has no step[^,]*$/))

test('one with every point done has to be closed', () => assert.match(untidy({ issues: [issue(90, { body: '- [x] a\n* [X] b', comments: { nodes: [{ body: 'no boxes' }] } })], merged: [] }).join(), /^issue #90 has every point done[^,]*,[^,]*$/))

test('a point that is not done counts wherever it stands: further in, with a star, or in any comment', () => {
  const says = more => untidy({ issues: [issue(92, { body: '- [x] a', ...more })], merged: [] })
  assert.equal(says({}).length, 1)
  assert.equal(says({ body: '- [X] a' }).length, 1)
  assert.deepEqual(says({ body: '- [x] a\n  * [ ] b' }), [])
  assert.deepEqual(says({ comments: { nodes: [{ body: 'left over\n- [ ] b' }, { body: 'later words' }] } }), [])
  // Points only in a comment say nothing about the issue itself.
  assert.deepEqual(says({ body: 'no boxes', comments: { nodes: [{ body: '- [x] b' }] } }), [])
})

test('after a part went in, the issue says what is left', () => {
  const says = (more, merged = [part]) => untidy({ issues: [issue(90, more)], merged })
  assert.match(says({}).join(), /^a part of issue #90 went in with #160/)
  assert.equal(says({ lastEditedAt: '2026-12-25T09:59:59Z', comments: { nodes: [{ createdAt: '2026-12-24T00:00:00Z', body: '' }] } }).length, 1)
  assert.deepEqual(says({ lastEditedAt: '2026-12-25T10:00:01Z' }), [])
  assert.deepEqual(says({ comments: { nodes: [{ createdAt: '2026-12-24T00:00:00Z', body: '' }, { createdAt: '2026-12-25T10:00:01Z', body: '' }] } }), [])
  // Another issue, whose number only begins the same.
  assert.deepEqual(says({}, [{ ...part, body: 'Part of #901' }]), [])
})

// Without these words GitHub would answer something else, and every other test would still pass.
test('it asks for the open issues with all they say, and for what went in last', () => {
  let asked
  readIssues(query => { asked = query; return { data: { repository: { issues: { pageInfo: {}, nodes: [] }, pullRequests: { nodes: [] } } } } }, 'o', 'r')
  for (const words of ['issues(states:OPEN,first:100)', 'number body lastEditedAt milestone{title} comments(last:100){nodes{createdAt body}}', 'pullRequests(states:MERGED,first:20,orderBy:{field:UPDATED_AT,direction:DESC}){nodes{number body mergedAt}}']) assert.ok(asked.includes(words), words)
})

test('all pages of the list are read', () => {
  const asked = []
  const ask = query => { asked.push(query); const second = query.includes('after:"c1"'); return { data: { repository: { issues: { pageInfo: { hasNextPage: !second, endCursor: 'c1' }, nodes: [issue(second ? 2 : 1)] }, pullRequests: { nodes: [part] } } } } }
  const { issues, merged } = readIssues(ask, 'o', 'r')
  assert.deepEqual([issues.map(i => i.number), merged, asked.length], [[1, 2], [part], 2])
})
