// Row C of round 1, section 19: a running server, and a disk that takes 3 to 4 s. What waits or comes when Stop is pressed. Each kind says what has to be right.
import fs from 'node:fs'
import { commandThatWaits, sleep, trial, until } from '../kit/trial.mjs'

const slow = () => 3000 + Math.random() * 1000
const fine = x => x.filter(Boolean)[0] ?? ''

/** A correction waits. It is answered next, without another click. */
const correction = { async round(r) {
  await r.scene(r.half() ? 'both' : 'plain'); const o = await r.window.order(r.c, 'Correction', { correction: true }), lay = await r.window.look(r.c, o), atWork = r.ai.working(r.name).length
  const p = r.window.stop(r.c, { slow: slow() }); await p.cut
  const how = await r.window.decide(r.c, o), result = await r.window.result(r.c, o)   // it leaves when its row is on the disk, with the Stop
  return { why: fine([!atWork && 'nothing was at work', lay !== 'waits' && 'the correction did not wait']), ...r.afterPromise(r.c), stillOpen: r.stillOpen(r.c), orders: [{ name: 'correction', ...how, ...result }], othersGoOn: r.othersGoOn() }
} }

/** An order lay there: a correction that waited in a pause. It stands above the field, the AI never gets it, and a newer order is answered. */
const lay = { async round(r) {
  await r.scene('helpers'); await r.window.order(r.c, 'Own SLOW 15'); if (!await until(() => r.ai.working('Own SLOW 15').length, 10000)) throw Error('its own work did not begin')
  const o = await r.window.order(r.c, 'Lies there', { correction: true }); await r.window.pause(r.c); if (!await r.rests(r.c)) throw Error('it did not come to rest in the pause')
  const there = await r.window.look(r.c, o), atWork = r.ai.working(r.name).length
  const p = r.window.stop(r.c, { slow: slow() }); await p.cut; const how = await r.window.decide(r.c, o); await p.onDisk
  const n = await r.window.order(r.c, 'Newer SLOW 3'), newer = await r.window.result(r.c, n); await r.window.save(r.c)
  const kept = r.window.keeper.read(r.name).orders.find(x => x.id === o.id)
  return { why: fine([!atWork && 'nothing was at work', there !== 'waits' && 'the order did not lie there']), ...r.afterPromise(r.c), stillOpen: r.stillOpen(r.c),
    back: { ...how, where: await r.window.look(r.c, o), asked: r.ai.asked(o.mark).length, aboveTheField: kept?.stage === 'Back' && kept.words === 'Lies there' }, orders: [{ name: 'newer', ...newer }], othersGoOn: r.othersGoOn() }
} }

/** An order that was given before the Stop arrives after it. The AI does not get it, and it goes back above the field. */
const late = { async round(r) {
  await r.scene(r.half() ? 'both' : 'plain'); const o = await r.window.order(r.c, 'Late', { hold: true }), atWork = r.ai.working(r.name).length
  const p = r.window.stop(r.c, { slow: slow() }); await p.isTold; await sleep(Math.random() * 300); const arrived = r.window.send(r.c, o); await arrived; const after = Date.now() - p.told
  await p.cut; await sleep(700); const how = await r.window.decide(r.c, o); await p.onDisk; await sleep(300)
  return { why: fine([!atWork && 'nothing was at work', o.stop >= p.nr && 'the order was not older']), ...r.afterPromise(r.c), stillOpen: r.stillOpen(r.c), arrivedAfter: after,
    back: { ...how, where: await r.window.look(r.c, o), asked: r.ai.asked(o.mark).length, aboveTheField: o.stage === 'Back' }, othersGoOn: r.othersGoOn() }
} }

/** The reports of its helpers and of a command arrive while the disk is still busy, and one more afterwards. The AI gets none of them.
 *  The command ends when the guard has the Stop, and not after a time: with `sleep 2` it missed the busy disk in 30 of 30 rounds on GitHub's Windows. */
const reports = { async round(r) {
  await r.scene('helpers'); const waits = commandThatWaits(r), asked = Date.now(); await r.window.order(r.c, `Command TOOL shell ${JSON.stringify({ command: waits.command, background: true })}`)
  if (!await until(() => fs.existsSync(waits.begun), 60000)) throw Error('the command did not begin'); const commandBegan = Date.now() - asked; await r.rests(r.c)
  if (r.half()) { await r.window.order(r.c, 'Own SLOW 300'); if (!await until(() => r.ai.working('Own SLOW 300').length, 10000)) throw Error('its own work did not begin') }
  const arrived = async kind => [...await r.oc.inbox(r.c.s), ...await r.oc.messages(r.c.s)].filter(x => (x.payload?.text ?? x.text ?? '').startsWith(`<background-result kind="${kind}"`)).length
  const before = [await arrived('subagent'), await arrived('shell')], atWork = r.ai.working(r.name).length, p = r.window.stop(r.c, { slow: slow() }); await p.isTold; fs.writeFileSync(waits.go, ''); await p.onDisk
  const helper = await arrived('subagent') - before[0], command = await arrived('shell') - before[1]
  await r.oc.report(r.c.s, `${r.name} One more report.`); await sleep(700)
  return { why: fine([!atWork && 'nothing was at work', !p.told && 'the guard did not have it', !helper && 'no helper reported while the disk was busy', !command && 'the command did not report while the disk was busy']), ...r.afterPromise(r.c), stillOpen: r.stillOpen(r.c), reports: { helper, command }, commandBegan, stillBusy: await r.busy(r.c), othersGoOn: r.othersGoOn() }
} }

/** An order from opencode's own screen, 0 to 70 ms after the click; in half of the rounds opencode takes our interrupts 80 ms late, as on a busy computer.
 *  After the guard has the Stop it is answered once, and the old work ends. Before that it counts as older (section 5, "What it does not do"): no pass, and not lost.
 *  aimed: 10 to 70 ms after the guard has the Stop and always 80 ms late, so that it comes while our interrupt is on its way (section 5, rules 6 and 7). */
const typed = aimed => ({ most: 3, async round(r) {
  await r.scene(r.half() ? 'both' : 'plain'); const late = aimed || r.half(2) ? 80 : 0, gap = aimed ? 10 + r.n % 7 * 10 : (r.n * 3 + Math.floor(r.n / 8)) % 8 * 10, atWork = r.ai.working(r.name).length; await r.oc.rpc('slow', { ms: late })
  const p = r.window.stop(r.c, { slow: slow() }); if (aimed) await p.isTold; await sleep(gap)
  const o = await r.window.typedThere(r.c, 'Typed there SLOW 5', r.half(3) ? 'queue' : 'steer')
  const number = [...await r.oc.inbox(r.c.s), ...await r.oc.messages(r.c.s)].find(x => x.id === o.id), nr = number?.metadata?.workspaceStop ?? number?.payload?.metadata?.workspaceStop, newer = nr === p.nr
  if (newer) r.c.newer.push(o)
  const cuts = await p.cut, result = await r.window.result(r.c, o, newer ? 15000 : 1500); await p.onDisk; await sleep(300); await r.oc.rpc('slow', { ms: 0 })
  return { why: fine([!atWork && 'nothing was at work', !newer && 'it came before the guard had the Stop']), gap, late, ...r.afterPromise(r.c, newer ? [] : [o.mark]), stillOpen: r.stillOpen(r.c), weEnded: newer ? r.ended(cuts, o.mark) : 0, lost: result.where === 'nowhere', orders: newer ? [{ name: 'typed there', ...result }] : [], othersGoOn: r.othersGoOn() }
} })

/** While newer work goes on, the interrupts of the old Stop go out again and again. They never end it. Fewer than three that met it while it went on are no trial,
 *  unless it was ended just by them. */
const tooFew = (during, outcome) => during < 3 && outcome === 'succeeded' && 'the newer work was not interrupted while it went on'
async function again(r, mark) {
  const cuts = []; let during = 0
  await until(async () => {
    const open = r.ai.working(mark).length; if (open) during++; cuts.push(...await r.window.cut(r.c)); await sleep(100)
    return !open && r.ai.asked(mark).length && await r.rests(r.c, 0)
  }, 15000, 0)
  return { during, weEnded: r.ended(cuts, mark) }
}

/** A newer order of ours, while our interrupts go out again and again. */
const newer = { async round(r) {
  await r.scene(r.half() ? 'both' : 'plain'); const atWork = r.ai.working(r.name).length
  const p = r.window.stop(r.c, { slow: slow() }); await p.cut; const o = await r.window.order(r.c, 'Newer SLOW 20'), { during, weEnded } = await again(r, o.mark), result = await r.window.result(r.c, o); await p.onDisk
  return { why: fine([!atWork && 'nothing was at work', tooFew(during, result.outcome)]), during, ...r.afterPromise(r.c), stillOpen: r.stillOpen(r.c), weEnded, orders: [{ name: 'newer', ...result }], othersGoOn: r.othersGoOn() }
} }

/** The same after a shortening: the guard no longer sees the newer order among the messages. Its work goes on, also against our interrupts. One more Stop holds. */
const shortened = { async round(r) {
  await r.scene('plain'); await r.window.stop(r.c).cut; const o = await r.window.order(r.c, 'Newer one'), first = await r.window.result(r.c, o)
  const done = async () => (await r.oc.messages(r.c.s)).filter(m => m.type === 'compaction' && m.status === 'completed').length
  const shorten = async () => { const n = await done(); await r.oc.data('POST', `/api/session/${r.c.s}/compact`, {}); if (!await until(async () => await done() > n, 10000)) throw Error('it was not shortened'); await r.rests(r.c) }
  await shorten(); for (let n = 0; n < 2; n++) { await r.oc.report(r.c.s, `${r.name} long report ${n} ${'and so on '.repeat(200)}`); await sleep(300); await r.rests(r.c) } await shorten()
  const hidden = !(await r.oc.data('GET', `/api/session/${r.c.s}/context`)).some(x => x.id === o.id)
  await r.oc.report(r.c.s, `${r.name} report after it SLOW 20`); const went = await until(() => r.ai.working('report after it').length, 3000), { during, weEnded } = went ? await again(r, 'report after it') : { during: 0, weEnded: 0 }, outcome = (await r.oc.session(r.c.s)).outcome
  await r.oc.report(r.c.s, `${r.name} report before the Stop SLOW 300`); await until(() => r.ai.working('report before the Stop').length, 3000); const atWork = r.ai.working(r.name).length
  const p = r.window.stop(r.c, { slow: slow() }); await p.cut; await r.oc.report(r.c.s, `${r.name} report while the disk is busy`); await p.onDisk; await sleep(300)
  return { why: fine([!hidden && 'the newer order was still in sight', went && !atWork && 'nothing was at work at the second Stop', went && tooFew(during, outcome)]), during, ...r.afterPromise(r.c), stillOpen: r.stillOpen(r.c), weEnded, wentOn: !!went && outcome === 'succeeded', orders: [{ name: 'newer, before it was shortened', ...first }], othersGoOn: r.othersGoOn() }
} }

/** The guard has the Stop, and then the window and opencode both end before the disk has it. opencode starts, and nobody is there. */
const both = { async round(r) {
  await r.scene(r.half() ? 'helpers' : 'plain'); const atWork = r.ai.working(r.name).length; await r.stopTyping()
  const p = r.window.stop(r.c, { slow: slow() }); await p.isTold; await Promise.all([r.oc.kill(), r.noWindow()]); await p.onDisk
  const disk = r.window.keeper.read(r.name).at[0].stop; await r.oc.start(); const back = r.oc.up; for (const c of r.others) r.cutAt[c.name] = back
  const nobody = await r.takenUp(back); await r.newWindow()
  const o = await r.window.order(r.c, 'Newer SLOW 3'), result = await r.window.result(r.c, o)
  return { why: fine([!atWork && 'nothing was at work', disk === p.nr && 'the disk already had it']), ...r.afterPromise(r.c), stillOpen: r.stillOpen(r.c), numberKept: r.c.stop === p.nr, orders: [{ name: 'newer', ...result }], othersGoOn: nobody }
} }

/** Pause, and "Go on". In a pause nobody asks for the conversation itself, its helpers finish, and a correction stays where it is. "Go on" takes it along. */
const pause = { async round(r) {
  const helpers = r.half(); await r.scene('plain', [0, 1, 2].map(i => i !== r.n % 3 ? 'plain' : 'none'))
  await r.work(r.c, helpers ? 'helpers' : 'plain', { slow: 15, again: 15 }); const o = helpers ? undefined : await r.window.order(r.c, 'Correction', { correction: true }), atWork = r.ai.working(r.name).length
  const { told, disk } = await r.window.pause(r.c, { slow: slow() }); await until(() => !r.ai.working(r.name).length, 10000); await r.oc.report(r.c.s, `${r.name} A report.`); await disk; await sleep(500)
  // a helper sees its own task ("Dig") and not the words of its conversation
  const own = r.ai.asked(r.name, told).filter(x => !x.text.includes('Dig SLOW') || x.text.includes('Helpers TOOLS')).length, done = r.ai.asked(r.name).filter(x => x.done).length, waits = o && await r.window.look(r.c, o)
  const go = await r.window.goOn(r.c), orders = [{ name: 'go on', ...await r.window.result(r.c, go) }]; if (o) orders.push({ name: 'correction', ...await r.window.result(r.c, o) })
  return { why: fine([!atWork && 'nothing was at work', o && waits !== 'waits' && 'the correction did not wait']), helpers, askedInThePause: own, finished: done >= (helpers ? 3 : 1), orders, othersGoOn: r.othersGoOn() }
} }

await trial('C', { correction, 'an order lay there': lay, 'an older order arrives late': late, 'reports while the disk is busy': reports, 'typed in opencode': typed(false), 'typed while we interrupt': typed(true), 'a newer order': newer, 'after a shortening': shortened, 'both end before the disk': both, 'pause and go on': pause })
