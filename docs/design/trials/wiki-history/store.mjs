// Trial: fast-import as the only writer of a bare store; time, exact bytes, and what a killed one leaves.
import { spawnSync, spawn } from 'node:child_process'
import fs from 'node:fs'
const dir = process.argv[2] + '/History'
fs.rmSync(dir, { recursive: true, force: true })
const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith('GIT_')))
Object.assign(env, { GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null', LC_ALL: 'C', GIT_ATTR_NOSYSTEM: '1' })
const git = (args, input) => { const t = performance.now(); const r = spawnSync('git', ['--git-dir=' + dir, ...args], { env, input, maxBuffer: 1e9 }); console.log(args.join(' ').slice(0, 60), r.status, (performance.now() - t).toFixed(0) + ' ms', r.stderr.toString().trim().slice(0, 200)); return r.stdout }
git(['init', '-q', '--bare', '--template=', '-b', 'main', dir])
const commit = (who, at, files, from) => Buffer.concat([Buffer.from(`commit refs/heads/main\nauthor ${who} <${who.replaceAll(' ', '-')}> ${at} +0000\ncommitter history <history> ${at} +0000\ndata 0\n${from ? `from ${from}\n` : ''}`), ...files.flatMap(([p, b]) => b === null ? [Buffer.from(`D "${p}"\n`)] : [Buffer.from(`M 100644 inline "${p}"\ndata ${b.length}\n`), b, Buffer.from('\n')]), Buffer.from('\n')])
const pages = []; for (let i = 0; i < 300; i++) pages.push([`Wiki/seite-${i} ä.md`, Buffer.from(`# Page ${i}\r\n\r\n` + `words ${i} `.repeat(200) + '\r\n')])
git(['fast-import', '--quiet', '--done', '--date-format=raw'], Buffer.concat([commit('first', 1700000000, pages), Buffer.from('done\n')]))
const head = () => git(['rev-parse', 'refs/heads/main']).toString().trim()
for (let i = 0; i < 4; i++) git(['fast-import', '--quiet', '--done'], Buffer.concat([commit('you', 1700000100 + i, [[pages[3][0], Buffer.from('new ' + i + '\r\n')]], head()), Buffer.from('done\n')]))
git(['ls-tree', '-r', '-z', 'refs/heads/main'])
console.log(git(['log', '-z', '--no-renames', '--name-status', '--format=%H%x00%an%x00%at', 'refs/heads/main', '--', pages[3][0]]).toString().replaceAll('\0', '|').slice(0, 500))
console.log(git(['cat-file', 'blob', head() + ':' + pages[4][0]]).equals(pages[4][1]))
console.log('entries', fs.readdirSync(dir), fs.readdirSync(dir + '/objects').length)
// A wrong parent, as when two windows write.
const h = head(); git(['fast-import', '--quiet', '--done'], Buffer.concat([commit('you', 1700000200, [['Wiki/x.md', Buffer.from('x')]], h), Buffer.from('done\n')]))
git(['fast-import', '--quiet', '--done'], Buffer.concat([commit('you', 1700000201, [['Wiki/y.md', Buffer.from('y')]], h), Buffer.from('done\n')]))
// Killed in the middle.
const before = head()
const c = spawn('git', ['--git-dir=' + dir, 'fast-import', '--quiet', '--done'], { env })
c.stdin.on('error', () => {}); c.stdin.write(commit('you', 1700000300, pages.map(([p]) => [p, Buffer.from('half ' + p)]), before))
await new Promise(r => setTimeout(r, 400)); c.kill('SIGKILL'); await new Promise(r => c.on('close', r))
console.log('same head after kill', head() === before, fs.readdirSync(dir), fs.readdirSync(dir + '/objects/pack'))
git(['fast-import', '--quiet', '--done'], Buffer.concat([commit('you', 1700000400, [['Wiki/z.md', Buffer.from('z')]], before), Buffer.from('done\n')]))
// Many entries: what a list costs then.
let n = [], from = head(); for (let i = 0; i < 10000; i++) { n.push(commit(i % 2 ? 'you' : 'the AI', 1700001000 + i, [[pages[i % 300][0], Buffer.from('v' + i)]], i ? '' : from)) }
git(['fast-import', '--quiet', '--done'], Buffer.concat([...n, Buffer.from('done\n')]))
git(['log', '-z', '--no-renames', '--name-status', '--format=%H%x00%an%x00%at', 'refs/heads/main', '--', pages[3][0]])
git(['gc', '--auto', '--quiet']); git(['fsck'])
