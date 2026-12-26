# Workspace themes and interface design

> [Start with the current handoff](handoff.md) · [Merged theme selector](https://github.com/hmdfrds/workspace/pull/255) · [Typography review](typography.md) · [Blood tests and measurements](typography-probes.md)
>
> The original proposal below predates implementation. [#243](https://github.com/hmdfrds/workspace/issues/243) tracks delivery. [#257](https://github.com/hmdfrds/workspace/issues/257) and [#258](https://github.com/hmdfrds/workspace/issues/258) track the two problems reproduced during the typography review.

**Recommendation for 26 December 2026** · Keep the Blood theme provider. Redesign the change review and the way controls show state. Compare a wider layout before replacing the shell.

[Open the illustrated study](Workspace-design.pdf) · Page 1 shows Shadow Gate. Page 3 compares the palettes. Pages 5 and 8 compare layouts. Page 7 isolates a Search problem. Page 13 is our reusable review sheet.

This is a design proposal. The drawings use a fictional project called Orchard. No theme was installed or applied. The measurements below come from source and color calculations. Desktop behavior and reader performance are unverified.

## What the first screen should do

After an AI reply, show **what changed, which projects were touched, what needs a second look and whether the latest edits were tested**. In the example, 18 tests passed at 10:14, then someone disabled the expiry test. A green success label by itself would give the wrong impression.

1. **Keep the summary honest.** Label AI summaries. List the projects and flag concurrent work. A time window can include another agent’s edits. A person reading a pull should see facts without having to ask an AI. [Product goal](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/docs/VISION.md#L5-L20) · [Attribution](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/changes/since.blood#L1-L13) · [Chat evidence](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/chat/said.blood#L210-L265)
2. **Make risk actionable.** Show *Must read* only for a finding. Link the reason to a file and line, then return to the same review. Preserve the path to findings after the first five. Keep the reason available when space is tight. [Current limit and narrow layout](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/changes/must.blood#L5-L50) · [What can flag a disabled test](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/repo/must.blood#L140-L149)
3. **Separate test files from test runs.** Changes counts test files separately. Chat counts all touched files and reports observed commands. The drawing’s two source files plus one test file explain the three files in Chat. Show stale, failed, incomplete and unseen evidence separately. An unseen command proves nothing about whether someone ran it. [Counts](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/repo/files.blood#L5-L14) · [Chat totals](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/app/window.blood#L571-L574) · [Run ordering](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/chat/said.blood#L210-L235)
4. **Make the next action predictable.** In Search, selection and hover currently share a fill. Keep the query focused, add a persistent bar and Enter hint to the chosen row, and leave hover transient. A click still acts on the pointed row. [Current result styling](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/search/results.blood#L81-L98) · [Enter behavior](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/search/search.blood#L128-L142) · [Same fill in navigation](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/app/menu.blood#L44-L51)

## What to keep, what to own

| Keep | Build in Workspace when needed | Defer |
| --- | --- | --- |
| Dark and Light, existing custom files, one window theme, existing page and focus identities | Shared Blood styles for selected, hovered, focused and warning states. Readable overlapping highlights. Settings feedback that distinguishes visible from saved | Theme scripts, downloadable assets, custom fonts, a second rendering engine or a new file format |
| Today, Tasks, Changes, Chat and existing permission routing | Our own review sheet, a small set of fictional examples and checks in the existing Blood test harness | Replacing the whole shell until a comparison shows where it fails |

**Palette proposal.** Keep the shipped names and values. Porcelain is a formal light option with deep teal actions. Slate is the dark counterpart in graphite and sea green. Shadow Gate draws on Solo Leveling with midnight backgrounds, violet selection and ice blue actions. No game labels, ranks or moving effects. The cover motif belongs to the drawing. The existing format can express all three palettes. See page 10 for all 48 proposed values.

**Ownership.** Keep the product, review examples and checks local. Use the guides below for ideas. When a required capability is missing, build it in Blood and give it one clear owner.

## Why this design

<details>
<summary>Seven design questions, standard practice and the first breaking test</summary>

1. **What kind of problem is it?** One set of controls needs several appearances. Use a theme provider with typed values and reusable component states. [Zed](https://zed.dev/docs/themes) separates theme selection and overrides. [VS Code](https://code.visualstudio.com/docs/configure/themes) lets people inspect and select themes. [Obsidian](https://docs.obsidian.md/Reference/CSS%2Bvariables/Foundations/Colors) distinguishes basic colors and their uses. Blood already supplies a [window provider](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/app/window.blood#L155-L163).
2. **What cannot move?** A one-click choice, the same words and actions, file-based additions, a light idle footprint, private tasks and a user-authored daily page. Respect reduced motion. Let visuals carry the custom theme. [Issue 43](https://github.com/hmdfrds/workspace/issues/43) · [Product rules](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/docs/VISION.md#L55-L84)
3. **What merits a rewrite?** Fix duplicated decisions about how to distinguish selected, hovered and focused items. Keep the existing file parser, provider, and message and work cycle. Replacing them would leave the search ambiguity intact.
4. **What could break it immediately?** Start from Dark with only `green` changed to `#55FF99`. In a fictional editor diff, draw a changed word inside a changed line over a raised surface. The basic model gives a minimum of 4.65 to 1. The overlap predicts 4.33. Verify the real background and text before accepting. Reduce the weaker tint and keep the sign and a word marker if necessary. [Editor drawing order](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/editor/differences.blood#L63-L81)
5. **What can disappear?** Have a row request its selected and focused appearance by purpose. Then a new theme never needs a theme-specific condition in a page. Keep layout, typography, input behavior and motion independent of theme names.
6. **Where is hidden state?** File discovery, persistence, preview, focus, permission routing, motion and evidence all have independent lifetimes. Their owners and invalid transitions appear below.
7. **What is enough?** Keep the sixteen fields. Add a shared control style only where pages repeat a decision. Try the clearer review with the current shell first. Defer a schema change until two real needs cannot be expressed with the existing fields.

**Decision and first tests.** Try the layered editor case, hover one search result while another is selected, interrupt Focus with a question, and force an unsuccessful save. A failure should change the shared behavior before another palette is proposed.

</details>

<details>
<summary>Idea council, round 1 · ten proposals and their dispositions</summary>

The full idea-council process was adapted for 24 Codex agents working in parallel. Five looked at established approaches and five proposed alternatives. Other roles covered independent checks, debate, synthesis, critique, visual direction, accessibility, tools and user journeys. The conclusions are based on inspection and calculations. A native trial is still needed.

| Idea | Decision | Reason or test |
| --- | --- | --- |
| E1 · Preview like an editor | Optional | A preview may help unfamiliar names. Keep one-click choice and compare errors with a simple swatch. |
| E2 · Shared hierarchy and clear states | Keep | Search and the menu reuse active fills. Distinguish focus, hover and selection in a single style. |
| E3 · Shared metrics and custom ornament | Split | Retain shared sizes. Compare a static ornament only if color falls short. No file extension yet. |
| E4 · Test final layered colors | Keep | A concrete overlap can pass basic comparisons and still miss the text target. |
| E5 · Adapt to Windows preferences | Split | Keep motion independent now. Verify native contrast support separately. |
| N1 · Reclaim idle chat space | Experiment | The width gain is real. Faster reviews and reliable question handling need a desktop trial. |
| N2 · Resolve layers in a defined order | Keep the order | Existing base and overrides suffice. A general token compiler would add a second authoring system. |
| N3 · In-app diagnostic gallery | Narrow | Reuse the local scene harness with fictional examples first. Add an author tool only for recurring blind spots. |
| N4 · Leave authoring minimal | Choose | All three proposed palettes fit the current contract. A new theme should require only data. |
| N5 · Temporary inspection and rollback | Keep recovery | Inspection never writes. Retry or return to the last verified choice when a save fails. |

The review ruled out a mandatory confirmation step, treating an in-memory choice as proof of a save, hiding permission requests without a notice, and claiming complete readability from flat colors. A further round should start with a real Blood measurement.

</details>

## Blood design

<details>
<summary>Package boundaries and the public theme format</summary>

| Owner | Existing behavior | Proposed responsibility |
| --- | --- | --- |
| [`pkg/settings`](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/settings/themes.blood#L19-L61) | Lists Dark and Light, then sorted files. Uses the filename stem as the name. Flags case-insensitive duplicates. | Keep the registry local. Show a labeled miniature, selected check and errors. Keep row choice distinct from Preview. |
| [`pkg/look`](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/look/theme.blood#L87-L159) | Derives readable ink separately from the original fills. A common black or white text goal must work on the principal surfaces. | Resolve a foreground, effective background and shape for each shared state. Recheck after all tints. Compute stable choices at palette change, outside the draw loop. |
| [Window](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/app/window.blood#L155-L184) | Supplies `look.Theme.Of` and the motion preference. [The host](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/app/main.blood#L108-L123) updates frame brightness and motion. | Keep one live provider. A future preview can use one scoped sample with synthetic data and a different palette. |
| [Area packages](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/docs/STRUCTURE.md#L65-L82) | Draw from state and send messages. Pending work handles disk operations. | No disk reads during input or drawing. No checks for a particular theme name in feature views. Apply the same roles in menus, search, tasks, editors and chat. |

**Current contract.** A workspace file at `Themes/<name>.json` supplies optional `base`, either `dark` by default or `light`, and any subset of sixteen opaque `#RRGGBB` values. Omitted fields inherit. The parser handles a byte order mark and rejects unknown keys and incompatible surfaces. The documented discovery interval is up to 20 seconds. Keep Dark and Light stable because partial themes inherit their values. [Parser](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/look/theme.blood#L175-L230) · [Existing instructions](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/README.md#L70-L79)

**Shared design vocabulary.** Keep the existing 12 and 13 sizes for metadata, 14 for code, 15 for controls, 16 for reading and 20 for section headings. Reserve larger titles for a single page or decision. Use a 4-point spacing rhythm, 8 within groups, 16 between groups and 24 at the edges as a starting proposal. Measure long labels before choosing a row count. [Type scale and controls](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/look/look.blood#L5-L10) · [Measurement](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/look/look.blood#L64-L103)

| Control state | Appearance | What stays true |
| --- | --- | --- |
| Idle or hovered | Surface or a restrained raised fill | Hover does not choose, save or capture focus. |
| Selected | Active surface with an accent bar or labeled check | Persists when another row is hovered. |
| Keyboard focus | Visible outline with clearance from the fill | Can coexist with selection. Keep the marker inside clipping bounds. |
| Warning, removal or addition | Explicit words, sign or icon and a contrasting tint | The meaning survives grayscale and removing a tint. |
| Focus on a filled action | Separated outline with a contrasting gap | Check the cue against both adjacent surfaces. |

**Extension path.** For the first trial, use static colors only. If a visual identity truly needs more, compare one built-in, static corner motif against the plain version on an empty state. It must preserve layout and remain disposable. Decide backward compatibility before adding any field, since old readers reject unfamiliar keys. No external asset loader is justified. The [Design Tokens Resolver](https://www.designtokens.org/tr/2025.10/resolver/) is a reference for ordered resolution if the number of independent preferences grows.

</details>

<details>
<summary>State, failure and recovery rules</summary>

| Owner | Transition and response | Must never happen |
| --- | --- | --- |
| Theme catalog in Settings | Valid → malformed keeps last usable colors for this session if available. Missing → Dark with the chosen name retained. Reappearance → resolve again. On unreadable folder, preserve known colors where possible and report uncertainty. | Silently change the saved name, pick a duplicate or promise an in-memory fallback survives restart. |
| Settings choice | Idle → activated → visible and pending → verified saved or unsaved. Reread current settings and update only the theme field. On failure offer Retry or Use saved when the stored name can be verified. | Call a pending choice saved, write over an unrelated external edit or let an older completion override a newer choice. |
| Settings inspection | Closed → inspect a valid palette → close on Escape or navigation. Return focus to the original row if still present. If the file changes or disappears, invalidate the sample and explain. | Change the live window, selection, settings file, project field or terminal by hovering or inspecting. |
| Window and Chat | Open → hide on explicit request when idle → question waiting → Show chat → original panel. Keep a fixed, keyboard-reachable notice visible. Retain draft, focus history and session identity. | Hide a pending action without an alert, duplicate its controls, steal focus, move a target during input or reply to another session. |
| Search and review | Focus, hover and selected item vary independently. When data updates, preserve a stable target when possible. On removal, make the replacement visible before action. | Use color alone to decide what Enter will do, or carry stale evidence to another project. |
| Window preferences | Read motion independently. If a native contrast bridge is added, apply system colors temporarily and restore the user choice when it ends. | Save an OS override as a custom theme or require animation for a status change. |

The extra feedback, review states and preview are proposals. Currently the [choice changes in memory](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/settings/settings.blood#L185-L187) before [work refreshes and writes the file](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/settings/file.blood#L65-L85). A refresh narrows the race with external edits. It cannot by itself prove atomicity. If the saved value is unknown, say so. Only offer a verified recovery. Keep the [original permission and opencode routes](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/chat/panel.blood#L59-L70) as the sole owners of the reply.

[Windows contrast themes](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes) need their own check. No support is assumed from light mode or reduced motion. The [Agents terminal](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/app/agents.blood#L154-L164) accepts host colors, while opencode may still display its own dark client. On boards preserve authored colors and check the [table header tint](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/boardview/draw.blood#L412-L416) separately from the [stored color names and values](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/boardview/colors.blood#L1-L17).

</details>

## Experiments in order

**First improve the current review.** Compare the unchanged screen with page 1 at the same size and palette. Keep existing navigation and chat. Then compare Focus on page 5, and only then the conversation-led route on page 8. Preserve the project timeline for teammate work outside chat. [Current Changes reference image](../pictures/changes-words-on-a-dot.png)

<details>
<summary>Window sizes, interaction cases and the decision rule</summary>

The [menu](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/app/menu.blood#L4-L10) takes 208 logical points, [chat](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/chat/panel.blood#L1-L7) takes 336 and [each divider](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/app/window.blood#L168-L184) takes one. Focus hides chat and its divider on request. Agents already omits chat.

| Window width | Current middle | Proposed Focus | Eligible for side by side |
| ---: | ---: | ---: | --- |
| 1,280 | 734 | 1,071 | Focus |
| 1,366 | 820 | 1,157 | Focus |
| 1,440 | 894 | 1,231 | Focus |
| 1,920 | 1,374 | 1,711 | Both |

An opened change in the picture view is eligible at 1,000 points in the middle, hence 1,546 total or 1,209 with Focus. Test one point either side. A file or object still gets the full middle area. These are design calculations from [picture.blood](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/changes/picture.blood#L18-L38). No speed gain follows from them.

- **First read.** Show a fresh example for five seconds, hide it, then ask for the change, projects, risk and test freshness. Score each independently. Use clean, failed, unseen and stale runs. Change the examples and alternate order to reduce learning effects.
- **Follow through.** Time opening the correct file and returning. Count wrong turns, missed findings and interruptions. Include six findings, work by several agents, long names and a late permission request. Include a teammate change with no chat.
- **Evidence.** Preserve big solid, small solid, half, hollow and empty branch marks. Empty means unknown. A ring means checked and absent. Focus should reveal branch and evidence like hover. Keep commit proof and line coverage distinct. [Mark rules](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/changes/dots.blood#L7-L28) · [Wording](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/changes/stand.blood#L15-L33)
- **Switch.** For Dark, Light and the three candidates, compare 25 ordered pairs including reselecting the same theme. Check words, bounds, focus, caret, drafts, scrolling, history, action targets and terminal selection. Allow only expected Settings status changes. Include keyboard-only input and 100%, 125%, 150% and 200% display scaling.
- **Coverage.** Extend the [twelve scripted scenes](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/app/theme_tests.blood#L60-L124) to cover Agents, fake masked Secrets, boards inside chat, map highlights, task undo, an active search, all branch marks, clipped text and queued questions. Compare the real window separately from [Desk’s fake shell](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/desk/desk.blood#L5-L21) and [scene checks](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/desk/desk.blood#L39-L51).
- **Durability.** Try a bad file at launch and mid-edit, deletion and restoration, duplicate names, a damaged settings file, rapid choices and external edits. Restart after failure. Compare swatches alone with optional preview for mistaken applications, time and undo attempts.

Keep a change if comprehension or time to the right evidence improves without new misses. Reject lost drafts, hidden warnings, wrong approvals or lasting idle redraws. If the small and large redesigns tie, keep the smaller one. Record observations per trial, including uncertainty. These are proposed tests.

</details>

<details>
<summary>Contrast calculations, assumptions and two counterexamples</summary>

Target at least 4.5 to 1 for ordinary text, and 3 to 1 against adjacent colors for essential non-text indicators. Decorative separators need no such distinction if meaning survives their removal. [WCAG2ICT software guidance](https://www.w3.org/TR/wcag2ict-22/) · [Text](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html) · [Essential controls](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html)

| Candidate | Ink on page | Page on accent | Basic minimum | Tag on hover | Red overlap | Green overlap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Porcelain | 15.46 | 7.77 | 5.00 | 5.31 | 7.19 | 7.37 |
| Slate | 14.96 | 10.55 | 4.94 | 6.02 | 6.69 | 5.97 |
| Shadow Gate | 17.25 | 11.99 | 5.46 | 6.96 | 8.07 | 7.11 |

**Method.** Recreated the [basic comparisons](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/look/theme_tests.blood#L4-L24) numerically for each candidate. The 56 checks include 44 foreground and surface combinations, two text colors on `line`, one tag on active, one button and two foregrounds over each of four side tints. None of the candidate inks needed correction in this model. Values are rounded only for presentation.

For overlap, calculate relative luminance from linearized sRGB. The ratio is `(lighter + 0.05) / (darker + 0.05)`. Follow [Blood’s tint calculation](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/look/theme.blood#L87-L124), which chooses an opacity from the page color and the rounded sRGB mixture. Apply that opacity to the actual underlying luminance in linear light, in draw order. This assumption needs a renderer check.

- **Layered diff.** With Dark and `green #55FF99`, text `#DADADA` on `#232323` starts at 11.24. The 15% line and 30% word tints give effective opacities of about 0.03865 and 0.10934. Separately the ratios are 7.87 and 5.08. Together they yield 4.33. Keep the sign, then weaken or remove the decorative tint until the text and word cue both work.
- **Hovered tag.** With Dark, `active #767676` and white accent, white text is 4.54 on the flat surface and about 4.15 with the modeled 12% accent tint. The [foreground fallback](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/pkg/look/theme.blood#L144-L160) can reach white and still miss the target. Changing the background treatment is necessary then.

The current Dark and Light active fills differ from the sidebar by about 1.17 and 1.18 to 1. This explains the value of a second marker. It does not establish a failure of the entire control. Compare real examples of [overlapping diff colors in VS Code](https://github.com/microsoft/vscode/issues/103207) and [selection precedence in Zed](https://github.com/zed-industries/zed/issues/25014).

</details>

## Our design review guide

Use page 13 with each drawing and again with the native window. Record the screen, variant, decision, input method, window size and scale. List the first mistake, its consequence and the smallest change worth repeating. A screenshot cannot prove keyboard behavior or successful saving.

### What to build ourselves if a tool falls short

| Missing capability | Smallest useful addition | How to know it works |
| --- | --- | --- |
| A consistent control state | A shared row style in Blood’s `pkg/look`, first used in Search and the menu | The chosen row stays identifiable with the pointer elsewhere, even in grayscale. |
| A reliable test for overlapping color | An application test using `pkg/desk` with a fixed background, line tint, word tint and selection. Compare its result with the native window. | A failure identifies the theme, view, exact layers and measured ratio. It reproduces after restart. |
| A theme preview when authoring gets difficult | A single read-only sample using the actual Blood controls and fake content. Reuse it in Settings and the tests. | The sample can show a bad candidate without changing the active theme, saved file or terminal. |
| A review skill that understands this product | Pair the brief and sheet with examples of an interrupted review, a search result and a failed save. Package them locally if repeated use justifies it. | A fresh reviewer can find the three risks, cite evidence and flag untested behavior without uploading a project. |

**Reusable brief for a future Workspace skill**

> Review one Blood screen against the current product vision. Start with the action the person must get right. Compare the baseline and one alternative using fictional data. Identify the most costly misunderstanding. Check long text, interrupted work, failed writes, keyboard focus, motion off and each palette. For every finding show the exact evidence, expected action, consequence, smallest fix and a way to verify it. Label unobserved behavior unknown. Finish with Keep, Revise, Drop or Need evidence.

| Resource | What is worth borrowing |
| --- | --- |
| [Zed UI/UX checklist](https://zed.dev/docs/development/ui-checklist) and [Windows adaptive navigation](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/navigationview) | Start here for keyboard paths, narrow layouts and resizing. Test against Blood’s actual behavior. |
| [Impeccable](https://impeccable.style/docs) and [Anthropic frontend-design](https://github.com/anthropics/skills/blob/main/skills/frontend-design/SKILL.md) | Use critique, audit and hardening prompts. Choose a deliberate visual direction. Skip web-specific implementation instructions. |
| [Linear redesign](https://linear.app/now/how-we-redesigned-the-linear-ui) and [IntelliJ typography](https://plugins.jetbrains.com/docs/intellij/typography.html) | Compare sidebar weight, grouping, alignment and the role of each type size in dense tools. |
| [UI UX Pro Max](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) and [Taste Skill](https://github.com/Leonxlnx/taste-skill) | Optional sources for palettes and art direction. Reject suggestions that make controls, motion or hierarchy depend on a theme. |
| [Mobbin](https://mobbin.com/) and [Figma design context](https://developers.figma.com/docs/figma-mcp-server/tools-and-prompts/) | Optional plugins for public flow references or agreed design files and variables. Keep private work local. No plugin is required or newly installed. |

**Evidence boundary.** Reviewed on 26 December 2026 against [main at dd6e84b](https://github.com/hmdfrds/workspace/tree/dd6e84bf7733117fc01f2c9ec1a654031a5613b6) and the existing records drawing. The [toolchain pin](https://github.com/hmdfrds/workspace/blob/dd6e84bf7733117fc01f2c9ec1a654031a5613b6/workspace.blood#L1-L8) is Blood 0.0.21. Project links require repository access. External references inform the proposals. No native rendering, usability results or performance gains are claimed.
