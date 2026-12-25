// Reads a call of a tool: does it hand in, mark or merge a pull request, or start a council, and with which text? Issue #144.
// A command is read word by word, because its text alone misleads: a note that only speaks of "gh pr merge" was refused on 2026-12-25,
// and "gh -R owner/repo pr merge" went through. Tests: tracked_tests.mjs.
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'

// What stands in a here-document is text and no command.
const withoutDocuments = s => s.replace(/<<-?\s*(['"]?)(\w+)\1([^\n]*)\n[\s\S]*?\n\s*\2(?=\n|\)|$)/g, '$3')

// The simple commands in a line of Bash or PowerShell, each as its words. A backslash stays, because Windows paths have them.
export function commands(line) {
  const all = [[]]
  let word = null, quote = ''
  const end = () => { if (word !== null) all.at(-1).push(word); word = null }
  const text = withoutDocuments(line).replace(/[\\`]\r?\n/g, ' ')
  for (let i = 0; i < text.length; i++) {
    const c = text[i]
    if (quote) { if (c === quote) quote = ''; else if (c === '\\' && text[i + 1] === quote) word += text[++i]; else word += c }
    else if (c === '"' || c === "'") { quote = c; word ??= '' }
    else if (/[;|&\n(){}`]/.test(c)) { end(); all.push([]) }
    else if (/\s/.test(c)) end()
    else word = (word ?? '') + c
  }
  end()
  return all.filter(w => w.length)
}

const BEFORE = /^(\w+=.*|time|env|exec|command|sudo|then|do|else|if|while|until|!|\$)$/
const SHELL = /(^|[\\/])(bash|sh|cmd|powershell|pwsh|eval)(\.exe)?$/i

// The calls of gh in a line, without the program and without -R owner/repo. A shell that gets a command as text is read too.
function calls(line) {
  return commands(line).flatMap(all => {
    const words = all.slice(all.findIndex(w => !BEFORE.test(w)))
    if (SHELL.test(words[0])) return words.slice(1).filter(w => /\s/.test(w)).flatMap(calls)
    if (!/(^|[\\/])gh(\.exe|\.cmd)?$/i.test(words[0])) return []
    return [words.slice(1).filter((w, i, a) => !/^(-R|--repo)(=.*)?$/.test(w) && !/^(-R|--repo)$/.test(a[i - 1] ?? ''))]
  })
}

const creates = w => w[0] === 'pr' && (w[1] === 'create' || w[1] === 'new')
const HANDS_IN = [
  w => w[0] === 'pr' && /^(create|new|ready|merge)$/.test(w[1]),
  w => w[0] === 'api' && w.some(a => /^context=review\/independent$|\/pulls\/\d+\/merge$|(create|merge)PullRequest|markPullRequestReady/.test(a)),
  w => w[0] === 'api' && w.some(a => /\/pulls$/.test(a)) && w.some(a => /^(-[fFX]|--(raw-)?field|--input|--method)/.test(a)),
]

// Which check a call has to pass: none, only the councils (a new one starts), or everything (work is handed in, marked or merged).
export function gate(tool, input) {
  if (tool === 'Workflow') return /module-council/.test(JSON.stringify(input)) && !input.resumeFromRunId ? 'councils' : ''
  if (/github.*__(create_pull_request|merge_pull_request)$/.test(tool)) return 'all'
  return calls(String(input.command || '')).some(w => HANDS_IN.some(is => is(w))) ? 'all' : ''
}

// The text of the pull request that a call would make: { text }, { unreadable }, or null when it makes none.
export function bodyOf(tool, input, cwd) {
  if (/create_pull_request$/.test(tool)) return { text: String(input.body ?? '') }
  const line = String(input.command || '')
  const words = calls(line).find(creates)
  if (!words) return null
  const value = (...flags) => {
    const at = words.findIndex(w => flags.some(f => w === f || f.startsWith('--') && w.startsWith(`${f}=`)))
    return at < 0 ? null : words[at].startsWith('--') && words[at].includes('=') ? words[at].slice(words[at].indexOf('=') + 1) : words[at + 1] ?? ''
  }
  const file = value('-F', '--body-file')
  // From a here-document or another command: it stands somewhere in the line.
  if (file === '-') return { text: line }
  if (file === null) { const text = value('-b', '--body') ?? ''; return { text: text.includes('$(') || text.includes('`') ? line : text } }
  try { return { text: readFileSync(resolve(cwd || '.', file.replace(/^\/([a-z])\//i, '$1:/')), 'utf8') } }
  catch { return { unreadable: file } }
}
