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
