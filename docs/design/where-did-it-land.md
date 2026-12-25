# Where did it land? How the app knows (R11)

Measured 2026-12-24 on two real projects (dspace-angular and DSpace, `main` and the release branches 10_x, 9_x, 8_x), 66 changes on 3 branches each, 198 cases. Compared with GitHub's own port pull requests. Scripts: `evidence/score.mjs` (commits) and `evidence/content.mjs` (lines).

## The question that works

"Are the lines this change added in the branch's files, and the lines it removed gone?"

| Share of lines found in the branch | GitHub: ported | port still open | no port known |
|---|---|---|---|
| 90 to 100 % | 143 | 0 | 1 |
| 60 to 90 % | 4 (all 89.6 to 89.8 %) | 0 | 1 |
| 25 to 60 % | 1 | 0 | 7 |
| 0 to 25 % | **0** | 1 | 40 |

- The "no port known" case with 100 % is a real port that the title comparison missed (backend 13513 on 8_x, 300 of 300 lines).
- Looking only at commits (same commit, `cherry picked from` note, same patch, same author and title) missed 8 of 148 ports. Those ports had been rewritten as new commits.

## Rule

| Share | Shown as |
|---|---|
| 85 % or more | **Landed**, with the numbers |
| 25 to 85 % | **Check**, "19 of 35 lines are there" |
| under 25 % | **Not there** |

The commit evidence is shown as the reason when there is one ("cherry-picked as 1a2b3c4"). It never overrides the lines.

- Lines with fewer than 6 letters or digits are not counted: `}` proves nothing.
- Lines that already existed in the file before the change are not counted.
- "Not there" is a fact about the code, not a task: the fix may not be needed on that branch. Only Firda or the issue says which branches are wanted.

## Known limits

- The limits 85 and 25 were chosen on this same data, not on a fresh set.
- A later edit in the branch lowers the share, so old changes drift towards "Check".
- The app reads the branches this PC has. It must say when they were last fetched.
- Comparing patches of 3,800 commits took 66 s once; reading 1,495 files one process at a time took 46 s. Both can be kept, since a commit never changes, and `git cat-file --batch` avoids starting a process per file.
