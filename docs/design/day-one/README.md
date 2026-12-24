# Checks that can break an idea on the first day

## 1. Do real changes bring something that can be run on the old and the new version?

Measured 2026-12-24, for the idea "show what changed in what the software does, with proof from running both versions".

| Project | Merged changes | Of them, with code | Bring a new or edited check | Share |
|---|---|---|---|---|
| Java backend, 2026-06-25 to 2026-12-21 | 146 | 136 | 43 | 32 % |
| Angular UI, 2026-05-22 to 2026-12-21 | 228 | 76 | 19 | 25 % |
| Both | 374 | 212 | 62 | 29 % |

**Result: the idea does not hold as it was described.** For 71 % of the changes there is nothing ready to run. It survives only
if such checks can be made automatically, and that is not shown.

**Limits.** This counts changes that add or edit an assertion line in a test file. No check was run. So it is not known how
many of the 62 really behave differently on the old and the new version.

Command: `node tests-with-changes.mjs 300 <backend clone> <UI clone>` (read only, 9 seconds).

## 2. Does the view from above hold with real changes? (#61)

Measured 2026-12-24 on all merged changes to the program: 42 in the UI, 65 in the backend. The pass lines were written down before measuring.

| How a change gets its place | One to three parts, UI | Backend | Result |
|---|---|---|---|
| The names of the folders (40 and 61 changes, settings not counted) | 53 % | 72 % | fails |
| One map from folder to part, made once by an AI that saw no change | 81 % | 66 % | fails |
| An AI reads the change and picks from the fixed list of 26 parts | 77 % of all 107, the other 23 % "Under the hood" | | see below |

For the third way two AIs (different models of one maker) worked without seeing each other. Same first part: 95 of 107 (89 %; 0.88 with chance taken out). At least one part in common: 103 of 107 (96 %). "Under the hood": 25 each, 23 the same.

- Line 1, 8 of 10 changes have a clear part: **missed by a little** (82 of 107, 77 %). The rest are changes that nobody who uses the product would notice, and both readers agree on 23 of those 25.
- Line 2, at most 1 of 10 without a clear place: **held** (4 of 107 where the two readers had nothing in common).
- Line 3, the busiest real week on one screen: **held** (14 changes, `../drawings/3-busiest-week.png`, 1440 by 900, about a quarter still free).

**Limits.** Agreement is not correctness: no person has judged the places. Two projects of one product. The two red answers in the drawing are written by hand. Nobody has tried to find something in it.

Commands: `node places.mjs <UI clone> <backend clone> [--folders | map.json]`, then `node agree.mjs <this folder>` with the `placed-*.json` files that the first command writes.
