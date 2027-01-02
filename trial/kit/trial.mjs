// What the rows share: the arguments, the scene of section 19 of round 1 (Lead and two brainstorms at work, half-typed words and a picture in each field,
// somebody types on all the time), what is counted, and one line of JSON for each round. It only measures; judge.mjs says what is right.
import { execFileSync } from 'node:child_process'
import { createHash, randomBytes } from 'node:crypto'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { parseArgs } from 'node:util'
import { deflateSync } from 'node:zlib'
import { Opencode, sleep, until, WINDOWS } from './opencode.mjs'
import { Screen } from './screen.mjs'
import { NOTICE, Standin } from './standin.mjs'
import { Window } from './window.mjs'
export { NOTICE, sleep, until }

/** A real PNG of 120 by 120 points that nobody has seen before, some 58 KB as text. */
function picture() {
  const part = (type, data) => { const b = Buffer.concat([Buffer.from(type), data]), out = Buffer.alloc(b.length + 8); out.writeUInt32BE(data.length); b.copy(out, 4); out.writeUInt32BE(crc(b), b.length + 4); return out }
  const size = 120, head = Buffer.alloc(13); head.writeUInt32BE(size, 0); head.writeUInt32BE(size, 4); head.set([8, 2], 8)
  const rows = Buffer.concat(Array.from({ length: size }, () => Buffer.concat([Buffer.from([0]), randomBytes(size * 3)])))
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), part('IHDR', head), part('IDAT', deflateSync(rows)), part('IEND', Buffer.alloc(0))]).toString('base64')
}
const crc = b => { let c = ~0; for (const x of b) { c ^= x; for (let k = 0; k < 8; k++) c = c >>> 1 ^ (c & 1 ? 0xEDB88320 : 0) } return ~c >>> 0 }
const hash = x => createHash('sha256').update(JSON.stringify(x)).digest('hex')

/** A command that ends when the script says so. Windows PowerShell is the shell that opencode finds with our short PATH there (2.6.4, packages/core/src/shell/select.ts:114-127), bash on Linux. */
export function commandThatWaits(r) {
  const [begun, go] = ['begun', 'go'].map(x => path.join(r.oc.folder, `command-${r.number}.${x}`))
  return { begun, go, command: WINDOWS ? `Set-Content '${begun}' 1; while (-not (Test-Path '${go}')) { Start-Sleep -Milliseconds 50 }` : `echo 1 > '${begun}'; until [ -e '${go}' ]; do sleep 0.05; done` }
}

/** One round: its scene, and what was measured in it. */
export class Round {
  constructor(t, n) { Object.assign(this, { oc: t.oc, ai: t.ai, n, since: Date.now(), number: t.numbers++, cutAt: {} }); this.window = new Window(t.oc, t.ai, t.how) }
  /** Is this round one of the other half? Every `of` rounds it changes. */
  half(of = 1) { return Math.floor(this.n / of) % 2 === 1 }

  /** Lead and two brainstorms at work. works: what the one that is tried does; the other two stream. It is another one of the three in each round. */
  async scene(works = 'plain', all) {
    const names = ['lead', 'one', 'two'].map(x => `${x}-${String(this.number).padStart(4, '0')}`), at = this.n % 3
    this.person = Object.fromEntries(names.map(n => [n, { words: `Half a sentence for ${n}`, picture: picture() }]))
    const made = await Promise.all(names.map(async (n, i) => { const c = await this.window.begin(n, { ...this.person[n] }); await this.work(c, all?.[i] ?? (i === at ? works : 'plain')); return c }))
    this.name = names[at]; this.typing = names[this.half(3) ? at : (at + 1) % 3]; this.#type()
    this.screen = new Screen(this.oc, this.ai, () => this.window.conversations); this.screen.start()
    await sleep(Math.random() * 300); return made
  }
  get c() { return this.window.named(this.name) }
  get others() { return this.window.conversations.filter(x => x.name !== this.name) }

  /** plain: it streams. helpers: it rests, two helpers stream. both: all three. none: nothing yet. Back when the AI is at work on all of it. */
  // 900 pieces are 90 s: longer than the longest wait inside a round, the 60 s that a command may take to begin (rows/c.mjs, `reports`). With 300 it had simply
  // finished in the 5 of 59 rounds on GitHub's Windows in which that command began after 28.7 s or more, and was taken for cut (README, "Second run").
  async work(c, kind, { slow = 900, again = 300 } = {}) {
    if (kind === 'none') return
    const long = `SLOW ${slow}${again ? ` AGAIN ${again}` : ''}`, busy = async n => { if (!await until(() => this.ai.working(c.name).length >= n, 20000)) throw Error(`${c.name} did not come to work`) }
    const at = this.ai.working(c.name).length
    if (kind === 'plain') { await this.window.order(c, `Plain ${long}`); return busy(at + 1) }
    await this.window.order(c, `Helpers TOOLS 2 subagent ${JSON.stringify({ agent: 'general', description: 'dig', prompt: `${c.name} Dig ${long}` })}`); await busy(at + 2)
    if (!await this.rests(c)) throw Error(`${c.name} did not rest beside its helpers`)
    c.helpers = await this.oc.helpers(c.s)
    if (kind === 'both') { await this.window.order(c, `Own ${long}`); await busy(at + 3) }
  }
  /** The conversation itself is at rest; its helpers may work. */
  rests(c, ms = 15000) { return until(async () => { const g = await this.oc.session(c.s); return (g.time.idle ?? 0) >= (g.time.busy ?? 0) && !(await this.oc.active())[c.s] }, ms, 20) }
  /** Nobody of it works. */
  async busy(c) { const a = await this.oc.active(); return [c.s, ...await this.oc.helpers(c.s)].filter(x => a[x]).length }

  // ---- the person types on all the time, so the file is replaced while the guard reads it
  #type() {
    this.types = true
    this.typed = (async () => {
      for (let k = 0; this.types; k++) { const p = this.person[this.typing], c = this.window.named(this.typing); p.words += 'abcdefghij '[k % 11]; this.lastKey = this.window.type(c, { ...p }); await sleep(30) }
      await this.lastKey
    })()
  }
  async stopTyping() { this.types = false; await this.typed }
  /** The window ends and another one reads everything again. Keys that were not on the disk are gone with it, so the person stops typing before. */
  async newWindow() { await this.noWindow(); this.window = await Window.again(this.window); this.#type(); this.screen.start() }
  /** Nobody is there: the screen asks nothing either, for a question would make opencode load the folder. */
  async noWindow() { await this.screen.stop(); await this.window.end() }

  // ---- what is counted
  /** Requests for work from before the last Stop, since then. Newer: it carries the mark of an order with the number of the last Stop, or a word of `also`. */
  old(c, since, also = []) { return this.ai.asked(c.name, since).filter(r => !c.newer.some(o => r.at >= o.sent && r.text.includes(o.mark)) && !also.some(w => r.text.includes(w))) }
  /** Those that left after the promise. One that the guard had let go just before can arrive a few ms after it: that one left in time, and is counted for itself. */
  afterPromise(c, also) {
    const at = this.window.promise(c); if (!at) throw Error('nothing was promised')
    const mine = new Set([c.s, ...c.helpers]), NEAR = 300, arrived = this.old(c, at, also)
    const let_go = this.oc.guarded().filter(x => x.goes && mine.has(x.goes) && x.asOf >= at - NEAR && x.asOf < at).length, before = this.ai.asked(c.name, at - NEAR).filter(r => r.at < at).length
    const late = arrived.filter(r => r.at < at + NEAR).slice(0, Math.max(0, let_go - before)).length
    return { asked: arrived.length - late, onTheWay: late, promisedAfter: at - c.press.at, by: at === c.press.told ? 'guard' : 'disk', texts: arrived.slice(late, late + 3).map(r => `${r.at - at} ms: ${r.text.slice(-120)}`) }
  }
  /** Old requests that the AI still answers. */
  stillOpen(c, also) { const open = new Set(this.ai.working(c.name)); return this.old(c, 0, also).filter(r => open.has(r)).length }
  /** Our interrupts that ended the conversation itself after the AI had the newer order with this mark. Before that one may still meet the turn in its first ms: the
   *  guard then lets opencode go on with the newer order at once (rule 6), and whether that one is answered is a rule of its own. */
  ended(cuts, mark) { const from = this.ai.asked(mark)[0]?.at ?? Infinity; return cuts.filter(x => x.top && x.ended && x.sent > from).length }

  /** Does the other work go on? On a running server the first request is still open; after a death the AI was told to go on. */
  othersGoOn(back = 0) { return this.others.map(c => back ? this.ai.asked(c.name, back).some(r => r.text.includes(NOTICE) && (r.done || !r.end)) : this.ai.working(c.name).length > 0) }

  /** After a death: waits until opencode has gone on with the other work by itself, and then a second more, so that stopped work has had the same chance. */
  async takenUp(back) { await until(() => this.othersGoOn(back).every(Boolean), 30000, 50); await sleep(1000); return this.othersGoOn(back) }

  /** The end of a round: fields, the screen, and then everything that is left is ended, so that the next round begins at rest. */
  async close() {
    await this.stopTyping(); await this.screen.stop()
    const fields = Object.entries(this.person).filter(([n, p]) => hash(this.window.keeper.read(n).field) !== hash(p)).map(([n]) => n)
    const refused = this.oc.guarded().filter(x => x.unreadable && x.at > this.since).length, screen = this.screen.wrong(this.window.conversations, this.cutAt)
    return { fieldsChanged: fields, screen, unreadable: refused, replacedAgain: this.window.keeper.refused }
  }
  async clean() {
    this.types = false; if (this.screen) await this.screen.stop(); await this.typed?.catch(() => {}); await this.window.end()
    if (this.oc.exited) return
    // all that is at work, also what a round before this one left behind when it broke
    if (!await until(async () => { const all = Object.keys(await this.oc.active()); for (const s of all) await this.oc.interrupt(s); return !all.length }, 20000, 50)) throw Error('something was still at work after the round')
  }
}

/** Runs the kinds of a row one after the other. A kind: { most, service, round(r) } and gives { why, ...measured }; why: what did not come about. */
export async function trial(row, kinds) {
  const { values: a } = parseArgs({ options: { opencode: { type: 'string', default: process.env.OPENCODE_EXE }, rounds: { type: 'string', default: '20' }, way: { type: 'string', default: 'A' }, only: { type: 'string' }, fault: { type: 'string', default: '' }, out: { type: 'string', default: `row-${row}.jsonl` }, work: { type: 'string', default: path.join(os.tmpdir(), `workspace-1226-${process.pid}`) }, port: { type: 'string', default: '33511' } } })
  if (!a.opencode) throw Error('which opencode? --opencode PATH, or OPENCODE_EXE')
  const rounds = Number(a.rounds), port = Number(a.port), names = a.only ? a.only.split(',').map(x => x.trim()) : Object.keys(kinds)
  if (!['A', 'B'].includes(a.way)) throw Error('--way is A or B')
  if (!(rounds > 0)) throw Error('--rounds wants a number above 0'); for (const k of names) if (!kinds[k]) throw Error(`row ${row} has no "${k}". It has: ${Object.keys(kinds).join(', ')}`)
  fs.writeFileSync(a.out, ''); fs.mkdirSync(a.work, { recursive: true })
  const ai = new Standin(); await ai.open(port + 1)
  const t = { ai, numbers: 0, how: { way: a.way, release: a.fault !== 'k' } }, write = x => fs.appendFileSync(a.out, JSON.stringify({ row, way: a.way, fault: a.fault, os: process.platform, version: t.version, ...x }) + '\n')
  let broken = 0, peak = 0
  try { for (const service of [true, false]) {
    const mine = names.filter(k => (kinds[k].service ?? true) === service); if (!mine.length) continue
    t.oc = new Opencode({ exe: path.resolve(a.opencode), home: path.resolve(a.work, service ? 'service' : 'plain'), port, modelPort: port + 1, fault: a.fault, service })
    t.version = execFileSync(t.oc.exe, ['--version'], { env: t.oc.env(), encoding: 'utf8' }).trim().split(/\s+/).at(-1).replace(/^v/, '')
    for (const kind of mine) {
      // A round in which the condition did not come about is no pass: another one is made for it, up to `most` times as many.
      for (let n = 0, good = 0; good < rounds && n < Math.ceil(rounds * (kinds[kind].most ?? 1.5)) && broken < 3; n++) {
        const begun = Date.now(), r = new Round(t, n); let line
        try {
          if (t.oc.exited) await t.oc.start()
          ai.log.length = 0; const { why = '', ...m } = await kinds[kind].round(r); line = { reached: !why, why, m: { ...m, ...await r.close() } }; await r.clean(); broken = 0
        } catch (e) {
          line = { reached: false, broke: `${e.message}${e.cause ? ` (${e.cause.code ?? e.cause.message})` : ''}`, where: e.stack?.split('\n').slice(1, 4).map(x => path.basename(x.trim()).replace(/\)$/, '')) }; broken++
          r.types = false; if (r.screen) await r.screen.stop(); await r.window.end(); await t.oc.kill()   // the next round begins with a fresh start
        }
        if (line.reached) good++
        peak = Math.max(peak, process.memoryUsage().rss); write({ kind, round: n, ms: Date.now() - begun, ...line })
        console.log(`${row} ${kind} ${n}: ${line.broke ? 'THE TRIAL BROKE: ' + line.broke : line.why ? 'not reached: ' + line.why : 'measured'} (${Date.now() - begun} ms)`)
      }
    }
    await t.oc.kill()
  } } finally { await t.oc?.kill(); ai.close() }
  console.log(`written: ${a.out}; the trial itself had at most ${Math.round(peak / 2 ** 20)} MiB`)
}
