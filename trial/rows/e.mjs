// Row E of round 1, section 19: Enter in the first moment after the start of opencode, X ms after its first answer. Section 12, second choice: --way A, the order leaves at once; --way B, it is parked until the cut work is taken up.
// In one round Lead is at work, one has two helpers that are cut, and in one a correction waits. Also with 30 conversations in 10 folders, and with plain `serve`.
// Right: each order stands once and is answered, and the AI is told to go on with the cut work as well (not with plain `serve`, which takes up nothing).
import fs from 'node:fs'
import path from 'node:path'
import { newId } from '../kit/opencode.mjs'
import { NOTICE, sleep, trial, until } from '../kit/trial.mjs'

// A turn that is told to go on answers at once here (again: 0), or the new order would wait behind it for half a minute.
const works = { slow: 300, again: 0 }

/** What the AI heard of this conversation since the start. */
const heard = (r, name, back) => ({ toldToGoOn: r.ai.asked(name, back).some(x => x.text.includes(NOTICE)), helpersTakenUp: r.ai.asked(name, back).filter(x => x.text.includes('Dig SLOW') && !x.text.includes('Helpers TOOLS')).length })

/** An order that waits for plain `serve` is released after 10 s, and is answered after that. */
const LONG = 25000

const at = (ms, service) => ({ service, async round(r) {
  const made = await r.scene('none', ['none', 'none', 'none']), kinds = ['cut work', 'cut helpers', 'a correction waits'], turn = made.map((_, i) => kinds[(i + r.n) % 3])
  await Promise.all(made.map((c, i) => r.work(c, turn[i] === 'cut helpers' ? 'helpers' : 'plain', works)))
  const i = turn.indexOf('a correction waits'), o = await r.window.order(made[i], 'Correction', { correction: true }), waited = await r.window.look(made[i], o), atWork = made.map(c => r.ai.working(c.name).length)
  await r.oc.kill(); await r.oc.start(); const back = r.oc.up; if (service) for (const c of made) r.cutAt[c.name] = back; await sleep(ms)
  // Half of the corrections are left to opencode, which takes them along with the cut work; the others are taken out and given again at once (the third choice of section 12).
  const given = await Promise.all(made.map(async (c, k) => { const order = r.window.order(c, 'Brand-new'); if (k === i && r.half()) await r.window.decide(c, o); return order }))
  const conversations = []
  for (const [k, c] of made.entries()) {
    const orders = [{ name: 'brand-new', after: given[k].sent - back, ...await r.window.result(c, given[k], LONG) }]; if (k === i) orders.push({ name: 'correction', again: r.half(), ...await r.window.result(c, o, LONG) })
    await until(() => heard(r, c.name, back).helpersTakenUp >= (service && turn[k] === 'cut helpers' ? 2 : 0), 5000); conversations.push({ kind: turn[k], orders, ...heard(r, c.name, back) })
  }
  return { why: atWork.some(x => !x) ? 'not all were at work when opencode was killed' : waited !== 'waits' ? 'the correction did not wait' : '', conversations }
} })

/** Our three in the folder of the workspace, and three of the person in each of nine other folders, which have no guard. One in each folder gets an order at once. */
const many = ms => ({ async round(r) {
  const made = await r.scene('none', ['none', 'none', 'none']), theirs = []
  await Promise.all(made.map(c => r.work(c, 'plain', { ...works, slow: 900 })))
  // opencode loads each folder at its first conversation, so nine at once; the work is long enough that the first one still goes on when the last one begins
  await Promise.all(Array.from({ length: 9 }, async (_, f) => { const directory = path.join(r.oc.home, `folder ${f}`); fs.mkdirSync(directory, { recursive: true }); for (let k = 0; k < 3; k++) { const c = { name: `theirs-${r.number}-${f}-${k}`, s: newId('ses'), stop: 0, newer: [] }; await r.oc.make(c.s, { directory }); await r.oc.prompt(c.s, { id: newId('msg'), text: `${c.name} Plain SLOW 900` }); theirs.push(c) } }))
  const atWork = await until(() => theirs.every(c => r.ai.working(c.name).length), 60000); if (!atWork) return { why: 'not all 30 were at work' }
  const first = [made[r.n % 3], ...theirs.filter(c => c.name.endsWith('-0'))]
  await r.oc.kill(); await r.oc.start(); const back = r.oc.up; for (const c of made) r.cutAt[c.name] = back; await sleep(ms)
  const given = await Promise.all(first.map(async c => { if (c.orders) return r.window.order(c, 'Brand-new'); const o = { id: newId('msg'), mark: `(${c.name} brand-new)`, words: 'Brand-new', stop: 0 }; await r.window.send(c, o); return o }))
  const conversations = []; for (const [k, c] of first.entries()) conversations.push({ kind: 'cut work', orders: [{ name: 'brand-new', after: given[k].sent - back, ...await r.window.result(c, given[k], LONG) }], ...heard(r, c.name, back) })
  const rest = [...made, ...theirs].filter(c => !first.includes(c)); await until(() => rest.every(c => heard(r, c.name, back).toldToGoOn), 15000)
  for (const c of theirs) await r.oc.interrupt(c.s)
  return { conversations, restToldToGoOn: rest.filter(c => heard(r, c.name, back).toldToGoOn).length, rest: rest.length }
} })

await trial('E', { 'service 0 ms': at(0, true), 'service 100 ms': at(100, true), 'service 300 ms': at(300, true), 'many 0 ms': many(0), 'many 100 ms': many(100), 'many 300 ms': many(300), 'many 1000 ms': many(1000), 'many 2000 ms': many(2000), 'plain serve 0 ms': at(0, false), 'plain serve 100 ms': at(100, false), 'plain serve 300 ms': at(300, false) })
