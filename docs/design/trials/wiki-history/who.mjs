// Every way in which the AI can write a page, against a real opencode with a stand-in for the AI; prints what opencode says about it, and the time of the file.
import fs from 'node:fs'
const [,, space] = process.argv, url = 'http://127.0.0.1:47632', auth = 'Basic ' + btoa('opencode:made-up')
const go = async (m, p, b) => { const r = await fetch(url + p, { method: m, headers: { authorization: auth, 'content-type': 'application/json' }, body: b && JSON.stringify(b) }); const t = await r.text(); if (!r.ok) console.log(m, p, r.status, t.slice(0, 300)); return t ? JSON.parse(t) : {} }
const chat = 'ses_' + Date.now().toString(16) + 'whotrial0000000000'.slice(0, 14)
console.log((await go('POST', '/api/session', { id: chat, title: 'T', agent: 'lead', location: { directory: space.replaceAll('/', '\\') } })).data?.id)
const wait = ms => new Promise(r => setTimeout(r, ms))
const quiet = async () => { await wait(700); for (let i = 0; i < 100; i++) { const a = (await go('GET', '/api/session/active')).data; if (!Object.keys(a).length) return; for (const id of Object.keys(a)) for (const q of (await go('GET', `/api/session/${id}/permission`)).data) await go('POST', `/api/session/${id}/permission/${q.id}/reply`, { decision: 'once' }); await wait(200) } console.log('not quiet') }
let n = 0
const say = async text => { await go('POST', `/api/session/${chat}/prompt`, { id: 'msg_' + (Date.now() * 4096 + n++).toString(16).padStart(12, '0') + 'aaaaaaaaaaaaaa', text }); await quiet() }
const call = (tool, input) => say(`CALL ${tool} ${JSON.stringify(input)}`)
await call('write', { path: 'Wiki/a.md', content: '# A\n' })
await call('edit', { path: space + '/Wiki/b.md', oldString: 'old words', newString: 'new words' })
await call('patch', { patchText: '*** Begin Patch\n*** Update File: Wiki/c.md\n@@\n-old words\n+patched words\n*** End Patch' })
await call('shell', { command: 'echo "from the shell" > Wiki/d.md' })
await call('execute', { code: 'await tools.write({ path: "Wiki/e.md", content: "# E\\n" })' })
await call('subagent', { agent: 'general', description: 'write f', prompt: 'CALL write {"path":"Wiki/f.md","content":"# From the helper\\n"}' })
await wait(3000); await quiet()
const show = async (id, deep) => {
  for (const m of (await go('GET', `/api/session/${id}/message?limit=100`)).data) {
    if (m.snapshot) console.log(deep, 'SNAPSHOT', JSON.stringify(m.snapshot))
    for (const c of m.content || []) if (c.type === 'tool') { const s = JSON.stringify(c.state); console.log(deep, c.name, JSON.stringify(c.time), s.slice(0, 900)) }
  }
  for (const k of (await go('GET', `/api/session?parentID=${id}&limit=100`)).data) { console.log(deep, 'helper', k.id, k.title); await show(k.id, deep + '  ') }
}
await show(chat, '')
for (const f of fs.readdirSync(space + '/Wiki')) console.log(f, fs.statSync(space + '/Wiki/' + f).mtimeMs)
