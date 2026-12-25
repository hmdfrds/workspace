Everything below comes from reading source and docs at tag v2.6.4. Nothing was run.
Paths are under `C:\Users\Firda\src\opencode-v2.6.4`: `docs/` = `services/site/src/docs/content/`, `core/` = `packages/core/src/`, `proto/` = `packages/protocol/src/groups/`.

## 1. Answers

| # | Answer | In one line | Proof |
|---|---|---|---|
| 1 | Yes | One shared server. Events missed while disconnected are gone, so the app must reload state. | `docs/cli/index.mdx:49` "Every local OpenCode client connects to that server"; `proto/event.ts:77` "events during disconnection are missed" |
| 2 | Yes, with a catch | Helpers use their own rules. They start in the parent's folder and must be moved to a worktree. | `docs/permissions.mdx:272` "not a subset of its parent's"; `core/session.ts:331` `parent?.location`; move tool: `core/tool/plugin/opencode.ts:150` |
| 3 | Partly | Status, permission and question events exist. Changed files need a git folder. | `packages/schema/src/permission.ts:45`; `form.ts:173`; `session-status-event.ts:36`; `core/snapshot.ts:131` `vcs?.type === "git"` |
| 4 | Partly | A plugin hook can ask and show a reason. Scripts get around it. | `docs/build/plugins/server.mdx:1804-1805`; `packages/core/test/shell-scan/adversarial.test.ts:15`: `bash -lc 'rm -rf /'` is seen only as `bash` |
| 5 | Partly | Old messages stay readable. HTTP search covers titles only; full-text search is an AI tool behind a flag. | `docs/compaction.mdx:247` "Earlier messages remain stored"; `proto/session.ts:123` "title contains this text"; `packages/schema/src/config/flag.ts:45` `sqlite_fts` |
| 6 | Yes | All three ways exist. Client-hosted MCP is experimental. | `proto/mcp.ts:206` "tools stay available while the socket is open"; `docs/build/plugins/rpc.mdx:6` |
| 7 | Partly | At the root: no snapshots or turn diffs. Worktree tools should fail too (inferred). | `core/snapshot.ts:131`; `core/project.ts:502` `vcs: undefined`; `core/worktree.ts:196` |
| 8 | Yes, per docs | OpenCode runs tools, permissions, compaction and subagents. | `docs/claude-agent.mdx:36-38`; limits at `:167-172` |
| 9 | Many | Session, message, permission and event routes are all labelled experimental. | `proto/session.ts:1013`, `permission.ts:164`, `event.ts:81` |

**More on 2:** set the main agent's denials on the agent, not the session. Children inherit session rules (`core/session.ts:351`). Helpers can start their own helpers: the default depth is 2 (`core/session/subagent-depth.ts:13`), though `docs/tools.mdx:224` says one.

**More on 5:** the model keeps a summary plus about 15,000 recent tokens. The `prompt` hook can add notes once, and they are saved (`server.mdx:1467`). The `context` hook adds them on every model call, unsaved (`:1502`).
**Correction to the brief:** a long-term memory feature does exist in source, `home_memory` (`flag.ts:34`). Flags are off in releases by default (`flag.ts:7`).

**More on 8:** Claude Code must be on the same machine as the server. Plugin HTTP hooks do not run. Claude context is capped at 432,000 tokens and compacts near 367,200 (`CHANGELOG.md:293`).

**More on 9:** v2.6.0 alone raised helper depth from 1 to 2 (`CHANGELOG.md:294`) and changed the Claude cap. There were six releases from 9 to 18 December.

## 2. The three hardest limits

1. **The push stop is a guard rail, not a lock.** Rules match command text. `git -C ui push`, `FOO=bar git push` and `bash -c "git push"` do not match `git push *` (prefix kept in `shell-parse-compatibility.test.ts:103-105`; the `-C` case is my reading). The docs say shell "runs with the host user's … authority" (`permissions.mdx:188`).
   - *MUST READ:* use the hook for the prompt and reason. For a real stop, use branch protection on the git server.
   - *Port tracker:* read the remote branches, never the AI's answer.

2. **The root folder is not git, and helpers start there.**
   - *Changes, map and port tracker:* the app reads each repo with git itself, not through OpenCode's diff.
   - *Helpers:* create a worktree inside the right repo first, then move the helper into it.

3. **One endless chat forgets.** Each summary updates the previous one (`compaction.mdx:23-24`). Listing helpers in the summary is behind another flag, `compaction_jobs` (`flag.ts:42`), so the main AI may lose track of them.
   - *Reasons, issues and notes:* the app stores them outside the chat and adds back only the relevant ones.
   - *Helpers panel:* build it from sessions and events, not from what the AI says.
   - *Search:* the app needs its own message index, or the flag.

## 3. First live test

Use a throwaway root folder (not git) holding two small repos with a local bare remote. Use the Claude provider, the terminal, and a tiny script acting as the app. Pin v2.6.4. It passes only if all of these hold:

1. Terminal and script each send a prompt to the same session, and both see both replies live.
2. The main agent cannot edit or run shell, but its helper can.
3. The helper moves into a worktree of repo one, edits a file, and its result still returns to the main chat.
4. The script sees the helper's status and changed file, using git.
5. `git push origin develop` waits and shows the reason; reject leaves the remote unchanged.
6. `git -C`, `bash -c` and a script file are each tried, and the result recorded. With branch protection on, the remote must refuse all three.

## 4. Not checked

- Any live behaviour, including whether results still return after a helper moves.
- A Windows app reaching a server inside WSL.
- Speed or size of a months-long session.
- How reliable `home_memory` and `sqlite_fts` are.
- Whether pending permissions survive a server restart.
- Bitbucket branch protection.
- Claude subscription limits with many helpers.