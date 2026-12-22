# Roadmap

Live progress is on the [milestones page](https://github.com/hmdfrds/tavern/milestones): each milestone has a bar that fills as its issues close. This page only says what each step is for and why it sits where it does.

| Step | What you get | Why here |
|---|---|---|
| **Look and feel** | Real designs to choose from. No app yet. | How it looks and explains things matters most, so it is chosen before anything is built around it. |
| **Architecture** | A window that opens and does one real thing. | Many changes will come, so the parts must be easy to change before there are many of them. |
| **v0.1 See what changed** | The first version to use for real, with no AI needed. | The most wanted feature. Its plain facts are also what an AI later explains. |
| **v0.2 The story** | AIs explain and point at the picture. Maybe marks and drawings on it, if Firda likes what the designs show. | Needs the picture from v0.1. |
| **v0.3 Foot notes and quests** | The daily page, the board, and tags. | Easier once the shared parts have been proven by v0.1. |
| **v0.4 Themes** | A formal theme next to the cozy one. | Cozy is there from v0.1. The formal one is for showing colleagues. |
| **v0.5 Your work stack** | *Proposed:* Angular to Spring links, Helm and Kubernetes. | Builds on the code picture. |
| **v0.6 Start an AI from Tavern** | *Proposed:* hand over a quest and watch. | Needs quests and the "what did it do" screen. |
| **v0.7 Work tools** | Bitbucket, Jira, Jenkins. | Asked for as "maybe that's for future". |
| **v1.0 Open doors** | Plugins, and open source if wanted. | Needs a settled Tavern. |

The order is a plan, not a promise. If something from a later step turns out to be missed every day, it moves up.

## Versions

- Versions follow [semantic versioning](https://semver.org): `0.2.0` brings something new, `0.2.1` only fixes. Before `1.0.0` things may still change shape, but your data always survives an update.
- A version can be used as soon as it is out, while the next one is being built. Things noticed while using it become issues.
- Every release goes through the museum check (#31): what was built since last time, and is it really used? Unused things get used, fixed or removed.
