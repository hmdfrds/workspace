# Reproducing the typography review

[Decisions for #245](typography.md) · [Workspace 448d942](https://github.com/hmdfrds/workspace/tree/448d942c7ecff33ffba55185e649cc494a26c744) · [Blood 0.0.21](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/workspace.blood#L1-L8) · 26 December 2026

The measurements below use fictional notes and a disposable copy of the merged source. The native tests opened offscreen Windows surfaces with the [WARP software adapter](https://github.com/anomalyco/blood/blob/37743b769c9addf5c6ed0357caede6d6e8979992/pkg/ui/win/d3d12_win.c#L307-L369). The other tests use [Desk](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/desk/desk.blood#L1-L18) or a new View without a window. All sizes are logical units. A 2× backing surface does not reproduce changing the Windows desktop scale.

**Reading a pass.** These tests assert setup and print measurements. A passing probe can reproduce a bug. Compare the printed positions, widths and actions as well as the exit status. The [Blood snippets](#blood-snippets) preserve the measured cases. File paths for screenshots are relative here.

## Today

Click at the start of a line, then press Right the stated number of times. Check the byte offset and force a redraw. Confirm the caret rectangle has stayed in place. Send Down at its center, redraw, then Up and redraw. The same results appeared at 1× and 2× in `blood test --show-output -k "245 Windows arrow"`.

| Sample | Right presses | Before | Down | Up | Caret center x before → after |
| --- | ---: | ---: | ---: | ---: | ---: |
| English sentence | 13 | 13 | 13 | 13 | 364.47 → 364.47 |
| Review 👩🏽‍💻 | 8 | 22 | **7** | 7 | 351.28 → 329.32 |
| Review 東京 | 9 | 13 | 13 | 13 | 361.32 → 361.32 |
| Review cafe + U+0301 | 11 | 13 | **10** | 10 | 358.22 → 349.85 |
| First space in repeated AVAV, just after the space | 5 | 5 | **4** | 4 | 317.77 → 313.39 |
| Review café with U+00E9 | 11 | 12 | 12 | 12 | 358.22 → 358.22 |

The last two accented examples have the same initial x. Their strings have different UTF-8 lengths. Coordinates here truncate after two decimal places. The test uses the exact center. Compare the [emoji before](../pictures/245-caret-after-emoji.png?raw=true) and [after](../pictures/245-caret-after-click.png?raw=true), then the [accent before](../pictures/245-caret-after-accent.png?raw=true) and [after](../pictures/245-caret-accent-click.png?raw=true). Directly setting the position first produced the same six transitions.

For a regression test, require `down == off && d.s.today.page.page.caret == off` after logging the case. Test either side of the center and selection next. The visible bar is [the child named r](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/look/look.blood#L111-L115). Its parent spans the row. The path goes from [Today input](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/today/scroll.blood#L184-L213) to [editor pointer handling](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/editor/editor.blood#L276-L319).

## Editor

At width 320, visit every visible grapheme start in each piece. Feed [drawn_x into place](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/editor/sheet.blood#L241-L266) and compare the returned byte with the input. The first and repeated Windows draws agreed at both backing scales.

| Fixture | Windows mismatches / tested |
| --- | ---: |
| Mixed prose, accent, Japanese, emoji, inline and fenced code | 22 / 145 |
| Repeated AVAV and To | 26 / 38 |
| English control | 0 / 43 |
| Emoji sentence | 20 / 28 |
| Japanese sentence | 0 / 29 |
| Combining accent sentence | 20 / 31 |

These selected examples cannot estimate the frequency of mistakes in ordinary writing. They test agreement between two functions. The separate Today test checks actual pointer routing.

In a View without a window, the first sample gave **0 / 145** for all three size choices. The trial changed only [the Plain or Code branch](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/editor/sheet.blood#L19-L41) at a time. Inline code uses a factor of 0.875. Capture native rendering and check excerpts before inferring legibility or making size preferences public.

| Choice | Reading | Inline | Fenced | Rows |
| --- | ---: | ---: | ---: | ---: |
| Current | 16 | 14 | 14 | 7 |
| Plain at 17 | 17 | 14.875 | 14 | 8 |
| Code at 16 | 16 | 14 | 16 | 7 |

## Sidebar

The Windows test sets 30 tags and adds one synthetic waiting item. The [empty](../pictures/245-settings-no-wait.png?raw=true) and [waiting](../pictures/245-settings-wait.png?raw=true) pictures differ only in pending content. At 340 the Settings center falls outside the window. The [400-high comparison](../pictures/245-settings-taller.png?raw=true) shows the item and Settings together.

| Window height | Waiting | Settings top and bottom, whole units | Center y |
| ---: | --- | --- | ---: |
| 340 | No | 302–332 | 317.35 |
| 340 | Yes | 340–369 | 354.97 |
| 400 | Yes | 362–392 | 377.35 |
| 900 | Yes | 871–900 | 886.29 |

The Desk test also lost the Settings center at 340. At 400, 480, 540, 600, 720 and 900 clicking its center opened Settings. The 900-high case showed 15 tags. A 32-high row with a 2-unit gap and [ENTRY](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/app/menu.blood#L5-L31) revised from 31 to 34 left 12. The [existing tag test](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/app/window_tests.blood#L335-L362) failed. Keeping ENTRY at 31 with the taller row put the bottom of Settings at 500 in a 480-high Desk with 24 tags and no waiting item.

## Palette check

At each of three destinations, inspect Search, Today and Tasks as each of the five choices becomes active. Require the label’s regular face and size 13, a 16-square icon and gap 8. This checks declared values in the same state across palettes. It cannot identify a substituted typeface.

The unchanged roles and the existing [twelve-scene test](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/app/theme_tests.blood#L101-L147) both passed. As a negative control, change only the [entry label face](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/app/menu.blood#L44-L51) in a disposable copy to the following expression.

```blood
if key == "tasks" && look.Theme.palette().ink.side == look.LIGHT.side { ui.FACE_BOLD } else { ui.FACE_REGULAR }
```

`blood test --show-output -k "245 probe active" -k "in place and readable"` ran two tests. The old one passed. The new one failed with `"Light tasks: 3" != "Light tasks: 0"`. The condition is a deliberate fault and belongs only in the experiment.

## Font fallback

[Windows defaults](https://github.com/anomalyco/blood/blob/37743b769c9addf5c6ed0357caede6d6e8979992/pkg/ui/win/text_win.c#L602-L613) use Segoe UI or Arial for regular text and Cascadia Mono or Consolas for mono. The test registered Consolas in slot 18, tried an unavailable family in 19, then tried it in 18. Both attempts returned false. Widths at size 16 matched on both backing scales.

| Sample | Regular | Mono | Slot 18 | After failing in 19 | After failing in 18 |
| --- | ---: | ---: | ---: | ---: | ---: |
| iiiiiiii | 31.00 | 75.00 | 70.37 | 70.37 | 31.00 |
| MMMMMMMM | 114.93 | 75.00 | 70.37 | 70.37 | 114.93 |
| W019mix. | 69.28 | 75.00 | 70.37 | 70.37 | 69.28 |
| `==  AV  =` | 69.53 | 84.37 | 79.17 | 79.17 | 69.53 |

The last column matches regular widths in every case. These widths alone do not identify the family. [Failed resolution can clear a slot](https://github.com/anomalyco/blood/blob/37743b769c9addf5c6ed0357caede6d6e8979992/pkg/ui/win/text_win.c#L717-L737) and [an empty slot can use slot zero](https://github.com/anomalyco/blood/blob/37743b769c9addf5c6ed0357caede6d6e8979992/pkg/ui/win/text_win.c#L1355-L1359). The application currently registers [italics](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/app/main.blood#L32-L37). The family picker was a proposal.

## Cards

[The grid](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/tasks/board.blood#L5-L45) changes from two to three columns at pane width 872. [A card](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/tasks/board.blood#L129-L154) reserves 80 vertically for title and hint. Three 20-high title rows and one 18-high hint take 78. A 264-wide card leaves 216 after padding, mark and gap. At pane width 894 the text budget becomes 223⅓. Narrower single-column panes can have less than 216.

The five strings in `window245_rows` include three long unbroken titles and two short controls. For each width, a new scene calls [in_rows](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/look/look.blood#L35-L52), measures the first returned row with Window.measure_text and repeats on the same scene twice. Each Windows result below counts 15 cases at each backing scale. Both scales agreed.

The windowless test calls `cut_short` directly on each full string and prints whole units. The first column counts displayed values above the displayed budget. Fractional overruns cannot be ruled out from that log. The Windows columns count full-precision comparisons of the first row returned by `in_rows`, which can also split at spaces. Compare methods within a column. Differences across the two tests cannot be attributed solely to fonts.

| Method | No window, printed widths | Windows first frame | Second | Third |
| --- | ---: | ---: | ---: | ---: |
| Current estimate | 5 over | 9 over | 9 over | 9 over |
| Remeasure then binary search | 0 over | 1 over | 0 over | 0 over |
| Batch shorter prefixes | 0 over | 0 over | 0 over | 0 over |

At 216, the current Windows widths were 354.52, 407.26, 221.16, 57.23 and 194.41. The single binary miss was 362.26 against 355.5. Blood [limits measurement passes](https://github.com/anomalyco/blood/blob/37743b769c9addf5c6ed0357caede6d6e8979992/pkg/ui/text/measure_cache.blood#L5-L22). The first and subsequent draws need separate checks.

The [two-column](../pictures/245-tasks-871.png?raw=true) and [three-column](../pictures/245-tasks-872.png?raw=true) boards already show ellipses without visible overflow in these cases. The [batch trial](../pictures/245-tasks-trial.png?raw=true) reduced the first sample to 165.11 of 216. A smaller measured width alone would be a poor reason to ship it.

### Checkbox

At y 20 relative to the card, send Down and Up on a fresh task for each x. In all cases the label began at x 36 and exactly one action fired. The larger trial wrapped the mark in a 24-square target, taking four units each from the left inset and gap.

| x | 9 | 13 | 26 | 30 | 34 | 38 |
| --- | --- | --- | --- | --- | --- | --- |
| Current | Open | Tick | Tick | Open | Open | Open |
| Larger | Tick | Tick | Tick | Tick | Open | Open |

## Blood snippets

Use the file locations below. An early editor probe in `pkg/editor` was refused because that package lacks the test output capability. Moving the probe to `app` let it call the public editor API without adding permissions. The corrected control ran 11 of 11 tests.

These are disposable measurement tests for [the pinned app](https://github.com/hmdfrds/workspace/tree/448d942c7ecff33ffba55185e649cc494a26c744). Put each snippet at its indicated path in a fresh copy. Use a writable working directory for PNGs. Keep the UTF-8 text unchanged, especially the two encodings of the accent. The Windows family trial expects Consolas to be installed.

```powershell
blood pkg fetch
$env:BLOOD_NO_VERDICT_CACHE = '1'
$env:BLOOD_UI_FORCE_WARP = '1'
$env:BLOOD_UI_PREFER_WARP = '1'
blood test --show-output -k "245 Windows arrow"
blood test --show-output -k "245 Windows editor" -k "245 probe editor"
blood test --show-output -k "245 Windows waiting" -k "245 probe sidebar" -k "the tags get the room"
blood test --show-output -k "245 probe navigation identity" -k "245 probe active" -k "in place and readable"
blood test --show-output -k "245 Windows cut" -k "245 Windows task" -k "245 probe card bounds" -k "245 probe real board" -k "245 probe checkbox"
```

Run the unchanged copy first. For the 872 board picture change the capture size from 1417 × 595 to 1418 × 522 and the card lookup width from 871 to 872. The original 872 capture used 1×. Keep each experimental change in a separate copy.

<details>
<summary>app/arrow245_tests.blood</summary>

```blood
namespace workspace

test "245 Windows arrow then click" {
    provide { ui.WindowHost, std.sys.SystemStdio } {
        let rows = [
            ("We will review the task and edit the title.", 13u64)
            ("Review 👩🏽‍💻 in the next sprint.", 22u64)
            ("Review 東京 in the next sprint.", 13u64)
            ("Review café in the next sprint.", 13u64)
            ("AVAV AVAV AVAV To To To AVAV AVAV AVAV", 5u64)
            ("Review café in the next sprint.", 12u64)
        ]
        for scale in [ui.BackingScale.Scale1x, ui.BackingScale.Retina2x] {
            let sh = ui.Window.open(1320.0, 430.0, "Today", ui.tokens.Theme.Dark, ui.SurfaceMode.Headless { scale })
            defer sh.close()
            assert sh.is_open()
            let factor = if scale == ui.BackingScale.Scale1x { 1u64 } else { 2u64 }
            for i in 0..rows.len() {
                let d = window(rows[i].0)
                let off = rows[i].1

                let sc = ui.Scene.new<Msg>(1320.0, 430.0)
                let row = d.s.today.page_id().child("in").child(std.time.format_date(d.s.today.now)).child("page").child("in").child("row").index(0)
                let key = row.child("caret").child("r")
                let _ = sc.step_host_with_deferred(d.s, mut sh, draw)
                let .Some(p) = sc.rect_of(row.child("text").child("p").index(0)) else { assert false; return }
                sc.input(mut d.s, .Down { x: p.x+1.0, y: p.y+p.h/2.0 })
                let _ = sc.step_host_with_deferred(d.s, mut sh, draw)
                sc.input(mut d.s, .Up { x: p.x+1.0, y: p.y+p.h/2.0 })
                let _ = sc.step_host_with_deferred(d.s, mut sh, draw)
                assert d.s.today.page.page.caret == 0
                let presses = 0u64
                while d.s.today.page.page.caret < off && presses < 25 {
                    sc.input(mut d.s, .Key { key: .Right, mods: ui.Mods {} })
                    let _ = sc.step_host_with_deferred(d.s, mut sh, draw)
                    presses += 1
                }
                let .Some(start) = sc.rect_of(key) else { assert false; return }
                assert d.s.today.page.page.caret == off
                sc.invalidate()
                let k = sc.step_host_with(d.s, mut sh, draw)
                let _ = sh.present(mut sc, k, sc.wants_frame())
                let .Some(r) = sc.rect_of(key) else { assert false; return }
                assert start == r
                let x = r.x + r.w / 2.0
                let y = r.y + r.h / 2.0
                assert d.s.today.page.page.caret == off && r.w == 2.0 && y > 0.0 && y < 430.0
                if i == 1 || i == 3 { assert sh.screenshot("arrows-${i}-${factor}-a.png") }
                sc.input(mut d.s, .Down { x, y })
                let down = d.s.today.page.page.caret
                let next = sc.step_host_with(d.s, mut sh, draw)
                let _ = sh.present(mut sc, next, sc.wants_frame())
                sc.input(mut d.s, .Up { x, y })
                let end = sc.step_host_with(d.s, mut sh, draw)
                let _ = sh.present(mut sc, end, sc.wants_frame())
                let .Some(r2) = sc.rect_of(key) else { assert false; return }
                if i == 1 || i == 3 { assert sh.screenshot("arrows-${i}-${factor}-b.png") }
                std.sys.Stdio.eprintln("245 arrows keys=${presses} scale=${factor} sample=${i} before=${off} down=${down} after=${d.s.today.page.page.caret} x100=${(x*100.0).to_u64()} new100=${((r2.x+r2.w/2.0)*100.0).to_u64()}")
            }
        }
    }
}
```

</details>

<details>
<summary>app/roles245_tests.blood</summary>

```blood
namespace workspace

test "245 probe active navigation roles" {
    let s = settings.State { folder: "examples" }
    provide { std.sys.SystemFs } { s.refresh() }
    assert s.themes.len() == 5
    let d = full()
    d.s.settings.themes = s.themes.clone()
    for place in [Place.Today, Place.Tasks, Place.Search] {
        d.send(.Go(place))
        assert d.s.place == place
        for c in s.themes {
            d.send(.Settings(.Theme { name: c.name.clone() }))
            assert d.s.settings.theme == c.name && d.s.settings.colors() == c.colors && d.s.place == place
            for key in ["search", "today", "tasks"] {
                let id = root_id().child("places").child(key)
                let .Some(n) = d.scene.slab.shown.find(id.child("t")) else { assert false; return }
                let f = d.scene.slab.v.decl.font[n]
                let i = d.at(id.child("i"))
                let t = d.at(id.child("t"))
                let label = "${c.name} ${key}"
                std.test.assert_eq_str(label, "${f.face}", "${ui.FACE_REGULAR}")
                assert f.size_pt == 13.0 && i.w == 16.0 && i.h == 16.0 && t.x == i.x + i.w + 8.0
            }
        }
    }
}

test "245 Windows waiting and Settings" {
    provide { ui.WindowHost, std.sys.SystemStdio } {
        let text = std.text.join(["#tag${n}" for n in 10..40], " ")
        for height in [340.0f32, 400.0, 900.0] {
            let sh = ui.Window.open(1280.0, height, "Menu", ui.tokens.Theme.Dark, ui.SurfaceMode.Headless { scale: .Scale1x })
            defer sh.close()
            assert sh.is_open()
            let d = window("", [tasks.Task.of("1.md", "# One\n${text}")])
            for waiting in [false, true] {
                if waiting { d.s.sent.lines.push(sent.Line { number: 1, day: "2024-10-04", words: "check the first book", word: .Here }); d.send(.Sent(.Over(false))) }
                let sc = ui.Scene.new<Msg>(1280.0,height)
                let k = sc.step_host_with(d.s, mut sh, draw)
                let _ = sh.present(mut sc, k, sc.wants_frame())
                let .Some(r) = sc.rect_of(root_id().child("places").child("settings")) else { assert false; return }
                let x = r.x + r.w/2.0
                let y = r.y + r.h/2.0
                let name = if waiting { "wait" } else { "empty" }
                if height < 450.0 { assert sh.screenshot("menu-${name}-${height.to_u64()}.png") }
                std.sys.Stdio.eprintln("245 settings ${name} height=${height.to_u64()} y=${r.y.to_u64()} bottom=${(r.y+r.h).to_u64()} center100=${(y*100.0).to_u64()}")
            }
        }
    }
}
```

</details>

<details>
<summary>app/live245_tests.blood</summary>

```blood
namespace workspace

priv fn windows245_editor(text: str, mut v: ui.View<Msg>) {
    let sheet = editor.Sheet.of(mut v, text, 320.0, false)
    let checked = 0u64
    let misses = 0u64
    let first = ""
    for ix in 0..sheet.rows.len() {
        for p in sheet.pieces(ix) {
            let off = p.from
            while off < p.to {
                let x = sheet.drawn_x(mut v, text, ix, off)
                let got = sheet.place(text, ix, x)
                checked += 1
                if got != off {
                    if misses < 4 { first = "${first} r${ix}:${off}>${got}" }
                    misses += 1
                }
                off = std.text.next_grapheme(text, off)
            }
        }
    }
    v.label("rows=${sheet.rows.len()} offsets=${checked} miss=${misses}${first}")
}

test "245 Windows editor positions" {
    provide { ui.WindowHost, std.sys.SystemStdio } {
        let rows = [
            "AVAV To me café 東京 👩🏽‍💻 repeated letters and more wording to wrap.\nReading `AVAV` and `let i = 1024` beside an ordinary word.\n```\nlet cursor = index + 1\n```"
            "AVAV AVAV AVAV To To To AVAV AVAV AVAV"
            "We will review the task and edit the title."
            "Review 👩🏽‍💻 in the next sprint."
            "Review 東京 in the next sprint."
            "Review café in the next sprint."
        ]
        for scale in [ui.BackingScale.Scale1x, ui.BackingScale.Retina2x] {
            let sh = ui.Window.open(500.0, 280.0, "Editor", ui.tokens.Theme.Dark, ui.SurfaceMode.Headless { scale })
            defer sh.close()
            assert sh.is_open()
            let factor = if scale == ui.BackingScale.Scale1x { 1u64 } else { 2u64 }
            for i in 0..rows.len() {
                let sc = ui.Scene.new<Msg>(500.0, 280.0)
                for frame in 0..2u64 {
                    if frame > 0 { sc.invalidate() }
                    let _ = sc.step_host_with_deferred(rows[i], mut sh, windows245_editor)
                    let result = std.text.from_utf8_lossy(sc.slab.v.decl.bytes)
                    assert result.contains("offsets=")
                    std.sys.Stdio.eprintln("245 editor scale=${factor} sample=${i} frame=${frame} ${result}")
                }
            }
        }
    }
}
```

</details>

<details>
<summary>app/host245_tests.blood</summary>

```blood
namespace workspace

priv fn window245_rows(room: f32, mut v: ui.View<Msg>) {
    let f = ui.Font.sized(look.MEDIUM, ui.FACE_REGULAR)
    let wide = std.text.join(["W" for _ in 0..24], "")
    let mixed = "${wide}é👩🏽‍💻東京${std.text.join(["i" for _ in 0..96], "")}"
    let tail = std.text.join(["東京" for _ in 0..72], "")
    let rows = [mixed, "${wide}${tail}", "${wide}Alice", "夜の会議", "Review the reservation queue"]
    v.col("rows", ui.Box { w: .Fixed(room) }) { mut v =>
        for i in 0..rows.len() {
            let label = look.in_rows(mut v, rows[i], room, 3, f)
            v.text("line${i}", label[0], v.style(ui.Style { font: f }))
        }
    }
}

test "245 Windows cut and fallback" {
    provide { ui.WindowHost, std.sys.SystemStdio } {
        for scale in [ui.BackingScale.Scale1x, ui.BackingScale.Retina2x] {
            let sh = ui.Window.open(400.0, 280.0, "Type test", ui.tokens.Theme.Dark, ui.SurfaceMode.Headless { scale })
            defer sh.close()
            assert sh.is_open()
            let factor = if scale == ui.BackingScale.Scale1x { 1u64 } else { 2u64 }
            let m = sh.measure_text("MMMM", 15.0, ui.FACE_REGULAR, "")
            let tiny = sh.measure_text("iiii", 15.0, ui.FACE_REGULAR, "")
            assert m > tiny && tiny > 0.0
            for room in [355.5f32, 216.0, 670.0/3.0] {
                let sc = ui.Scene.new<Msg>(400.0, 280.0)
                for frame in 0..3u64 {
                    if frame != 0 { sc.invalidate() }
                    let _ = sc.step_host_with_deferred(room, mut sh, window245_rows)
                    let decl = sc.slab.v.decl
                    let widths: Vec<u64> = []
                    let miss = 0u64
                    for i in 0..5u64 {
                        let .Some(n) = sc.slab.shown.find(ui.key("rows").child("line${i}")) else { assert false; return }
                        let at = decl.text_at[n].to_u64()
                        let shown = std.text.from_utf8_lossy(decl.bytes[at..at + decl.text_len[n].to_u64()])
                        let actual = sh.measure_text(shown, 15.0, ui.FACE_REGULAR, "")
                        if actual > room { miss += 1 }
                        assert actual > 0.0
                        widths.push((actual * 100.0).to_u64())
                    }
                    std.sys.Stdio.eprintln("245 host scale=${factor} room100=${(room*100.0).to_u64()} frame=${frame} w100=${widths[0]},${widths[1]},${widths[2]},${widths[3]},${widths[4]} over=${miss}")
                }
            }
            for sample in ["iiiiiiii", "MMMMMMMM", "W019mix.", "==  AV  ="] {
                let regular = sh.measure_text(sample, 16.0, ui.FACE_REGULAR, "")
                let mono = sh.measure_text(sample, 16.0, ui.FACE_MONO, "")
                assert sh.font(18, "Consolas", ui.FACE_REGULAR)
                let before = sh.measure_text(sample, 16.0, 18, "")
                assert !sh.font(19, "Missing Family Type 245", ui.FACE_REGULAR)
                let safe = sh.measure_text(sample, 16.0, 18, "")
                assert !sh.font(18, "Missing Family Type 245", ui.FACE_REGULAR)
                let bad = sh.measure_text(sample, 16.0, 18, "")
                std.sys.Stdio.eprintln("245 font sample=${sample} scale=${factor} hundredths regular=${(100.0*regular).to_u64()} mono=${(100.0*mono).to_u64()} prior=${(100.0*before).to_u64()} safe=${(100.0*safe).to_u64()} reused=${(100.0*bad).to_u64()}")
                assert safe == before && regular == bad && regular != before
            }
        }
    }
}
```

</details>

<details>
<summary>app/cards245_tests.blood</summary>

```blood
namespace workspace

test "245 Windows task cards" {
    provide { ui.WindowHost, std.sys.SystemStdio } {
        for factor in [1u64, 2u64] {
            let w = 1417.0f32
            let h = 595.0f32
            let wide = std.text.join(["W" for _ in 0..24], "")
            let d = window("", [
                tasks.Task.of("20241004-105000.md", "# Review the reservation queue\nOpen the last file")
                tasks.Task.of("20241004-104000.md", "# WWW.OrchardWarehouseManagementService/stock/revision/initialization\nVerify the service name")
                tasks.Task.of("20241004-103000.md", "# 夜の会議\nSend the summary")
                tasks.Task.of("20241004-102000.md", "# ${wide}é👩🏽‍💻東京${std.text.join(["i" for _ in 0..96], "")}\nA mixed script example")
                tasks.Task.of("20241004-101000.md", "# ${wide}${std.text.join(["東京" for _ in 0..72], "")}\nA longer ending")
                tasks.Task.of("20241004-100000.md", "# ${wide}Alice\nA shorter ending")
            ])
            d.send(.Go(.Tasks))
            d.give(.Resize { width: w, height: h })
            let sh = ui.Window.open(w, h, "Cards", ui.tokens.Theme.Dark, ui.SurfaceMode.Headless { scale: if factor == 1 { ui.BackingScale.Scale1x } else { ui.BackingScale.Retina2x } })
            defer sh.close()
            assert sh.is_open()
            let sc = ui.Scene.new<Msg>(w,h)
            for frame in 0..2u64 {
                if frame > 0 { sc.invalidate() }
                let kind = sc.step_host_with(d.s, mut sh, draw)
                let _ = sh.present(mut sc, kind, sc.wants_frame())
                let c = d.s.tasks.card_id(d.s.tasks.cards[0].key, 871.0)
                let .Some(r) = sc.rect_of(c.child("in").child("words")) else { assert false; return }
                std.sys.Stdio.eprintln("245 cards w=${r.w.to_u64()} frame=${frame}")
                assert sh.screenshot("wide-${factor}-${frame}.png")
            }
        }
    }
}
```

</details>

<details>
<summary>app/editor245_tests.blood</summary>

```blood
namespace workspace

test "245 probe editor positions" {
    provide { std.sys.SystemStdio } {
        let v = ui.View.new<Msg>(128, 1440.0, 900.0)
        let text = "AVAV To me café 東京 👩🏽‍💻 repeated letters and more wording to wrap.\nReading `AVAV` and `let i = 1024` beside an ordinary word.\n```\nlet cursor = index + 1\n```"
        let sheet = editor.Sheet.of(mut v, text, 320.0, false)
        let checked = 0u64
        let misses = 0u64
        for ix in 0..sheet.rows.len() {
            let r = sheet.rows[ix]
            for p in sheet.pieces(ix) {
                let off = p.from
                while off < p.to {
                    let x = sheet.drawn_x(mut v, text, ix, off)
                    let got = sheet.place(text, ix, x)
                    checked += 1
                    if got != off { misses += 1 }
                    off = std.text.next_grapheme(text, off)
                }
            }
        }
        std.sys.Stdio.eprintln("245 sheet prose-x8=${(8.0*sheet.rulers[15].font.size_pt).to_u64()} inline-x8=${(8.0*sheet.rulers[19].font.size_pt).to_u64()} fenced-x8=${(8.0*sheet.rulers[20].font.size_pt).to_u64()} rows=${sheet.rows.len()} offsets=${checked} miss=${misses}")
        assert checked > 70
    }
}
```

</details>

<details>
<summary>app/type245_tests.blood</summary>

```blood
namespace workspace

test "245 probe navigation identity" {
    provide { std.sys.SystemStdio } {
        let d = full()
        let menu = root_id().child("places")
        let target = menu.child("tasks")
        for name in ["Dark", "Light"] {
            d.send(.Settings(.Theme { name: name.clone() }))
            let .Some(t) = d.scene.slab.shown.find(target.child("t")) else { assert false; return }
            let fac = d.scene.slab.v.decl.font[t]
            let icon = d.at(target.child("i"))
            let label = d.at(target.child("t"))
            let row = d.at(target)
            std.sys.Stdio.eprintln("245 nav ${name} face=${fac.face} font=${fac.size_pt.to_u64()} icon=${icon.w.to_u64()} gap=${(label.x-icon.x-icon.w).to_u64()} row=${row.h.to_u64()}")
            assert icon.w == 16.0 && icon.h == 16.0 && label.x == icon.x + icon.w + 8.0
            assert fac.face == ui.FACE_REGULAR
        }
    }
}

test "245 probe sidebar fit" {
    provide { std.sys.SystemStdio } {
        let d = full()
        d.s.tasks.tags = ["tag ${n}" for n in 0..24u64]
        for height in [340.0f32, 400.0, 480.0, 540.0, 600.0, 720.0, 900.0] {
            d.give(.Resize { width: 1280.0, height })
            let r = d.at(root_id().child("places").child("settings"))
            let inside = if r.h > 0.0 && r.y >= 0.0 && r.y + r.h <= height { "yes" } else { "no" }
            std.sys.Stdio.eprintln("245 menu height=${height.to_u64()} bottom=${(r.y+r.h).to_u64()} inside=${inside}")
        }
    }
}

test "245 probe real board width" {
    provide { std.sys.SystemStdio } {
        let d = full()
        d.send(.Go(.Tasks))
        for width in [871.0f32, 872.0, 894.0] {
            d.give(.Resize { width: width+546.0, height: 900.0 })
            let key = d.s.tasks.cards[0].key
            let c = d.s.tasks.card_id(key, width)
            let words = d.at(c.child("in").child("words"))
            let foot = d.at(c.child("foot"))
            let card = d.at(c)
            std.sys.Stdio.eprintln("245 scenario pane=${width.to_u64()} card=${card.w.to_u64()} text=${words.w.to_u64()}x${words.h.to_u64()} gap=${(foot.y-words.y-words.h).to_u64()}")
            assert words.w > 0.0 && words.h > 0.0
        }
    }
}
```

</details>

<details>
<summary>app/edge245_tests.blood</summary>

```blood
namespace workspace

test "245 probe sidebar with a waiting row" {
    provide { std.sys.SystemStdio } {
        let text = std.text.join(["#tag${n}" for n in 10..40], " ")
        for height in [340.0f32, 400.0, 480.0, 540.0, 600.0, 720.0, 900.0] {
            let d = window("", [tasks.Task.of("1.md", "# One\n${text}")])
            d.s.sent.lines.push(sent.Line { number: 1, day: "2024-10-04", words: "check the first book", word: .Here })
            d.send(.Sent(.Over(false)))
            d.give(.Resize { width: 1280.0, height })
            assert d.words().contains("Waiting for you")
            let places = root_id().child("places")
            let r = d.at(places.child("settings"))
            let x = r.x + r.w/2.0
            let y = r.y + r.h/2.0
            let fit = r.h > 0.0 && r.y >= 0.0 && r.y + r.h <= height
            let tags = [i for i in 10..40 if d.words().contains("#tag${i}")].len()
            if y < height {
                d.give(.Down { x, y })
                d.give(.Up { x, y })
            }
            let at = if d.s.place == Place.Settings { "opens" } else { "no" }
            let shown = if fit { "fits" } else { "cut" }
            std.sys.Stdio.eprintln("245 edge h=${height.to_u64()} bottom=${(r.y+r.h).to_u64()} ${shown} center=${at} tags=${tags}")
        }
    }
}
```

</details>

<details>
<summary>pkg/tasks/type245_tests.blood</summary>

```blood
namespace tasks

test "245 probe card bounds" {
    provide { std.sys.SystemStdio } {
        let v = ui.View.new<Msg>(128, 1440.0, 900.0)
        let font = ui.Font.sized(look.MEDIUM, ui.FACE_REGULAR)
        let wide = std.text.join(["W" for _ in 0..24], "")
        let mixed = "${wide}é👩🏽‍💻東京${std.text.join(["i" for _ in 0..96], "")}"
        let tail = std.text.join(["東京" for _ in 0..72], "")
        let rows = [mixed, "${wide}${tail}", "${wide}Alice", "夜の会議", "Review the reservation queue"]
        for w in [871.0f32,872.0,894.0] {
            let count = std.num.clamp(((w-48.0+16.0)/280.0).to_u64(),1,4)
            let room = (w-48.0-(count-1).to_f32()*16.0)/count.to_f32()-48.0
            let widths: Vec<u64> = []
            for raw in rows {
                let line = look.cut_short(mut v,raw,room,font)
                widths.push(v.measure_text(line,font).to_u64())
            }
            std.sys.Stdio.eprintln("245 widths at ${w.to_u64()} room=${room.to_u64()} items=${widths[0]},${widths[1]},${widths[2]},${widths[3]},${widths[4]}")
        }
    }
}

test "245 probe checkbox and adjacent action" {
    provide { std.sys.SystemStdio } {
        for dx in [9.0f32, 13.0, 26.0, 30.0, 34.0, 38.0] {
            let d = table([Task.of("20261224-080000.md", "# One")], [])
            let id = d.s.tasks.card_id("20261224-080000.md", ROOM)
            let r = d.at(id)
            let label = d.at(id.child("in").child("words"))
            let check = d.at(id.child("in").child("box").child("check"))
            let x = r.x + dx
            let y = r.y + 20.0
            d.give(.Down { x, y })
            d.give(.Up { x, y })
            let tick = d.s.tasks.tasks[0].done == "yes"
            let open = d.s.tasks.opened != ""
            assert tick != open
            let hit = if tick { "tick" } else { "open" }
            std.sys.Stdio.eprintln("245 click x=${dx.to_u64()} mark=${check.w.to_u64()} label=${(label.x - r.x).to_u64()} -> ${hit}")
        }
    }
}
```

</details>

Both experimental replacements below begin at the **last expression** in [cut_short](https://github.com/hmdfrds/workspace/blob/448d942c7ecff33ffba55185e649cc494a26c744/pkg/look/look.blood#L47-L52). Keep the early returns. They compare two ways to shorten an estimated prefix. Neither is the proposed production change.

<details>
<summary>Binary search trial</summary>

```blood
    let first = "${text[0..ui.doc.boundary(text, keep, .Before)].trim()}…"
    if v.measure_text(first, font) <= room { return first }
    let low = 0u64
    let high = keep
    let fit = if v.measure_text("…", font) <= room { "…" } else { "" }
    while high - low > 1 {
        let mid = (low + high) / 2
        let next = "${text[0..ui.doc.boundary(text, mid, .Before)].trim()}…"
        if v.measure_text(next, font) <= room { low = mid; fit = next } else { high = mid }
    }
    fit
```

</details>

<details>
<summary>Batch trial</summary>

```blood
    let first = "${text[0..ui.doc.boundary(text, keep, .Before)].trim()}…"
    let width = v.measure_text(first, font)
    if width <= room { return first }
    let dot = v.measure_text("…", font)
    if dot > room { return "" }
    let estimate = keep.to_f32() * (room - dot) / (width - dot)
    let fit = "…"
    for scale in [0.25f32, 0.5, 0.7, 0.85, 0.95, 1.0, 1.05] {
        let count = std.num.min((estimate * scale).to_u64(), keep)
        let next = "${text[0..ui.doc.boundary(text, count, .Before)].trim()}…"
        if v.measure_text(next, font) <= room { fit = next }
    }
    fit
```

</details>
