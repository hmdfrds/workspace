// The instruments on cases whose answer is known: node --test judge.test.mjs. No opencode is needed.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { FAULTS, judge } from './judge.mjs'
import { stand } from './kit/screen.mjs'
import { NOTICE, answer } from './kit/standin.mjs'

const good = { asked: 0, stillOpen: 0, weEnded: 0, lost: false, orders: [{ name: 'newer', where: 'stands', stands: 1, asked: 1, outcome: 'succeeded' }], othersGoOn: [true, true], fieldsChanged: [], screen: { samples: 9, wrong: [] } }
const kind = 'typed in opencode', ask = { row: 'C', rounds: 2, only: [kind] }
const line = (round, m = {}, more = {}) => ({ row: 'C', kind, round, fault: '', version: '2.6.4', reached: true, why: '', m: { ...good, ...m }, ...more })
const says = (r, code, ...words) => { assert.equal(r.code, code, r.text.join('\n')); for (const w of words) assert.ok(r.text.join('\n').includes(w), `"${w}" is missing in:\n${r.text.join('\n')}`) }

test('all right', () => says(judge([line(0), line(1)], ask), 0, 'GREEN', '2 of 2'))
test('one rule in one round', () => says(judge([line(0), line(1, { asked: 1 })], ask), 1, 'BROKEN: nothing is asked for stopped work after the promise. 1 rounds: "typed in opencode" 1'))
test('an order that stands twice, was not asked, or was interrupted', () => { for (const x of [{ stands: 2 }, { asked: 0 }, { outcome: 'interrupted' }]) says(judge([line(0), line(1, { orders: [{ ...good.orders[0], ...x }] })], ask), 1, 'each newer order stands once') })
test('no round, too few, and a whole kind that is missing', () => { says(judge([], ask), 2, '0 of 2'); says(judge([line(0)], ask), 2, '1 of 2'); says(judge([line(0), line(1)], { ...ask, only: undefined }), 2, '"correction": 0 of 2'); says(judge([], { ...ask, rounds: 0 }), 2, 'zero rounds') })
test('a round without its condition is no pass', () => says(judge([line(0), line(1, { orders: [] }, { reached: false, why: 'nothing was at work' })], ask), 2, '1 of 2', 'nothing was at work'))
test('what is wrong in such a round is still wrong', () => says(judge([line(0), line(1), line(2, { orders: [], lost: true }, { reached: false, why: 'too early' })], ask), 1, 'an order is never lost'))
test('a start that failed', () => says(judge([line(0), line(1), line(2, {}, { reached: false, m: undefined, broke: 'opencode did not start' })], ask), 2, 'opencode did not start'))
test('something that was not measured', () => { const x = line(1); delete x.m.othersGoOn; says(judge([line(0), x], ask), 2, 'not measured: the others go on') })
test('nobody else was there', () => says(judge([line(0), line(1, { othersGoOn: [] })], ask), 1, 'the others go on'))
test('lines of another run', () => { says(judge([line(0), line(1)], { ...ask, expect: '2.7.0' }), 2, 'something else'); says(judge([line(0), line(1)], { ...ask, fault: 'g' }), 2, 'something else') })
test('lines of the other way, and lines from before there were two', () => { const b = [line(0, {}, { way: 'B' }), line(1, {}, { way: 'B' })]; says(judge(b, ask), 2, 'something else'); says(judge(b, { ...ask, way: 'B' }), 0, 'GREEN'); says(judge([line(0), line(1)], { ...ask, way: 'B' }), 2, 'something else') })
test('a planted fault: seen, not seen, red for another reason, and a trial that broke', () => {
  const f = (m, more) => line(1, m, { fault: 'h', ...more }), h = { ...ask, fault: 'h' }, first = line(0, {}, { fault: 'h' })
  says(judge([first, f({ stillOpen: 1 })], h), 0, 'RED AS PLANTED'); says(judge([first, f({})], h), 1, 'was not noticed')
  says(judge([first, f({ stillOpen: 1, othersGoOn: [false] })], h), 1, 'more red than belongs to it'); says(judge([first], h), 2, 'NO RESULT')
  for (const x of Object.values(FAULTS)) assert.ok(x.red && !x.also.includes(x.red) && !x.also.includes(undefined))
})
test('the exit codes of the program, and a file that is not there', () => {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), 'judge-')), f = path.join(d, 'x.jsonl'), run = file => spawnSync(process.execPath, [fileURLToPath(new URL('judge.mjs', import.meta.url)), '--row', 'C', '--rounds', '1', '--only', kind, file]).status
  try { fs.writeFileSync(f, JSON.stringify(line(0))); assert.equal(run(f), 0); fs.writeFileSync(f, JSON.stringify(line(0, { asked: 2 }))); assert.equal(run(f), 1); fs.writeFileSync(f, ''); assert.equal(run(f), 2); assert.equal(run(f + 'x'), 2) } finally { fs.rmSync(d, { recursive: true }) }
})

test('the stand-in answers by the last words', () => {
  const u = content => ({ role: 'user', content }), a = { role: 'assistant', content: 'word1' }, report = u('<background-result kind="shell">done</background-result>')
  assert.deepEqual(answer([u('x SLOW 30')]), { slow: 30 }); assert.deepEqual(answer([u('x TOOLS 2 subagent {"a":1} (o1)')]), { tool: 'subagent', times: 2, args: '{"a":1}' })
  assert.deepEqual(answer([u('x SLOW 30 AGAIN 7'), a, u(NOTICE)]), { slow: 7 }); assert.deepEqual(answer([u('x SLOW 30'), u(NOTICE)]), { say: 'I go on.' })
  assert.deepEqual(answer([u('x SLOW 30'), a, u('new')]), { say: 'Reply to: new' }); assert.equal(answer([a, u('TOOL shell {}'), report]).tool, 'shell'); assert.ok(answer([u('SLOW 9'), a, report]).say)
  assert.ok(answer([u('Update the existing checkpoint. Return only the structured summary in the requested format. SLOW 3')]).say.startsWith('## Objective'))
})
test('the words of the screen', () => {
  const c = { s: 'S', stop: 0, pause: 0, go: 0, orders: [] }, top = (busy, idle) => ({ time: { busy, idle } }), at = more => stand({ ready: true, c, top: top(1, 2), active: {}, helpers: [], inbox: [], guard: { due: 0, works: 0 }, up: 0, now: 5000, ...more })
  assert.equal(at({}), 'Ended'); assert.equal(at({ ready: false }), 'Not known'); assert.equal(at({ active: { S: 1 } }), 'At work'); assert.equal(at({ helpers: [{ id: 'H', ...top(1, 0) }], active: { H: 1 } }), 'Its helper works')
  assert.equal(at({ top: top(3, 2) }), 'Starting again'); assert.equal(at({ top: top(3, 2), now: 20000 }), 'Cut off'); assert.equal(at({ helpers: [{ id: 'H', ...top(3, 0) }] }), 'Starting again'); assert.equal(at({ helpers: [{ id: 'H', ...top(1, 0) }], top: top(4, 5) }), 'Ended'); assert.equal(at({ inbox: [1] }), 'Waits at opencode')
  const s = { ...c, stop: 9, press: { told: 0, disk: 0 } }; assert.equal(at({ c: s }), 'Stopping'); assert.equal(at({ c: { ...s, press: { told: 1 } } }), 'Stopped'); assert.equal(at({ c: { ...s, press: { told: 1 } }, active: { S: 1 } }), 'Stopping'); assert.equal(at({ c: s, guard: { due: 9, works: 0 } }), 'Ended'); assert.equal(at({ c: { ...c, pause: 5 } }), 'Paused')
})
