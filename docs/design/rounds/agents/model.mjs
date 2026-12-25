// Stand-in for the AI in the trial of #214: answers at once, or keeps on working when the order says so.
import http from 'node:http'
http.createServer((q, r) => { let b = ''; q.on('data', d => b += d); q.on('end', () => {
  if (q.method === 'GET') { r.setHeader('content-type', 'application/json'); return r.end(JSON.stringify({ object: 'list', data: [{ id: 'stand-in', object: 'model' }] })) }
  const last = JSON.parse(b).messages.at(-1), txt = typeof last.content === 'string' ? last.content : last.content.map(c => c.text || '').join(' ')
  const send = o => r.write('data: ' + JSON.stringify({ id: 'x', object: 'chat.completion.chunk', created: 1, model: 'stand-in', ...o }) + '\n\n')
  r.writeHead(200, { 'content-type': 'text/event-stream' })
  const slow = /price/i.test(txt)
  const say = slow ? 'I read `OrderService` first.\n\n' : 'Done. The order list has an **Export** button now.\n\n- `OrderController` has the new address `/orders/export`\n- empty columns are left out\n- 2 tests added, 48 passed\n'
  send({ choices: [{ index: 0, delta: { role: 'assistant', content: say } }] })
  const end = () => { send({ choices: [{ index: 0, delta: {}, finish_reason: 'stop' }], usage: { prompt_tokens: 10, completion_tokens: 40, total_tokens: 50 } }); r.end('data: [DONE]\n\n') }
  slow ? setTimeout(end, 600000) : end()
}) }).listen(47871, '127.0.0.1', () => console.log('ready'))
