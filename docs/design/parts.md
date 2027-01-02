# The shared parts

Every button, row and card is to come from one set, `pkg/look/control.blood`, and no area builds its own (#969, Firda's yes of 31 December 2026). The areas move over one after the other: on 2 January 2027 they made 114 controls by themselves, and a test lets that number only fall.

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
| One recipe for all states | In twelve screens, 131 of 153 controls showed nothing when they were pressed ([counted](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/one-set-of-parts/README.md)) | "two states of a part can be told from each other ...", "the picture of the parts shows ..." |
| A ground goes towards white or black, and not towards the ink | In a dark theme the ink is as bright as the accent, and a strong button washed with it showed nothing | the same two |
| `act` and `row` each have options of their own | With one set for both, half of them did nothing on the other part, and nobody was told | the compiler |
| A button is called by its words, a row by a name that has to be given | The words in a row can be many or none | "a screen reader hears what each part is ..." |
| What is off has to say why, and what a click sends stands in the same call | An offer can take their place at one point ([council on acts](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/acts/round-1.md), 1.4) | the same |
| Tab passes over what is off | As in Windows. Whether it is better to reach it waits for a trial with a screen reader (the same council, choice 3) | "Tab comes to every part that is not off ..." |
| What goes to work or off while the keys are on it keeps them and does nothing | Blood takes the keys from what cannot be pressed any more, and the next Tab would begin at the top of the window. Web pages keep them in the same way ([WAI-ARIA Authoring Practices](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/), "Focusability of disabled controls") | "what goes to work or off ..." |
| `used` and `mark` are two things | The value in use and the row that Enter takes can be two rows, and both have to be seen without colours: a tick, and a bar at the side | "two states of a part ..." |
| Each of several values keeps the room for the tick | Otherwise the others jump when one is chosen. Settings does the same (`pkg/settings/choices.blood`) | "nothing moves when another value is chosen" |
| A ring for the keys on every part | 126 places could be reached with Tab and showed none (#969, comment of 1 January 2027). Rows touch, so theirs has an edge inside too | "Tab comes to every part ..." |
| `act_width` says how wide a button is before it is drawn | With a sign, a tick, or at work, it is wider than its words | "a button is as wide as it says ..." |

**How to look at them:** `blood run samples.main` draws two pictures for each theme, one without its colours, into the folder it is started in. No state is painted by hand: a mouse and keys go to each part.

**How an area moves over:** one pull request for each area, by whoever owns it, and its number in `OWN_CONTROLS` (`app/borders_tests.blood`) goes down. `look.button` and `look.choice` go with the last one that uses them. What one area alone needed so far (a field, a menu, a button with only a sign, a box to tick) comes into the set with the first area that moves it.

**Left open**
- The reason why something is off is heard and not seen at the control: Blood reports no mouse over what takes no click. The area says it in words beside the control, until the offers of the council bring one line for it.
- What is at work is a group and no button for a screen reader, for Blood calls only what takes a click a button. It keeps its name and says "working".
- The words in a chosen row keep their colour. A contrast theme of Windows needs another one there (#1047).
- A screen reader was not tried.
