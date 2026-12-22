# One sentence

One sentence fills the screen and says who, where, what, what is risky and what was tested. The good half is thin, and from "but" it turns fat; every underlined word opens in place while the rest of the sentence shrinks around it.

- **Remember one thing:** the sentence puts on weight at "but". No risk, no "but".
- **Type and colour:** one family, Recursive in its casual cut, thin 320 to black 1000. Matcha ground, ink, a quieter ink. Red is only ever MUST READ, blue is only ever you.
- **The one small drawing** is the full stop, which is the AI. It sleeps at the end of the sentence and wakes when asked. It marks in dots; people mark in solid lines. A guess gets dots, a slant and the words "AI's guess"; a quote gets a solid tag, quote marks and a name.
- **Movement:** the risk gains weight once when a pull lands, and the full stop nods while it talks. Nothing else.

## Can software draw it?

The app owns the frame: names, parts, counts, "but you MUST READ that", and the test line. An AI fills only the short clauses, before you look up. The MUST READ clauses come from a stored list it can add to but not remove from.

| Case | What happens | Checked |
|---|---|---|
| Nothing risky | The sentence ends before "but". Three thin lines, the rest is empty | Drawn with this CSS, 0 faults |
| One line changed | One name, one part, one clause | Drawn, 0 faults |
| 900 files | "mostly in accounts, search and 11 other parts". Two risks shown, then "and 3 more things" | Drawn with made-up text, 0 faults |
| One repo | The first line loses its second name | Same frame, not drawn |

**Where it breaks:** a side note whose widest line went from 33 to 37 characters pushed the last line off the screen (seen in my fifth run). The app needs a length limit per clause and must shrink the type until it fits.

## Hard in gpui

Read in `gpui-v0.3.0`, not run:

- One text run has a font, colour and underline but no size (`text_system.rs:1186`), so every phrase is its own box in a wrapping row. `flex_wrap` and `items_baseline` exist (`styled.rs:266`, `:308`).
- `Font` has weight and style but no font axes (`text_system.rs:1250`). The casual cut would need its own font files, and the weight change on arrival would become a fade.
- Underlines are straight or wavy, never dotted (`style.rs:828`). Dots are paths with `dash_array` (`path_builder.rs:149`), and round dots are untested.
- Easy: no pictures, no icons, no scrolling, one circle with two eyes.

## Proposals

1. **"Left out" line** (board 1). One sentence always hides something, so it says what: a clearer save error, 4 smaller worries, 12 files to skip. Cost: 14 words, and the counts must be right.
2. **Cross it out** (board 2). Only a person can strike a MUST READ from the sentence; their name and the date stay on it. Cost: shared storage, and the temptation to strike without reading.
3. **Circle it to ask** (board 3). A circle drawn by you is the question, and the AI goes there next. Cost: working out which words a hand-drawn loop means.
