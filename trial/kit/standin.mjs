// The stand-in for the AI. It answers by the words of the last message and writes down every request, so that requests can be counted.
// No real model is ever asked. Round 1, section 19 ("How to count"). It runs in the process of the row, so its clock is the clock of the row.
//   SLOW n            streams n pieces, ten in a second
//   AGAIN n           the same when opencode tells it to go on after a death ("The server restarted ..."); without it that is answered at once
//   TOOL name {json}  calls a tool once; TOOLS 2 name {json} twice at once
//   anything else     is answered at once
import http from 'node:http'
import { sleep } from './opencode.mjs'

/** What opencode tells the AI after a death (packages/core/src/session/execution/restart.ts:50, v2.6.4). */
export const NOTICE = 'The server restarted while you were working'
const words = m => typeof m?.content === 'string' ? m.content : (m?.content ?? []).map(c => c.text ?? '').join(' ')
// opencode takes a summary only in its own form, else a shortening fails (round 1, section 21, "What went wrong on the way"). The first one and
// those after it are asked for in other words, with this sentence in both (packages/core/src/session/compaction.ts:253-277, v2.6.4).
const SUMMARY = '## Objective\nA trial.\n\n## Requirements\n- none\n\n## Work State\n\n### Completed\n- all\n\n## Next Move\nWait.\n'

/** What to do with these messages: { tool, times, args } or { slow } or { say }. */
export function answer(messages) {
  const end = messages.at(-1); if (end.role !== 'user') return { say: 'Done.' }
  // A report behind an order does not hide the order: an AI reads both.
  const open = messages.slice(messages.findLastIndex(m => m.role !== 'user') + 1)
  const text = words(/^<background-result/.test(words(end)) ? open.find(m => /TOOL/.test(words(m))) ?? end : end)
  if (text.includes('Return only the structured summary in the requested format.')) return { say: SUMMARY }
  if (text.startsWith(NOTICE)) { const n = words(messages.findLast(m => /AGAIN \d/.test(words(m)))).match(/AGAIN (\d+)/); return n ? { slow: Number(n[1]) } : { say: 'I go on.' } }
  const tool = text.match(/TOOL(?:S (\d))? (\S+) (\{.*\})/s); if (tool) return { tool: tool[2], times: Number(tool[1] ?? 1), args: tool[3] }
  const slow = text.match(/SLOW (\d+)/); if (slow) return { slow: Number(slow[1]) }
  return { say: `Reply to: ${text.slice(-80)}` }
}

export class Standin {
  log = []   // { at, text, done, end }: done = answered to the end, end = when the line was closed
  async open(port) {
    this.server = http.createServer((q, r) => {
      let body = ''
      q.on('data', p => body += p)
      q.on('end', () => this.#answer(q, r, body))
    })
    await new Promise((go, no) => { this.server.on('error', no); this.server.listen(port, '127.0.0.1', go) })
  }
  close() { this.server.close(); this.server.closeAllConnections() }

  async #answer(q, r, body) {
    if (q.method === 'GET') return r.setHeader('content-type', 'application/json').end(JSON.stringify({ object: 'list', data: [{ id: 'stand-in', object: 'model' }] }))
    const { messages } = JSON.parse(body), entry = { at: Date.now(), text: messages.map(m => words(m).slice(0, 4000)).join('\n'), done: false, end: 0 }
    this.log.push(entry); r.on('close', () => { entry.end = Date.now() })
    const send = (delta, why) => r.write(`data: ${JSON.stringify({ id: 'x', object: 'chat.completion.chunk', created: 1, model: 'stand-in', choices: [{ index: 0, delta, ...(why && { finish_reason: why }) }] })}\n\n`)
    const end = why => { entry.done = true; send({}, why); r.end('data: [DONE]\n\n') }
    r.writeHead(200, { 'content-type': 'text/event-stream' })
    const what = answer(messages)
    if (what.slow) {
      for (let n = 1; n <= what.slow && !r.destroyed; n++) { send({ role: 'assistant', content: `word${n} ` }); await sleep(100) }
      if (!r.destroyed) end('stop')
    } else if (what.tool) {
      for (let n = 0; n < what.times; n++) send({ role: 'assistant', tool_calls: [{ index: n, id: `c${n}x${this.log.length}x${Date.now()}`, type: 'function', function: { name: what.tool, arguments: what.args } }] })
      end('tool_calls')
    } else { send({ role: 'assistant', content: what.say }); end('stop') }
  }

  /** The requests with this word, since then. A name stands in every text of its conversation and of its helpers. */
  asked(word, since = 0) { return this.log.filter(x => x.at >= since && x.text.includes(word)) }
  /** Those that are still being answered. */
  working(word) { return this.log.filter(x => !x.end && x.text.includes(word)) }
}
