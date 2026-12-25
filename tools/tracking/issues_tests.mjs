// node --test issues_tests.mjs
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { readIssues, untidy } from './issues.mjs'

const issue = (number, more = {}) => ({ number, body: '- [ ] a\n- [x] b', lastEditedAt: null, milestone: { title: '1 Today' }, comments: { nodes: [] }, ...more })
const part = { number: 160, body: 'Part of #90 (step 1)', mergedAt: '2026-12-25T10:00:00Z' }

test('an issue with a step and something to do is in order', () => assert.deepEqual(untidy({ issues: [issue(90), issue(91, { body: 'no boxes' })], merged: [] }), []))

test('the 70 of 2026-12-25: an issue without a step is named', () => assert.match(untidy({ issues: [issue(90, { milestone: null })], merged: [] }).join(), /^issue #90 has no step[^,]*$/))

test('one with every point done has to be closed', () => assert.match(untidy({ issues: [issue(90, { body: '- [x] a\n* [X] b' })], merged: [] }).join(), /^issue #90 has every point done[^,]*,[^,]*$/))

test('after a part went in, the issue says what is left', () => {
  const says = (more, merged = [part]) => untidy({ issues: [issue(90, more)], merged })
  assert.match(says({}).join(), /^a part of issue #90 went in with #160/)
  assert.equal(says({ lastEditedAt: '2026-12-25T09:59:59Z', comments: { nodes: [{ createdAt: '2026-12-24T00:00:00Z' }] } }).length, 1)
  assert.deepEqual(says({ lastEditedAt: '2026-12-25T10:00:01Z' }), [])
  assert.deepEqual(says({ comments: { nodes: [{ createdAt: '2026-12-25T10:00:01Z' }] } }), [])
  // Another issue, whose number only begins the same.
  assert.deepEqual(says({}, [{ ...part, body: 'Part of #901' }]), [])
})

test('all pages of the list are read', () => {
  const asked = []
  const ask = query => { asked.push(query); const second = query.includes('after:"c1"'); return { data: { repository: { issues: { pageInfo: { hasNextPage: !second, endCursor: 'c1' }, nodes: [issue(second ? 2 : 1)] }, pullRequests: { nodes: [part] } } } } }
  const { issues, merged } = readIssues(ask, 'o', 'r')
  assert.deepEqual([issues.map(i => i.number), merged, asked.length], [[1, 2], [part], 2])
})
