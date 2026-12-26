# Releases and decided values (2026-12-26)

Question: the extra round left rows for releases out because 9 of 141 chosen proofs differed. It said itself: "Decided ones are those somebody changed, so they will differ more often. Not counted." Counted here, on DSpace and DSpace Angular, `main` against the release branches.

| | 9.x another value | 8.x another value |
|---|---|---|
| all 773 settings on main | 9 (1.2 %) | 9 (1.2 %) |
| the values that somebody changed on main in the last nine months (3 settings, 1 constant) | 3 of 4 | 3 of 4 |

**What it shows.** Values in general rarely differ. A value that was just decided differs nearly by nature: it was changed after the release was cut, and stays another one there until somebody carries it over. The 9 of 141 looked at old, settled code, so it answered another question.

**What it does not show.** Four values are few. The histories here go back to spring 2026 only. No project of the person was looked at.

Run: `python decided.py <main> <releases> <since>` and `python consts.py <main> <releases> <since>`, each on a clone with `main` and one with the release branches.
