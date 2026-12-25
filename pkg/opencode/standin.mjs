// Stands in for the AI of opencode in the tests that need a real opencode (live_tests.blood here and in app/): `node standin.mjs <port>` speaks
// the chat format of OpenAI on this computer. What it answers is chosen by the words it hears, so a run always goes the same way. For lines of the
// page it follows "# Lines from the page" of lead.md to the letter.
//
//   "CALL <tool> {…}"                 -> uses that tool, then "Tool said: …"
//   lead, "why …" with (line 47)      -> "47: Because …"
//   lead, "<what> in <folder>" (…)    -> an order "47: <what>" to a helper, then, when that is done, "47: Done."
//   helper, "WORK 47 <what> in <folder>" -> one commit in that folder
//   anything else                     -> "Stand-in reply to: …"
import http from 'node:http'

const words = m => typeof m?.content === 'string' ? m.content : (m?.content || []).map(c => c.text || '').join(' ')
const says = text => ({ content: text })
const calls = (name, input) => ({ tool_calls: [{ index: 0, id: 'c' + Date.now(), type: 'function', function: { name, arguments: JSON.stringify(input) } }] })

function answer(messages) {
  const last = messages.at(-1), text = words(last)
  const order = messages.filter(m => m.role === 'user').map(words).map(t => t.match(/WORK (\d+) (.*) in (\S+)/)).find(Boolean)
  if (order) {
    const [, line, what, folder] = order
    if (last.role === 'tool') return says(`READY ${line}`)
    return calls('shell', { command: `git -c user.name=Ana -c user.email=ana@example.com commit -q --allow-empty -m "${what}"`, workdir: folder })
  }
  const call = words(messages.findLast(m => m.role === 'user')).match(/CALL (\S+) (\{.*\})/s)
  if (last.role === 'tool') return says(call ? `Tool said: ${text.slice(0, 200)}` : 'A helper is at it.')
  if (call) return calls(call[1], JSON.parse(call[2]))
  const ready = text.match(/READY (\d+)/)
  if (ready) return says(`${ready[1]}: Done.`)
  const line = text.match(/([^\n]*)\n\n\(line (\d+)\)/)
  if (!line) return says(`Stand-in reply to: ${text.slice(-60)}`)
  if (line[1].startsWith('why ')) return says(`${line[2]}: Because the stand-in says so.`)
  return calls('subagent', { agent: 'general', description: `${line[2]}: ${line[1].split(' in ')[0]}`, prompt: `WORK ${line[2]} ${line[1]}` })
}

http.createServer((asked, reply) => {
  let body = ''
  asked.on('data', part => body += part)
  asked.on('end', () => {
    if (asked.method === 'GET') return reply.setHeader('content-type', 'application/json').end(JSON.stringify({ object: 'list', data: [{ id: 'stand-in', object: 'model' }] }))
    const delta = answer(JSON.parse(body).messages)
    const send = choice => reply.write(`data: ${JSON.stringify({ id: 'x', object: 'chat.completion.chunk', created: 1, model: 'stand-in', choices: [{ index: 0, ...choice }] })}\n\n`)
    reply.writeHead(200, { 'content-type': 'text/event-stream' })
    send({ delta: { role: 'assistant', ...delta } })
    send({ delta: {}, finish_reason: delta.tool_calls ? 'tool_calls' : 'stop' })
    reply.end('data: [DONE]\n\n')
  })
}).listen(Number(process.argv[2]), '127.0.0.1', () => console.log('ready'))
