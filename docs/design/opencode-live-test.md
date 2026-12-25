# opencode 2.6.4: live test, 2026-12-24

Run on Windows with opencode's own command line program (`opencode-cli.exe` 2.6.4), in an empty, separate home folder.
The user's chats, settings and logins were not touched. The model was a stand-in on localhost that speaks the OpenAI chat format, so nothing left the PC and no subscription was used.

## What works

| Checked | Result |
|---|---|
| Start a server with a password (`OPENCODE_SERVER_PASSWORD`) | Works. Requests without it get 401. The user name is always `opencode` (`packages/server/src/auth.ts:22`); `OPENCODE_SERVER_USERNAME` is ignored. |
| One chat with an id we choose (`POST /api/session` with `id`) | Works. Creating it again returns the same chat, so it is safe to repeat. |
| Follow the chat live (`GET /api/event`) | Works. One prompt gives `session.execution.started`, `session.text.delta`, `session.tool.called`, `session.tool.success`, `session.execution.succeeded`. |
| Offer our own tools (`PUT /api/experimental/mcp/workspace`, body `{"config": {...}}`) | Works. With `codemode: false` the model sees `workspace_issue_create` directly. Our password header arrives with every call. |
| Main AI may only hand out work | Works. With `edit` and `shell` denied on the agent, the model is not even offered those tools. It keeps `subagent`, `read`, `grep`, `glob`, `question`, `skill`, `webfetch`, `websearch`, `execute` and ours. |
| Helper in the background | Works. It is a session with `parentID`. Its result comes back into the chat as a `synthetic` message. A helper has `edit`, `write`, `shell`, and our tools too. |
| Same chat from the command line (`opencode run --server <url> --session <id>`) | Works, 0.3 s. The message and the answer are in the chat the app reads. |
| Chat after the server was killed and started again | Kept. |

## What the app must handle

1. **The tool offer is gone after a server restart** (`GET /api/mcp` returns an empty list). Offer the tools again on every connection.
2. **Missed events are not repeated.** After a lost connection, read the messages again.
3. **Helpers get our tools as well.** Our side cannot tell from the password header alone whether the main AI or a helper is calling.
4. **`opencode run` waits for typed input** when its input is left open. A program that starts it must close the input.
5. The server also writes to the shared temp folder (`%TEMP%\opencode`).

## Not checked

- A real model, and Claude through the subscription. Left for the first real use.
- A server inside WSL reached from Windows.
- A chat that is months long.
- Permission questions, and what happens to them after a restart.
