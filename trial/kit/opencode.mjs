// One real opencode in an empty made-up home: start it, ask it, kill it. Windows and Linux.
// For step 0 of round 1 (rounds/conversation/round-1.md, section 13). Proven by every row: a start that fails ends the round as "the trial broke".
import { spawn } from 'node:child_process'
import fs from 'node:fs'
import net from 'node:net'
import path from 'node:path'

export const WINDOWS = process.platform === 'win32'
export const sleep = ms => new Promise(go => setTimeout(go, ms))
/** Asks until something true comes, or null when the time is up. */
export const until = async (ask, ms = 20000, step = 20) => {
  const end = Date.now() + ms
  for (;;) { const r = await ask(); if (r) return r; if (Date.now() > end) return null; await sleep(step) }
}

const SIGNS = '0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz'
let last = 0n
/** An id as opencode makes them: the time first, so that they sort. Sessions count downwards. Two in one millisecond still differ. */
export const newId = kind => {
  let t = BigInt(Date.now()) * 4096n + 1n; if (t <= last) t = last + 1n; last = t
  t %= 1n << 48n; if (kind === 'ses') t = (1n << 48n) - 1n - t
  return `${kind}_${t.toString(16).padStart(12, '0')}${Array.from({ length: 14 }, () => SIGNS[Math.floor(Math.random() * 62)]).join('')}`
}

/** Where a program of the computer lies, for the short PATH of the made-up home. */
const folderOf = program => (process.env.PATH ?? process.env.Path ?? '').split(path.delimiter).find(d => d && fs.existsSync(path.join(d, program)))

export class Opencode {
  constructor({ exe, home, port, modelPort, fault = '', service = true }) {
    Object.assign(this, { exe, home, port, service, fault, exited: true, folder: path.join(home, 'ws'), guardLog: path.join(home, 'guard.log') })
    for (const d of ['state', 'data', 'config/opencode', 'cache', 'ws/.opencode/plugins', 'ws/Chats', 'roam', 'local', 'tmp']) fs.mkdirSync(path.join(home, d), { recursive: true })
    fs.copyFileSync(new URL('guard.js', import.meta.url), path.join(this.folder, '.opencode', 'plugins', 'guard.js'))
    // keep.tokens 60: a shortening really hides the older messages of these small conversations (row C, "shortened").
    fs.writeFileSync(path.join(home, 'standin.json'), JSON.stringify({
      $schema: 'https://opencode.ai/config.json', update: 'disable', model: 'standin/stand-in', compaction: { auto: true, keep: { tokens: 60 } },
      providers: { standin: { name: 'Stand-in', env: ['STANDIN_KEY'], package: '@opencode/ai/providers/openai-compatible', settings: { baseURL: `http://127.0.0.1:${modelPort}/v1` }, models: { 'stand-in': { name: 'Stand-in' } } } },
    }))
  }

  /** Nothing of the person's own environment goes in: no login, no settings, no name. */
  env() {
    const at = d => path.join(this.home, d), system = process.env.SystemRoot, git = folderOf(WINDOWS ? 'git.exe' : 'git')
    return {
      ...(WINDOWS
        ? { SystemRoot: system, SystemDrive: process.env.SystemDrive, PATHEXT: process.env.PATHEXT, ComSpec: process.env.ComSpec, USERPROFILE: this.home, APPDATA: at('roam'), LOCALAPPDATA: at('local'), TEMP: at('tmp'), TMP: at('tmp'),
            PATH: [`${system}\\System32`, system, `${system}\\System32\\WindowsPowerShell\\v1.0`, git].filter(Boolean).join(';') }
        : { PATH: [...new Set(['/usr/local/bin', '/usr/bin', '/bin', git].filter(Boolean))].join(':'), SHELL: '/bin/bash', LANG: 'C.UTF-8', TMPDIR: at('tmp') }),
      HOME: this.home, XDG_STATE_HOME: at('state'), XDG_DATA_HOME: at('data'), XDG_CONFIG_HOME: at('config'), XDG_CACHE_HOME: at('cache'),
      OPENCODE_CONFIG: at('standin.json'), OPENCODE_PASSWORD: 'x', OPENCODE_DISABLE_MODELS_FETCH: '1', OPENCODE_DISABLE_CLAUDE_CODE: '1', STANDIN_KEY: 'none',
      GUARD_FAULT: this.fault, GUARD_LOG: this.guardLog,
    }
  }

  /** As a service opencode writes its password into a file of its state folder. */
  #password() {
    if (!this.service) return 'x'
    const d = path.join(this.home, 'state', 'opencode'), f = fs.existsSync(d) && fs.readdirSync(d).find(x => /^service.*\.json$/.test(x))
    try { return f && JSON.parse(fs.readFileSync(path.join(d, f), 'utf8')).password } catch { return }   // half written: the next look has it
  }

  /** Back when it answers for the first time. Says how long that took. */
  async start() {
    if (!this.exited) throw Error('opencode still runs')
    const t = Date.now(), d = path.join(this.home, 'state', 'opencode')
    if (fs.existsSync(d)) for (const f of fs.readdirSync(d)) if (/^service.*\.json$/.test(f)) fs.rmSync(path.join(d, f))   // of the one that was killed
    this.said = ''; this.exited = false; this.pw = undefined
    // On Linux a group of its own, so that kill() reaches what it started as well.
    const p = this.process = spawn(this.exe, ['serve', ...(this.service ? ['--service'] : []), '--port', String(this.port), '--hostname', '127.0.0.1'], { env: this.env(), cwd: this.home, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true, detached: !WINDOWS })
    for (const s of [p.stdout, p.stderr]) s.on('data', x => { this.said = (this.said + x).slice(-4000) })
    p.on('error', e => { this.exited = true; this.said += e.message }); p.on('exit', code => { this.exited = true; this.code = code })
    for (;;) {
      if (this.exited) throw Error(`opencode did not start, it ended with ${this.code}: ${this.said.slice(-600)}`)
      if (Date.now() - t > 90000) throw Error(`opencode did not answer within 90 s: ${this.said.slice(-600)}`)
      if (this.pw = this.#password()) { const r = await this.call('GET', '/api/session/active').catch(() => null); if (r?.s === 200) return this.up = Date.now(), this.up - t }
      await sleep(3)
    }
  }

  /** Dead at once, as when the power goes: nothing is said to it. Back when nobody answers at its door any more. */
  async kill() {
    if (this.exited) return
    // `serve` is one process on Windows; the commands that it started end by themselves (row C uses one of 2 s).
    if (WINDOWS) this.process.kill('SIGKILL'); else try { process.kill(-this.process.pid, 'SIGKILL') } catch (e) { if (e.code !== 'ESRCH') throw e }
    if (!await until(() => this.exited, 10000, 1)) throw Error('opencode could not be killed')
    const shut = () => new Promise(go => { const s = net.connect(this.port, '127.0.0.1'); s.on('connect', () => { s.destroy(); go(false) }); s.on('error', () => go(true)) })
    if (!await until(shut, 10000, 20)) throw Error('somebody still answers at the door of the opencode that was killed')
  }

  async call(method, where, body) {
    const r = await fetch(`http://127.0.0.1:${this.port}${where}`, { method, headers: { authorization: 'Basic ' + Buffer.from('opencode:' + this.pw).toString('base64'), ...(body !== undefined && { 'content-type': 'application/json' }) }, body: body === undefined ? undefined : JSON.stringify(body) })
    const t = await r.text(); let j; try { j = JSON.parse(t) } catch { j = t }
    return { s: r.status, j, d: j?.data }
  }
  /** The same where only the data is wanted. Another answer than 2xx is a fault of the trial. */
  async data(method, where, body) { const r = await this.call(method, where, body); if (r.s < 200 || r.s > 299) throw Error(`${method} ${where.replace(/\w{20,}/g, '…')} answered ${r.s}: ${JSON.stringify(r.j).slice(0, 200)}`); return r.d }

  // The title is given, so none is asked for beside the turn (round 1, section 19, "How to count").
  make(s, { directory = this.folder, file } = {}) { return this.data('POST', '/api/session', { id: s, title: 'T', location: { directory }, ...(file && { metadata: { workspace: { file } } }) }) }
  prompt(s, body) { return this.call('POST', `/api/session/${s}/prompt`, body) }
  /** What opencode itself puts into a conversation: the report of a command or of a helper. */
  report(s, text) { return this.data('POST', `/api/session/${s}/synthetic`, { text, delivery: 'steer' }) }
  session(s) { return this.data('GET', `/api/session/${s}`) }
  messages(s) { return this.data('GET', `/api/session/${s}/message?limit=200&order=asc`) }
  message(s, m) { return this.call('GET', `/api/session/${s}/message/${m}`) }
  inbox(s) { return this.data('GET', `/api/session/${s}/inbox`) }
  active() { return this.data('GET', '/api/session/active') }
  helperList(s) { return this.data('GET', `/api/session?parentID=${s}&limit=50`) }
  async helpers(s) { return (await this.helperList(s)).map(x => x.id) }
  interrupt(s) { return this.data('POST', `/api/session/${s}/interrupt`) }
  rpc(method, input) { return method === 'look' ? this.#rpc(method, { chats: [input.chat] }).then(r => ({ ok: !!r.ok && !!r.all[0].ours, ...r.all?.[0] })) : this.#rpc(method, input) }
  #rpc(method, input) { return this.call('POST', `/api/rpc/workspaceChat/${method}?location%5Bdirectory%5D=${encodeURIComponent(this.folder)}`, { input }).then(r => r.j?.data?.output ?? r.j?.output ?? r.j?.data ?? { ok: false }, () => ({ ok: false })) }

  /** What the guard wrote down, oldest first. */
  guarded() { return fs.existsSync(this.guardLog) ? fs.readFileSync(this.guardLog, 'utf8').split('\n').filter(x => x.endsWith('}')).map(x => JSON.parse(x)) : [] }
}
