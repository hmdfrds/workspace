# Review a screen locally

What must the person get right? Compare one change with the same data, window and starting state.
Use a temporary workspace (name an empty folder in `WORKSPACE_FOLDER`), fictional projects and simulated messages.
Keep opencode disconnected. Check pictures and logs for private paths or text. No upload or plugin needed.

## Label the evidence

For a first impression, open the [screen comparison](https://github.com/hmdfrds/workspace-evidence/blob/decd1e09d4241d1aaf39647e07bcdca6f762eb13/docs/design/themes/review.html) from a local copy of workspace-evidence.
Keep `pictures` beside `themes`. Append `#first-read` to the file address before looking at any examples.
Ask the reviewer for their first choice and confidence before showing the answer. Record their notes before resetting the tab.
For untimed review, open the file without the suffix.

Use Blood 0.0.25 from the repository root with `WORKSPACE_LIVE` unset. Save commands, test names and output.

| Check | How to repeat it |
| --- | --- |
| [Desk](../pkg/desk/desk.blood) | Use the first command below for simulated input and outline text. The [twelve scenes](../app/theme_tests.blood) switch colors directly. [Settings](../app/settings_choice_tests.blood) clicks each visible row, saves and reloads from a temporary folder. Include [interrupted reviews and failed saves](../app/interruption_tests.blood). |
| Windows offscreen | The second command samples [Allow once](../app/native_palette_tests.blood) and checks [caret positions](../app/caret_tests.blood). The first command can include a test that returns early without the native flag. Count the ten printed Allow once measurements from the second command and inspect the caret results. |
| Live window | Record physical input, monitor, Windows settings and outcome. Mark skipped or unseen cases **unchecked**. |

Run in a fresh PowerShell session. The Windows checks use offscreen surfaces at 1× and 2×. Physical input and display scaling need a separate run.

```powershell
$env:WORKSPACE_LIVE = $null
$env:BLOOD_NO_VERDICT_CACHE = '1'
$env:WORKSPACE_NATIVE = $null
blood test app -k "a theme keeps" -k "a theme preserves" -k "a theme that cannot be saved" -k "the contrast check catches" --show-output --engine native --timeout=180
$env:WORKSPACE_NATIVE = '1'
blood test app -k "a theme keeps Allow once" -k "clicking the caret in Today" --show-output --engine native --timeout=180
```

## Repeat on the affected screen

- [ ] Start in Dark, Light, Porcelain, Slate and Shadow Gate in turn. Choose all five from each, including repeats. Record pairs checked out of 25 per scene. Compare words, font, geometry, targets, focus, draft, scroll, undo and motion preference.
- [ ] Use the [Search example](https://github.com/hmdfrds/workspace/blob/decd1e09d4241d1aaf39647e07bcdca6f762eb13/docs/design/themes/replay/247-after.blood). Type **checkout**, press Down and hover **Checkout copy**. With the query focused, Enter should open **Checkout review**. Repeat and click to open **Checkout copy**. Verify file and line. Replace the pressed row before release. Its replacement must stay closed.
- [ ] In **Settings**, simulate a blocked save. Compare active and saved themes. Edit another field externally, restore write access, retry and restart in the same temporary folder. Verify both fields.
- [ ] Show each **Changes** view for five seconds. Ask what changed, what is risky and what ran. Count missed risks and false confidence. Time the trip to the sixth finding and back. Interrupt with a question. Check session, draft, focus and folds.
- [ ] Check Today, Tasks, masked dummy Secrets, a board in chat, Map emphasis and a simulated Agents terminal. Record opencode separately. [It may stay dark on Windows](../app/agents.blood).
- [ ] Check narrow panes, long labels, mixed scripts, grayscale, Windows contrast themes and motion off. On overlapping highlights check final contrast, 4.5 to 1 for text and 3 to 1 for essential marks.
- [ ] Try 100%, 125%, 150% and 200% display scaling. Vary text size separately. Move between monitors and check the first click, caret and selection.
- [ ] Time input to next frame under equal load. Record sample count and timings. Check for idle redraw loops. Separate simulated ticks from live idle time.

## Example finding

[Search](https://github.com/hmdfrds/workspace/blob/decd1e09d4241d1aaf39647e07bcdca6f762eb13/docs/design/themes/interaction-tests.md#press-results) opened a replacement row when a refresh came between press and release.
The person could land on an unrelated page. [Keep the original target](https://github.com/hmdfrds/workspace/pull/278) or cancel the action.
Recheck both a replacement and a refresh that keeps the same result. A static picture cannot show which page opens.

## Keep one note per finding

- Date, issue, revision, screen, variant, fixture, palette pair, size and scale.
- Input → expected action → observed action. Attach before and after pictures or test output.
- First mistake, consequence, smallest fix, recheck and gaps. Compare an independent review.
- Decide **Keep**, **Revise**, **Drop** or **Need evidence**.

[Review guide](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/themes/README.md#our-design-review-guide) ·
[Interaction examples](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/themes/interaction.md) ·
[Live checks #105](https://github.com/hmdfrds/workspace/issues/105)
