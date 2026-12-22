# The village

The code is a small place seen from above, and every part of it is a house that stands in the same spot every day. A pull changes only the lights: a lit house changed, each lit window is a changed file, each street lamp is a new test, and a red fire with a sign is a MUST READ.

Red is used for nothing else. The river is the border between two repos, and the cart on the bridge means both halves belong together. The words stay plain in any theme; only the picture is a village.

**Real data on the map:** house sizes come from file counts at `a2e5efe0` and `ed3c1c54` (`gh api repos/.../git/trees`). 24 lit windows for 24 files, 25 lit lamps for 25 new tests (13 UI, 12 backend), and two unlit lamps at the two fires. I placed the houses by hand. The quotes were checked on GitHub.

## Other days

| Day | What happens | Checked |
|---|---|---|
| One line | One small house with one lit window, the rest dark | Drawn with the same code, works |
| 900 files | Windows show a share, not a count. The fires still stand out, but most houses are lit, so "where" is lost. Fix: full light and a label only for the few parts holding most of the change | Problem seen when drawn, fix not drawn |
| One repo | One bank fills the map: no river, bridge or cart | Not drawn |
| Nothing risky | No red anywhere, and no empty frame | Drawn, works |

## Hard to build with gpui (v0.3.0)

- **Placing the houses** is the hardest part: a good layout for any repo, saved so it never shuffles, with free plots for new parts and free space for signs. First test: add one part, remove another. If any other house moves, the idea has failed.
- **Glows:** there are linear gradients but no radial ones (`crates/gpui/src/color.rs:745-750`), so glows must be ready-made images.
- **The map** is about 400 KB of shapes. Draw it once as an image (`platform.rs:3520` reads SVG) and lay only lights, signs and dotted marks (`path_builder.rs:149`) on top. Speed is not measured.
- **Board 2's scene** needs the AI to fill in a small fixed form: what can cause it, what is passed on, what people read.

## Proposed features

1. **The missing test is a lamp you can light** (boards 1 and 2). It says "tested, but not this" without a misleading tick, and one button starts the fix. Cost: whether a test touches a risk is partly the AI's judgement, so it can be wrong.
2. **Only a person can put a fire out** (board 2, "I already asked"). A MUST READ goes from open, to asked, to settled, and no AI can change that. Cost: recognising the same concern after the next pull.
3. **A teammate's lantern** (not drawn, the story has no facts for it). Pushed but unmerged work shows as a lantern at the house it touches, so two people in one house is visible early. Cost: fetching everyone's branches, and it must not feel like watching people.

**Movement:** windows light up once and smoke drifts twice after a pull, then all is still. The AI's dotted trail moves only while it talks.
