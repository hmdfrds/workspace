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
