# Typography and controls in Workspace

[Design study](README.md) · [#245](https://github.com/hmdfrds/workspace/issues/245) · [Measurements and Blood tests](typography-probes.md) · 26 December 2026

**Fix the caret first.** At the current font size a click can put the next letter on the wrong side of a character. In a short window, a waiting item can also push Settings out of sight. Keep the existing sizes and the five palettes while fixing those two problems independently.

This is the first design review after [the theme selector merged](https://github.com/hmdfrds/workspace/pull/255). The pictures use fictional examples in [Workspace at 448d942](https://github.com/hmdfrds/workspace/tree/448d942c7ecff33ffba55185e649cc494a26c744), Blood 0.0.21 on Windows. All changes for this comparison were temporary. The recommended changes are still open.

## What went wrong

### Clicking the caret moves it

**Before the click.** Eight presses of the right arrow put the purple line just after the emoji.

![The caret stands between the emoji and the following space](../pictures/245-caret-after-emoji.png?raw=true)

**After clicking the middle of that line.** The caret has moved to the left of the emoji. The next keystroke would go there.

![The caret now stands between Review and the emoji](../pictures/245-caret-after-click.png?raw=true)

The move happens on pointer down. We reproduced it on both 1× and 2× offscreen surfaces. It also happened after a combining accent and between two groups of Latin letters. The same word with a precomposed accent worked. [All six results and the exact test](typography-probes.md#today).

[Drawing](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/editor/show.blood#L59-L79) measures a piece of text up to the caret. [Picking](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/editor/sheet.blood#L241-L266) adds separate character widths. These can disagree. Keep byte offsets as the saved positions. Compare two ways to get the nearest valid position on the displayed line.

1. Measure whole prefixes at grapheme boundaries on the lines that need them. This matches the current caret calculation but can cost many measurements.
2. Keep positions from layout for each visible line. Use the same positions to draw, click, drag and move vertically. Check whether Blood’s [field offsets](https://github.com/anomalyco/blood/blob/37743b769c9addf5c6ed0357caede6d6e8979992/pkg/ui/field/offsets.blood#L191-L205) handle styled spans and hidden Markdown. Invalidate positions when text, width or the effective font changes.

Neither candidate has passed the test. Require zero jumps at the six caret centers and zero mismatches at distinct, visible positions in the 145-position sample. Check both sides, selection, wrapping, scroll and the first frame. Compare frame time and memory on a long page. Keep [bidirectional text](https://github.com/hmdfrds/workspace/issues/120) in its own test set.

### A waiting item hides Settings

At 1280 × 340, Settings is [visible without a waiting item](../pictures/245-settings-no-wait.png?raw=true). With one waiting item the row begins below the visible area. [At 400 high it returns](../pictures/245-settings-taller.png?raw=true).

![Waiting for you occupies the bottom of the sidebar and Settings is outside the window](../pictures/245-settings-wait.png?raw=true)

Reserve Settings before dividing the remaining height between waiting items and tags. Compare a compact link showing the pending count against scrolling just the middle of the menu. Both must keep the waiting item reachable by keyboard and pointer. [Menu layout](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/app/menu.blood#L4-L31) · [Height results](typography-probes.md#sidebar)

## What belongs in each package

| Owner | Decision | Check |
| --- | --- | --- |
| [`pkg/look`](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/look/look.blood#L5-L25) | Keep shared roles for metadata 12–13, code 14, controls 15, reading 16, headings 20. Start with present exceptions, including 13 for navigation and 15 for card titles. | Use the same effective font for measuring and drawing a role. Keep icon size separate from the clickable area. |
| [Window](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/app/main.blood#L29-L38) and [Settings](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/settings/themes.blood#L19-L61) | Keep Dark, Light, Porcelain, Slate and Shadow Gate as colors. A future font preference belongs to the reader. | Switching palettes preserves bounds, words, selection, focus and drafts. No font downloads or new palette keys. |
| [Editor](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/editor/sheet.blood#L19-L42) | Reflow reading text. Keep inline, fenced and excerpt code explicit. Preserve the caret, selection and scroll anchor through reflow. | Draw and accept input against the same layout. Verify [line numbers](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/editor/excerpts.blood#L119-L131), mixed scripts and narrow tables. |
| [Tasks](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/tasks/board.blood#L129-L155) and [navigation](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/app/menu.blood#L44-L52) | The page owns its width, capacity and action. Respect each card’s height budget. | Clicking a title opens it. Checkbox expansion must not silently take over nearby clicks. |
| [Terminal](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/app/terminal.blood#L121-L128) | Keep the independent 13-unit monospaced grid until a 14-unit comparison earns the space. | Remeasure cells before accepting coordinates. Check cursor, selection, wrapping and available columns. |

**If a font setting earns its place**, first try it in an unused window slot. Publish the new choice only on success. Keep the last working face on failure, or select the local regular or mono default explicitly. Reset restores original metrics. Preserve italic slots 16 and 17. Separate family from emphasis before changing prose faces, because [the current code tests for a non-regular slot](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/editor/sheet.blood#L34-L41). [Failure trial](typography-probes.md#font-fallback)

## How to decide the next changes

The council considered three levels of change. **Keep the current defaults and fix input first.** Compare reading and code sizes independently next. Defer the family menu until the simpler choices show a benefit and fallback is reliable.

| Proposal | Evidence and decision |
| --- | --- |
| E1 · Separate reading and code | Compare 16/14, 17/14 and 16/16. Plain text at 17 added one line to the sample and enlarged inline code to 14.875. Check whether inline code should follow reading text or the code preference. |
| E2 · Base row height on measured type | Try only where clipping is demonstrated. Compare current spacing with 8 within groups, 16 between groups and 24 outside. Test Windows text enlargement separately from display scaling. |
| E3 · Register a few local families | Defer. Replacing a working slot with a missing family changed its measured widths. A separate slot protected the working face. |
| E4 · Share text positions | First priority. [The Windows test](typography-probes.md#editor) exposed 22 mismatches that the fallback measurement missed. |
| E5 · Enlarge checkbox targets | Hold. A 24-wide target around the 16-wide mark changed two of six actions. Test edges and undo before adopting. |
| N1 · Separate cards from flowing prose | Keep. Moving the Tasks pane from [871](../pictures/245-tasks-871.png?raw=true) to [872](../pictures/245-tasks-872.png?raw=true) changes two columns to three. Text width falls from 355.5 to 216. |
| N2 · Check the declared type per role | Add the [small assertion](typography-probes.md#palette-check) to the review suite. A Light-only bold Tasks label passed the old scene check. |
| N3 · Set one taller menu row | Reject 32 plus a 2-unit gap. The revised budget lost three tags at 900 high and failed an existing test. Derive capacity from the final layout. |
| N4 · Compare hierarchy in actual tasks | Try 15 regular versus 15 semibold titles in both wrapping and painting. Alternate order on matched unfamiliar cards. Count wrong choices before timing correct ones. Test reading changes separately. |
| N5 · Measure the final shortened text | Defer a general replacement. The renderer already shows ellipses. The [batch trial](../pictures/245-tasks-trial.png?raw=true) discarded more of some titles. Keep explicit mono fallback. |

**What changed after review.** The early tests suggested changing the shortening function first. Reviewing [real card images and first-frame results](typography-probes.md#cards) showed no visible overflow in the samples. The keyboard and pointer reproduction moved caret placement ahead of truncation. The proposed larger controls would also change behavior, so they stay out of both fixes.

### What still needs a person and a display

Compare reading accuracy and preference on unfamiliar notes, and time correct finds on similar titles. Repeat at 100%, 125%, 150% and 200% display scaling, then vary the Windows text-size setting independently. Check keyboard focus, Narrator, old theme files, save failure and reset. Offscreen surface scale alone cannot settle these questions.

## Rounds

### Round 1 · First measurements, 26 December 2026

The typography council used 18 roles. Ten proposed designs, two challenged claims, two checked them independently, two compared the groups, one synthesized the decision and one reviewed it. The original synthesis was revised after critique. The earlier 24-role review covered the wider interface and theme architecture.

Five proposals studied existing patterns (E1–E5). Five explored alternatives (N1–N5). Separate reviewers checked the claims and tested their scope before comparing the two groups. The [decision table](#how-to-decide-the-next-changes) gives the outcome for each. This topic has its own record, separate from the earlier [theme architecture review](README.md#why-this-design).

| Independent check | Finding | Limit |
| --- | --- | --- |
| Would simple size controls isolate reading from code? | [The size trial](typography-probes.md#editor) confirmed that inline code follows reading size. | No reader comparison. Fenced code is a separate case. |
| Would fixed card dimensions or a taller row guarantee room? | Three title rows and a hint use 78 of 80. [The menu trial](typography-probes.md#sidebar) lost space for tags. | Card arithmetic alone cannot establish glyph fit. |
| Would existing geometry tests catch a wrong label weight? | [A deliberate change in Light](typography-probes.md#palette-check) passed the old check and failed the proposed assertion. | This tests declared style. Native glyph fallback needs a separate check. |
| Would a larger checkbox keep the same action? | [Two of six sampled clicks](typography-probes.md#checkbox) changed from opening the task to ticking it. | The trial cannot establish which action a person intended. |
| Would the caret stay where it was painted? | [Three of six targeted Windows cases](typography-probes.md#today) moved on Down after key input. | The underlying defect and the cost of either correction need a controlled comparison. |

**First test for a proposed fix.** Turn the printed [Today transitions](typography-probes.md#today) into assertions. Run the unchanged control first. Check fresh and repeated draws, both sides of a grapheme, dragging across a wrap, and returning to the same spot after resizing and changing palettes. Test a real keyboard and mouse separately. Include the cost of measuring the longest visible line.

**Open preference.** Once the input checks hold, compare matched notes at reading sizes 16 and 17, then code sizes 14 and 16. Record errors, visible rows and which view the reader prefers. No choice of font family is needed to begin the caret work.

## References checked on 26 December 2026

[Obsidian](https://obsidian.md/help/settings) separates interface, text and monospace fonts. [Zed](https://zed.dev/docs/reference/all-settings) scopes settings to different reading and editing surfaces. [VS Code](https://code.visualstudio.com/docs/terminal/appearance#_text-style) gives terminals their own text controls. These are useful comparisons for a local preference.

[Windows typography](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography) pairs size with weight and line height. [Windows spacing](https://learn.microsoft.com/en-us/windows/apps/design/style/spacing) and [text scaling](https://learn.microsoft.com/en-us/windows/apps/develop/input/text-scaling) inform the test plan. [DirectWrite fallback](https://learn.microsoft.com/en-us/windows/win32/api/dwrite_2/nf-dwrite_2-idwritefontfallback-mapcharacters) can vary by text range. Registering a family cannot establish coverage of every character.

<details>
<summary>Further sources considered and the limits of each comparison</summary>

- [Reading and display size](https://pubmed.ncbi.nlm.nih.gov/33168745/) and [Chinese and English reading](https://pubmed.ncbi.nlm.nih.gov/30793523/) support testing line capacity and mixed scripts. The latter used rapid serial presentation. Neither study picks a default for this editor.
- [Obsidian typography](https://raw.githubusercontent.com/obsidianmd/obsidian-developer-docs/main/en/Reference/CSS%20variables/Foundations/Typography.md) and [spacing](https://raw.githubusercontent.com/obsidianmd/obsidian-developer-docs/main/en/Reference/CSS%20variables/Foundations/Spacing.md) explain the starting values. [Windows layout](https://learn.microsoft.com/en-us/windows/apps/design/layout/screen-sizes-and-breakpoints-for-responsive-design), [compact controls](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/compact-sizing), [icons](https://learn.microsoft.com/en-us/windows/apps/design/iconography) and [target guidance](https://learn.microsoft.com/en-us/windows/apps/develop/input/guidelines-for-targeting) help compare density with click safety. The Workspace measurements decide what fits.
- [Windows Terminal fallback](https://learn.microsoft.com/en-us/windows/terminal/customize-settings/profile-appearance#font-face) supplies a precedent for a known mono fallback. [A VS Code cursor report](https://github.com/microsoft/vscode/issues/128131) illustrates why the terminal needs independent verification. Its cause cannot be assumed here.
- [Playwright comparisons](https://playwright.dev/docs/test-snapshots) and [LLVM FileCheck](https://llvm.org/docs/CommandGuide/FileCheck.html) informed the choice to pair images with checks of specific values. The tests here run in Blood.

</details>
