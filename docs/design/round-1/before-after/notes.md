# Before and after

**The idea.** The edge of the daylight falls across a browser window: left of it, in the shade, is what a person used to see; right of it, in the sun, is what they see now, after the very same action. A risk uses the same split window, drawn as it will look on the day it goes wrong, so nothing on the first screen describes code.

**The one unit:** what you do, the old screen, the new screen. Every window on boards 1 and 2 is that unit. Board 3 splits time instead: the change before the review and after it.

**Who made a mark:** a person's words sit on solid paper with an ink tag, "They wrote this". The AI is dashed green, with an AI tag. Firda is handwriting and a loose pen line, with a "You" tag. A red sticker is the app correcting what a drawn page says. The cat sleeps on the sunny side, never on a board about a risk.

## The four cases

| Case | What you see |
|---|---|
| One line | One wide window. If both halves are identical: "Nobody will see a difference", one parts square, and that is all. |
| 900 files | Still two windows, the ones that touch the most people, then "+14 more screens". Squares become bars once a part passes 20 files. |
| One repo | The bottom line has one name. Nothing else changes. |
| Nothing risky | The red band is not there. The windows get its space. |

**Change nobody can see** (a refactor, a build file): the "person" is whoever uses that code, so the halves show a request and its reply, or a log line. This is where the idea is weakest.

## Where the pictures come from

Before Firda looks, the AI that made or fetched the change fills in the unit from about ten pieces: page, error, warning, list, form, spinner, button, address, text, crash. Texts must be found in the code, or the window is not drawn. The boards use DSpace's own wording (`en.json5`). `/items/étude` is my example address, made from DSpace's own test title "Étude". Which risks are MUST READ is still a judgement; this design only draws it.

## Hard in gpui (read in `gpui-v0.3.0/crates/gpui/src`, not built)

- **The slanted cut.** Only rectangles can clip (`window.rs:2835`, "only rectangular content masks are supported"), so both halves must be drawn as paths. Do that once, in one split-window part. A straight cut is the cheap way out.
- **Tight headlines.** I found no letter spacing setting, so big text will sit a little wider.
- **Easy:** flat colours, dashed lines (`path_builder.rs:146`), art as SVG. There is no blur, glow or gradient.

## Three proposals

1. **"Have an AI write the missing test"** (board 2). A drawn risk already says what you do, what you should see and what you will see, which is a test. Helps: "nobody checks this" becomes one click. Costs: an AI run, a project that builds, and a person to read the test.
2. **"Copy question and picture"** (board 2). The teammate sees the same split window, so Firda types nothing. Costs: the clipboard takes images (`platform.rs:3373`), but gpui can only photograph a window in test builds (`window.rs:3553`), so it needs that switched on or its own small drawing path.
3. **MUST READ shrinks once opened** (board 3, top). A red third of a screen is right for news and wrong for eight hours. It becomes one red line and leaves only when Firda says it is settled. Costs: remembering "opened" and "settled" for each risk. An AI may set neither.

## Design check

- **Cannot move:** one glance, honest risks, Firda decides, nothing drawn that data could not draw.
- **Breaks it on day one:** a backend-only refactor. Try that change first. If the halves look the same, the board must say so and stay nearly empty.
- **Hidden states:** a risk is new, opened or settled. The AI is talking, paused or stopped. Firda can draw in all three.
- **Simplest version:** board 1 with the split window and no AI drawing tools.
