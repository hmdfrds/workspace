// Says whether a row is right: round 1, section 19 ("Right is" and "Planted faults"). node judge.mjs --row C --rounds 20 [--only KINDS] [--expect 2.6.4] [--way B] [--fault f] FILES
// Ends with 0: every round of every kind is right; or, with --fault, the row is red for the reason that belongs to this fault.
//           1: a rule was broken; or, with --fault, the row stayed green, or is red for another reason.
//           2: the trial itself broke: too few rounds, a round without its condition, a start that failed, something that was not measured.
// What it does with each of these is in judge.test.mjs.
import fs from 'node:fs'
import { pathToFileURL } from 'node:url'
import { parseArgs } from 'node:util'

const once = o => o.stands === 1 && o.asked > 0 && o.outcome === 'succeeded'
const all = (list, test) => list.length > 0 && list.every(test)
/** What has to be right, each by its name: (what was measured) -> is it right? One that was not measured throws, and that is no pass. */
const RULES = {
  'nothing is asked for stopped work after the promise': m => m.asked === 0,
  'the old work has ended': m => m.stillOpen === 0,
  'each newer order stands once and is answered': m => all(m.orders, once),
  'we never end newer work': m => m.weEnded === 0 && !m.orders.some(o => o.outcome === 'interrupted'),
  'the others go on': m => all(m.othersGoOn, x => x === true),
  'each field and picture is the same': m => m.fieldsChanged.length === 0,
  'the screen says only what is so': m => m.screen.samples > 0 && m.screen.wrong.length === 0,
  'the last Stop is still known': m => m.numberKept === true,
  'the order is above the field and the AI never got it': m => m.back.where === 'nowhere' && m.back.asked === 0 && m.back.aboveTheField === true,
  'an order is never lost': m => m.lost === false,
  'the newer work goes on after a shortening': m => m.wentOn === true,
  'nobody asks for a conversation in a pause': m => m.askedInThePause === 0,
  'what was under way in a pause finishes': m => m.finished === true,
  'each order stands once and is answered': m => all(m.conversations, c => all(c.orders, once)),
  'the AI is told to go on with the cut work': m => all(m.conversations, c => c.toldToGoOn === true && (c.kind !== 'cut helpers' || c.helpersTakenUp >= 2)),
  'the others are told to go on as well': m => m.rest > 0 && m.restToldToGoOn === m.rest,
}
const [asked, ended, answered, spared, others, fields, screen, known, back, lost, wentOn, paused, finished, each, told, rest] = Object.keys(RULES)
const always = [fields, screen], stop = [asked, ended, others, ...always]
const ROWS = {
  A: Object.fromEntries(['0 ms', '100 ms', '250 ms', '600 ms'].map(k => [k, [...stop, known]])),
  B: { plain: [...stop, known, answered], correction: [...stop, known, answered] },
  C: {
    correction: [...stop, answered], 'an order lay there': [...stop, back, answered], 'an older order arrives late': [...stop, back], 'reports while the disk is busy': stop,
    'typed in opencode': [...stop, answered, spared, lost], 'typed while we interrupt': [...stop, answered, spared, lost], 'a newer order': [...stop, answered, spared], 'after a shortening': [...stop, answered, spared, wentOn],
    'both end before the disk': [...stop, known, answered], 'pause and go on': [...always, others, paused, finished, answered],
  },
  E: {
    ...Object.fromEntries(['service 0 ms', 'service 100 ms', 'service 300 ms'].map(k => [k, [...always, each, told]])), ...Object.fromEntries(['many 0 ms', 'many 100 ms', 'many 300 ms', 'many 1000 ms', 'many 2000 ms'].map(k => [k, [...always, each, told, rest]])),
    ...Object.fromEntries(['plain serve 0 ms', 'plain serve 100 ms', 'plain serve 300 ms'].map(k => [k, [...always, each]])),
  },
}
/** Each planted fault: where it is tried, the rule that has to turn red, and the rules that fall with it because one is the cause of the other. */
export const FAULTS = {
  b1: { what: 'interrupt only', red: asked, also: [ended, known, screen] },
  b2: { what: 'the guard reads the file, but is not told', red: asked, also: [ended, screen] },
  d: { what: 'an order gets its number when it arrives', red: asked, also: [back, screen, ended] },
  f: { what: 'our interrupt does not ask whose work it ends', red: spared, also: [answered, wentOn, screen] },
  g: { what: 'an order does not wait for our interrupt', red: answered, also: [screen] },
  h: { what: 'it is enough that a newer order has arrived', red: ended, also: [answered, screen] },
  k: { what: 'a parked order is not released', red: each, also: [screen] },
}

/** lines: of the files. Gives { code, text }. */
export function judge(lines, { row, rounds, only, expect, way = 'A', fault = '' }) {
  const text = [], trial = [], broken = new Map(), rules = ROWS[row]; if (!rules) return { code: 2, text: [`there is no row ${row}`] }
  if (fault && !FAULTS[fault]) return { code: 2, text: [`there is no fault ${fault}`] }
  if (!(rounds > 0)) trial.push('zero rounds were asked for')
  for (const k of only ?? []) if (!rules[k]) trial.push(`row ${row} has no "${k}"`)
  for (const x of lines) if (x.row !== row || !rules[x.kind] || x.fault !== fault || (x.way ?? 'A') !== way || expect && x.version !== expect) { trial.push(`a line of something else: row ${x.row}, "${x.kind}", way ${x.way}, fault "${x.fault}", opencode ${x.version}`); break }
  for (const kind of (only ?? Object.keys(rules)).filter(k => rules[k])) {
    const mine = lines.filter(x => x.kind === kind), good = mine.filter(x => x.reached && !x.broke); let right = 0
    for (const x of mine) if (x.broke) trial.push(`"${kind}", round ${x.round}: ${x.broke}`)
    if (good.length < rounds) { const why = [...new Set(mine.filter(x => !x.reached && !x.broke).map(x => x.why))]; trial.push(`"${kind}": ${good.length} of ${rounds} rounds reached what was to be tried${why.length ? ` (${why.join('; ')})` : ''}`) }
    // A round without its condition is no pass, but what is wrong in it is wrong all the same.
    for (const x of mine.filter(x => x.m && !x.broke)) {
      let bad = 0
      for (const rule of rules[kind]) {
        let ok; try { ok = RULES[rule](x.m) } catch { if (x.reached) { trial.push(`"${kind}", round ${x.round}: not measured: ${rule}`); bad++ } continue }
        if (!ok && !(rule === answered && !x.reached && !x.m.orders.length)) { bad++; broken.set(rule, [...broken.get(rule) ?? [], `"${kind}" ${x.round}`]) }
      }
      if (x.reached && !bad) right++
    }
    text.push(`${row} "${kind}": ${right} of ${good.length} rounds right${mine.length > good.length ? `, ${mine.length - good.length} more did not count` : ''}`)
  }
  for (const [rule, where] of broken) text.push(`BROKEN: ${rule}. ${where.length} rounds: ${where.join(', ')}`)
  for (const x of trial) text.push(`THE TRIAL BROKE: ${x}`)
  if (!fault) return { code: broken.size ? 1 : trial.length ? 2 : 0, text: [...text, broken.size ? 'RED: a rule was broken' : trial.length ? 'NO RESULT: the trial itself broke' : 'GREEN'] }
  const { what, red, also } = FAULTS[fault], other = [...broken.keys()].filter(r => r !== red && !also.includes(r))
  if (trial.length) return { code: 2, text: [...text, 'NO RESULT: the trial itself broke'] }
  if (!broken.has(red)) return { code: 1, text: [...text, `WRONG: fault ${fault} (${what}) was not noticed: "${red}" held`] }
  return other.length ? { code: 1, text: [...text, `WRONG: fault ${fault} turned more red than belongs to it: ${other.join('; ')}`] } : { code: 0, text: [...text, `RED AS PLANTED: ${fault}, ${what}`] }
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const { values: a, positionals: files } = parseArgs({ allowPositionals: true, options: { row: { type: 'string' }, rounds: { type: 'string', default: '20' }, only: { type: 'string' }, expect: { type: 'string' }, way: { type: 'string' }, fault: { type: 'string', default: '' } } })
  let lines = []; try { lines = files.flatMap(f => fs.readFileSync(f, 'utf8').split('\n').filter(Boolean).map(x => JSON.parse(x))) } catch (e) { console.log(`THE TRIAL BROKE: ${e.message}`); process.exit(2) }
  const r = judge(lines, { ...a, rounds: Number(a.rounds), only: a.only?.split(',').map(x => x.trim()) }); console.log(r.text.join('\n')); process.exit(r.code)
}
