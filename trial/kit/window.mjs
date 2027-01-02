// The window, played: it keeps the files, gives orders, presses Stop, Pause and "Go on", and sends the interrupts through the guard.
// It does what round 1 describes in sections 4 and 5 and nothing else. way: how an order leaves while opencode has not yet taken up cut work (section 12, second choice).
// A: at once. B: at once with `resume: false`, so that opencode keeps it and nothing is begun; the cut work takes it along. A conversation is { name, s, stop, pause, go, orders, field }.
import { Keeper } from './keeper.mjs'
import { newId, sleep, until } from './opencode.mjs'

export class Window {
  conversations = []
  constructor(oc, ai, how = { way: 'A', release: true }) { this.oc = oc; this.ai = ai; this.how = how; this.keeper = new Keeper(`${oc.folder}/Chats`) }

  save(c) { return this.keeper.save(c.name, { at: [{ chat: c.s, stop: c.stop, pause: c.pause, go: c.go }], field: c.field, orders: c.orders.map(({ id, words, stop, correction, stage }) => ({ id, words, stop, correction, stage })) }) }
  /** A new conversation with unsent words in its field. Its file is there before opencode hears of it, for the guard ends one without a file. */
  async begin(name, field) {
    const c = { name, s: newId('ses'), stop: 0, pause: 0, go: 0, orders: [], field, helpers: [], count: 0, newer: [] }
    await this.save(c); await this.oc.make(c.s, { file: name }); this.conversations.push(c); return c
  }
  type(c, field) { c.field = field; return this.save(c) }

  // ---- orders (section 4)

  /** Enter: the order is written, and then it leaves at once. With `hold` it only waits in our file. */
  async order(c, words, { correction = false, hold = false } = {}) {
    const o = { id: newId('msg'), mark: `(${c.name} order ${++c.count})`, words, correction, stop: c.stop, stage: 'Written', given: Date.now() }
    c.orders.push(o); if (await this.save(c) && !hold) await this.send(c, o); return o
  }
  async send(c, o) {
    const parked = this.how.way === 'B' && !o.released && await this.#startingAgain(c)
    o.sent = Date.now(); if (o.stop >= c.stop) c.newer.push(o)
    const r = await this.oc.prompt(c.s, { id: o.id, text: `${c.name} ${o.words} ${o.mark}`, metadata: { workspaceStop: o.stop }, ...(parked && { resume: false }) })
    if (r.s !== 200) throw Error(`an order was answered with ${r.s}: ${JSON.stringify(r.j).slice(0, 200)}`)
    o.stage = 'There'; if (parked) { o.parked = true; if (this.how.release) this.#release(c, o).catch(e => { o.fault = e.message }) }
  }
  /** Row 11 of the states in round 1: its last start is newer than its last end, nobody is active, and opencode has been there for less than 10 s. */
  async #startingAgain(c) { const g = await this.oc.session(c.s); return Date.now() - this.oc.up < 10000 && (g.time.busy ?? 0) > (g.time.idle ?? 0) && !(await this.oc.active())[c.s] }
  /** A parked order begins with the cut work. When that has ended without it, or nobody takes the work up within the 10 s, the order is taken out and given again, like any other that sleeps. */
  async #release(c, o) {
    for (;; await sleep(100)) {
      if (this.keeper.ended || await this.look(c, o) !== 'waits') return
      const g = await this.oc.session(c.s), rests = (g.time.idle ?? 0) >= (g.time.busy ?? 0); if ((await this.oc.active())[c.s] || !rests && Date.now() - this.oc.up < 10000) continue
      await this.oc.call('DELETE', `/api/session/${c.s}/inbox/${o.id}`); if (await this.look(c, o) !== 'nowhere') return
      o.released = Date.now() - this.oc.up; return this.send(c, o)
    }
  }
  /** What opencode's own screen sends: no number of ours. */
  async typedThere(c, words, delivery) {
    const o = { id: newId('msg'), mark: `(${c.name} typed ${++c.count})`, words, sent: Date.now() }
    const r = await this.oc.prompt(c.s, { id: o.id, text: `${c.name} ${words} ${o.mark}`, delivery }); if (r.s !== 200) throw Error(`opencode's own screen was answered with ${r.s}`)
    o.there = Date.now(); return o   // only now can our window hear of it
  }
  /** A look: the inbox first, then the message. */
  async look(c, o) {
    if ((await this.oc.inbox(c.s)).some(x => x.id === o.id)) return 'waits'
    const r = await this.oc.message(c.s, o.id); if (r.s !== 200 && r.s !== 404) throw Error(`a look was answered with ${r.s}`)
    return r.s === 200 ? 'stands' : 'nowhere'
  }
  /** An order that lies in the inbox is taken out, and looked up once more. A correction is given again under the same id, any other goes back above the field. */
  async decide(c, o, again = o.correction) {
    const was = await this.look(c, o)
    if (was === 'waits') await this.oc.data('DELETE', `/api/session/${c.s}/inbox/${o.id}`)
    const then = await this.look(c, o)
    if (then === 'nowhere') { o.stage = again ? 'Written' : 'Back'; o.stop = again ? c.stop : o.stop; if (await this.save(c) && again) await this.send(c, o) }
    return { was, then }
  }
  /** Waits until the order stands and everything after it is at rest. What became of it, counted in the conversation and not in requests. */
  async result(c, o, ms = 15000) {
    const outcome = await until(async () => {
      if ((await this.oc.message(c.s, o.id)).s !== 200) return
      const g = await this.oc.session(c.s); return !(await this.oc.active())[c.s] && (g.time.idle ?? 0) >= (g.time.busy ?? 0) && g.outcome
    }, ms, 30)
    const stands = (await this.oc.messages(c.s)).filter(m => m.type === 'user' && m.text.includes(o.mark)).length
    if (o.fault) throw Error(`a parked order was not released: ${o.fault}`)
    return { ...(o.parked && { parked: true, released: o.released ?? 0 }), where: await this.look(c, o), stands, asked: this.ai.asked(o.mark).length, outcome: outcome ?? 'no end' }
  }

  // ---- Stop, Pause and "Go on" (section 5)

  #later(c) { return Math.max(Date.now(), c.stop + 1, c.pause + 1, c.go + 1) }
  /** Until the guard answers, as after a start. null: this window has ended. */
  async tell(c, what) {
    const r = await until(async () => this.keeper.ended ? 'ended' : (r => r.ok && r)(await this.oc.rpc('want', { chat: c.s, ...what })), 60000, 20)
    if (!r) throw Error('the guard did not answer within 60 s'); return r === 'ended' ? null : Date.now()
  }
  /** The disk is slow for the one write that comes now. */
  #write(c, slow) { this.keeper.slow = slow; return this.save(c).then(at => { this.keeper.slow = 0; return at }) }
  /** Stop goes two ways at once. The promise holds from the guard's answer or from the disk, whichever is first. */
  stop(c, { slow = 0, tell = true } = {}) {
    const p = { at: Date.now(), nr: this.#later(c), disk: 0, told: 0 }, inPause = c.pause > Math.max(c.stop, c.go)
    c.stop = p.nr; c.newer = []; c.press = p
    // A correction is given again with the new number, behind the disk. One that waited in a pause goes back above the field, like any other.
    for (const o of c.orders) if (inPause) o.correction = false; else if (o.correction) o.stop = c.stop
    p.onDisk = this.#write(c, slow).then(at => p.disk = at)
    p.isTold = tell ? this.tell(c, { stop: p.nr }).then(at => p.told = at) : Promise.resolve()
    p.cut = p.isTold.then(() => tell && this.cut(c))
    for (const x of [p.onDisk, p.isTold, p.cut]) x.catch(() => {})   // the round waits for them later, and hears of the fault there
    return p
  }
  promise(c) { const t = [c.press.disk, c.press.told].filter(Boolean); return t.length ? Math.min(...t) : 0 }
  /** Our interrupts, helpers first and the conversation last, one after the other. */
  async cut(c) {
    const out = []; c.helpers = await this.oc.helpers(c.s)
    for (const s of [...c.helpers, c.s]) { const sent = Date.now(), r = await this.oc.rpc('cut', { chat: s, nr: c.stop }); if (!r.ok) throw Error('an interrupt got no answer'); out.push({ sent, top: s === c.s, spared: r.spared, ended: !!r.interrupted }) }
    return out
  }
  async pause(c, { slow = 0 } = {}) { c.pause = this.#later(c); const disk = this.#write(c, slow), told = await this.tell(c, { pause: c.pause }); return { told, disk } }
  /** One write with the order, then the word, then the order. */
  async goOn(c) { c.go = this.#later(c); const o = await this.order(c, 'Go on with the work I paused.', { hold: true }); await this.tell(c, { go: c.go }); await this.send(c, o); return o }

  /** The window ends: what was not on the disk is lost. */
  end() { return this.keeper.end() }
  /** A new window that knows only what the files and opencode say. */
  static async again(old) {
    const w = new Window(old.oc, old.ai, old.how)
    for (const was of old.conversations) {
      const f = w.keeper.read(was.name), at = f.at[0], told = await until(async () => (r => r.ok && r)(await w.oc.rpc('look', { chat: at.chat })), 60000, 20)
      if (!told) throw Error('the guard did not answer within 60 s')
      const mark = Object.fromEntries(was.orders.map(o => [o.id, o.mark])), of = k => Math.max(at[k], told[k])   // the later one counts
      w.conversations.push({ name: was.name, s: at.chat, stop: of('stop'), pause: of('pause'), go: of('go'), field: f.field, orders: f.orders.map(o => ({ ...o, mark: mark[o.id] })), helpers: was.helpers, count: was.count, newer: was.newer, press: was.press })   // the last three are only for counting
    }
    return w
  }
  named(name) { return this.conversations.find(c => c.name === name) }
}
