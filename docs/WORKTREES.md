# Keep one project folder

List linked checkouts when starting, recovering after a restart and finishing.

```powershell
git worktree list --porcelain
git branch -vv
git fetch --prune origin
```

The first checkout is the primary root. Keep it in place even when it is on `records`.
Use its ignored `.wt/` for separate working files. [Git stores the links and indexes](https://git-scm.com/docs/git-worktree#_details) in `.git/worktrees/`. Leave that directory alone.

## Install once per clone

In a checkout of `main`, review [the guard](../tools/worktrees/reference-transaction), then run these commands in PowerShell with Git for Windows. Check for existing or shared work first.

```powershell
.\tools\worktrees\test.ps1
.\tools\worktrees\check.ps1 -Install
.\tools\worktrees\check.ps1
```

This copies one hook to the common Git directory. It stays there through branch switches and restarts. A fresh clone needs its own installation. The check prints the locations, flags misplaced worktrees and checks the installed bytes. It refuses to overwrite a different hook. Review such a hook separately.

## Start a task

Reuse a suitable clean checkout. If isolation is needed, run from the **primary** root. For example, replace `123-topic` with the issue number and a short name. Check that the branch and path are free.

```powershell
git branch --list 123-topic
git branch --remotes --list origin/123-topic
Test-Path -LiteralPath .wt/123-topic
git worktree add --no-track -b 123-topic .wt/123-topic origin/main
```

If the branch already exists, inspect it. To resume it, omit both `-b` and the starting point and put the existing branch after the path. Never reset a branch to retry a failed add. Git may create a branch before the guard can reject the checkout.

## Finish or recover

1. Check the PR's merge and fetch the destination. Confirm the task tip is included with `git merge-base --is-ancestor <tip> origin/main` (exit 0). Compare the remote branch tip too. Keep `main`, `records`, active PRs, new commits and work owned by others.
2. Check the worktree list, locks, running processes and `git -C .wt/123-topic status --short --ignored`. Preserve unique files, including ignored proof. Wait for the owner's jobs to finish. Report anything unresolved with the path, issue and reason.
3. From the primary root remove only the verified clean checkout with `git worktree remove -- .wt/123-topic`. Remove the merged task branch locally and on GitHub. Verify the exact remote tip at deletion and stop if it changed. Push named branches only.
4. Run `git fetch --prune origin`, `git worktree list --porcelain` and `git ls-remote --heads origin` again. A merged PR alone does not remove local folders. Never force cleanup.

To recover a misplaced checkout, verify the source and destination, wait for active work and use `git worktree move -- <old> .wt/123-topic` from the primary root. If a crash left a lock, identify its owner and inspect `git worktree prune --dry-run` before taking any action. Preserve anything you cannot verify.

## What Git can catch

On Git for Windows 2.54 the [reference-transaction hook](https://git-scm.com/docs/githooks#_reference_transaction) checks the new HEAD while a worktree is initializing. The test covers normal, detached, orphan and no-checkout additions, a linked caller, relative links and commits. The initialization check depends on Git's file layout. Repeat the test after Git upgrades.

A plain move can bypass creation checks. The audit catches it and the hook rejects later ref updates from outside the pool. During installation, an existing checkout directly inside the pool with an old name gets a warning so its owner can finish. The ordinary check still flags it. New names must begin with an issue number. Direct file copies, other clones, clients that skip hooks and deliberate bypasses remain possible. Use ordinary directories. This guard is for mistakes. It never cleans up someone else's files.
