export const meta = {
  name: 'design-round-1',
  description: 'Tavern design round 1: eight designers draw the same change with different ideas, readers who see only the pictures say what they understood, two judges compare, and a summary goes to Firda',
  whenToUse: 'Issue hmdfrds/tavern#3, once. Args: {root: the worktree folder, shots: a folder for the pictures}. Round 2 gets its own script.',
  phases: [
    { title: 'Draw', detail: 'eight designers, one idea each, three boards each' },
    { title: 'Read', detail: 'two readers per design see only the pictures' },
    { title: 'Compare', detail: 'one scorer, and two judges: living with it, building it' },
    { title: 'Conclude', detail: 'a short summary for Firda, then a critic' },
  ],
}

// Adapted from the games workspace's idea-council (Firda, 2026-12-23 00:24: "i think the look and feel ui/ux is the most
// important and we need to spend a long time and more agent on this [...] you can modified the workflow to follow the
// suitable base on what we doing"). What differs: the proposals are drawn, not argued, and the independent test is a
// reader who sees only the picture. Models are named on every agent, as ~/.claude/hooks/agent_guard.py asks.
const A = args || {}
if (!A.root || !A.shots) throw new Error('design-round-1 needs args.root and args.shots')
const BRIEF = `${A.root}/docs/design/round-1/BRIEF.md`
const STORY = `${A.root}/docs/design/example/STORY.md`

// "idea" is forced so the eight cannot drift to the same page; "ground" keeps their looks apart.
const IDEAS = [
  { key: 'village', name: 'The village', idea: 'The codebase is a small place seen from above. Each part of the code is a building or a corner of it, in the same spot every day, so you learn your way around. A change is something you can see from far away: lights on, smoke, a cart between two houses. Two repos are two sides of the same place.', ground: 'An illustrated map at dusk. Dark, with warm lights that mean something.' },
  { key: 'journal', name: 'The quest journal', idea: 'Every change is a quest somebody finished, written up in a journal: what was asked, what was done, what is still open, and one thing you must read before you turn the page. No rewards, no levels. The structure of a quest log is what helps, not the game.', ground: 'Not paper-coloured. Find another material for a journal, with deep colour and good typography.' },
  { key: 'panels', name: 'The story panels', idea: 'The change is told as a short comic, read in order: the trouble, the fix, the catch. Each panel is one fact, drawn. The most important panel is the biggest.', ground: 'Ink and one or two spot colours, like a printed comic or a webtoon. Bold and light.' },
  { key: 'road', name: 'The road', idea: 'Time is the picture. The change is a journey over days: who walked where, when the review found the two holes, where the two roads joined on 20 April, and what still lies ahead. You are standing at today.', ground: 'A wide, quiet landscape with air and distance. Light and cool.' },
  { key: 'innkeeper', name: 'The innkeeper', idea: 'You are told, not shown a report. A host in a scene says one short thing at a time, as in a visual novel, while the picture behind changes to match. You steer by choosing what to ask next. On board 1 the host speaks plain facts only, since no AI has run yet.', ground: 'An interior at night: one scene, one speaker, one line of text at a time.' },
  { key: 'one-line', name: 'One sentence', idea: 'Almost nothing is on the screen. One sentence, set very large, says it all, and every important word in it opens into more. The page grows only where you touch it. The risk is part of the sentence.', ground: 'Pure typography on one calm colour. At most one small drawing.' },
  { key: 'before-after', name: 'Before and after', idea: 'Never describe the code. Show what a person using the website sees before and after, side by side, as small drawn screens. Risks are shown the same way: what will go wrong, drawn as it will look on the day it happens.', ground: 'Two halves with strong contrast between them. Daylight.' },
  { key: 'best-of', name: 'The best of what exists', idea: 'First study how existing tools show changes and why people like or drop them: GitHub, Graphite, GitKraken, Linear, CodeSee, Gource, Stage-style AI review tools, and calm game interfaces such as Stardew Valley. Then combine the parts proven to work into one precise screen. Every borrowed part names its source and link in the notes. No tool is copied as a whole.', ground: 'A precise working tool that still feels warm. Dense in the right places, quiet elsewhere.' },
]

const DRAWN = {
  type: 'object', required: ['summary', 'copes', 'features', 'words', 'rounds', 'faults_left', 'unsure'],
  properties: {
    summary: { type: 'string', description: 'the design in two plain sentences' },
    copes: { type: 'string', description: 'how it copes with one line, 900 files, one repo, and nothing risky' },
    features: { type: 'array', maxItems: 3, items: { type: 'object', required: ['name', 'what', 'why', 'cost', 'board'], properties: { name: { type: 'string' }, what: { type: 'string' }, why: { type: 'string' }, cost: { type: 'string' }, board: { type: 'string', description: 'where it is drawn, or "not drawn"' } } } },
    words: { type: 'string', description: 'words on boards 1, 2 and 3 from the last run of look.mjs' },
    rounds: { type: 'integer', description: 'how many times the pictures were taken and looked at' },
    faults_left: { type: 'array', items: { type: 'string' } },
    unsure: { type: 'array', items: { type: 'string' }, description: 'what you doubt about your own design' },
  },
}
const SAID = { type: 'string', description: 'your own words; write "cannot tell" when the picture does not say' }
const UNDERSTOOD = {
  type: 'object', required: ['glance', 'full'],
  properties: {
    glance: { type: 'object', required: ['about', 'worry', 'next', 'eye'], properties: { about: SAID, worry: SAID, next: SAID, eye: { type: 'string', description: 'where your eye went first, second, third' } } },
    full: {
      type: 'object', required: ['what_changed', 'who_and_where', 'risks', 'next_step', 'why', 'tested', 'facts_or_guesses', 'marks', 'confusing', 'skipped', 'clicks'],
      properties: {
        what_changed: SAID, who_and_where: SAID, risks: { type: 'array', items: { type: 'string' }, description: 'biggest first, each with what could go wrong for whom' }, next_step: SAID,
        why: { type: 'string', description: 'why the change was made and why it looks the way it does' },
        tested: { type: 'string', description: 'was it tested, by whom or what, and what was not' },
        facts_or_guesses: { type: 'string', description: 'which statements come from people and which are the AI guessing, and how you could tell' },
        marks: { type: 'string', description: 'on board 3: what the AI marked, what the person marked, and how you would take over' },
        confusing: { type: 'array', items: { type: 'string' } }, skipped: { type: 'array', items: { type: 'string' }, description: 'what you did not bother to read' },
        clicks: { type: 'string', description: 'what you would click to get from board 1 to 2 and from 2 to 3' },
      },
    },
  },
}
const POINTS = { type: 'integer', minimum: 0, maximum: 2, description: '0 missed or wrong, 1 partly, 2 clearly right' }
const SCORES = {
  type: 'object', required: ['designs', 'notes'],
  properties: {
    designs: { type: 'array', items: { type: 'object', required: ['letter', 'readers'], properties: { letter: { type: 'string' }, readers: { type: 'array', items: {
      type: 'object', required: ['glance_what', 'glance_risk', 'glance_next', 'what', 'who_where', 'R1', 'R2', 'next', 'tested', 'why_W1_to_W3', 'guess_W4', 'false_beliefs'],
      properties: { glance_what: POINTS, glance_risk: POINTS, glance_next: POINTS, what: POINTS, who_where: POINTS, R1: POINTS, R2: POINTS, next: POINTS, tested: POINTS, why_W1_to_W3: POINTS, guess_W4: POINTS, false_beliefs: { type: 'array', items: { type: 'string' }, description: 'things the reader now believes that STORY.md contradicts' } } } } } } },
    notes: { type: 'string' },
  },
}
const VERDICTS = {
  type: 'object', required: ['designs', 'features', 'mix', 'all_miss'],
  properties: {
    designs: { type: 'array', items: { type: 'object', required: ['key', 'best', 'worst', 'broken_rules', 'verdict', 'grade'], properties: { key: { type: 'string' }, best: { type: 'string' }, worst: { type: 'string' }, broken_rules: { type: 'array', items: { type: 'string' } }, verdict: { type: 'string' }, grade: { type: 'integer', minimum: 1, maximum: 10 } } } },
    features: { type: 'array', items: { type: 'object', required: ['name', 'from', 'say', 'why'], properties: { name: { type: 'string' }, from: { type: 'array', items: { type: 'string' } }, say: { type: 'string', enum: ['yes', 'later', 'no'] }, why: { type: 'string' } } } },
    mix: { type: 'string', description: 'which parts of which designs would make the best whole, and why they fit together' },
    all_miss: { type: 'string', description: 'what none of the eight got right' },
  },
}
const SUMMARY = {
  type: 'object', required: ['designs', 'pick', 'features', 'learned', 'not_answered'],
  properties: {
    designs: { type: 'array', items: { type: 'object', required: ['key', 'line', 'good', 'bad'], properties: { key: { type: 'string' }, line: { type: 'string', description: 'at most 15 words' }, good: { type: 'string', description: 'at most 20 words' }, bad: { type: 'string', description: 'at most 20 words' } } } },
    pick: { type: 'object', required: ['base', 'add', 'why', 'runner_up'], properties: { base: { type: 'string' }, add: { type: 'array', items: { type: 'string' } }, why: { type: 'string' }, runner_up: { type: 'string' } } },
    features: { type: 'array', items: { type: 'object', required: ['name', 'what', 'say', 'why', 'version'], properties: { name: { type: 'string' }, what: { type: 'string', description: 'one plain sentence' }, say: { type: 'string', enum: ['yes', 'later', 'no'] }, why: { type: 'string' }, version: { type: 'string' } } } },
    learned: { type: 'array', items: { type: 'string' } }, not_answered: { type: 'array', items: { type: 'string' } },
  },
}
const CRITIQUE = { type: 'object', required: ['faults', 'missed', 'verdict'], properties: { faults: { type: 'array', items: { type: 'object', required: ['what', 'proof', 'severity'], properties: { what: { type: 'string' }, proof: { type: 'string' }, severity: { type: 'string', enum: ['must fix', 'should fix', 'small'] } } } }, missed: { type: 'array', items: { type: 'string' } }, verdict: { type: 'string' } } }

const shots = (key) => `${A.shots}/${key}`

const draw = (d) => agent(`You are one of eight designers. Your idea: "${d.name}".

${d.idea}

Your ground: ${d.ground}

The other seven ideas are ${IDEAS.filter((o) => o.key !== d.key).map((o) => o.name).join(', ')}. Stay out of their territory, and never look at their folders.

Read the brief first, all of it: ${BRIEF}
Then the content: ${STORY}

Your key is "${d.key}": write to ${A.root}/docs/design/round-1/${d.key}/ and nowhere else. Take pictures with:
node "${A.root}/tools/design/look.mjs" "${A.root}/docs/design/round-1/${d.key}" "${shots(d.key)}"

Push your idea as far as it can honestly go. A safe version of it is a wasted seat, and so is one where the idea is only decoration around an ordinary report. Decide the look on purpose before you write any markup: the one thing people should remember, the type, three to five colours, the layout, and what each board leaves out. Then draw, take pictures, open them, and judge them as a stranger who has two seconds and does not care. Fix what is ugly, crowded, dull or unclear, and go again, at least three times. Your last run of the tool must come after your last edit, because others will see those exact pictures.

Do not commit, push, or start WSL. Return the summary the schema asks for, with honest doubts.`, { label: `draw:${d.key}`, phase: 'Draw', model: 'opus', schema: DRAWN })

const read = (d, n) => agent(`You are a developer on a team that makes DSpace, a website where universities keep papers and theses. You have just pulled your teammates' work and you look up at the second screen. You are a little tired and you do not like reading. You have never seen this screen before.

Open ONLY the pictures named here, in this order. Do not open, list or search anything else: no code, no notes, no other folder. The point is what the pictures alone tell you.

1. Open ${shots(d.key)}/1-glance.png. It is small on purpose, as if you only glanced across the room. Decide your "glance" answers now, before you open the next picture, and do not change them afterwards. If you cannot read something, do not guess from tiny letters.
2. Open ${shots(d.key)}/1.png, the same screen up close.
3. Open ${shots(d.key)}/2.png, then ${shots(d.key)}/3.png, the next two screens you reach by clicking.

Then give your "full" answers, in your own words, from what the pictures say and nothing else. Say "cannot tell" when you cannot. Say what confused you. Being polite helps nobody.${n === 2 ? ' Skim: read only what pulls your eye, as people really do.' : ''}`, { label: `read:${d.key}:${n}`, phase: 'Read', model: 'sonnet', schema: UNDERSTOOD })

// Each design goes on to its readers as soon as it is drawn; nobody waits for the slowest designer.
const results = await pipeline(IDEAS,
  (d) => draw(d),
  async (drawn, d) => drawn && ({ key: d.key, drawn, readers: (await parallel([() => read(d, 1), () => read(d, 2)])).filter(Boolean) }),
)
const done = results.filter(Boolean)
const lost = IDEAS.filter((d) => !done.some((r) => r.key === d.key)).map((d) => d.key)
if (lost.length) log(`No result from: ${lost.join(', ')}`)
if (done.length < 2) throw new Error('fewer than two designs were drawn; nothing to compare')

phase('Compare')
const letter = (i) => 'ABCDEFGH'[i]
const features = done.flatMap((r) => r.drawn.features.map((f) => ({ from: r.key, ...f })))
const judge = (who, what) => agent(`You judge ${done.length} designs for the same screen. ${who}

Read the brief: ${BRIEF}
The content they all draw: ${STORY}

Look at every picture, three per design, at full size: ${done.map((r) => `${shots(r.key)}/1.png, 2.png and 3.png`).join('; ')}.
Then read each designer's notes: ${done.map((r) => `${A.root}/docs/design/round-1/${r.key}/notes.md`).join(', ')}.

${what}

Judge what is on the screen, not what the notes promise. Name the exact spot when you praise or complain. Use the whole range of grades; two designs with the same grade need a reason. Check the rules that do not bend one by one for each design, against the pictures. The designers propose these features; merge the ones that are the same thing and give each a yes, a later or a no: ${JSON.stringify(features)}

Do not edit anything.`, { label: `judge:${who.split(' ')[2]}`, phase: 'Compare', model: 'opus', schema: VERDICTS })

const [scores, living, building] = await parallel([
  () => agent(`Score how well readers understood ${done.length} designs. You do not know the designs and must not look for them: open only ${STORY}, which is the answer key. Each design has a letter, and each had readers who saw only pictures of it.

Give each reader points per item: "glance_*" from the glance answers, the rest from the full answers. "what" means F1 and F2 in plain words. "who_where" means both teammates or both repos are recognised. "next" means N1, asking FrancescoMolinaro or looking at the server log, with N2 as a bonus. "tested" means T1 and T2: tested by people and by automatic tests, but not for the things in MUST READ. "why_W1_to_W3" means the release blockers, the team's choice to forbid odd letters, and why the UI half grew. "guess_W4" means the reader knows that "the glued words were probably not meant" is only the AI's guess. Someone who thinks shared addresses are now fixed, or that glued words hit every site, holds a false belief. Score meaning, not wording. A vague answer that would fit any change gets 0. List every false belief, since a design that misleads is worse than one that hides. Be equally strict with all.

${JSON.stringify(done.map((r, i) => ({ letter: letter(i), readers: r.readers })))}`, { label: 'score', phase: 'Compare', model: 'opus', schema: SCORES }),
  () => judge('You are living with this screen: it is on your second monitor all day, every day, for a year.', 'Judge it as Firda would live with it. After the fiftieth change, is it still pleasant, or has the joke worn off? Does it make you want to look? Do you know in two seconds whether something needs you? Is it cozy and a little funny without trying hard? Is the drawing good, or is it clumsy? Would you show it to a friend?'),
  () => judge('You are building this screen in Rust with gpui, for real data, and you will maintain it.', 'Judge whether it is real. For every element, ask which data draws it and what happens for a one-line change, 900 files, one repo, no risks, forty changes in a day, very long names, and a repo nobody has drawn anything for. A picture that only works for this story is a painting, not a design. gpui draws boxes, text, images, paths and simple animation. Say what is cheap, what is hard, and what is impossible. Also judge whether an AI could really point at, move and mark this picture, since that comes in v0.2.'),
])

phase('Conclude')
const table = scores && scores.designs.map((s) => { const i = 'ABCDEFGH'.indexOf(s.letter); return { key: done[i]?.key, readers: s.readers } })
const material = JSON.stringify({ designs: done.map((r) => ({ key: r.key, drawn: r.drawn, confusing: r.readers.flatMap((x) => x.full.confusing) })), scores: table, scorer_notes: scores?.notes, living, building, no_result: lost })
const summary = await agent(`Write the summary of design round 1 for Firda, who decides which design goes on and hates walls of text. Read the brief (${BRIEF}) and look at all the pictures yourself before you write: ${done.map((r) => `${shots(r.key)}/1.png, 2.png, 3.png`).join('; ')}.

Everything the round produced: ${material}

Rules for the summary: plain, short, relaxed words. Recommend one base and what to add to it from the others, and say why in a few sentences. Name a runner-up that is truly different, for when Firda's taste differs. Where the judges and the scores disagree, say so instead of averaging it away. The scores come from two AI readers per design, so small differences mean nothing. Merge the proposed features into one list without doubles, each with a yes, a later or a no and the version it fits (v0.1 what changed, v0.2 the AI explains and marks, v0.3 notes and quests, or later). "learned" is what the round taught that holds for any design. "not_answered" is what round 1 cannot tell us. Do not edit anything.`, { label: 'summary', phase: 'Conclude', model: 'opus', schema: SUMMARY })

const critique = summary && await agent(`Attack this summary of a design round before Firda sees it. Read the brief (${BRIEF}), look at the pictures (${done.map((r) => `${shots(r.key)}/1.png, 2.png, 3.png`).join('; ')}) and compare the summary with the material it came from.

Summary: ${JSON.stringify(summary)}

Material: ${material}

Look for: claims the material does not support; a recommendation that rests on small score differences; a strong design or idea written off or left out; faults visible in the recommended design's pictures that nobody mentioned; a mix that would not work as one screen; features Firda ruled out (points, levels, streaks, anything that lets an AI hide MUST READ or write in foot notes). Give proof for each fault. "Nothing found" is a fine answer when it is true. Do not edit anything.`, { label: 'critic', phase: 'Conclude', model: 'opus', schema: CRITIQUE })

return { summary, critique, scores: table, scorer_notes: scores?.notes, living, building, designs: done, lost }
