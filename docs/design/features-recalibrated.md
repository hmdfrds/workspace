# The features, weighed again

Asked for by Firda on 2026-12-24: "each feature you better recalibrate it back. i also might not know what i want. rither
we should change the feature, and new feature, or modify it. i want everything each everything have deep reasoning and
proof". The wishes with their dates are in `whole-app.md`; its layout was refused, its list stays valid.

**Status:** a first guess. Only the author has looked at it. A verdict becomes a decision when its test has been run and
Firda has said yes. "From memory" marks what was not looked up.

## The problem everything is measured against

Firda, 2026-12-22: "these days i barely look at code. i don't open anything. ai just tell like wall of texts which i too
lazy to read [...] i think the problem is like understanding like what actually changed, what actually happen. is there
concerns, what i should know."

So a feature earns its place when it does one of three things, and is measured by that:

1. Firda knows what really happened without reading much.
2. Firda gets something done with fewer steps than today.
3. Something is not forgotten that is forgotten today.

A feature that does none of them is out, however good it looks.

## Verdicts

| Feature | Helps with | Verdict | Proof today |
|---|---|---|---|
| What changed, why, MUST READ | 1 | **Keep, first** | Part: tavern#62, 6 of 6 hidden changes told, but 3 of 79 sentences false |
| A second AI that checks the first | 1 | **New, belongs to the one above** | Same test; one run, same model on both sides |
| One chat | 2 | **Keep** | Part: `opencode-live-test.md`, with a stand-in model, never a real one |
| What the AI is doing now | 1 | **Keep, small** | None. Git shows files that are being changed; whether that is enough to understand is not known |
| Daily note | 3 | **Keep, changed: it is where tasks begin** | None |
| Tasks | 3 | **Keep, changed: made from notes and chat, not filled in by hand** | None |
| Changes of teammates, branches, commits | 1 | **Join with "What changed"**: the same question about other people and other times | None |
| Search | 2 | **New** | None needed for the idea; every app Firda named has it (from memory) |
| Map from above | 1, perhaps | **Test before drawing again** | tavern#61: sorting works (95 of 107), being helped by it was never tested |
| AI lights up the map | 1, perhaps | **Stands or falls with the map** | None |
| Wiki | 3 | **Test first: can it stay true without Firda's work?** | None |
| Tags | 2 | **Later** | None. Worth little before there are many notes and tasks |
| Themes | none of the three | **Later, but prepared**: colours in one place from the first day, so that a theme is a list of colours | None |
| Drawing on the map | none known | **Later, with the map** | None. Firda said "idk if that good or not" |
| AI uses the app itself | 2 | **Keep**: without it the AI cannot make a task or read a note | Part: own tools over MCP worked with a stand-in model |
| Plugins, Jira, Bitbucket, Jenkins, Kubernetes | 2 | **Later**, as Firda said | None |

## The test that could prove each verdict wrong

Written before anything is built. A lost test changes the verdict, not the test.

- **What changed.** Ten changes the AI made in a real project. For each: one or two sentences, and red only when
  something is wrong. It fails with one false sentence, with one missed hidden change, or when the answer takes longer
  than ten seconds to read (at 200 words a minute, from memory: at most 33 words).
- **Second AI.** The same ten, checked by a different model than the one that did the work. It fails when it finds
  nothing that the first did not already say.
- **Notes to tasks.** Twenty messy notes written like Firda writes. It fails when a task is missed, invented, or made
  twice, in more than one note.
- **Map.** Two people get five questions such as "where did the last change happen, and what does it touch?", once with
  the map and once with a plain list. It fails when the map is not faster or not more often right. A study with 41
  people found shapes better for overview and a table as good or better for finding one exact thing (Wettel, Lanza,
  Robbes 2011, sections 8 and 9); it used a 3D city, so it does not settle this.
- **Wiki.** One page for one part of a real project, then twenty later changes to that part. It fails when a sentence on
  the page is no longer true and nothing marks it.
- **What the AI is doing now.** A helper works for ten minutes. Afterwards one person says what it did, only from the
  screen. It fails when they cannot.

## Order

One at a time, and the next only starts when the one before has passed its test and been used:
What changed (with the second AI) → chat → notes and tasks → search → map or no map → wiki or no wiki → the rest.

The reason for the start: it is the problem Firda named first, it is the only feature with a measured result, and its
known fault (false sentences) decides whether anything the AI writes in this app can be trusted, the wiki included.

## Proof for code and pixels

- **Every line of code** has a reason and a test that fails without it, checked in review (`docs/PROCESS.md`).
- **Every size and colour** comes from one published system, and a program refuses a value that is not in it. Which
  system is open: shadcn/ui and Obsidian's were looked at, neither has Firda's yes.
- **That it feels right** cannot be proven beforehand. Only use shows it.
