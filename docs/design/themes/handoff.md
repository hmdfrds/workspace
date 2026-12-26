# Workspace UI and theme handoff

26 December 2026 · [Live tracker](https://github.com/hmdfrds/workspace/issues/243) · [Illustrated study](Workspace-design.pdf) · [Original decisions](README.md#why-this-design) · [New measurements](typography-probes.md)

## Start here

**Shipped to main.** [#255](https://github.com/hmdfrds/workspace/pull/255) closed [#244](https://github.com/hmdfrds/workspace/issues/244) at [448d942](https://github.com/hmdfrds/workspace/commit/448d942c7ecff33ffba55185e649cc494a26c744). Settings compares and applies Dark, Light and optional [Porcelain, Slate and Shadow Gate files](https://github.com/hmdfrds/workspace/tree/448d942c7ecff33ffba55185e649cc494a26c744/examples/Themes). [Try them in a separate folder](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/README.md#L27-L45). Shadow Gate is the Solo Leveling-inspired color study. The illustrated cover motif stays in the study.

**Next recommendation.** Reproduce [the caret jump in Today](https://github.com/hmdfrds/workspace/issues/257) before changing font sizes. The [short sidebar](https://github.com/hmdfrds/workspace/issues/258) is independent. Both belong to [#245](https://github.com/hmdfrds/workspace/issues/245). A change to the reading font would make these measurements harder to compare. The fixes, font controls and wider redesign are still open.

**Which branch to use.** Build the application from the newest `main` in a fresh branch for one issue. Use Blood 0.0.21 throughout. This `records` branch stores designs and screenshots. Older implementation files here are historical. Read the [project rules](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/AGENTS.md), [vision](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/docs/VISION.md) and [package structure](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/docs/STRUCTURE.md) first. Show a new design before building it. Keep personal content out of tests and captures.

## Where the work lives

The drawing is the original proposal. An issue records what was accepted, what shipped and what remains. Follow the live issues for updates after this snapshot.

| PDF pages | Decision or experiment | GitHub |
| --- | --- | --- |
| 1–2 | Show the change, evidence, risk and whether the tests cover the latest edit. Start with the current shell. | [#249](https://github.com/hmdfrds/workspace/issues/249) |
| 3–4 | Palette comparison and one-click choice shipped. Preview without applying, save failure and recovery remain separate. | [#244](https://github.com/hmdfrds/workspace/issues/244) · [#248](https://github.com/hmdfrds/workspace/issues/248) |
| 5, 8, 12 | Compare the current layout with Focus and a conversation-led review. Keep questions reachable and preserve drafts. | [#250](https://github.com/hmdfrds/workspace/issues/250) after [#249](https://github.com/hmdfrds/workspace/issues/249) |
| 6 | Typography, spacing and actions across reading and task cards. | [#245](https://github.com/hmdfrds/workspace/issues/245) · [ten proposals](typography.md#how-to-decide-the-next-changes) |
| 7 | Separate what Enter opens from hover and keyboard focus. | [#247](https://github.com/hmdfrds/workspace/issues/247) |
| 9–10 | One window theme, 16 colors and local inheritance. Preserve file compatibility. | [#243](https://github.com/hmdfrds/workspace/issues/243) · [package and state rules](README.md#blood-design) |
| 11 | Measure overlapping colors on the actual final background. The contrast model still needs a render check. | [#246](https://github.com/hmdfrds/workspace/issues/246) |
| 12–14 | Comparison protocol, reusable review sheet and research references. | [#251](https://github.com/hmdfrds/workspace/issues/251) · [guide](README.md#our-design-review-guide) |

### Changes baseline

Before comparing PDF pages 1–2, read [the follow-up on #249](https://github.com/hmdfrds/workspace/issues/249#issuecomment-8088590105). Start from the [opened change with facts beside their evidence](../pictures/changes-calm.png?raw=true) and [Ask in both places](../pictures/changes-ask.png?raw=true). Use a previously running test that was later disabled. [#256](https://github.com/hmdfrds/workspace/pull/256) distinguishes that case from a new test which was disabled from the start.

### Research to retain

- **Architecture.** Use the [original council record](README.md#why-this-design) and the [state and recovery rules](README.md#blood-design). A page uses a shared role. The window provides the live palette. Settings owns discovery and persistence. Keep input, motion, fonts and layout independent of palette names.
- **Design critique.** [The guide](README.md#what-to-build-ourselves-if-a-tool-falls-short) links the Zed checklist, Windows navigation, Impeccable, frontend-design, Linear, IntelliJ, UI UX Pro Max, Taste Skill, Mobbin and Figma. Page 13 is a working review sheet. Use public references and fictional data. A packaged Workspace skill remains a decision for [#251](https://github.com/hmdfrds/workspace/issues/251).
- **Typography.** [The second topic](typography.md) has its own first round. It includes precedents for text roles, terminal sizing and Windows fallback. [The test appendix](typography-probes.md) contains the six pointer cases, font registration checks, narrow layouts, a deliberate theme regression and Blood snippets.

## How to repeat the council

The review adapted Claude Code’s `idea-council` and `design-check` for parallel Codex roles. The steps below are sufficient to repeat the review without a particular host or plugin. The older module council in this repository is a separate workflow.

1. **Choose a single decision.** Write the question, user action, constraints, likely failure, alternatives and source revision. Start with a shipped precedent and its limitations. Record the seven design answers before comparing options.
2. **Propose independently.** For the full review use five established approaches and five alternatives. Give each a different lens, failure prediction, proof, cost and smallest test. Keep app work in Blood. Share one owner for local tests, commits and integration.
3. **Check, then test.** Give each group one skeptical checker and a separate tester. The tester starts from the claims without the proposed proof. Keep, narrow, reject or mark each claim untested. Distinguish a source, a calculation, a measured result and a working demonstration. Record the command and output.
4. **Debate across groups.** Ask each group to attack the other’s strongest surviving claim and suggest a combined design. Record the tradeoff. A vote is insufficient evidence.
5. **Conclude once.** Name the preferred design, ownership and first test. Keep all ten ideas and what happened to each. Where data can choose, retain two or three candidates and a deciding measurement. An independent critic reviews the conclusion. Revise once against specific objections.
6. **Measure before another round on the same topic.** Give the next review the previous decision record and new results. Have an independent judge identify a measured improvement before replacing a decision. Retain unaffected parts. Stop when there is no improvement. The source workflow caps one topic at ten measured rounds.
7. **Track and verify.** Link the issue, design, evidence, alternatives and open checks. Make a focused PR with a picture and tests. Verify the diff, tests, review status and merged revision. Close only completed work and update the parent tracker.

Reviewers can analyze in parallel. Keep builds, renders and hardware checks under the shared machine’s workload rules. Avoid simultaneous heavy jobs. Keep tests in a disposable copy with synthetic data.

### The seven questions applied to typography

| Question | Answer before the comparison |
| --- | --- |
| What is the underlying problem? | The text that people see and where they act must agree. |
| What must stay true? | Existing themes, local fallback, the current editor and a lightweight Blood application. |
| What deserves a rewrite? | First find a reproducible disagreement between the two measurements. Limit the change to that path. |
| What breaks first? | Cross the 871/872 Tasks breakpoint, vary a single label weight in Light, shorten the sidebar and try mixed text at width 320. |
| What can simplify it? | Text roles belong to the work. A palette should change only color. |
| Who owns each state? | The window publishes a working face, the editor reflows and keeps byte anchors, Tasks routes clicks and Settings tracks pending versus saved choices. Never mix old input coordinates with a new layout. |
| What is enough? | Keep defaults. Add the smallest test that catches a real failure. |

**Review outcome.** The first comparison favored a new truncation rule. The critic asked for the first Windows frame and the actual rendered words. The [control and trial](typography-probes.md#cards) showed why that change should wait. Repeating the [Today test](typography-probes.md#today) with arrow keys confirmed the caret jump on Down. This changed the priority.

### Record the next result

Use the previous record, issue, new evidence, proposed change and deciding test as inputs. For each run note the Blood and app revisions, fixture, screen, theme, surface or display scale, input sequence, expected result, observed result, cost, screenshots, unresolved checks and decision. Record how to reproduce failures even when the probe exits successfully.

For [#257](https://github.com/hmdfrds/workspace/issues/257), start from [these six cases](typography-probes.md#today). Compare prefix measurements with retaining caret positions from the displayed row. Confirm clicks and selections on a live window, then compare frame time and memory before keeping either approach.

### Inputs for another round

For a second round on text input, use the whole [typography decision record](typography.md#rounds) as `prior_record`. Keep the prior round and its evidence intact. For the separate theme architecture topic use [the original council](README.md#why-this-design) instead. In a fresh application checkout, read these files on the records branch.

| Input | What to provide |
| --- | --- |
| `question` and `context` | One decision, the issue, observed failure, alternatives, product constraints and exact source revision. For the caret, ask how to keep drawing and pointer input in agreement without slowing long pages. |
| `size` | The full review used the high setting, with five proposals per group. Adapt the lenses to a Blood desktop application. |
| `prior_record` and `new_data` | Earlier decisions and a new measurement made since that round. For example, compare the two candidate fixes on the same six Today cases and a long page. An empty log supplies no evidence. |
| `start_round` and `record_path` | Continue the same topic at its next round. Preserve the preceding decisions, rejected alternatives and proof in the updated Markdown record. |

The council used the method above with Codex roles. The local Claude Code workflow includes assumptions from another project. Keep its proposal, checking and critique process. Use Workspace’s own toolchain, paths and examples.

## Recovery check

- The [archived study and notes](https://github.com/hmdfrds/workspace/tree/14d03a25baf8460341d1912aa1519524d4e05def/docs/design/themes) include all 14 pages. The original notes contain the first ten proposals. [Nine study illustrations](https://github.com/hmdfrds/workspace/commit/e01ab87248f680f739eba5537837ea1cf5e0d65d), [twelve theme screenshots](https://github.com/hmdfrds/workspace/commit/50a8a9341dc7a8724b1b3de6661d639728ec8c4d) and [ten typography screenshots](https://github.com/hmdfrds/workspace/commit/dc917f57766b3c898c03fd4e4e4e9e958dd955ce) are versioned separately.
- The [merged selector results](https://github.com/hmdfrds/workspace/issues/244) record 1,083 passing tests, 12 scenes and 25 ordered pairs across the suite. A fresh comparison of page 10 against the files in main at [0aeba30](https://github.com/hmdfrds/workspace/commit/0aeba30be8d1f76040aa52709676672a70d73cf4) matched 48 of 48 color inputs. The original 27 external guide and typography links resolved during the review.
- The issue tree, cited source revisions and screenshots preserve decisions and evidence. A further editor experiment ended without a result and is excluded. No candidate fix is verified. The offscreen trials leave actual display scaling, keyboard hardware, Narrator, real reading preference and long-page performance open.
