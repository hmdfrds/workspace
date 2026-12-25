# Diagrams in a repository of their own: where to begin

Firda, 2026-12-25: "i want to start the diagram, visualize, the infographics things already in another repo. what should we call this. i can do this in another sessions." This takes back "later, when a second project wants it". The name is **Glideboard**, chosen by Firda the same day.

For the session that does it. Read `wiki-board.md` first (parts, options, states, tests), then try `../trials/wiki-board`.

## What it is

A small text becomes a picture that explains: boxes with real things in them (screenshot, code, table, note), arrows, scenes that glide. An AI changes it with one line; a person with the mouse, which writes the same line. Later also numbers and infographics: that part has no design yet and begins with real examples from Firda.

## What is there

| Part | Where (branch `94-board`, later `main`) | State |
|---|---|---|
| reading, placing, arrows, writing one line | `pkg/board` | needs nothing else (`deps: []`): can move as it is |
| the drawing | `pkg/boardview` | needs `look` of the app: colours, letter sizes, buttons |
| a window that follows a file | `boardapp` on the branch `trial-board` | a trial |

**First step: free the drawing from `look`.** It should be given its colours and sizes by whoever shows it. Then the app gives it its theme, and the window of the repository has its own.

## Who does what

- The session of the wiki finishes the board in the app (`94-board`) and merges it. **Take the two packages after that merge**, not before: until then they change every hour.
- After the move, the app takes them by a tag (Blood, docs/guide/packages.md, "Publishing": `github:owner/mylib@v0.1.0`), and its own copies are deleted in the same pull request. Never two copies that both change. Not tried: that Blood fetches from a private repository.
- The app shows a board as a block of a page (`page-blocks.md`): it asks how high it is at a width, tells it to draw, and hands it clicks. Keep these three stable.

## Not to be put there

Anything of Workspace: pages, projects, chat, files of the person. The samples are made up.
