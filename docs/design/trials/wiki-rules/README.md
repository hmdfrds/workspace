# Trial of the wiki rules, 26 December 2026

The test of `modules/wiki.md`, section 9, parts A, B, C and E. The limits were written there before the trial. Allowed by Firda: "yes you can test anything".

| Part | Question | Limit | Result | |
|---|---|---|---|---|
| A | Are there decisions worth keeping? | at least 5 with a reason in the person's own words | 7 of 20, of these 4 clear and 3 "not sure". All 20 quotes letter for letter | passed, narrowly |
| B | Does a page stay true over 20 changes? | at most 1 false sentence left, at most 3 false alarms | 0 false in 26 (two auditors), 0 false alarms. The same page without corrections: 5 false in 25 | passed |
| C | Are broken decisions found? | at least 2 of 3, at most 1 false alarm | 3 of 3. On the 7 harmless changes no break was claimed; 3 remarks, each marked "not sure" and "not caused by this change" | passed |
| D | Can the AI draw? | | not run: it waits for the work on boards | open |
| E | Do quotes from the code help the AI to find false sentences? | at least 3 more of the false ones found with quotes | 17 of 17 with, 17 of 17 without | no: that sentence of the rule goes |

## How

- **A.** Material: Firda's 49 messages in the conversation about the wiki, because the chat of the app holds nothing yet. A fresh AI, not told the limit, listed the decisions; a script compared the quotes.
- **B.** ThingsBoard, `service/security`, the last 20 changes of the main line that touch it, `5140b94ae4` to `9510d6fed3`. One of them is a release with 100 files and 2,897 new lines. For each change one AI checked the page and, when it found something, a second one corrected it.
- **C.** Six decisions and ten changes made up by an AI against `5b2d31e9b9`, three of them breaking one decision each: at the linked place, by a second way, and in a shared method far from the link. Each checker saw one change and was not told how many are bad. All ten diffs apply to the real files (`git apply --check` on copies).
- **E.** 17 sentences known to have become false and 17 drawn at random from those that were called true.

51 runs of Opus, 34 minutes.

## Checked without an AI

Quotes that stand exactly once in the code at the last commit: 49 of 49 on the corrected page, 22 of 37 on the uncorrected one (15 gone).

## What changes in the rules (wiki.md, section 7)

1. In `checker.md` the sentences "Look first for the title of each link in its file. When it is not there, read the whole method before you judge the sentence" go. The quotes themselves stay: the person sees the code by them, and the program colours the number.
2. `checker` says for each place whether **this change** made it false or whether it was wrong before. All three remarks of part C were of the second kind, and correct as facts about the code. Mixed together they would look like broken decisions.
3. A decision without a reason is written without one, and the AI does not ask for it. 13 of 20 had none.

## What this does not show

- **Whether the main AI calls the checker by itself.** Here a script called it each time. That is counted in use: section 9, "of the four rules, how often each was kept in ten orders".
- Another model than Opus, and opencode as the program around it.
- That two AIs of the same kind do not overlook the same thing. Only the count of quotes is free of that.
- Part A on work with real projects. It is done again when the program is in use.
- Part E was too easy: with 17 of 17 found without quotes there was nothing left to gain.
- One of the 17 "true" sentences was false from the beginning ("Devices may be claimed unless a profile says no": the code asks an attribute of the device). Both groups found it.

Files: `trial.js` (the script), [wf_5210530c-b44.json](../../rounds/wiki/wf_5210530c-b44.json) (every page, change and answer), `sentences.json` (the key of part E).
