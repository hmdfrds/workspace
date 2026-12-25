// Writes every idea of a module council, with the checker's verdict, into docs/design/modules/<module>-ideas.md, where tracked.mjs reads it.
// Shown to the person together with the design. node ideas.mjs <result file of the workflow run> <Module>
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const [file, module] = process.argv.slice(2)
const { ledger, rounds } = JSON.parse(readFileSync(file, 'utf8')).result
const say = { holds: 'held', 'holds smaller': 'held, in a smaller form', struck: 'struck' }
const count = v => ledger.filter(i => i.verdict === v).length
const out = [`# ${module}: every idea of the council`, '', `${ledger.length} ideas in ${rounds.length} rounds: ${count('holds')} held, ${count('holds smaller')} held in a smaller form, ${count('struck')} were struck. "Held" means that a second AI could not refute it. Where each one went stands in ${module.toLowerCase()}-places.json and in the issue of the module.`]
let round = 0
for (const i of ledger) {
  if (i.round !== round) out.push('', `## Round ${round = i.round}`)
  out.push('', `### ${i.name}`, '', i.what.trim(), '', `**${say[i.verdict] || 'struck'}.** ${i.why || ''}`.trim())
}
const to = join(dirname(fileURLToPath(import.meta.url)), '..', '..', 'docs', 'design', 'modules', `${module.toLowerCase()}-ideas.md`)
writeFileSync(to, out.join('\n') + '\n')
console.log(`${ledger.length} ideas in ${to}`)
