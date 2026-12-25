# Roadmap

Live progress is on the [milestones page](https://github.com/hmdfrds/workspace/milestones): each milestone has a bar that fills as its issues close. This page only says what each step is for and why it sits where it does.

| Step | What you get | State |
|---|---|---|
| **0.1** | The page of the day, tasks, the wiki. | Built |
| **0.2** | Search over everything, the one conversation with the AI, what changed in all projects, settings. | Built |
| **Map** | All projects from above, down to the lines of a file; what a part uses and what uses it, read from the imports; the AI names the parts and points at them. | Built |
| **Structure** | Every area in a package of its own (docs/STRUCTURE.md, #68). | Built |
| **Pictures** | Pictures in tasks and pages (#40). | Built |
| **Drawing** | Notes and arrows on the map, by the person and by the AI; they go with a file that moves (#36). | Built |
| **Themes** | Dark, Light, and any other as a file; the words stay the same (#43). | Built |
| **Must read** | A change that touches a database migration, an API endpoint, a security rule or deleted tests says so first; with nothing to say it says nothing (#26). Of an endpoint that is gone it names who still asks for it (#80). | Built |
| **UI to server** | The map joins an Angular call to the Spring endpoint that answers it, also in another project; an open file names what uses it (#44). | Built |
| **Not committed** | What an AI has just written opens like a commit, before anybody commits it, and the chat shows what changed since your message and which tests ran after it (#34). | Built |
| **Helm** | A change to a chart shows what differs in the rendered manifests (#45). | Built |
| **Tags** | `#` in Search lists all tags, and one can get another name everywhere at once (#41). | Built |
| **Check** | A second AI reads a change that the first one made, when it is asked to (#83). | Built |
| **Work tools** | Jira, Bitbucket, Jenkins, and plugins. | Later |
| **Hardening** | Security, builds by a server, long trials with many AIs. | Last, as Firda decided on 2026-12-24 |

Built means that it can be installed and used. It reaches `main` when Firda has agreed to its look (docs/PROCESS.md).

The order is a plan, not a promise. If something from a later step turns out to be missed every day, it moves up.

## Versions

- Versions follow [semantic versioning](https://semver.org): `0.2.0` brings something new, `0.2.1` only fixes. Before `1.0.0` things may still change shape, but your data always survives an update.
- A version can be used as soon as it is out, while the next one is being built. Things noticed while using it become issues.
- Every release goes through the museum check (#31): what was built since last time, and is it really used? Unused things get used, fixed or removed.
