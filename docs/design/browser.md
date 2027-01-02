# The browser part: `pkg/browser`

A custom page that is HTML is drawn by Microsoft Edge WebView2, inside of our window (#1153). This package is all of the program that knows it. It knows addresses, and no pages: which files there are and what a page may ask, the program says.

The design was made by two agents apart from each other, attacked by a third ([the joined design](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/page-view/critic.md)), and then tried with real keys and a real mouse ([the trials](https://github.com/hmdfrds/workspace-evidence/tree/main/docs/design/trials/1153-window), 2 January 2027).

```mermaid
stateDiagram-v2
  [*] --> Opening: open
  Opening --> Ready: the browser is there
  Ready --> Ready: Asked and answer, Said and tell
  Opening --> Failed: Windows says no
  Ready --> Failed: its process is gone, or it says too much at once
  Opening --> [*]: close
  Ready --> [*]: close
  Failed --> [*]: close
```

**A view holds nothing that somebody would miss.** So there is one cure for everything: close it and open it again.

## How it works

| Part | How | Why |
|---|---|---|
| Who calls | Only the thread of the window. Each event of the browser is copied into a queue and wakes the window, which reads it in its next turn with `heard` | WebView2 lets only that thread in. And nothing of ours runs in the middle of a call of the browser |
| The page's files | Each request for its own address comes as `Asked`, and waits for `answer` | The browser asks nobody else: there is no server, and no port that another program could open |
| Where it goes | Nowhere. A link, `window.open` and a script that leads elsewhere are stopped and told as `Goes`. Only the page itself may load itself anew | The window decides what a link opens |
| How long the browser runs | From the first view to the last. When it breaks down every view says so, and the next one gets another browser | With none it holds no memory. And a browser that is gone makes no more views |
| The first view after a start of Windows | Another thread asks for the browser part first and throws the answer away | That call took 0.4 to 3.3 s on 9 of 9 machines, and the window would stand still for as long |
| The window is small | The browser is told that nobody sees the page | Else one that moves goes on working: 750 to 892 million cycles of the processor in a second, and 6 to 16 when it is told ([study 08](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/custom-pages/study/08-browser-cost.md)) |
| Too much at once | More than 1,000 unread messages of one page, then it has failed `[choice]` | A page that never stops sending would fill our memory |
| What a page may | Camera, place, clipboard and so on for the page, nothing for a strange frame inside of it | A page can do anything (#970). Whoever it shows a part of is not the page |
| What is switched off | Tools for developers, zoom, the status line, saved passwords, filled-in forms, Microsoft's check of addresses, and the keys of the browser but for Ctrl+F | F5 would throw away what was typed. With the check 20 of 24 ends took over 6 s ([study 08](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/rounds/custom-pages/study/08-browser-cost.md)) |

## Keys, mouse and the edge of the window

Each of these was wrong in the trial without it.

| What | How |
|---|---|
| You press beside the page | The keys come back at the press itself. In our next turn only 6 to 18 of 20 words arrived whole, this way 200 of 200 |
| The page wants the keys by itself (`autofocus`, a timer) | It does not get them: who writes to Lead goes on writing to Lead |
| Our own keys, such as Ctrl+K, while you are in the page | They come as `Pressed`, and the page does not see them |
| Something of ours covers a corner | The corner is cut out of the page (`cut`), so a press there reaches Blood |
| Search or a question lies over all of it | The page is deaf (`cover`), and the keys go back before that |
| The edge of the window is pulled | The page goes along with each step. Windows holds our turns for that time |
| Esc in an open Japanese word | The input method is closed and opened again (`end_word`), each step answered before the next. Else the word stays open ([WebView2Feedback 5878](https://github.com/MicrosoftEdge/WebView2Feedback/issues/5878)) |

`end_word` is called by the window, one turn after Esc. A letter that is typed within that turn still belongs to the old word. Nobody has measured how often that happens by hand.

## What comes from Microsoft

`pkg/browser/microsoft` has the header and the small library that finds the browser part, unchanged, out of the package [Microsoft.Web.WebView2 1.0.4443.33](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.4443.33), under a BSD licence that lies beside them. The browser itself is a part of Windows 11. Where it is missing, the view fails and says so. The library is loaded by its full path, so none of the same name can take its place.

## What was not tried

Touch, a real screen reader, a browser part that is brought up to date while a page is open, and the keys of this package itself by hand: the trials had its first form, and its own tests use a window that nobody sees.
