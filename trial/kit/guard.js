// Workspace writes this file. It decides whether work goes on, also when no window is open (docs/design/conversation.md, "Stop and Pause").
// Work goes on only when an order with the number of the last Stop stands in its conversation. A number is the time of a click, and each only goes up.
import { randomUUID } from 'node:crypto'
import fs from 'node:fs/promises'
import { appendFileSync } from 'node:fs'
const FAULT = process.env.GUARD_FAULT || '', log = x => appendFileSync(process.env.GUARD_LOG, JSON.stringify({ at: Date.now(), ...x }) + '\n')
let slow = 0
const VERSION = 5, DAYS = 72 * 3600000
const object = {type:'object', additionalProperties:true}, both = {input:object, output:object}
const data = r => r?.data ?? r, nap = ms => new Promise(done => setTimeout(done, ms)), count = n => Number.isSafeInteger(n) && n > 0 ? n : 0
const PRESSED = ['stop','pause','go'], later = (a, b) => Object.fromEntries(PRESSED.map(k => [k, Math.max(count(a?.[k]), count(b?.[k]))]))
const ids = list => Array.isArray(list) && list.every(id => typeof id === 'string' && id)
const lines = item => ids(item?.messages) && ids(item?.helpers)

export default {
  id: 'workspace-chat',
  async setup(ctx) {
    const instance = randomUUID()
    // Says that there is something new to read about this conversation, once the window can hear it.
    let tell = async () => {}

    // ---- Whose a session is. Ours carries the name of our file, and so does a copy of it: only the id in that file proves anything. It also carries the place in which the window found this opencode:
    // before #1229 a chat had the same id in Windows and in each Linux, and each of them has its own line in the file.
    const places = new Map()
    const whose = async id => {
      if (places.has(id)) return places.get(id)
      const seen = new Set(), up = async id => {
        if (seen.has(id)) throw Error('Bad parent')
        seen.add(id)
        const info = data(await ctx.session.get({sessionID:id}))
        if (info?.id !== id) throw Error('Missing parent')
        return info
      }
      const me = await up(id)
      let top = me, via = id
      while (top.parentID) { via = top.id; top = await up(top.parentID) }
      const {file, linux = ''} = top.metadata?.workspace ?? {}
      // `via`: the helper below the top that it works for.
      if (typeof file !== 'string' || !/^[\w-]+$/.test(file)) return   // not kept: the word can come later
      const place = {id, top:top.id, file, linux, parent:me.parentID, via}
      places.set(id, place)
      return place
    }
    // What our file says, and the copy beside it, which has the newest when the disk refused the file (pkg/chat/recovery.blood). `why`: what is missing, at a second try too.
    const parsed = async (p, end) => {
      try {
        const all = JSON.parse(await fs.readFile(`${ctx.location.directory}/Chats/${p.file}${end}`, 'utf8'))
        return {place:(all.next ?? all).at?.find(x => x.chat === p.top && (x.linux ?? '') === p.linux)}
      } catch (e) { return {why:e?.code === 'ENOENT' ? 'gone' : 'unreadable'} }
    }
    const written = async p => {
      for (let again = false; ; again = true) {
        const file = await parsed(p, '.json'), copy = await parsed(p, '.recovery.json')
        const why = copy.place ? undefined : copy.why === 'unreadable' ? copy.why : file.why
        if (why && again) log({ unreadable: p.file, why })
        if (!why || again) return {names:!!(file.place ?? copy.place), why, ...later(file.place, copy.place)}
        await nap(20)
      }
    }

    // ---- What is kept here. Of a conversation: what was pressed, whether its file named it once (`named`), a usage limit, and what was too old to go on. Of each session: `due`, the highest number that arrived, `works`, the highest that stands,
    // and `asked`, when it was last given something. `flies` (a request was let go, or its tools can still be at work), `ending` (our interrupt, until opencode took it) and `checked` live only in memory.
    const kept = new Map(), once = (key, make) => kept.get(key) ?? kept.set(key, make()).get(key)
    const read = key => ctx.storage.get(key).catch(() => undefined)
    const hold = top => once('hold/' + top, async () => {
      const was = await read('hold/' + top), limit = was?.limit, away = was?.away
      // What was pressed before #1229 had no number yet.
      const pressed = {paused:{pause:1}, stopping:{stop:1}, stopped:{stop:1}}[was?.state]
      const h = {top, ...later(was, pressed), named:was?.named === true, limit:null, away:null, restored:false, last:Promise.resolve()}
      if (lines(limit) && limit.id && count(limit.at) && typeof limit.spent === 'boolean' && limit.model && limit.provider && limit.agent) { h.limit = limit; h.restored = true }
      if (lines(away) && ids(away.ids) && away.ids.length) h.away = away
      return h
    })
    const note = id => once('work/' + id, async () => {
      const was = await read('work/' + id)
      return {id, due:count(was?.due), works:count(was?.works), asked:count(was?.asked), flies:false, ending:undefined, checked:false}
    })
    const keep = n => ctx.storage.set('work/' + n.id, {due:n.due, works:n.works, asked:n.asked})
    const save = h => ctx.storage.set('hold/' + h.top, {stop:h.stop, pause:h.pause, go:h.go, named:h.named, limit:h.limit, away:h.away})
    // One after the other for each conversation: two of them may wait for the same save.
    const ordered = (h, f) => { const job = h.last.then(f); h.last = job.catch(() => {}); return job }
    const change = async (h, next) => {
      Object.assign(h, next)
      if (!h.limit) { h.restored = false; h.release?.() }
      try { await save(h) } finally { await tell(h.top) }
    }

    // ---- What counts now. Of what was told here and what the file says the later one: either can be out of reach. A conversation is ours from the moment that its file names it or the window presses
    // something in it. After that a file that is missing counts as a Stop. Before that nothing is missing: the window of a new version has yet to write it, while work of before goes on.
    const wants = async p => {
      const asOf = Date.now(), h = FAULT === 'b2' ? {named:true} : await hold(p.top), f = await written(p), now = later(h, f)
      if (FAULT === 'b1') return {...now, asOf, ours:true, known:0, stop:0, paused:false}
      // Not waited for: whoever asks can be in that line himself.
      if (f.names && !h.named) { h.named = true; ordered(h, () => save(h)).catch(() => {}) }
      const why = h.named ? f.why : undefined
      return {...now, why, asOf, ours:h.named || PRESSED.some(k => now[k]), known:now.stop, stop:why ? Infinity : now.stop, paused:now.pause > Math.max(now.stop, now.go)}
    }
    // Another program can hold the file for a moment, and what is ended for that nobody begins again. So work waits for it here, five seconds [choice], or until somebody presses Stop.
    const settled = async (p, n) => {
      for (let tries = 50; ; tries--) {
        const w = await wants(p)
        if (!w.why || !tries || n.due < w.known) return w
        await nap(100)
      }
    }
    // Nothing moves in a session while our interrupt is on its way: an order that is let in now would lose its bell to it.
    const still = async n => { if (FAULT !== 'g') while (n.ending) await n.ending.catch(() => {}) }
    // Decided and begun in one tick, so an order either raised `due` before it or waits for it.
    const quit = async (n, resume = false) => {
      if (FAULT === 'g') resume = false
      const job = (async () => { if (slow) await nap(slow); return ctx.session.interrupt({sessionID:n.id, resume}) })()
      log({ quit: n.id, resume })
      n.ending = job
      try { return data(await job) } finally { if (n.ending === job) n.ending = undefined }
    }
    // Before a step and before a request this turn has to end. When opencode did not confirm that, the old work still reached the AI (measured in #125). So then the turn fails, and nothing goes out.
    const prevent = async (n, resume) => { if ((await quit(n, resume))?.interrupted !== true) { log({ unconfirmed: n.id }); throw Error('The old work could not be stopped.') } }
    const history = async sessionID => data(await ctx.session.context({sessionID}))
    const turnOf = rows => {
      const turn = rows.slice(rows.findLastIndex(m => m.type === 'idle') + 1), report = m => m.type === 'synthetic' && m.metadata?.source === 'subagent'
      return {
        id:turn.findLast(m => m.type === 'user' || report(m))?.id,
        messages:turn.filter(m => m.type === 'user').map(m => m.id),
        helpers:turn.filter(report).map(m => m.metadata.childID).filter(Boolean)
      }
    }
    const work = async id => turnOf(await history(id))
    // The orders that a Stop ended. `open`: those whose work was interrupted and never came to its end, by a pause or by a Stop that a correction followed. They go on together, under the number of the
    // newest of them, so a higher one ends them all: that of an order which is no correction, or of the last Stop. It can come into the very turn that was stopped, and ends what stands there too.
    const number = m => count(m.metadata?.workspaceStop)
    const ended = (rows, stop) => {
      const all = new Set()
      let open = [], turn = [], last = 0
      for (const m of rows) {
        if (m.type === 'user') {
          if (number(m) > last && !m.metadata?.workspaceCorrects) { for (const id of [...open, ...turn]) all.add(id); open = []; turn = [] }
          last = Math.max(last, number(m))
          turn.push(m.id)
        }
        if (m.type === 'idle') { open = m.outcome === 'interrupted' ? open.concat(turn) : []; turn = [] }
      }
      if (stop > last) for (const id of open) all.add(id)
      return all
    }

    // ---- An order arrives.
    const sleeping = h => h.limit && !h.limit.spent
    // Somebody can have ended that turn in opencode's own screen.
    const reconcile = async h => { if (sleeping(h) && h.limit.id !== (await work(h.top)).id) await change(h, {limit:null}) }
    await ctx.session.hook('prompt', async e => {
      const p = await whose(e.sessionID)
      if (!p) return
      const w = await wants(p)
      if (!w.ours) return
      const h = await hold(p.top), n = await note(p.id), own = e.metadata?.workspaceStop
      // Ours has its number. One that was typed in opencode was typed just now, and one for a helper goes on with the work of its parent.
      const nr = FAULT !== 'd' && Number.isSafeInteger(own) && own >= 0 ? own : p.parent ? (await note(p.parent)).works : w.known
      if (!p.parent) await ordered(h, async () => {
        await reconcile(h)
        if (sleeping(h)) throw Error('Usage limit. Keep the message and send it later.')
        if (nr >= w.known && (h.away || h.limit)) await change(h, {limit:null, away:null})
      })
      // At a stopped one there is nothing to queue behind.
      if (nr && n.works < nr) e.delivery = 'steer'
      e.metadata = {...e.metadata, workspaceStop:nr}
      if (nr >= w.known) n.checked = true
      const first = nr > n.due
      n.due = Math.max(n.due, nr)
      n.asked = Date.now()
      // Without this note the messages still say how old the work is, and that is no reason to refuse an order.
      await keep(n).catch(() => {})
      if (first && !p.parent) await tell(p.top)
      await still(n)
    })

    // ---- Work that is taken up after a start. What nobody gave anything for 72 hours waits for the person. Each session is looked at once.
    // A cancelled helper reports to its parent, and that alone is no reason to work. An order of its own is, and so is the real end of a younger helper.
    const wake = new Map()
    const recent = (rows, n) => {
      const action = rows.findLast(m => m.type === 'user' || m.type === 'assistant')
      return [Number(action?.time?.created), n.asked].some(at => Date.now() - at >= 0 && Date.now() - at <= DAYS)
    }
    const tooOld = async (p, h, n, first = false) => {
      if (n.checked || !p.parent && sleeping(h)) return false
      if (h.away?.ids.includes(p.id)) { await prevent(n); return true }
      const rows = await history(p.id).catch(() => [])
      if (first && wake.get(p.id) === 'cancelled' && !turnOf(rows).messages.length) { await prevent(n); return true }
      if (recent(rows, n)) { n.checked = true; return false }
      return ordered(h, async () => {
        if (n.checked) return false
        const {messages, helpers} = p.parent ? {messages:[], helpers:[p.via]} : turnOf(rows), add = (k, xs) => [...new Set([...(h.away?.[k] ?? []), ...xs])]
        if (p.parent && !wake.has(p.parent)) wake.set(p.parent, 'cancelled')
        await prevent(n)
        await change(h, {away:{ids:add('ids', [p.id]), messages:add('messages', messages), helpers:add('helpers', helpers)}})
        return true
      })
    }

    // Before a step. Nothing with the last number has arrived: the turn ends before anything is taken out of the inbox, so a correction that waits there can be given again.
    await ctx.session.hook('experimental.step', async e => {
      const p = await whose(e.sessionID)
      if (!p) return
      const h = await hold(p.top), n = await note(p.id), w = await settled(p, n)
      if (!w.ours) return
      await still(n)
      // In a pause the helpers finish.
      if (n.due < w.stop || w.paused && !p.parent) { await prevent(n); return }
      n.flies = false
      if (await tooOld(p, h, n, e.first) || p.parent || !h.limit) return
      // opencode waits on the running server. Only one that started again has lost that timer.
      if (!h.restored) { if (h.limit.spent) await ordered(h, () => change(h, {limit:null})); return }
      const held = h.limit
      if (held.spent || held.id !== (await work(p.id)).id) { await prevent(n); return }
      const left = held.at - Date.now()
      if (held !== h.limit || left <= 0) return
      await new Promise(done => {
        const timer = setTimeout(done, Math.min(left, 2147483647))
        h.release = () => { clearTimeout(timer); done() }
      })
      h.release = undefined
    })

    // What stands is learned from the messages that are shown before a request, and kept, for a shortening hides them. Orders that a Stop ended are not read again, but for one that the person replied to.
    const shown = async e => {
      const p = await whose(e.sessionID)
      if (!p || !(await wants(p)).ours) return
      const n = await note(p.id), users = e.messages.filter(m => m.role === 'user'), stands = Math.max(0, ...users.map(number))
      if (stands > n.works) {
        n.works = stands
        n.due = Math.max(n.due, stands)
        await keep(n).catch(() => {})
        if (!p.parent) await tell(p.top)
      }
      if (p.parent || !users.some(m => number(m) < stands)) return
      const skip = ended(await history(p.id), stands), replies = new Set()
      for (const m of users.toReversed()) {
        const original = m.metadata?.workspaceReply
        if (skip.has(m.id)) { if (replies.has(original ?? m.id)) skip.delete(m.id) } else if (original) replies.add(original)
      }
      // Results of tools have no id of a message. They go with the step that asked.
      let omit = false
      e.messages = e.messages.filter(m => { if (m.role === 'user') omit = skip.has(m.id); return !omit })
    }
    await ctx.session.hook('context', shown)
    await ctx.session.hook('compaction', shown)

    // Before the request. That a newer order has arrived is not enough, it has to stand there: then opencode goes on with that one at once.
    await ctx.session.hook('model.request', async e => {
      if (e.kind !== 'primary' && e.kind !== 'compaction') return   // a title is no work of the conversation
      const p = await whose(e.sessionID)
      if (!p) return
      const h = await hold(p.top), n = await note(p.id), w = await settled(p, n)
      if (!w.ours) return
      await still(n)
      if (w.paused && !p.parent) { await prevent(n); return }
      if (n.works < w.stop) { await prevent(n, n.due >= w.stop); return }
      if (await tooOld(p, h, n)) return
      if (e.kind === 'primary') {
        await h.last
        if (h.away) {
          const turn = await work(p.id)
          if (!turn.messages.length && turn.helpers.length && turn.helpers.every(id => h.away.ids.includes(id))) { await prevent(n); return }
        }
        if (!p.parent && h.limit) {
          const order = await work(p.id)
          const goes = await ordered(h, async () => {
            const l = h.limit
            if (!l) return true
            if (l.spent || l.at > Date.now() || l.id !== order.id || e.model.id !== l.model || e.model.providerID !== l.provider || e.agent !== l.agent) {
              if (!l.spent) await change(h, {limit:null})
              await prevent(n)
              return false
            }
            await change(h, {limit:{...l, spent:true}})
            h.restored = false
            return true
          })
          if (!goes) return
        }
      }
      n.flies = true
      log({ goes: p.id, asOf: w.asOf, nr: w.stop, works: n.works })
    })

    // ---- A usage limit: one more try for the same step, at the time that the provider named. A helper reports to its parent and never starts a timer of its own.
    await ctx.session.hook('retry', async e => {
      const p = await whose(e.sessionID)
      if (!p || p.parent || !(await wants(p)).ours) return
      const h = await hold(p.top)
      // A different error on the last attempt must not buy another try.
      if (h.limit) { e.decision = {retry:false}; return }
      const {status, type, retryAfterMs:wait} = e.error
      if (status !== 429 || !['provider.go-limit','provider.free-limit','provider.quota'].includes(type)) return
      const delay = Math.max(wait, e.decision.retry ? e.decision.delay : 0)
      e.decision = {retry:false}
      if (e.attempt !== 2 || !count(wait) || !count(delay) || delay > 2147483647) return
      const order = await work(p.id)
      if (!order.id || (!order.messages.length && !order.helpers.length)) return
      await ordered(h, async () => {
        const w = await wants(p)
        if (h.limit || w.paused || (await note(p.id)).works < w.stop) return
        await change(h, {limit:{at:Date.now() + delay, spent:false, ...order, model:e.model.id, provider:e.model.providerID, agent:e.agent}})
        e.decision = {retry:true, delay}
      })
    })
    await ctx.session.hook('experimental.idle', async e => {
      const p = await whose(e.sessionID)
      if (!p) return
      if (p.parent) { if ((await note(p.id)).checked) wake.set(p.parent, 'finished'); return }
      const h = await hold(p.top)
      if (h.limit?.spent) await ordered(h, () => change(h, {limit:null}))
    })
    await ctx.permission.hook('evaluate', async e => {
      if (e.action !== 'subagent') return
      const held = await (async () => {
        const p = await whose(e.sessionID)
        if (!p) return false
        const w = await wants(p)
        return w.ours && (w.paused || (await note(p.id)).works < w.stop)
      })().catch(() => true)
      if (held) { e.effect = 'deny'; e.message = 'The person stopped new helpers.' }
    })

    // ---- The window.
    // `ok`: it is on the disk here, so it holds also when opencode dies now.
    const want = async ({chat, ...pressed}) => {
      const p = await whose(chat)
      if (!p || p.top !== chat) return {ok:false}
      const h = await hold(chat), next = later(h, pressed)
      const stopped = next.stop > h.stop
      // It holds from here on, also while an earlier save is under way.
      Object.assign(h, next)
      await ordered(h, () => change(h, stopped ? {limit:null} : {}))
      return {ok:true}
    }
    // Ends one of the family, but never work that is newer than that Stop.
    const cut = async ({chat, nr}) => {
      if (!await whose(chat)) return {ok:false}
      const n = await note(chat)
      await still(n)
      // It arrived, and nothing old is under way: its own step decides.
      if (!['b1', 'f'].includes(FAULT) && (n.works >= nr || n.due >= nr && (!n.flies || FAULT === 'h'))) return {ok:true, spared:true}
      return {ok:true, spared:false, ...await quit(n, n.due >= nr)}
    }
    const look = async ({chats}) => {
      const all = []
      for (const chat of ids(chats) ? chats : []) {
        const p = await whose(chat).catch(() => undefined)
        if (!p || p.top !== chat) { all.push({chat, ours:false}); continue }
        const h = await hold(chat), n = await note(chat), w = await wants(p)
        await ordered(h, () => reconcile(h)).catch(() => {})
        const over = w.known ? [...ended(await history(chat).catch(() => []), w.known)] : []
        all.push({chat, ours:w.ours, file:w.why ?? '', stop:w.known, pause:w.pause, go:w.go, due:n.due, works:n.works, left:h.away?.ids.includes(chat) ?? false,
          usage:sleeping(h) ? {at:h.limit.at, messages:h.limit.messages, helpers:h.limit.helpers} : null,
          stopped:{messages:[...new Set([...over, ...h.away?.messages ?? []])], helpers:h.away?.helpers ?? []}})
      }
      return {ok:true, all}
    }
    // `serial`: two answers can pass each other on their way, and the later one counts.
    let serial = 0
    const answer = f => async input => { const said = await f(input ?? {}); return {version:VERSION, instance, serial:++serial, ...said} }
    const rpc = await ctx.rpc.register({id:'workspaceChat', methods:{want:both, cut:both, look:both, slow:both}, events:{changed:{schema:object}, loaded:{schema:object}}}, {want:answer(want), cut:answer(cut), look:answer(look), slow:answer(async ({ms}) => { slow = ms; return {ok:true} })})
    tell = top => rpc.events.emit('changed', {sessionID:top}).catch(() => {})
    // Nobody else tells that this file was written anew. A setup that throws would take the hooks above away.
    try { await rpc.events.emit('loaded', {instance}) } catch {}
  }
}
