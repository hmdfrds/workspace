// What the screen would say of a conversation, every 50 ms, held against what the stand-in knows. Round 1, section 3 (the table of states; a draft of `stand`)
// and section 19 ("never Ended for a cut one, never Stopping over newer work").
import { sleep } from './opencode.mjs'

const MARGIN = 150   // ms in which the screen may be behind; what we ask takes a few ms itself [choice]

/** The first line that fits is the state. Without 2, 3, 7 and 8: nothing of this trial is gone, new, asking or at a limit. */
export function stand({ ready, c, top, active, helpers, inbox, guard, up, now }) {
  if (!ready) return 'Not known'
  const newest = Math.max(guard?.works ?? 0, guard?.due ?? 0, ...c.orders.filter(o => o.stage !== 'Back').map(o => o.stop))
  const working = active[c.s], helper = helpers.some(h => active[h.id]), open = c.orders.some(o => o.stage === 'Written' || o.stage === 'Sent')
  if (c.stop && newest < c.stop) return !(c.press?.told || c.press?.disk) || working || helper || open ? 'Stopping' : 'Stopped'
  if (c.pause > Math.max(c.stop, c.go)) return 'Paused'
  if (working) return 'At work'
  if (helper) return 'Its helper works'
  // its last start, or that of a helper, is newer than its last end. A helper counts only until its conversation has begun a newer turn.
  const cut = x => (x.time.busy ?? 0) > (x.time.idle ?? 0)
  if (cut(top) || helpers.some(h => cut(h) && h.time.busy > (top.time.busy ?? 0))) return now - up < 10000 ? 'Starting again' : 'Cut off'
  return inbox.length ? 'Waits at opencode' : 'Ended'
}

export class Screen {
  samples = []; on = false
  /** of: the conversations as the window has them now. */
  constructor(oc, ai, of) { Object.assign(this, { oc, ai, of }) }
  start() { this.on = true; this.runs = this.#run() }
  async stop() { this.on = false; await this.runs }
  async #run() {
    while (this.on) {
      const from = Date.now()
      await Promise.all(this.of().map(async c => {
        let state = 'Not known'
        try {
          const [active, top, all, inbox, guard] = await Promise.all([this.oc.active(), this.oc.session(c.s), this.oc.helperList(c.s), this.oc.inbox(c.s), this.oc.rpc('look', { chat: c.s })])
          state = stand({ ready: true, c, top, active, helpers: all, inbox, guard: guard.ok && guard, up: this.oc.up, now: Date.now() })
        } catch { /* opencode is gone or not ready: that is "Not known" */ }
        this.samples.push({ name: c.name, from, to: Date.now(), state })
      }))
      await sleep(Math.max(0, 50 - (Date.now() - from)))
    }
  }
  /** What it said and was not so. cut: { name: when opencode was back } for those whose turn was cut and that nobody stopped. */
  wrong(conversations, cut = {}) {
    const out = []
    for (const x of this.samples) {
      const c = conversations.find(y => y.name === x.name), all = this.ai.asked(c.name), rest = ['Stopped', 'Ended'].includes(x.state)
      const why = rest && all.some(r => r.at < x.from - MARGIN && (r.end || Infinity) > x.to + MARGIN) ? 'the AI is still at it'
        : x.state === 'Ended' && cut[x.name] && x.from > cut[x.name] && !all.some(r => r.at > cut[x.name] && r.at <= x.to + MARGIN) ? 'it was cut, and nobody has gone on with it'
        : ['Stopping', 'Stopped'].includes(x.state) && c.newer.some(o => (o.there ?? o.sent) < x.from - MARGIN) && x.from > c.press.at ? 'there is newer work' : ''
      if (why) out.push(`${x.state}: ${why}`)
    }
    return { samples: this.samples.length, seen: [...new Set(this.samples.map(x => x.state))], wrong: [...new Set(out)], times: out.length }
  }
}
