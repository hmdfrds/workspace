# The shared parts

Every button, row and card of the program comes from one set, `pkg/look/control.blood`. An area builds none of its own (#969, Firda's yes of 31 December 2026).

```mermaid
flowchart TB
  T["colours, letter sizes, spaces"] --> R["one recipe for every state: surface"]
  R --> B["act: a button with words"]
  R --> O["row: a row or a card that is pressed as a whole"]
  B --> A["the areas"]
  O --> A
  B --> S["pkg/samples: every part in every state and theme"]
  O --> S
```

| Decision | Why | Held by |
|---|---|---|
| Our own parts above Blood's plain toolkit | Blood's own parts know two looks, its dark and its light (`pkg/ui/kit/surface.blood:5`, v0.0.28). We have five themes and any other as a file | |
| One recipe for all states | In twelve screens, 131 of 153 controls showed nothing when they were pressed ([counted](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/one-set-of-parts/README.md)) | "no two states of a part look the same" |
| The name, whether it can be used, why not, and what a click sends stand in one call | None can be forgotten, and an offer can take their place at one point ([council on acts](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/acts/round-1.md), 1.4) | "every part has a name ..." |
| `used` and `mark` are two things | The value in use and the row that Enter takes can be two rows, and both have to be seen without colours: a tick, and a bar at the side | the same test, without colours |
| A ring for the keys on every part | 126 places could be reached with Tab and showed none (#969, comment of 1 January 2027). Rows touch, so theirs lies inside | "Tab comes to every part that works ..." |
| `act_width` says how wide a button is before it is drawn | With a sign, or at work, it is wider than its words | "a button is as wide as it says ..." |

**How to look at them:** `blood run samples.main` draws one picture for each theme into the folder it is started in. No state is painted by hand: a mouse and keys go to each part.

**How an area moves over:** one pull request for each area, by whoever owns it. `look.button` and `look.choice` go with the last one that uses them. What one area alone needed so far (a field, a menu, a button with only a sign,
a box to tick) comes into the set with the first area that moves it.

**Not tried:** a screen reader.
