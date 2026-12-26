# Review a screen locally

What must the person get right? Compare one change with the same data, window and starting state.
Use [a temporary workspace](../README.md#try-the-themes), fictional projects and simulated messages.
Keep opencode disconnected. Check pictures and logs for private paths or text. No upload or plugin needed.

## Label the evidence

Use Blood 0.0.21 from the repository root with `WORKSPACE_LIVE` unset. Save commands, test names and output.

| Check | How to repeat it |
| --- | --- |
| [Desk](../pkg/desk/desk.blood) | `blood test --show-output -k "a theme keeps"` uses synthetic input and outline text. The [scene checks](../app/theme_tests.blood) send theme choices directly. Check actual clicks separately. |
| Windows offscreen | In a fresh PowerShell session set `$env:WORKSPACE_NATIVE = '1'` and `$env:BLOOD_NO_VERDICT_CACHE = '1'` before `blood test --show-output -k "clicking the caret in Today"`. The [caret tests](../app/caret_tests.blood) skip their checks without the native flag. |
| Live window | Record physical input, monitor, Windows settings and outcome. Mark skipped or unseen cases **unchecked**. |

## Repeat on the affected screen

- [ ] Start in Dark, Light, Porcelain, Shadow Gate and Slate in turn. Choose all five from each, including repeats. Record pairs checked out of 25 per scene. Compare words, font, geometry, targets, focus, draft, scroll, undo and motion preference.
- [ ] In **Search**, hover Checkout copy and select Checkout review by keyboard. From the query, Enter should open review. Clicking should open copy. Verify file and line. Replace the pressed row before release. Its replacement must stay closed.
- [ ] In **Settings**, simulate a blocked save. Compare active and saved themes. Edit another field externally, restore write access, retry and restart in the same temporary folder. Verify both fields.
- [ ] Show each **Changes** view for five seconds. Ask what changed, what is risky and what ran. Count missed risks and false confidence. Time the trip to the sixth finding and back. Interrupt with a question. Check session, draft, focus and folds.
- [ ] Check Today, Tasks, masked dummy Secrets, a board in chat, Map emphasis and a simulated Agents terminal. Record opencode separately. [It may stay dark on Windows](../app/agents.blood).
- [ ] Check narrow panes, long labels, mixed scripts, grayscale, Windows contrast themes and motion off. On overlapping highlights check final contrast, 4.5 to 1 for text and 3 to 1 for essential marks.
- [ ] Try 100%, 125%, 150% and 200% display scaling. Vary text size separately. Move between monitors and check the first click, caret and selection.
- [ ] Time input to next frame under equal load. Record sample count and timings. Check for idle redraw loops. Separate simulated ticks from live idle time.

## Keep one note per finding

- Date, issue, revision, screen, variant, fixture, palette pair, size and scale.
- Input → expected action → observed action. Attach before and after pictures or test output.
- First mistake, consequence, smallest fix, recheck and gaps. Compare an independent review.
- Decide **Keep**, **Revise**, **Drop** or **Need evidence**.

[Review guide](https://github.com/hmdfrds/workspace/blob/records/docs/design/themes/README.md#our-design-review-guide) ·
[Interaction examples](https://github.com/hmdfrds/workspace/blob/records/docs/design/themes/interaction.md) ·
[Live checks #105](https://github.com/hmdfrds/workspace/issues/105)
