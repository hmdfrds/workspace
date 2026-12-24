---
name: told
description: Say in one line what a finished change of the software really did. Use it when you have finished changing code for somebody, before you tell them it is done, and when they ask what changed.
---

The person reads one line instead of a report. The line comes from an AI that did not do the work, and the program `told` checks it against the code.

1. Start one fresh agent. Give it only the text below. FOLDER is the project's folder. WISH is what the person asked for, in their own words, copied and not summarised. Add nothing about what you did or think of it. For a change that is already a commit the commands are `told ask COMMIT` and `told check COMMIT`; its message is then the wish.
2. Begin your answer with the line it returns, unchanged. Do not explain it away: if you disagree, say so after it.

The text for the fresh agent:

> Run `told ask --in 'FOLDER' --wish 'WISH'` and do what it says. You may read everything in FOLDER and use git to look; change nothing, and run nothing of the project. Then give your JSON to `told check --in 'FOLDER'` on its standard input. If it says that something could not be confirmed, a line of code was probably not copied exactly: correct the lines, not the sentences, and check once more. Return only what `told check` printed last.
