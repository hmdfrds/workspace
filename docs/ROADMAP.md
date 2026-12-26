# Roadmap

## What comes, in this order

Each step is a [milestone](https://github.com/hmdfrds/workspace/milestones), with a bar that fills as its issues close, and every open issue stands in one.

| Step | What it is |
|---|---|
| **1 Today** | Give a line of the page to the AI, and see it again when it is your move (#90). |
| **2 Tasks** | The tasks, made new from their foundation (#91). |
| **3 Changes** | What changed, what must be read, what it touches (#92). |
| **4 Map** | The code from above, and what belongs together (#93). |
| **5 Wiki** | Pages about the projects (#94). |
| **6 Search** | One field over pages, tasks, days and tags (#95). |
| **7 Chat and Agents** | The one conversation with the AI and its helpers, and a page for sessions of your own (#96). |
| **8 Tools of work** | Jira, Bitbucket, Jenkins, plugins, and the AI at the controls of the whole program. |
| **Look and themes** | Text sizes, spacing and the themes, beside the other steps (#243). |
| **9 Last** | Security, hardening, builds by a server, other systems, and what is needed before others use it. Last, as Firda decided on 2026-12-24. |

For each module many agents first look for the best idea there is, for up to ten rounds; then it is shown, and what Firda accepts is built at once ("after we get the accepted upgrade for the module. straight away implement it", 2026-12-25). The order is a plan, not a promise. If something from a later step turns out to be missed every day, it moves up.

## What is built

| What | What you get |
|---|---|
| **0.1** | The page of the day, tasks, the wiki. |
| **0.2** | Search over everything, the one conversation with the AI, what changed in all projects, settings. |
| **Map** | All projects from above, down to the lines of a file; what a part uses and what uses it, read from the imports; the AI names the parts and points at them. |
| **Structure** | Every area in a package of its own (docs/STRUCTURE.md, #68). |
| **Pictures** | Pictures in tasks and pages (#40). |
| **Drawing** | Notes and arrows on the map, by the person and by the AI; they go with a file that moves (#36). |
| **Themes** | Dark, Light, and any other as a file; the words stay the same (#43). |
| **Must read** | A change that touches a database migration, an API endpoint, a security rule or deleted tests says so first; with nothing to say it says nothing (#26). Of an endpoint that is gone it names who still asks for it (#80). |
| **UI to server** | The map joins an Angular call to the Spring endpoint that answers it, also in another project; an open file names what uses it (#44). |
| **Not committed** | What an AI has just written opens like a commit, before anybody commits it, and the chat shows what changed since your message and which tests ran after it (#34). |
| **Helm** | A change to a chart shows what differs in the rendered manifests (#45). |
| **Tags** | `#` in Search lists all tags, and one can get another name everywhere at once (#41). |
| **Check** | A second AI reads a change that the first one made, when it is asked to (#83). |
| **Today and Tasks, made new** | Ctrl+Enter gives a line to the AI, and the line says what became of it; a box on any day is a task (#90, #91). |
| **Changes as a picture** | Branches as lines, each change once, what has not landed beside it, "Ask" for all that came (#208). What is missing: #263. |
| **Agents** | opencode with its tabs inside the window, and the sessions that wait for you first (#228 has what is missing). |
| **Secrets** | Passwords encrypted by Windows; a page shows only their names, the AI may use them without reading them. |
| **History** | Every change of a page with who made it, and the way back. |
| **Diagrams** | A small text file that the AI writes and a hand can move. |

Built means that it can be installed and used. **No part was tried with a real AI yet**: the tests play its answers (#105).

## Versions

- Versions follow [semantic versioning](https://semver.org): `0.2.0` brings something new, `0.2.1` only fixes. Before `1.0.0` things may still change shape, but your data always survives an update.
- A version can be used as soon as it is out, while the next one is being built. Things noticed while using it become issues.
- Before a release one question is asked of each new part (#31): is it really used? What is not gets used, fixed or removed.
