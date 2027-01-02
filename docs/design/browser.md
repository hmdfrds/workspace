# The browser part: `pkg/browser`

A custom page that is HTML is drawn by Microsoft Edge WebView2, inside of our window (#1153). This package is all of the program that knows it. It knows addresses, and no pages: which files there are and what a page may ask, the program says.

The design was made by two agents apart from each other, attacked by a third ([the joined design](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/page-view/critic.md)), and then tried with real keys and a real mouse ([the trials](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1153-window), 2 January 2027).

```mermaid
stateDiagram-v2
  [*] --> Opening: open
  Opening --> Ready: the browser is there
  Ready --> Ready: Asked and answer, Said and tell
  Opening --> Failed: Windows says no
  Ready --> Failed: its process is gone, or too much of it waits
  Opening --> [*]: close
  Ready --> [*]: close
  Failed --> [*]: by itself, at the next message of Windows
```

**A view holds nothing that somebody would miss.** So there is one cure for everything: close it and open it again.

## How it works

| Part | How | Why |
|---|---|---|
| Who calls | Only the thread of the window. Each event of the browser is copied into a queue and wakes the window, which reads it in its next turn with `heard` | WebView2 lets only that thread in. And nothing of ours runs in the middle of a call of the browser |
| The page's files | Each request for its own address comes as `Asked`, and waits for `answer` | The browser asks nobody else: there is no server, and no port that another program could open. A question without an answer would be asked on port 80 of this computer, so each one gets one: a no when the page is closed, and a 500 when Windows has no room for an answer |
| Where it goes | Nowhere. A link, `window.open`, a form that no script has stopped and a script that leads elsewhere are stopped and told as `Goes`. Only the address where the page stands may load anew, and its beginning | The window decides what a link opens. A form would load `/?name=x`, and what was typed would be gone. So `location.search = …` is told too; `history.replaceState` and then `location.reload()` does the same |
| A service worker | It cannot be registered | It would stay in the store and give out the files of an old version |
| How long the browser runs | From the first view to the last. When it breaks down every view says so, and the next one gets another browser | With none it holds no memory. And a browser that is gone makes no more views |
| The first view after a start of Windows | Another thread asks for the browser part first and throws the answer away | That call took 0.4 to 3.3 s on 11 of 11 machines, and the window would stand still for as long. It still does for 134 to 184 ms, more than the 100 ms that the trial asked for. Another unseen page would take 50 ms of that away once a day: not worth it |
| The window is small or hidden | The browser is told that nobody sees the page. This package hears it from the window itself, for Blood does not tell the program that its window gets small | Else one that moves goes on working: 750 to 892 million cycles of the processor in a second, and 6 to 16 when it is told ([study 08](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/custom-pages/study/08-browser-cost.md)) |
| Too much at once | 64 MB that the window has not read, each message as its text and 1 KB, then the page has failed `[choice]`, and is stopped at once, also before the window closes it | A page that never stops sending would fill our memory. With five ways to do it our program had 155 MB at most ([the numbers](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1153-flood)). The joined design said 1,000 messages: a few large ones are more than that, and a page with many pictures is no fault |
| What a page may | Camera, place, clipboard and so on for the page, nothing for a strange frame inside of it | A page can do anything (#970). Whoever it shows a part of is not the page |
| What is switched off | Tools for developers, zoom, the status line, saved passwords, filled-in forms, Microsoft's check of addresses, and the keys of the browser but for Ctrl+F | F5 would throw away what was typed, and is pressed by mistake. The menu of the right button stays, with its "Refresh": whoever reads that and presses it means it. The page begins anew in the same view then: what it has asked ends, its acts go on, and no answer to the page before can be taken for one to this. With the check 20 of 24 ends took over 6 s ([study 08](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/custom-pages/study/08-browser-cost.md)) |
| What leaves the computer by itself | With every page the browser part asks `config.edge.skype.com`, a server of Microsoft, also when the page shows only files of its own. Firda said yes to it on 3 January 2027 | Seen in its own log ([the study](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/custom-pages/study/08-browser-cost.md), "The browser calls home by itself"). We cannot read what it sends, and found no switch for it that Microsoft supports |

## Keys, mouse and the edge of the window

Each of these was wrong in the trial without it, but for the second row.

| What | How |
|---|---|
| You press beside the page | The keys come back at the press itself, and what the page says later of an older press counts no more. In our next turn only 6 to 18 of 20 words arrived whole, this way 200 of 200 |
| The page wants the keys by itself (`autofocus`, a timer) | It does not get them: who writes to Lead goes on writing to Lead. No page tried it with this browser (158), with or without the guard, so it has shown its use in our own test only |
| Our own keys, such as Ctrl+Shift+F, while you are in the page | They come as `Pressed`, and the page does not see them. A key is named by its sign on the keyboard of now, as Blood's window does it, so Ctrl and the plus of the number pad is Ctrl+Plus here too. **Not in an open word of an input method**: there the browser says nothing, and our script in the page has to tell when the key is let go ([change 7](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1153-window)) |
| Something of ours covers a corner | The corner is cut out of the page (`cut`), so a press there reaches Blood |
| Search or a question lies over all of it | The page is deaf (`cover`), and the keys go back before that. So they do when it is not seen. Whoever gives them to it then gives them to the window. Without that the browser, which hands the keys on to a window of its own a moment later, left them in the covered page in 3 of 4 runs of the test |
| The edge of the window is pulled | The page goes along with each step. Windows holds our turns for that time |
| Esc in an open Japanese word | The input method is closed and opened again (`end_word`), each step answered before the next. Else the word stays open ([WebView2Feedback 5878](https://github.com/MicrosoftEdge/WebView2Feedback/issues/5878)) |

**A key that leads into the page** (`leads`): after every picture the window says which of its keys would give the keys to the page now: Esc, when what lies over the page closes with it and the page had the keys before, and F6 in the chat. At such a key the page is uncovered and has the keys at once, in the procedure of our window, and the window hears the key too. In the next turn it would be too late for a letter that comes together with Esc: 0 of 20 words were whole in [the trial](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1153-window), and 20 of 20 this way. When the key did something else in the window, the next picture covers the page again and takes the keys back. Tab into a page comes a turn later, and a letter typed within that turn is lost.

The browser wakes the window with `blood_win_wake_ui`. Without it all would go on, up to 100 ms late, and nobody would notice. `app/page_live_tests.blood` fails when a newer Blood has another one.

`end_word` is called by the window, one turn after Esc. A letter that is typed within that turn still belongs to the old word. Nobody has measured how often that happens by hand.

## What comes from Microsoft

`pkg/browser/microsoft` has the header and the small library that finds the browser part, unchanged, out of the package [Microsoft.Web.WebView2 1.0.4443.33](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.4443.33), under a BSD licence that lies beside them. The browser itself is a part of Windows 11. Where it is missing, the view fails and says so. The library is loaded by its full path only, and what it needs itself from its own folder or from Windows, so none of the same name can take its place.

## What was not tried

One turn of the window took up to 0.9 s in the second in which a page that floods it fails, more than the 100 ms that the trial asked for. One single text of hundreds of MB was not tried.

No test would notice a fault in these: the button of the mouse is held beside the page, or over the corner that is cut out, while the page asks for the keys; a file that still waits when its page is closed gets its no; the 30 s after which nobody waits for the thread that goes ahead; `left` and `end_word`.

Touch, a browser part that is brought up to date while a page is open, and real keys with this package: the trials had its first form, and its own tests tell the browser of a press as Windows does, in a small window that is shown for a moment.

A screen reader that puts the focus into a field of the page makes no press, so by the code it loses the keys again. That needs a way of its own before somebody works that way.
