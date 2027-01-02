# The menu: wide, or a strip of icons

Issue #502, the half about the menu. Code: `app/menu.blood`. Tests: `app/fold_tests.blood`, `app/menu_tests.blood`.

## What it does

- The menu has 208 points, or 44 when it is folded. Ctrl+Shift+B and the button at its lower end change that, in every place.
- Folded, each entry is its icon, where it stood before. The name stands beside it while the mouse or the keys are on it.
- What waits for you is a number, red when something broke. A click on it unfolds the menu, where the words are. The tags are one click away in the same way.
- Pages that the AI made have entries of their own below the places ([pages-by-ai.md](pages-by-ai.md)).
- It never folds by itself, and is after a start as it was left: `"menu": "icons"` in `settings.json`.

```mermaid
stateDiagram-v2
  [*] --> Wide
  Wide --> Icons: the button, Ctrl+Shift+B
  Icons --> Wide: the button, Ctrl+Shift+B, the number
```

## How others do it

- Windows: "The pane shows only icons until opened", and its example gives each icon a tooltip with the name ([NavigationView](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/navigationview), LeftCompact, 2026-10-02). There an opened pane lies over the page. Here it stands beside the page, for the menu holds lines to read.
- VS Code: icons at the left edge with "additional context-specific indicators, like the number of outgoing changes", and one key for the side bar, Ctrl+B ([User interface](https://code.visualstudio.com/docs/getstarted/userinterface), 2026-12-15).

## Decisions

| | Why |
|---|---|
| Ctrl+Shift+B, not Ctrl+B | Ctrl+B is bold in most editors and stays free for it. In opencode 2.6.4 it moves the caret. Ctrl+Shift+B is used by neither. |
| One list of entries | Both forms draw it, so a new place cannot be missing in one of them. |
| No entry for Search | It is a window above every page and no place. Agreed in #521: Ctrl+Shift+F opens it, and a click on a tag on a page or in the chat; a tag in the menu leads to its tasks. The key stands in Settings. The price: the mouse alone cannot open it empty (#1154). |
| One value, `settings.State.menu` | `State.menu_width` makes the points of it, and everything that counts with the width asks there. |
| A page remembers how wide its lines were when it was scrolled | With other lines the same distance is another place in the text. So the first line in sight stays, also when the window is resized. Before, it moved then too. |
| After a click on the button the keys go back to whoever had them | A click takes them, and a letter typed next must not be lost. `app/front.blood` knows whom to give them. |
| The key waits while something is pulled with the mouse | The page would move away under it. |
| The loop of the window says whether the mouse is in the menu, not the menu | What hears the mouse in Blood 0.0.28 is a stop for Tab, and nothing happens on the menu as a whole. The rows that wait stay put under the mouse as before (`look_over_menu`). |

## Limits

- The cards of Tasks, the lists of Changes, a whole file and an old version keep their distance from the top, not their line.
- No dragging to another width. Nobody needed one yet.
