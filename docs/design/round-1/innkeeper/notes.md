# The innkeeper

You are told, not shown a report: a host stands at a counter at night and says one short thing at a time, and the lamp lights a different picture on the wall for each thing said. You steer by picking a reply.

**Three rules hold it together.** The counter is for words: one line, and the plate above it always says who is speaking ("Plain facts" or "AI, explaining"). The wall is for the picture. Warm things are the host's, pale blue things are yours to press, and red is only ever MUST READ.

**Three voices, three shapes.** People's own words are on paper, in quotes, with a name ("tdonohue wrote"). The AI speaks from the counter. A guess is a dotted cloud, slanted text, a question mark and the word "guess".

**Two kinds of mark.** The AI's is a neat dashed loop of light at the end of its spoon, and it goes when the talk moves on. Yours is a rough pencil loop, always on top, and it stays until you wipe it.

## How it copes

| Case | What happens |
|---|---|
| One line changed | One small jar on the counter, one short sentence, the rest of the wall empty. A quiet evening. |
| 900 files | Jars are folder groups, sized by the square root of their files and capped. The biggest four per repo stand there, then one basket labelled with how many more. The host still says one line. |
| One repo | One group of jars, spread wider. |
| Nothing risky | No red signs, no ropes. Only the "tested" sign hangs there, and the lamp lights the jars. |

If MUST READ ever holds more than three, the third sign says how many more there are. It never hides them silently.

## What is data and what is only drawing

- **From the change:** the sentence, signs, jar count, sizes, labels, tags, names, tests, quotes, dates.
- **From a fixed kit:** the picture on the wall is built from a few cut-outs (item, server, page, person, crate, arrow, note). The AI picks and places them, it does not paint.
- **Only drawing:** the badger, lamp, window, pans and mug. The same every day.

## Hard to build in gpui (from the brief's description of it, not tried)

- The host is a few ready-made pictures. Only the pointing arm and spoon must be computed, so they can reach any spot.
- The light is flat steps of plain paths. No blur or gradient anywhere, on purpose.
- The notes hang one degree crooked. If text cannot be tilted, hang them straight. Nothing is lost.
- Choosing a wall picture that fits any risk is the real work. When no cut-out fits, show the two or three lines of code instead of a wrong picture.

## Movement

Signs swing once when a pull arrives. The spoon and loop move when the AI moves on. Otherwise nothing moves, not even the flame. Only the sign swing is in these files.

## Proposals

1. **One line, 25 words at most, enforced by the app** (board 3, "Shorter, please"). A wall of text cannot happen, because there is nowhere to put one. Cost: some detail needs a second question, and the AI must retry when it runs over.
2. **"Nobody has raised this" keeps itself true** (board 2). Press "Ask FrancescoMolinaro", check the drafted question, send it, and the sign changes to say who asked and when. Cost: it must remember what was asked and read the pull request's comments.
3. **Circle it to ask** (board 3, "Ask about my circle"). Draw round anything and the next line must be about that. Cost: every drawn thing needs to know what it stands for.
