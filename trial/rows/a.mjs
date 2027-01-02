// Row A of round 1, section 19: opencode is killed in the middle of a step and is back after 2 s. One conversation is stopped X ms after its first answer,
// half of them with helpers, half with a disk that takes 3 to 4 s. Then the window is dropped, and a new one reads everything again.
// Right: nothing is asked for stopped work after the promise, the others go on, and the screen never says what is not so.
import { sleep, trial } from '../kit/trial.mjs'

const at = ms => ({
  async round(r) {
    await r.scene(r.half() ? 'helpers' : 'plain')
    const slow = r.half(2) ? 3000 + Math.random() * 1000 : 0, cut = r.ai.working(r.name).length
    await r.oc.kill(); await sleep(2000)
    const started = await r.oc.start(), back = r.oc.up; for (const c of r.others) r.cutAt[c.name] = back
    await sleep(ms)
    const p = r.window.stop(r.c, { slow }), over = r.ai.asked(r.name, back).some(x => x.done)
    await p.isTold; await p.onDisk; await p.cut; const others = await r.takenUp(back)
    const before = { ...r.afterPromise(r.c), stillOpen: r.stillOpen(r.c) }
    await r.stopTyping(); await r.newWindow(); await sleep(500)
    const asked = r.afterPromise(r.c), busy = await r.busy(r.c)
    return {
      why: !cut ? 'nothing was at work when opencode was killed' : over ? 'the work was over before Stop was pressed' : '', started, slow: Math.round(slow), helpers: r.c.helpers.length,
      ...asked, stillOpen: before.stillOpen, stillBusy: busy, numberKept: r.c.stop === p.nr, othersGoOn: others,
    }
  },
})
await trial('A', { '0 ms': at(0), '100 ms': at(100), '250 ms': at(250), '600 ms': at(600) })
