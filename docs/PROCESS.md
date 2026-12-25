# How the work is done

The same way as in the games workspace, made shorter. Firda, 2026-12-23 00:04, asked whether to reuse those rules: "yeah sure we can do that."

1. **Issue first.** Every piece of work has an issue that says what, why and who asked, when it is done, and what it waits for. Ideas nobody has agreed to yet get the label `idea`.
2. **Branch.** `<issue number>-<short-name>`, from the newest `main`. Several branches at once live in `.wt/`, one folder each.
3. **Commits.** Add files by name, never everything at once. Say what changed and why, in plain words.
4. **Pull request.** From the template. It closes its issue and shows proof, not claims. It stays a draft until the writer's own checks pass.
5. **Review.** Someone who did not write it checks it against the issue: a fresh agent that gets the issue and the changes, not the writer's opinion. Findings go on the pull request, each in its own thread. The writer fixes it or answers with a reason. **Only the reviewer closes a thread**, after looking again. When nothing is open, the reviewer marks the newest commit. A later commit has no mark, so it needs another look:
   `gh api repos/hmdfrds/workspace/statuses/<commit> -f state=success -f context=review/independent -f description="<one line>"`
6. **Merge.** The main session merges with a merge commit once that mark is there and every comment thread is resolved. GitHub refuses anything else on `main`, for everyone. Afterwards the branch and its folder in `.wt/` go, and the local `main` is brought up to date.
7. **Questions for Firda** are issues labelled `needs-ruling`, with the options and a recommendation. The answer is quoted there, and written into the vision if it changes it.
8. **Everything has a place on GitHub before the next step** (asked for on 2026-12-24 and 2026-12-25). Not only the work, also:
   - every idea of a council that held: built, a step of a plan, an issue of its own, or left out with the reason, in a table in the issue of its module;
   - every known limit, and everything that was not tried, in a pull request: the line names its issue, or says `stays: <reason>` when it is meant to be so;
   - every module that is planned, and every finding that is not repaired at once.

   This is not left to memory: a script refuses to open, finish, mark or merge a pull request, and to start the next council, while something has no place. It lists what is missing. What was only said in a chat no script can see, so whoever hears a wish writes the issue first.
9. **No wish disappears quietly.** An issue is closed when its work is merged. Closing one without doing it needs Firda's words, quoted there.

The reviewer also checks by hand what the automatic check will do later (#21): the pull request names an issue, and there are no attribution lines and no secrets.

The mark in step 5 is honest process, not a lock: everything runs under one GitHub account, so the same account could set it. The longer reasoning is in the games workspace's `forge/docs/PROCESS.md`.

## Gates: no code before the thinking is done and shown (#59)

On 2026-12-24 a whole app was rejected because it was built in one night with no agreed idea and no review. So any change that adds or alters something a user can see or do, or that adds, removes or replaces a part of the architecture, passes these gates in order. Exempt are only a fix that restores agreed behaviour, a refactor that changes neither, and text. When in doubt, the gates apply.

| Gate | What is shown | What opens it |
|---|---|---|
| 1. Idea | Every idea in a few plain sentences, the failed ones too, and the result of a test that could have broken it | Firda chooses one |
| 2. Design | Each screen and each step on it, as a picture that can be looked at | Firda says yes to it |
| 3. Architecture | The parts, the reason for each, the options that were refused, and a check by someone who did not write it | Firda says yes to it |
| 4. Code | One small part at a time, each through its own issue, pull request and review | Firda's yes at gate 3; each part is merged only after its review |

- Only Firda's own words open gates 1 to 3. Each gate has its own yes, given after the thing was shown: the issue quotes the words with their date and links what was shown. The yes covers only that; whatever is added or changed later goes back to its gate. Unclear words are a no: ask again. Silence, a deadline or passing tests open nothing.
- "No" at a gate sends the work back to that gate. It costs a sketch, not a night.
- Trying something out is allowed at any gate, but only when an issue first writes down the one question it answers. It is the smallest code that answers that question, not a working screen or feature. It is never merged and is deleted once the answer is in the issue. Only a script that produced a quoted number stays, next to that number.
- Product code is code on `main` that ships in the app or changes how it behaves. A pull request with product code names the issues where gates 1 to 3 were opened. The reviewer reads the quoted words, and refuses it if they are missing or if it builds anything that was not in what Firda said yes to. An exempt fix or refactor says so instead: it names the agreed behaviour that it restores or leaves unchanged, and the test that shows it. The reviewer checks that, and refuses it if the exemption does not hold.
