// Does a wsl.exe of its own always give all that the program in the Linux wrote? node long1252.mjs NAME TIMES AT_ONCE BYTES
import { spawn } from 'node:child_process'
const [name, times, atOnce, bytes] = [process.argv[2], ...process.argv.slice(3).map(Number)]
const env = { ...process.env, WSL_UTF8: '1' }
const ask = () => new Promise(done => {
  const from = Date.now(), p = spawn('wsl.exe', ['-d', name, '--exec', 'head', '-c', String(bytes), '/dev/zero'], { env, cwd: 'C:/', stdio: ['pipe', 'pipe', 'pipe'] })
  let n = 0, err = ''
  p.stdin.end(); p.stdout.on('data', d => n += d.length); p.stderr.on('data', d => err += d)
  p.on('close', code => done({ n, code, ms: Date.now() - from, err: err.slice(0, 200) }))
})
const all = []
const one = async () => { while (all.length + busy < times) { busy++; const r = await ask(); busy--; all.push(r); if (r.n !== bytes || r.code !== 0) console.log(JSON.stringify(r)) } }
let busy = 0
await Promise.all(Array.from({ length: atOnce }, one))
const ms = all.map(a => a.ms).sort((a, b) => a - b)
console.log(`${all.length} asked, ${atOnce} at once, ${bytes} bytes: ${all.filter(a => a.code === 0 && a.n < bytes).length} short with code 0, ${all.filter(a => a.code !== 0).length} with another code; median ${ms[ms.length >> 1]} ms, longest ${ms.at(-1)} ms`)
