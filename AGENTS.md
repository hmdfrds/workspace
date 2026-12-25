# Rules for every AI working here

Read [docs/VISION.md](docs/VISION.md) first, then the issue you are working on.

- **Read [docs/STRUCTURE.md](docs/STRUCTURE.md) before you touch code.** Every area is a package with the same outside; dependencies go downwards only; no prefixes; tests stand beside the code.
- **One branch from the newest `main` for one piece of work, one pull request, merged as soon as its tests pass.** Then the branch goes. Firda sees a new design before it is built.
- **Proof, not claims.** Every claim names its file and line, its command and output, or its link with the date. Say plainly what was not checked.
- **No attribution** in commits, pull requests, issues or comments: no "Co-Authored-By", no session links, no "generated with".
- **Never restart or shut down WSL.** Other work runs in it. Starting it is fine ("yeah ok you can start wsl", Firda, 2026-12-24).
- **No work code outside Firda's laptop.** Designs, tests and pictures use open source or made-up projects only.
- **Clones in `C:\Users\Firda\src` are for reading.** Never edit them, never run their scripts.
- **Write short and plain**, in the tone the vision describes. No walls of text. That is the problem this program exists to fix.
- **Before a bigger design**, answer the `design-check` questions and say how existing products solve it.
