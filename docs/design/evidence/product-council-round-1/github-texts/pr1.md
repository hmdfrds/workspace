Closes #1

## What changed

- `docs/VISION.md`: what Tavern is for, each wish with Firda's words and its issue, what never changes without asking, and what is settled so far.
- `docs/ROADMAP.md`: the steps from design to v1.0, why they are in this order, and how versions work.
- `docs/PROCESS.md`: how work reaches `main`, a shorter version of the games workspace's process.
- `AGENTS.md`: the rules for every AI working here. `CLAUDE.md` only imports it.

## Proof

- Every wish in the vision's table names at least one issue. All 51 issues exist, in 10 milestones.
- Every quote was searched for in the text of the planning talk: all found.
- The WSL numbers in "Settled so far" were measured on 2026-12-23 on the DSpace UI (3,325 TypeScript files): 70 ms inside WSL, 23.4 to 25.1 s from Windows, 0 change events seen by a Windows watcher.
- The toolkit claim is from the 2026-11-09 record `C:\Users\Firda\spikes\ui-gate\gate\RESULTS.md`.

## Tests run

- The hook refuses a commit on `main`, and GitHub refuses a direct push. The output is in a comment below.

## Decision

None. This writes down what was already agreed.
