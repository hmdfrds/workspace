# How the work is done

The same way as in the games workspace, made shorter. Firda, 2026-12-23 00:04, asked whether to reuse those rules: "yeah sure we can do that."

1. **Issue first.** Every piece of work has an issue that says what, why and who asked, when it is done, and what it waits for. Ideas nobody has agreed to yet get the label `idea`.
2. **Branch.** `<issue number>-<short-name>`, from the newest `main`, never on top of another branch. It lives for hours or days. What waits for another piece begins after that one is in.
3. **Commits.** Add files by name, never everything at once. Say what changed and why, in plain words.
4. **Pull request.** From the template, into `main`, when the writer's own checks pass. It closes its issue and shows proof, not claims. Right after it is opened: `gh pr merge <number> --auto --merge`. At most three pieces are open at a time.
5. **Review.** Someone who did not write it checks it against the issue: a fresh agent that gets the issue and the changes, not the writer's opinion. Findings go on the pull request, each in its own thread. The writer fixes it or answers with a reason. **Only the reviewer closes a thread**, after looking again. When nothing is open, the reviewer marks the newest commit. A later commit has no mark, so it needs another look:
   `gh api repos/hmdfrds/workspace/statuses/<commit> -f state=success -f context=review/independent -f description="<one line>"`
6. **Merge.** GitHub does it by itself, with a merge commit, once that mark is there and every comment thread is resolved, and deletes the branch. Nobody is asked for a yes: "why you don't merge it yourself?" (Firda, 2026-12-25). GitHub refuses anything else on `main`, for everyone. The writer then removes the branch and its folder on the computer, and closes what else is done.

   This is not left to memory either (#155). A script, `tools/tracking/flow.mjs`, refuses a new pull request while a finished one is not in, while the branch of a merged one is left over, when it would bring the work of another branch along, or when three are open. It says so at every message, and sends the AI back when it wants to stop before that is in order. Work that was given up goes under a tag, `archive/<branch>`, and its branch goes too.
7. **Questions for Firda** are issues labelled `needs-ruling`, with the options and a recommendation. The answer is quoted there, and written into the vision if it changes it.
8. **Everything has a place on GitHub before the next step** (asked for on 2026-12-24 and 2026-12-25). Not only the work, also:
   - every idea of a council that held: built, a step of a plan, an issue of its own, or left out with the reason, in a table in the issue of its module;
   - every known limit, and everything that was not tried, in a pull request: the line names its issue, or says `stays: <reason>` when it is meant to be so;
   - every module that is planned, and every finding that is not repaired at once.

   This is not left to memory: a script refuses to open, finish, mark or merge a pull request, and to start the next council, while something has no place. It lists what is missing. What was only said in a chat no script can see, so whoever hears a wish writes the issue first.
9. **No wish disappears quietly.** An issue is closed when its work is merged. Closing one without doing it needs Firda's words, quoted there.
10. **An open issue is really open, and has its step** (asked for on 2026-12-25, #157). The steps are the milestones, in the order in which they come. A pull request that is only a part of an issue says "Part of #"; when it is in, the issue says what is left, or is closed. When the main part is built, the issue is closed too, and its rest goes to the issue where it will be done. `tools/tracking/issues.mjs` names, at every message and at the end of a turn, an issue without a step, one with every point done, and one of which a part went in without a word.

The reviewer also checks by hand what the automatic check will do later (#149): the pull request names an issue, and there are no attribution lines and no secrets.

The mark in step 5 is honest process, not a lock: everything runs under one GitHub account, so the same account could set it. The longer reasoning is in the games workspace's `forge/docs/PROCESS.md`.

## Gates: no code before the thinking is done and shown (#59)

On 2026-12-24 a whole app was rejected because it was built in one night with no agreed idea and no review. So any change that adds or alters something a user can see or do, or that adds, removes or replaces a part of the architecture, passes these gates in order. Exempt are only a fix that restores agreed behaviour, a refactor that changes neither, and text. When in doubt, the gates apply.

| Gate | What is shown | What opens it |
|---|---|---|
| 1. Idea | Every idea in a few plain sentences, the failed ones too, and the result of a test that could have broken it | Firda chooses one |
| 2. Design | Each screen and each step on it, as a picture that can be looked at | Firda says yes to it |
| 3. Architecture | The parts, the reason for each, the options that were refused, and a check by someone who did not write it | Firda says yes to it |
| 4. Code | One small part at a time, each through its own issue, pull request and review | Firda's yes at gate 3; each part goes in by itself after its review, without another yes |

- Only Firda's own words open gates 1 to 3. Each gate has its own yes, given after the thing was shown: the issue quotes the words with their date and links what was shown. The yes covers only that; whatever is added or changed later goes back to its gate. Unclear words are a no: ask again. Silence, a deadline or passing tests open nothing.
- "No" at a gate sends the work back to that gate. It costs a sketch, not a night.
- Trying something out is allowed at any gate, but only when an issue first writes down the one question it answers. It is the smallest code that answers that question, not a working screen or feature. It is never merged and is deleted once the answer is in the issue. Only a script that produced a quoted number stays, next to that number.
- Product code is code on `main` that ships in the app or changes how it behaves. A pull request with product code names the issues where gates 1 to 3 were opened. The reviewer reads the quoted words, and refuses it if they are missing or if it builds anything that was not in what Firda said yes to. An exempt fix or refactor says so instead: it names the agreed behaviour that it restores or leaves unchanged, and the test that shows it. The reviewer checks that, and refuses it if the exemption does not hold.
