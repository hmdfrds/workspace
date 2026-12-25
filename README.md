# Workspace

One window for the work you and your AI do: issues, wiki, daily note, changes, and one chat that goes on for good.

## Open it

Double-click in this folder:

| Shortcut | What it opens |
|---|---|
| `Example workspace` | Two real open-source projects with example issues, pages and one unfinished change. Try things here. |
| `Workspace` | Your own, empty. Its data is in `C:\Users\<you>\.workspace`. Start in Settings with the folder your repositories are in. |

## What does not work yet

- **The map of the code is not built.** Everything else came first.
- **It has never run with a real AI model.** The chat was tested with the real opencode and a stand-in model. The first real message is yours: press `Connect opencode…`, read the files it shows, and send one.
- **It has never run on the work laptop**, so nothing inside WSL is proven.
- **The stop before a risky push is a guard, not a lock.** An AI that wants to get around it can. Only branch protection on the git server is a lock.
- "Where did it land?" compares text. When it is not sure it says `Look at this`, and then you have to look.
- A fix that was made only on a release branch is not in the list of changes. The list has the main branch and unfinished work.
- Pictures can be added and shown, and the AI can look at them. They cannot be deleted yet.
- Nobody has used it for a whole day. Expect small faults.

## What works

| Page | What it does |
|---|---|
| Needs you | Plans to approve, risky changes to read, issues to check, questions from the AI |
| Daily note | A new page every day at 6:30. Only you write in it |
| Issues | A board and a list. Markdown, pictures, tags, history |
| Changes | From git, over all repositories: what changed, what is risky, on which branches it is |
| Wiki | Pages in a tree with links in both directions. The AI writes, you correct |
| Search, `Ctrl+K` | Everything, the chat too |
| Chat | One chat, the same one in the opencode command line. The main AI only hands out work, and you see each helper |

Every save keeps the old version. A copy of all data is made every day, in `backups` beside the data.

## For whoever changes it

- `docs/REQUIREMENTS.md`: what it must do, in your words. `docs/ARCHITECTURE.md`: how it is built, why, what proves it, and how to add something.
- Build and put it in place: `powershell -ExecutionPolicy Bypass -File scripts\app.ps1`
- Needs git 2.30 or newer beside the repositories (`rev-parse --end-of-options` and several `--no-merged`, git release notes 2.29 and 2.30).
- Tests: `cargo test --workspace`. With the window: `cargo test --workspace --features workspace-window/driver`. The tests with opencode need `WORKSPACE_TEST_OPENCODE`, the path of `opencode-cli.exe`; without it they say `not run` and count as passed.
