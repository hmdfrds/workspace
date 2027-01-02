# What one can do here

Every act has one place: the area whose thing it changes. A button, a key, a terminal, Lead and a custom page are ways to it, and none of them has a list of its own (#1120, #1121).

```mermaid
flowchart LR
  A["the acts of an area:<br/>text size, theme"] --> O["offer: name, can it be done, key"]
  O --> B[button]
  O --> K["key, while it can be done"]
  O --> L["line in the list of keys"]
  B --> T["State.act: asks once more, then does it"]
  K --> T
  D["the door: terminal, Lead, custom page"] -->|"the same act, read from words"| T
  T --> F["keeper: compares with the file, writes"]
  F --> N["the answer, by the number of who asked"]
  F --> H["the history, when it came by the door"]
```

Settings has it for the size of the letters and the theme. The other areas follow, one pull request each, in the order of #1120.

## The rules

- **An act says how it shall be afterwards**, not what to press: "letters 17", never "larger". Twice the same is once.
- **Whoever says no says why**, in one sentence that the button, a screen reader and the door share. Something that only the person may do just now has its own "no", for the door alone.
- **It is asked once more when the wish arrives.** A click from an older picture and a wish from an older look end there.
- **The person wins.** What they press counts at once, also the value that is shown already and Reset: a wish from the door that still waits ends there, and hears it. While a choice of the person is not saved, the door changes nothing.
- **`was` is compared twice.** A wish from the door names the value it saw. When that is another one as it arrives, or as it goes to the keeper, nothing is done and the answer says what it is now.
- **What is out cannot be called back.** A wish that is with the keeper ends as any other: with its answer, "Done. It was Dark. The person chose Slate after it.", and with its line in the history. The choice of the person goes to the disk after it, once the mark says that it was done. Only then does a killed program always leave the line. Two cases do not wait: a disk that takes no mark, for there the choice would wait for ever, and a window that is closing. It writes the line as it ends, so only a kill in the middle of that loses it.
- **A file that cannot be read is no value.** `Already` is said only of what the disk has. Without a readable file the door hears why, and nothing is changed. The same for the theme alone, when the file names two or none that can be one.
- **Done means the disk has it.** A wish from the door is not shown before, so one that fails leaves nothing behind.
- **A wish from the door moves nobody:** the page, the keys, the scroll and an open preview stay.
- **What only the person does has no act.** No command reads a password or allows a script.

## Words at the door

`ws settings` says what is set and which act changes it. `ws settings text-size --to=17` changes it. A custom page writes `ws.do('settings text-size', { to: 17 })`, and Lead has `settings_text_size` with `to`.

Blood's own reader of command lines (`std/cli`) turns the words into the act, so a name, its values and their help are written once, at the act. Everything behind the first `=` belongs to the value, also `--help`. Its errors come as data, and the answer is made from that: the field, and the help of the act. What was given is never repeated, for it can be private.

### The list for Lead

An act stands there with its name and the names of its values, and its area has one line that says what it is about. The rest comes when it is asked for: `settings` names the values, and a refusal says what fits. Written out, 45 acts would add about 4,100 letters to 3,000, and a smaller model finds less in a longer list. Whether names alone are enough is measured with real models before the tasks move here.

## Keys

Ctrl+Plus, Ctrl+Minus and Ctrl+0 change the letters in the whole window, and stand in the list of keys in Settings, because the act brings its key along. A key is the person, so it counts wherever a click does (`Can.counts`, one answer for both): also while the last choice is being saved, and for what is shown already. One whose act cannot be done now is not bound and goes on to whoever else hears it, as in Windows. In Agents every key belongs to the terminal.

"Enlarge this day" of Today is gone. It was the same wish for one day, and it took the key away from the window.

## What an AI did stands in the history

Firda, 29 December 2026: what the program offers goes through the same doors, "and it stands in the history". A setting has no file there, so the thing itself is the path: `Settings/Theme`, and its words are the value. The list of everything, `ws history`, the daily copy and "Put this version back" work with it as with a page.

- **A mark first.** What was wanted is written down before it is done. When the program is killed, the next start compares the mark with what the file said before anybody could choose, and the line is there, or it is not. When that file cannot be read at this start, a deed whose mark does not say "done" has no line: nobody can know.
- **What the person clicks leaves no line.** What they chose in between is entered as it was before, and nobody is named for it.
- **Putting back is the act of the person**, with its checks. A theme that is gone by then says so. Each value that is not set now is offered, also the newest one: what the person chose after it stands in no version.
- When the disk does not take the mark, nothing is done, and the answer says it.

## Decided

| Choice | Why, and what else there was |
|---|---|
| One list for each area, closed, in its own package | A match that lacks an act does not compile. A table for the whole program would know every area, and every area it |
| An act and its offer are two values | The act is data and comes from words too. Words, keys and the look belong to the screen |
| `std/cli`, and no reader of our own | Names and help come from the type. JSON would need about 20 lines of ours to get there from `to=17`. Eight hard texts come through every reader as they were written (`app/acts_tests.blood`) |
| A wish from the door waits for its mark | Without it nobody could say after a kill who had changed the theme. It costs one more write, and only at the door |
| A version in the history, and no copy of `settings.json` | The file would show everything that was clicked, and no one reads a difference in JSON |
| Settings with the shared buttons at once, though a picture of it takes 14 % longer and the council allowed a tenth | The line was there to find an act that is asked too often, and [asking them is not to be seen in the numbers](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1120-acts-step-1/README.md). The rest, 7 µs, is what three parts in a button cost instead of one |

**What it comes down to.** It is the command object of Windows, Qt and VS Code, as a closed list. The test that would break it first: a theme from a terminal while the person takes another one, and the program is killed a second later ("what an AI changed has its line when the person chose another one ..." in `app/acts_tests.blood`, at four moments). The states are those of a wish: asked, marked, with the keeper, done or refused. A wish belongs to its area until it has its answer.

The council, with every idea and every test: [round 1](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/acts/round-1.md).

## Where it is in the code

| | |
|---|---|
| `pkg/look/offer.blood` | can it be done, the offer, its button and its key |
| `pkg/settings/act.blood` | the acts of Settings and the only way in |
| `app/acts.blood` | the words of the door become an act, its answer, and the line to the history |
| `pkg/history/deeds.blood` | the mark, the version, and what a killed program left |
