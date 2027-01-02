// Row B of round 1, section 19: Stop while opencode is gone, and our window ends as well. In half of them a correction was waiting. opencode starts twice, once with
// nobody there, and a report arrives. Then a new window gives the correction again, and a newer order.
// Right: nothing is asked for stopped work, then the correction and the newer order are answered once.
import { sleep, trial } from '../kit/trial.mjs'

const with_ = correction => ({
  async round(r) {
    const c0 = (await r.scene(r.half() ? 'both' : 'plain')).find(c => c.name === r.name), cut = r.ai.working(r.name).length
    const o = correction && await r.window.order(c0, 'Correction', { correction: true }), waited = !o || await r.window.look(c0, o) === 'waits'
    await r.oc.kill()
    const p = r.window.stop(r.c, { tell: false }); await p.onDisk; await r.stopTyping(); await r.noWindow()
    await r.oc.start(); const back = r.oc.up; for (const c of r.others) r.cutAt[c.name] = back
    const nobody = await r.takenUp(back)
    await r.oc.kill(); await r.oc.start()
    await r.newWindow(); await r.oc.report(r.c.s, `${r.name} A report.`); await r.window.tell(r.c, { stop: r.c.stop }); await r.window.cut(r.c); await sleep(800)
    const orders = []
    if (o) { const mine = r.c.orders.find(x => x.id === o.id), how = await r.window.decide(r.c, mine); orders.push({ name: 'correction', ...how, ...await r.window.result(r.c, mine) }) }
    const n = await r.window.order(r.c, 'Newer SLOW 5'); orders.push({ name: 'newer', ...await r.window.result(r.c, n) })
    return { why: !cut ? 'nothing was at work when opencode was killed' : !waited ? 'the correction did not wait' : '', helpers: r.c.helpers.length, ...r.afterPromise(r.c), stillOpen: r.stillOpen(r.c), numberKept: r.c.stop === p.nr, orders, othersGoOn: nobody }
  },
})
await trial('B', { plain: with_(false), correction: with_(true) })
