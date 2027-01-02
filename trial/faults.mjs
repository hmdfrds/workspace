// Each planted fault of round 1, section 19, in the kinds where it has to be seen: b, d, f, g and h, and k of candidate B. Each has to turn its row red for the reason that belongs to it.
// node faults.mjs --opencode PATH [--only b1,g] [--out FOLDER] [--work FOLDER]. Ends with 0 when all did, 1 when one was not noticed or red for another reason, 2 when the trial broke.
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { parseArgs } from 'node:util'

// Rounds: in row A only those with helpers show fault b, and fault b2 only those with a slow disk as well (1 in 4). g shows where the conversation itself is at
// work, h where its helpers are too (each 1 in 2). Measured on 2.6.4, README.
const PLAN = [
  ['b1', 'a', '0 ms', 8], ['b1', 'c', 'reports while the disk is busy', 4], ['b2', 'a', '0 ms', 8], ['b2', 'c', 'reports while the disk is busy', 4],
  ['d', 'c', 'an older order arrives late', 4], ['f', 'c', 'a newer order', 4], ['g', 'c', 'typed while we interrupt', 8], ['h', 'c', 'typed while we interrupt', 8],
  ['k', 'e', 'plain serve 0 ms', 2, 'B'],
]
const { values: a } = parseArgs({ options: { opencode: { type: 'string', default: process.env.OPENCODE_EXE }, only: { type: 'string' }, rounds: { type: 'string' }, out: { type: 'string', default: '.' }, work: { type: 'string' }, port: { type: 'string', default: '33511' } } })
const here = name => fileURLToPath(new URL(name, import.meta.url)), only = a.only?.split(','), mine = PLAN.filter(([f]) => !only || only.includes(f)), codes = []
if (!mine.length) { console.log('no such fault'); process.exit(2) }
fs.mkdirSync(a.out, { recursive: true })
for (const [fault, row, kinds, n, way = 'A'] of mine) {
  const rounds = a.rounds ?? String(n), file = path.join(a.out, `fault-${fault}-${row}.jsonl`), run = (...x) => spawnSync(process.execPath, x, { stdio: 'inherit' }).status
  console.log(`\n=== fault ${fault}, row ${row.toUpperCase()}, ${kinds}`)
  run(here(`rows/${row}.mjs`), '--opencode', a.opencode ?? '', '--fault', fault, '--way', way, '--only', kinds, '--rounds', rounds, '--out', file, '--port', a.port, ...(a.work ? ['--work', path.join(a.work, `${fault}-${row}`)] : []))
  codes.push(run(here('judge.mjs'), '--row', row.toUpperCase(), '--only', kinds, '--rounds', rounds, '--way', way, '--fault', fault, file))
}
console.log(`\n${codes.filter(c => c === 0).length} of ${codes.length} are red as planted`)
process.exit(codes.includes(1) ? 1 : codes.every(c => c === 0) ? 0 : 2)
