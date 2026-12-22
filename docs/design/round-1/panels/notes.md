# The story panels

**The idea.** Every change is one short comic page: the trouble, the fix, the catch, and the panel that matters most is the biggest. Yellow means "this is yours" (MUST READ, your marks, your buttons), so a page with nothing to decide is plain ink on white.

**Three hands.** People speak in ink balloons with quotation marks, a name and a date. The AI has a thin blue pencil. Firda has a fat outlined marker. A guess is a panel that was never inked: pencil frame, hatching, "AI's guess" on top. Real teammates are heard, never drawn. Board 1 has no blue, because nobody asked the AI anything yet.

**Where pictures come from.** The boards are built from about 20 small drawing functions (page, item, server, person from behind, lock, envelope, parcel, word tile), some with states (crashed, stuck, missing). The AI would only pick props, states and words. A change that fits no prop gets a panel of words.

| Case | What the page does |
|---|---|
| One line | One panel, one caption. The page does not stretch to look busy |
| 900 files | Still three beats. The small map shows the biggest parts and "the rest". Several stories get one page each |
| One repo | One page in the small map instead of two |
| Nothing risky | No yellow, and no empty box where it was. The fix becomes the biggest panel |

## Hard to build with gpui

From reading the source of `gpui` 0.3.0. Nothing was run.

- **Slanted panels:** clipping is a rectangle only (`window.rs:2839`). Way round: draw the art first, then gutters and frames on top.
- **Dots:** fills are solid, gradient, slashes or a checkerboard (`color.rs:745`), so dots need a small image tile. The pencil hatching exists (`color.rs:827`), and so do dashes and curves (`path_builder.rs:149`, `:178`).
- **Tilted text:** glyphs are never turned (`window.rs:5672`), so all lettering here is straight.
- **The real risk is the AI picking a wrong picture,** which is believed faster than a wrong sentence. Every panel needs its link to the code.

## Proposed features

1. **Done drains the colour.** "Done with this one" on board 2 turns that concern to ink on white. It stays on the page, and only Firda can do it. *Helps:* one look says whether anything is still open. *Costs:* a saved state per concern, and it must turn yellow again when the code under it changes.
2. **Your mark is the question.** On board 3 Firda swiped "for now", and the AI answers that next. *Helps:* asking is as cheap as pointing. *Costs:* the app must know what lies under a mark.
3. **Copy with the picture.** On board 2 the drafted question and the strip are copied together. *Helps:* a teammate understands it without this app. *Costs:* saving panels as an image, and a check before sending, since a picture can carry private code.

## Not drawn, or not finished

- Both "Open" buttons lead to board 2, because R2 has no board of its own. "Next", "Done" and "Ask AdamF42" do nothing yet.
- R3 to R6 would sit behind the parts in the small map. More than about four concerns would crowd the yellow side.
- The small map is sized by hand, roughly by file count.
- Panels appear once, in reading order, and the pencil draws once. Then everything stands still.
- tdonohue as author of the 3 February quote is not in STORY.md. Checked on GitHub, issue #5078.
