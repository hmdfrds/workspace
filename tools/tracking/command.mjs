// Reads a call of a tool: does it hand in, mark or merge a pull request, or start a council, and with which text? Issue #144.
// A command is read word by word, because its text alone misleads: a note that only speaks of "gh pr merge" was refused on 2026-12-25,
// and "gh -R owner/repo pr merge" went through. Tests: tracked_tests.mjs.
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'

// What stands in a here-document is text and no command.
const withoutDocuments = s => s.replace(/<<-?\s*(['"]?)(\w+)\1([^\n]*)\n[\s\S]*?\n\s*\2(?=\n|\)|$)/g, '$3')

// The simple commands in a line of Bash or PowerShell, each as its words. A backslash stays, because Windows paths have them. What
// stands in "$(...)" is run too, so it is read as a line of its own.
export function commands(line) {
  const all = [[]], inner = []
  let word = null, quote = '', from = 0
  const end = () => { if (word !== null) all.at(-1).push(word); word = null }
  const text = withoutDocuments(line).replace(/[\\`]\r?\n/g, ' ')
  for (let i = 0; i < text.length; i++) {
    const c = text[i]
    if (quote) { if (c === quote) { if (c === '"') inner.push(...[...word.slice(from).matchAll(/\$\(([\s\S]*)\)/g)].map(m => m[1])); quote = '' } else if (c === '\\' && text[i + 1] === quote) word += text[++i]; else word += c }
    else if (word === null && /^@(['"])\r?\n/.test(text.slice(i, i + 4))) { const last = text.indexOf(`\n${text[i + 1]}@`, i + 2); word = text.slice(i + 2, last < 0 ? text.length : last).trim(); i = last < 0 ? text.length : last + 2 }
    else if (word === null && c === '#') { while (i + 1 < text.length && text[i + 1] !== '\n') i++ }
    else if (c === '"' || c === "'") { quote = c; word ??= ''; from = word.length }
    else if (/[;|&\n(){}`]/.test(c)) { end(); all.push([]) }
    else if (/\s/.test(c)) end()
    else word = (word ?? '') + c
  }
  end()
  return [...all.filter(w => w.length), ...inner.flatMap(commands)]
}

const BEFORE = /^(\$?\w+=.*|\$\w+|=|\d+[smh]?|timeout|time|env|exec|command|sudo|then|do|else|if|while|until|!|\$)$/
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

// What a call says with one of these flags; null when it does not.
function value(words, ...flags) {
  const at = words.findIndex(w => flags.some(f => w === f || f.startsWith('--') && w.startsWith(`${f}=`)))
  return at < 0 ? null : words[at].startsWith('--') && words[at].includes('=') ? words[at].slice(words[at].indexOf('=') + 1) : words[at + 1] ?? ''
}

// The pull request that a call would make, as { base }: the branch it wants to go into. Null when it makes none.
export function newPull(tool, input) {
  if (/github.*__create_pull_request$/.test(tool)) return { base: input.base || 'main' }
  const all = calls(String(input.command || ''))
  const words = all.find(creates)
  if (words) return { base: value(words, '-B', '--base') ?? 'main' }
  const api = all.find(HANDS_IN[2])
  return api ? { base: api.find(w => w.startsWith('base='))?.slice(5) ?? 'main' } : null
}

// The text of the pull request that a call would make: { text }, { unreadable }, or null when it makes none.
export function bodyOf(tool, input, cwd) {
  if (/create_pull_request$/.test(tool)) return { text: String(input.body ?? '') }
  const line = String(input.command || '')
  const words = calls(line).find(creates)
  if (!words) return null
  const file = value(words, '-F', '--body-file')
  const text = value(words, '-b', '--body') ?? ''
  // From a here-document: it stands somewhere in the line. From a variable or another command: nobody can know it here.
  if (file === '-' || file === null && /^\$/.test(text)) return line.includes('<<') ? { text: line } : { unreadable: file ?? text }
  if (file === null) return { text }
  try { return { text: readFileSync(resolve(cwd || '.', file.replace(/^\/([a-z])\//i, '$1:/')), 'utf8') } }
  catch { return { unreadable: file } }
}
