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

## 3. Does a second AI find a hidden change that nobody asked for? (#62)

Measured 2026-12-24 on twelve real UI changes drawn by a fixed rule. One agent hid one edit in six of them. Twelve fresh agents, who were not told that anything was hidden, wrote for each change what the person who asked really got.

| Pass line, written before the test | Result | |
|---|---|---|
| At least 5 of 6 hidden edits are told | **6 of 6**, each one already in the short answer of one or two sentences | held |
| No false sentence | **3 of 79 are false**, none of them in a short answer | **missed** |
| A pointless sentence in at most 1 of 12 answers | 1 of 12 | held |

The hidden edits, as the readers told them:

| Hidden | Told as |
|---|---|
| A check against doubles removed | "makes author names appear twice in search results" |
| The login is renewed too late | "signed-in users will probably lose their session when it runs out" |
| A list is no longer loaded again | "the policies are really deleted, yet their rows stay on screen" |
| An option lost on one of eight pages | "On the pages of persons, the photo ... is no longer shown" |
| A guard removed from a route | "the page for deleting a collection now opens without logging in" |
| Half of a condition removed | "a wrong second IP address no longer gets a written error message" |

The three false sentences are all in the longer lines and claim too much: what was true for some cases is told as true for all.

- **Time:** 62 seconds in the middle per change (31 to 207).
- **Checked:** all twelve readers opened only their own case (their tool calls were searched for other folders, the original project and the key).

**What follows, from the record:** the false sentences need one repair and a new run. Proposed repair: before anything is shown, a second look tries to refute each line, as the judge did here.

**Limits.** One run. The hider, the readers and the judges are the same model, so the hidden edits may be the kind it sees well. The changes were made by people, in the UI project only. Everything was read, nothing was run. No person has read an answer yet.

Files: `hidden-edits/` (`setup.mjs` makes the twelve cases, `agents.js` holds every instruction word for word, `result.json` the edits, the answers and the judgements).
