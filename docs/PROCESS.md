# How the work is done

The same way as in the games workspace, made shorter. Firda, 2026-12-23 00:04, asked whether to reuse those rules: "yeah sure we can do that."

1. **Issue first.** Every piece of work has an issue that says what, why and who asked, when it is done, and what it waits for. Ideas nobody has agreed to yet get the label `idea`.
2. **Branch.** `<issue number>-<short-name>`, from the newest `main`. Several branches at once live in `.wt/`, one folder each.
3. **Commits.** Add files by name, never everything at once. Say what changed and why, in plain words.
4. **Pull request.** From the template. It closes its issue and shows proof, not claims. It stays a draft until the writer's own checks pass.
5. **Review.** Someone who did not write it checks it against the issue: a fresh agent that gets the issue and the changes, not the writer's opinion. Findings go on the pull request, each in its own thread. The writer fixes it or answers with a reason. **Only the reviewer closes a thread**, after looking again. When nothing is open, the reviewer marks the newest commit. A later commit has no mark, so it needs another look:
   `gh api repos/hmdfrds/tavern/statuses/<commit> -f state=success -f context=review/independent -f description="<one line>"`
6. **Merge.** The main session merges with a merge commit once that mark is there and every comment thread is resolved. GitHub refuses anything else on `main`, for everyone. Afterwards the branch and its folder in `.wt/` go, and the local `main` is brought up to date.
7. **Questions for Firda** are issues labelled `needs-ruling`, with the options and a recommendation. The answer is quoted there, and written into the vision if it changes it.
8. **No wish disappears quietly.** An issue is closed when its work is merged. Closing one without doing it needs Firda's words, quoted there.

The reviewer also checks by hand what the automatic check will do later (#21): the pull request names an issue, and there are no attribution lines and no secrets.

The mark in step 5 is honest process, not a lock: everything runs under one GitHub account, so the same account could set it. The longer reasoning is in the games workspace's `forge/docs/PROCESS.md`.

## Gates: no code before the thinking is done and shown (#59)

On 2026-12-24 a whole app was rejected because it was built in one night with no agreed idea and no review. So a new product or a new feature passes these gates in order:

| Gate | What is shown | What opens it |
|---|---|---|
| 1. Idea | Every idea in a few plain sentences, the failed ones too, and the result of a test that could have broken it | Firda chooses one |
| 2. Design | Each screen and each step on it, as a picture that can be looked at | Firda says yes to it |
| 3. Architecture | The parts, the reason for each, the options that were refused, and a check by someone who did not write it | Firda says yes to it |
| 4. Code | One small part at a time, each through its own issue, pull request and review | the review |

- Only Firda's own words open gates 1 to 3. They are quoted in the issue. Silence, a deadline or passing tests open nothing.
- "No" at a gate sends the work back to that gate. It costs a sketch, not a night.
- Trying something out to answer a question is allowed at any gate. Such code is thrown away and never becomes the product.
- A pull request with product code names the issues where gates 1 to 3 were opened. The reviewer refuses it otherwise.
