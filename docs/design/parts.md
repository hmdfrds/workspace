# The shared parts

Every button, row and card is to come from one set, `pkg/look/control.blood`, and no area builds its own (#969, Firda's yes of 31 December 2026). The areas move over one after the other. How many controls each of them still makes by itself stands in one place, `OWN_CONTROLS` in `app/borders_tests.blood`, and the test there fails for one more and for one fewer, so whoever takes one away writes the lower number down.

```mermaid
flowchart TB
  T["colours, letter sizes, spaces"] --> R["one recipe for every state: surface"]
  R --> B["act: a button with words"]
  R --> G["sign_button: only a sign"]
  R --> O["row: a row or a card that is pressed as a whole"]
  B --> A["the areas"]
  G --> A
  O --> A
  B --> S["pkg/samples: every part in every state and theme"]
  G --> S
  O --> S
```

| Decision | Why | Held by |
|---|---|---|
| Our own parts above Blood's plain toolkit | Blood's own parts know two looks, its dark and its light (`pkg/ui/kit/surface.blood:5`, v0.0.28). We have five themes and any other as a file | |
| One recipe for all states | In twelve screens, 131 of 153 controls showed nothing when they were pressed ([counted](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/one-set-of-parts/README.md)) | "two states of a part can be told from each other ...", "the picture of the parts shows ..." |
| A ground goes towards white or black, and not towards the ink. Lighter in a dark theme, and the other way when there is no room or its letters would be lost | In a dark theme the ink is as bright as the accent, and a strong button washed with it showed nothing. A theme from a file can have a white accent | the same two, also with six files whose accent or ground is at an end |
| Red, green and yellow may say something on a card | The palette promises them 4.5 to 1 on a card too, also pressed (`Tones.palette`), and red also in a pressed line on the side, for a report that failed. On a row that is marked or in use they are signs and not letters | "red, green and yellow can be read on a card that is pressed ..." |
| What can be pressed in the middle of words is a `Link`: the accent colour, and no ground | In the grey of a hint nobody can tell it from one: "Never make users rely on scrubbing the screen with the mouse to determine if a text is clickable" ([NN/g](https://www.nngroup.com/articles/clickable-elements/), read on 2 January 2027). The accent is told apart from every ground that a part has (`Tones.palette`) | "the words and signs can be read ..." |
| Other letters in a part are `ink`, `soft` or `accent_in_row` | The palette promises the first two 4.5 to 1 on every ground that a part has, also pressed (`Tones.palette`). `soft` in Light had 4.2 on a marked row that is pressed, and is a little darker now. The accent itself has 4.43 in Dark on a row with the keys, and 4.03 in a tag there, so words that are found and the names of tags take one that is raised as far as it needs, once for each theme (`raised_for_rows`) | "the words and signs can be read ...", "words in the accent, and a tag, can be read in a row ...", `desk.walked` |
| An area that follows the press by itself says so with `down` | Search holds the result under the finger while the list changes below it (#247), so Blood never hears of the press and showed nothing | "a row whose area follows the press by itself looks as one ...", and `desk.walked`: a press has to show |
| The state is said in words too: "in use", "selected", "working" | Blood gives Windows neither `CHECKED` of a button nor `SELECTED`, and it does give the words (`pkg/ui/win/uia_win.c:419` and `:966`, v0.0.28). Not for a row that is the direct child of a `v.list`: there they are only its value (`:409`), so a list puts a column around each, as those of Changes do | "Blood tells a screen reader ..." |
| `act` and `row` each have options of their own | With one set for both, half of them did nothing on the other part, and nobody was told | the compiler |
| A button is called by its words, and one with only a sign by a name that has to be given | A sign says nothing to who does not see it. In the chat eight of them had no name before (#1291) | "Blood tells a screen reader what each part is ..." |
| A row or card that says all of itself is called by all its words, which Blood reads from the picture. One with a state has a name, and the name holds every word that is drawn | The first try put the names of the cards together by hand, and left out "Test results unknown" and every warning. Blood reads the words only where no state is given (`pkg/ui/a11y.blood:1169`, v0.0.28) | `desk.unsaid`, in `desk.walked` and for the samples |
| A card has a line around it. Its ring for the keys lies inside, around what stands in it | The colour of a card alone is 1.04 to 1.09 from the side in our five themes, and nobody sees where it ends. The line has 1.29 to 1.85. Around a card in a list a ring would be cut off at both sides | "the picture of the parts ...", `desk.unringed` |
| What is off has to say why, and what a click sends stands in the same call | An offer can take their place at one point ([council on acts](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/acts/round-1.md), 1.4) | the same |
| Tab passes over what is off | As in Windows. Whether it is better to reach it waits for a trial with a screen reader (the same council, choice 3) | "Tab comes to every part that is not off ..." |
| What goes to work or off while the keys are on it, also after a click, keeps them and does nothing | Blood takes the keys from what cannot be pressed any more, and the next Tab would begin at the top of the window. Web pages keep them in the same way ([WAI-ARIA Authoring Practices](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/), "Focusability of disabled controls") | "what goes to work or off ..." |
| A long list beside the text that it leads to stays one control: the versions in History | With 200 stops in it Tab would never come to the text. It has a name, and its rows are drawn with the colours and the mark of the shared row (`choice_mark`) and say which one is chosen (`choice_said`). The count of an area's own controls does not see it, for it hears the mouse with `on_input` | "every row of the list can be read ...", "every row of the list says whether it is the chosen one ...", "the list and the text beside it have a name ..." (`pkg/history/parts_tests.blood`) |
| A button in a row keeps its clicks, also when it is off | Blood gives a click on what is off to whatever lies around it, so "Save" that is off would open its row (`pkg/ui/routing/projection.blood:1204`, v0.0.28). There it is a stop for Tab as well, for Blood gives the mouse to nothing that Tab cannot reach | "a click on a button in a row ..." |
| `used` and `mark` are two things | The value in use and the row that Enter takes can be two rows, and both have to be seen without colours: a tick, and a bar at the side | "two states of a part ..." |
| The mark goes along with the keys (`on_keys`) | Tab can bring the keys to another row than the marked one. Then one had the ring and the other the bar, and Enter took the one or the other (#1131). Search moves its choice in the same way. So a row in such a list is called by what it is and not by its number: else an answer that puts others above it moves the bar and not the ring | "the mark goes along when Tab ..." and "an answer that puts others above ...", in Changes |
| Each of several values keeps the room for the tick | Otherwise the others jump when one is chosen. Settings does the same (`pkg/settings/choices.blood`) | "nothing moves when another value is chosen" |
| A ring for the keys on every part | 126 places could be reached with Tab and showed none (#969, comment of 1 January 2027). Rows touch, and a sign in a text has words close by, so theirs has an edge inside too | "Tab comes to every part ...", and `desk.unringed` in `desk.walked`: no ring is cut off |
| `act_width` says how wide a button is before it is drawn | With a sign, a tick, or at work, it is wider than its words. Buttons that break into rows are measured as if they were at work: one that went into the next row when it is pressed would be a new one for Blood, and the keys would be gone | "a button is as wide as it says ...", "the button that opens a window keeps its place and the keys ..." (`pkg/settings/parts_tests.blood`) |

**How to look at them:** `blood run samples.main` draws two pictures for each theme, one without its colours, into the folder it is started in. No state is painted by hand: a mouse and keys go to each part.

**How an area moves over:** one pull request for each area, by whoever owns it, and its number in `OWN_CONTROLS` (`app/borders_tests.blood`) goes down. `look.button` and `look.choice` go with the last one that uses them. What one area alone needed so far (a field, a menu, a box to tick) comes into the set with the first area that moves it. The chat was the first one (#1291): it brought the button with only a sign, `opens` for what opens a list below or above, and `tight` for a line that is pressed among sentences, 24 high. Search was the next: it brought `down` and `accent_in_row`. History brought `choice_said`.

**How a moved area is held:** its tests go round with `Desk.walked` (`pkg/desk/walk.blood`), in Dark and in Light. It takes Tab from one control to the next as somebody without a mouse does, presses each and lets go somewhere else, and says every one without a name, smaller than 24 by 24, with a ring that is cut off, with words too weak to read, or that shows nothing when it is pressed.

**Left open**
- The reason why something is off is heard and not seen at the control: Blood reports no mouse over what takes no click. The area says it in words beside the control, until the offers of the council bring one line for it.
- What is off and lies over something that hears the mouse by itself, as a field does, gives its click to that. So Send is off only while the field is empty, and a click on it goes to the field. While pictures are being read it is on, and a click says why nothing goes out, as Enter does.
- What is at work is a group and no button for a screen reader, for Blood calls only what takes a click a button. It keeps its name and says "working". The same goes for what is off in a row or under somebody's fingers: it says "unavailable" and why.
- `look.password` (#1173) is a field that draws only dots, and Secrets alone has it. It is on no page of samples, for no field is there yet: each area still draws Blood's own one with colours of its own. It comes there with the first field of the set.
- The words in a chosen row keep their colour. A contrast theme of Windows needs another one there (#1047).
- Blood reads no more than 512 bytes of the words for such a name (`pkg/ui/a11y.blood:811`, v0.0.28). In a longer card the end is not said, and the warnings stand there.
- A screen reader was not tried.
