# Roadmap

## What comes, in this order

Each step is a [milestone](https://github.com/hmdfrds/workspace/milestones), with a bar that fills as its issues close, and every open issue stands in one. Custom pages are counted in **5 Wiki**, brainstorming in **7 Chat and Agents**.

| Step | Built | What is left |
|---|---|---|
| **1 Today** | A line of the page goes to the AI, and comes back when it is your move (#90). | What only a hand can try, on the work laptop too (#105), and the chat and the menu small in every place (#502). |
| **2 Tasks** | The new foundation (#91), what the AI may do with finished work, for each project (#134), and an AI that starts on a task (#46). | What you add to a task while the AI works on it (#1137). |
| **3 Changes** | The new foundation: what changed, what must be read, what it touches (#92). | Two sentences about what the AI really changed (#64), projects in WSL feel slow (#515), a link that shows the state of its change (#197), your own rules for what stands out (#198). |
| **4 Map** | The code from above, and what belongs together. | The new drawing: what is in work, a change, an answer (#312, #93). |
| **5 Wiki** | Pages about the projects, written by you and the AI, with every older version. | What only real pages can show (#94), and the new drawings of glideboard (#350). |
| **Custom pages** | Tools that the AI writes: questions and acts, for agents and a terminal (#1057, #1076, [pages.md](design/pages.md)). | Data that stays (#1089), a Linux (#1151), and a page that one can see (#1153). |
| **Brainstorming** | Nothing to see yet. The drawing has a yes (1 January 2027), and a brainstorm can be kept, with its rules, and read by every AI and in a terminal ([brainstorming.md](design/brainstorming.md)). | Its own agent, then the page (#1083). |
| **6 Search** | One field over pages, tasks, days and tags (#95). | Whether pages with words that only begin like yours should be found too: counted in 20 real searches (#1129). |
| **7 Chat and Agents** | The one conversation with the AI and its helpers, and opencode inside the window (#228). | Both thought through once more from the ground (#516). |
| **8 Tools of work** | Any AI uses the open window through `ws.exe` (#32, #528). | Plugins (#50), Bitbucket (#47), Jira (#48), Jenkins (#49), and what Lead still cannot do in the program (#1141). |
| **Architecture** | One package for each area (#68), a window that sleeps until something happens (#644), one open line into a Linux (#1044), words that wait when a vault, a start or a password is not done (#1095, #1101, #1110), and a history that keeps a version also when nobody pauses (#1122). | The causes that many faults share, one after the other: [the table in #1105](https://github.com/hmdfrds/workspace/issues/1105). |
| **Look and themes** | Five themes, and any other as a file (#243, #385). | One set of buttons, fields and cards for every screen (#969), then one audit of how everything answers the mouse and the keyboard (#509). |
| **9 Last** | Each version is built and tested by GitHub (#149). | Security and hardening (#106), Linux and macOS (#121), and what is needed before others use it (#51). Last, as Firda decided on 2026-12-24. |

For each module many agents first look for the best idea there is, in two rounds with measuring between them ("ok 2 round sound good", Firda, 2026-12-28); then the agents decide, and it is built at once ("i don't need to see the design. agents should able to think about it. they should able to debate", Firda, 2027-01-01). The order is a plan, not a promise. If something from a later step turns out to be missed every day, it moves up.

## What is built

| What | What you get |
|---|---|
| **0.1** | The page of the day, tasks, the wiki. |
| **0.2** | Search over everything, the one conversation with the AI, what changed in all projects, settings. |
| **Map** | All projects from above, down to the lines of a file; what a part uses and what uses it, read from the imports; the AI names the parts and points at them. |
| **Structure** | Every area in a package of its own (docs/STRUCTURE.md, #68). |
| **Pictures** | Pictures in tasks and pages (#40). |
| **Drawing** | Notes and arrows on the map, by the person and by the AI; they go with a file that moves (#36). |
| **Themes** | Five with the program, and any other as a file; the words stay the same (#43, #385). |
| **Must read** | A change that touches a database migration, an API endpoint, a security rule or deleted tests says so first; with nothing to say it says nothing (#26). Of an endpoint that is gone it names who still asks for it (#80). |
| **UI to server** | The map joins an Angular call to the Spring endpoint that answers it, also in another project; an open file names what uses it (#44). |
| **Not committed** | What an AI has just written opens like a commit, before anybody commits it, and the chat shows what changed since your message and which tests ran after it (#34). |
| **Tags** | `#` in Search lists all tags, and one can get another name everywhere at once (#41). |
| **Check** | A second AI reads a change that the first one made, when it is asked to (#83). |
| **Today and Tasks, made new** | Ctrl+Enter gives a line to the AI, and the line says what became of it; a box on any day is a task (#90, #91). |
| **Changes as a picture** | Branches as lines, each change once, what has not landed beside it, "Ask" for all that came (#208). |
| **Agents** | opencode with its tabs inside the window, and the sessions that wait for you first (#228). |
| **Secrets** | Passwords encrypted by Windows; a page shows only their names, the AI may use them without reading them. |
| **History** | Every change of a page, a task, a day, a board and the map with who made it, in one list, and the way back (#17). |
| **Backup** | Once a day everything as one zip in a folder of your choice (#18). |
| **Nothing gets lost** | What is typed is on the disk after two seconds at the latest (#729), a message that was sent stays there until opencode has it (#719), and a Linux that hangs holds nothing up (#111). |
| **Quick and quiet** | A page of 10,000 lines can be typed in without a delay, and at rest the program takes about a tenth of a percent of one core (#20, #644). GitHub measures both for every change. |
| **Diagrams** | A small text file that the AI writes and a hand can move. |

Built means that it can be installed and used. For every change the tests talk to a real opencode with a stand-in for the AI. With a **real AI** only single parts were tried: lines of a page brought to an end, the wiki that writes itself, the reason in a commit. What is still to be tried by hand stands in #105.

## Versions

- Versions follow [semantic versioning](https://semver.org): `0.2.0` brings something new, `0.2.1` only fixes. Before `1.0.0` things may still change shape, but your data always survives an update.
- A version can be used as soon as it is out, while the next one is being built. Things noticed while using it become issues.
- Before a release it is tested, packed, started and closed once as a real program. It shall be tried with a real AI too (*proposed by an agent, 2027-01-01*; v0.7.0 was not, the free model had reached its limit). Its notes say what was tried and what was not.
- Before a release one question is asked of each new part (#31): is it really used? What is not gets used, fixed or removed. The notes of the releases after v0.1.0 do not show it, so it is asked of every part before the next one.
