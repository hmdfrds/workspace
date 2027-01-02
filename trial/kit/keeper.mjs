// The files of the window, Chats/<name>.json: one write at a time for each, the newest content wins, and a write can be slow.
// Round 1, section 4 ("An order is on the disk before it goes") and section 19 ("a disk that takes 3 to 4 s").
// A slow disk is played: the write begins so much later. The time of a real flush is not in it (README, "What is not in it").
import fs from 'node:fs'
import path from 'node:path'
import { sleep } from './opencode.mjs'

export class Keeper {
  #files = new Map(); ended = false; refused = 0
  constructor(folder) { this.folder = folder; this.slow = 0 }   // slow: how many ms the next write takes
  /** On the disk: the time of it. null: the window ended before. */
  save(name, value) {
    const f = this.#files.get(name) ?? { waits: [] }; this.#files.set(name, f); f.next = JSON.stringify(value)
    const done = new Promise(go => f.waits.push(go))
    if (!f.runs) f.runs = this.#run(name, f).finally(() => { f.runs = undefined })
    return done
  }
  async #run(name, f) {
    while (f.next && !this.ended) {
      if (this.slow) await sleep(this.slow)
      if (this.ended) break
      const text = f.next, waits = f.waits; f.next = undefined; f.waits = []
      await this.#put(path.join(this.folder, name + '.json'), text); const at = Date.now(); for (const go of waits) go(at)
    }
    if (this.ended) for (const go of f.waits.splice(0)) go(null)
  }
  async #put(file, text) {
    await fs.promises.writeFile(file + '.part', text)
    // Windows does not replace a file while the guard reads it (EPERM), so it is tried again (round 1, section 21).
    for (;;) try { return await fs.promises.rename(file + '.part', file) } catch (e) { if (!['EPERM', 'EBUSY', 'EACCES'].includes(e.code)) throw e; this.refused++; await sleep(3) }
  }
  read(name) { return JSON.parse(fs.readFileSync(path.join(this.folder, name + '.json'), 'utf8')) }
  /** The window ends, or the power goes: what is not on the disk is lost. */
  async end() { this.ended = true; await Promise.all([...this.#files.values()].map(f => f.runs)) }
}
