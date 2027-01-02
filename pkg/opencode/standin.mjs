// Stands in for the AI of opencode in the tests that need a real opencode (live_tests.blood here and in app/): `node standin.mjs <port>` speaks
// the chat format of OpenAI on this computer. What it answers is chosen by the words it hears, so a run always goes the same way. For lines of the
// page it follows "# Lines from the page" of lead.md to the letter.
//
//   "CALL <tool> {…}"                 -> uses that tool, then "Tool said: …"
//   "LINES" on a task                -> the line numbers visible in this request
//   A task adds "The page: Tasks/…" between its title and (line 47), and a line of a day "The line: Today/…". A line of a day that has a page has both.
//   lead, "why …" with (line 47)      -> "47: Because …"
//   lead, "<what> in <folder>" (…)    -> an order "47: <what>" to a helper, then, when that is done, "47: Done."
//   helper, "WORK 47 <what> in <folder>" -> one commit in that folder
//   "WATCH <chat id>" in an order   -> GET /requests/<chat id> counts its requests and open slow replies
//   "LIMIT <message id>"             -> a usage limit of 20 seconds, then the number of the request
//   "SLOW" as the last word heard     -> "word 1 word 2 …", ten in a second for half a minute, or until opencode hangs up
//   "STAYS SLOW"                     -> the same, and once more when opencode was started again and tells it to go on with that
//   "NOTES"                          -> how many notes of the program this request had: in the words of a message, and as a message of their own (app/lead_tool.blood). Those in the
//                                       report of a helper are counted apart, with the page that they name
//   anything else                     -> "Stand-in reply to: …"
import http from 'node:http'

const words = m => typeof m?.content === 'string' ? m.content : (m?.content || []).map(c => c.text || '').join(' ')
const assigned = text => text.match(/([^\n]*)(?:\nThe page: Tasks\/[^\n]+)?(?:\nThe line: Today\/[^\n]+)?\n\n\(line (\d+)\)/)
// What the program adds for Lead is no word of anybody: it is counted, and the rest is answered as if it were not there.
const NOTE = /<note from="the program, not the person">.*?<\/note>/gs
function without_notes(messages) {
  const notes = { beside: 0, alone: 0, again: [] }
  const rest = messages.flatMap(m => {
    const text = words(m), found = m.role === 'user' ? text.match(NOTE)?.length ?? 0 : 0
    if (!found) return [m]
    const own = text.replace(NOTE, '').trim()
    if (text.startsWith('<background-result ')) notes.again.push(...text.match(NOTE).map(n => n.match(/read ((?:Tasks|Today)\/.+) again/)?.[1]))
    else notes[own ? 'beside' : 'alone'] += found
    return own ? [{ ...m, content: own }] : []
  })
  return { messages: rest, notes }
}

// The commit that a helper was sent for, on its way or made.
function work(order, done) {
  const [, line, what, folder] = order
  if (done) return { said: [`READY ${line}`], calls: [] }
  return { said: [], calls: [['shell', { command: `git -c user.name=Ana -c user.email=ana@example.com commit -q --allow-empty -m "${what}"`, workdir: folder }]] }
}

// The words of a person and the report of a helper are both messages of the user for the AI (packages/core/src/session/runner/to-llm-message.ts:383,
// v2.6.4), and they can come together. So all that is new since the AI spoke last gets its answer, not only the last of it (issue #671).
function answer(messages, notes) {
  const last = messages.at(-1)
  if (last?.role === 'user' && words(last).trim() === 'NOTES') return { said: [`Notes: ${notes.beside} beside words, ${notes.alone} alone.${notes.again.map(page => ` In a report: ${page}.`).join('')}`], calls: [] }
  if (last?.role === 'user' && assigned(words(last))?.[1] === 'LINES') {
    const lines = messages.filter(m => m.role === 'user').map(m => assigned(words(m))?.[2]).filter(Boolean)
    return { said: [`${lines.at(-1)}: Orders ${lines.join(', ')}.`], calls: [] }
  }
  const spoke = messages.findLastIndex(m => m.role === 'assistant')
  const fresh = messages.slice(spoke + 1), heard = fresh.filter(m => m.role === 'user').map(words), results = fresh.filter(m => m.role === 'tool').map(words)
  const order = messages.filter(m => m.role === 'user').map(words).map(t => t.match(/WORK (\d+) (.*) in (\S+)/)).find(Boolean)
  if (order) return work(order, results.length > 0)
  const said = [], calls = []
  // An order for a line of the page has its number in front.
  const ordered = messages[spoke]?.tool_calls?.some(c => /^\d+: /.test(JSON.parse(c.function.arguments).description || ''))
  for (const text of results) said.push(ordered ? 'A helper is at it.' : `Tool said: ${text.slice(0, 200)}`)
  for (const text of heard) {
    const call = text.match(/CALL (\S+) (\{.*\})/s), ready = text.match(/READY (\d+)/), line = assigned(text)
    if (call) calls.push([call[1], JSON.parse(call[2])])
    else if (ready) said.push(`${ready[1]}: Done.`)
    else if (!line) said.push(`Stand-in reply to: ${text.slice(-60)}`)
    else if (line[1].startsWith('why ')) said.push(`${line[2]}: Because the stand-in says so.`)
    else calls.push(['subagent', { agent: 'general', description: `${line[2]}: ${line[1].split(' in ')[0]}`, prompt: `WORK ${line[2]} ${line[1]}` }])
  }
  return { said, calls }
}

// Only the last message counts: after a Stop opencode sends the one before it once more, together with what was written meanwhile.
function slow(messages) {
  const last = messages.at(-1)
  if (last?.role !== 'user') return false
  const text = words(last).trim()
  if (text.endsWith('without repeating completed work.')) return /\bSTAYS SLOW$/.test(words(messages.slice(0, -1).findLast(m => m.role === 'user')).trim())
  return /\bSLOW$/.test(assigned(text)?.[1] ?? text)
}

// As the chat format has it: words and tools can be in one answer.
function delta({ said, calls }) {
  const tools = calls.map(([name, input], index) => ({ index, id: `c${Date.now()}-${index}`, type: 'function', function: { name, arguments: JSON.stringify(input) } }))
  return { ...(said.length > 0 && { content: said.join('\n') }), ...(tools.length > 0 && { tool_calls: tools }) }
}

// Count once per provider request. Both the Lead's history and its helpers' orders carry the same mark.
const watches = new Map()
function watch(messages, reply) {
  const chat = messages.filter(m => m.role === 'user').map(m => words(m).match(/\bWATCH (ses_\w+)\b/)?.[1]).find(Boolean)
  if (!chat) return
  const seen = watches.get(chat) ?? { total: 0, streaming: 0 }
  watches.set(chat, seen)
  seen.total++
  if (slow(messages)) {
    seen.streaming++
    reply.once('close', () => { seen.streaming-- })
  }
}

// A distinct order per run. Count the provider requests even when a second message wakes the chat.
// Long enough for the steps of the live test. Four seconds were not, in 6 of 56 runs on GitHub (#1307).
const LIMIT = 20
const limits = new Map()
function limited(messages, reply) {
  const order = messages.filter(m => m.role === 'user').map(words).findLast(t => /^LIMIT msg_\w+$/.test(t))
  if (!order) return
  if (!limits.has(order)) {
    limits.set(order, { at: performance.now(), count: 1 })
    reply.writeHead(429, { 'content-type': 'application/json', 'retry-after': String(LIMIT) })
    reply.end(JSON.stringify({ error: { code: 'GoUsageLimitError', type: 'GoUsageLimitError', message: 'Weekly usage limit reached.' } }))
    return
  }
  const test = limits.get(order)
  return `Request ${++test.count} ${performance.now() - test.at >= LIMIT * 1000 ? 'on time' : 'too early'}`
}

http.createServer((asked, reply) => {
  let body = ''
  asked.on('data', part => body += part)
  asked.on('end', async () => {
    const count = asked.method === 'GET' && asked.url.match(/^\/requests\/(ses_\w+)$/)
    if (count) return reply.setHeader('content-type', 'application/json').end(JSON.stringify(watches.get(count[1]) ?? { total: 0, streaming: 0 }))
    if (asked.method === 'GET') return reply.setHeader('content-type', 'application/json').end(JSON.stringify({ object: 'list', data: [{ id: 'stand-in', object: 'model' }] }))
    const { messages, notes } = without_notes(JSON.parse(body).messages)
    watch(messages, reply)
    const check = limited(messages, reply)
    if (reply.writableEnded) return
    const send = choice => reply.write(`data: ${JSON.stringify({ id: 'x', object: 'chat.completion.chunk', created: 1, model: 'stand-in', choices: [{ index: 0, ...choice }] })}\n\n`)
    reply.writeHead(200, { 'content-type': 'text/event-stream' })
    if (slow(messages)) {
      for (let n = 1; n <= 300 && !reply.destroyed; n++) {
        send({ delta: { role: 'assistant', content: `word ${n} ` } })
        await new Promise(go => setTimeout(go, 100))
      }
      if (reply.destroyed) return
      send({ delta: {}, finish_reason: 'stop' })
      return reply.end('data: [DONE]\n\n')
    }
    const told = check ? { content: check } : delta(answer(messages, notes))
    send({ delta: { role: 'assistant', ...told } })
    send({ delta: {}, finish_reason: told.tool_calls ? 'tool_calls' : 'stop' })
    reply.end('data: [DONE]\n\n')
  })
}).listen(Number(process.argv[2]), '127.0.0.1', () => console.log('ready'))
