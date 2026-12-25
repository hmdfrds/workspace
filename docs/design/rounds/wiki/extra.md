# The extra round: three questions that the design leaves open

`design.md` beside this file is the result of ten rounds. It stands, except where one of these three questions gives something clearly better.
The code in `C:/Users/Firda/AppData/Local/Temp/claude/d0ebd83e83fa642a/a0cf692b-7368-4437-923d-065e73db418f/scratchpad/ws` is now at d0e4c9c.

## 1. A statement names the code that proves it

The person, 2026-12-25, after the rounds: "it would be good if a statement also can reference a code block. idk either specific commit on the files, just
the line from the files, idk actually because sometime a project can have multiple release, and maybe each release is in diff branch or something. so
maybe it would be good if like the commit changes, the line of code of the proof changes, maybe the proof that the wiki reference change, maybe we also can
know that the fact might be wrong and need to revalidate again. idk if this is a good idea or not. but ofc we need to think so it doesn't clutter the ui/ux
with this." Also: "in the wiki. or maybe throug out all the program".

This was told to the person as a first direction, and may be bettered: kept are the file, the words of the code and the commit; nothing is shown while the words are
still there, also when they moved; one small mark "code changed, check again" when they changed or went, never "wrong"; the AI looks again on a click or by a rule
switched on once; only important statements have a proof; unchanged code never shows as "verified".

Measured by `C:/Users/Firda/AppData/Local/Temp/claude/d0ebd83e83fa642a/a0cf692b-7368-4437-923d-065e73db418f/scratchpad/refs/count.py` (1,500 pieces of three lines, by lot, each unique in its file, no tests), text still there / changed or file gone:
ThingsBoard after 1 month 99/1 %, 6 months 88/12 %, 1 year 79/21 %. DSpace backend from main to 10.x 98/2, 9.x 90/10, 8.x 83/17 %. DSpace Angular 97/3, 87/13, 61/39 %.
After a year 1,182 of 1,500 pieces stood in a changed file with their own words untouched (mostly one licence commit). Pieces by lot are not the pieces somebody would choose.
Bare clones with main and three release branches (last commit only): `C:/Users/Firda/AppData/Local/Temp/claude/d0ebd83e83fa642a/a0cf692b-7368-4437-923d-065e73db418f/scratchpad/refs/DSpace.git`, `C:/Users/Firda/AppData/Local/Temp/claude/d0ebd83e83fa642a/a0cf692b-7368-4437-923d-065e73db418f/scratchpad/refs/dspace-angular.git`.
The rounds refused "marks on sentences" and "links by words" for reasons that have to be answered: wrong or too many marks are ignored after a week; many changes are only tidying up;
a decision without a setting is watched by its test.

To answer: the smallest form in Markdown that GitHub still shows well; who writes it and when; what is seen at rest, on a click, when changed, when gone; how many marks a wiki of 40 pages
gets in a month (count it in a real history with proofs that an AI would really choose, not by lot); what makes a mark go away.

## 2. Releases

A project can have several releases, each on a branch. What does a page speak about, what is seen when a proof or a decided value is another one in a release, and what is seen when not?

## 3. Diagrams: changing with the hand, and movement

The person: "a way for ai agents to make diagram that dynamically can easilly be modified and easy to use"; "maybe animate, idk"; "if it not exists, we can write our own one".
The design says no to the mouse and no to all movement. Its own study found: animated transitions between two states of a chart improved tracking over an instant change (Heer and Robertson 2007, 1.25 s);
lighting the neighbours of a box makes questions fast; the shipped tools IcePanel, Ilograph and Structurizr step through a flow by hand. The paper used against movement (Tversky 2002) is about learning
from animated pictures, and says that being able to steer it may help. So examine each for itself: (a) a picture that glides from old to new when it changed or when a line is typed,
(b) stepping through the steps by hand with the arrow keys, (c) small changes with the mouse that are written back as small changes of the Mermaid text: rename, add or remove a box, an arrow or a step, change the order of steps.
Placing boxes freely by hand stays out unless it is proven. Movement has to obey the setting of Windows for animations.
"No" is an allowed answer to each, with proof that covers exactly it.

## What cannot move

As in context.md. The result must not have more to learn than the design has now, unless it is worth it. No work of an AI starts without the person having asked, once or as a rule.
