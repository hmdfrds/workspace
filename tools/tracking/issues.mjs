// What is wrong with the list of open issues: it shows what is really open, and in which step it comes. Issue #157.
// Why: on 2026-12-25 about 110 issues were open. 32 of them were built long ago or dropped, 70 had no step, and nothing said so.
// flow.mjs asks it at every message and at the end of a turn. Tests: issues_tests.mjs.

const page = (owner, name, after) => `{repository(owner:"${owner}",name:"${name}"){
  issues(states:OPEN,first:100${after ? `,after:"${after}"` : ''}){pageInfo{hasNextPage endCursor} nodes{number body lastEditedAt milestone{title} comments(last:1){nodes{createdAt}}}}
  pullRequests(states:MERGED,first:20,orderBy:{field:UPDATED_AT,direction:DESC}){nodes{number body mergedAt}}}}`

// Every open issue, and the pull requests that went in last. `ask` gets a query and gives what GitHub answers.
export function readIssues(ask, owner, name) {
  const issues = []
  let after = '', merged = []
  do {
    const r = ask(page(owner, name, after)).data.repository
    issues.push(...r.issues.nodes)
    merged = r.pullRequests.nodes
    after = r.issues.pageInfo.hasNextPage ? r.issues.pageInfo.endCursor : ''
  } while (after)
  return { issues, merged }
}

const BOX = /^\s*[-*] \[([ xX])\]/gm

export function untidy({ issues, merged }) {
  const all = []
  for (const i of issues) {
    if (!i.milestone) all.push(`issue #${i.number} has no step: gh issue edit ${i.number} --milestone "<step>"`)
    const boxes = [...i.body.matchAll(BOX)].map(m => m[1])
    if (boxes.length && !boxes.includes(' ')) all.push(`issue #${i.number} has every point done: close it, with the proof`)
    // A comment or a new text after the last part of it went in says what is left. Dates of GitHub compare as text.
    const said = [i.lastEditedAt ?? '', i.comments.nodes[0]?.createdAt ?? ''].sort().at(-1)
    const part = merged.filter(p => new RegExp(`\\bpart of #${i.number}\\b`, 'i').test(p.body) && p.mergedAt > said)[0]
    if (part) all.push(`a part of issue #${i.number} went in with #${part.number}: say there what is left, or close it`)
  }
  return all
}
