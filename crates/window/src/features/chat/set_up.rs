//! Connects opencode (R8). Firda sees every file before it is written.

use crate::{
    backend::ask,
    format,
    parts::{self, footer},
};
use gpui_kit::{
    component::{ActiveTheme as _, StyledExt as _, WindowExt as _, h_flex, notification::Notification, v_flex},
    *,
};
use workspace_api::{
    Refusal,
    chat::{SetUp, SetUpFile},
};

/// Asks which files are needed and shows them.
pub fn open(window: &mut Window, cx: &mut App) {
    let files = ask(&SetUp { preview: true }, cx);
    window
        .spawn(cx, async move |cx| {
            let files = files.await;
            let _ = cx.update(|window, cx| match files {
                Ok(files) => show(files, window, cx),
                Err(problem) => window.push_notification(Notification::warning(problem.text), cx),
            });
        })
        .detach();
}

fn show(files: Vec<SetUpFile>, window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, move |dialog, window, cx| {
        let intro = "These files give the AI the workspace's tools and its rules. Nothing else is changed, and your own \
            opencode settings stay as they are. Deleting the files undoes it.";
        let rows = files.iter().map(|file| render_file(file, cx)).collect::<Vec<_>>();
        dialog
            .title("Connect opencode")
            .w(rems(46.).to_pixels(window.rem_size()))
            .child(
                v_flex()
                    .gap_3()
                    .child(intro)
                    .child(div().id("files").max_h(rems(22.)).overflow_y_scroll().child(v_flex().gap_3().children(rows))),
            )
            .on_ok(|_, window, cx| {
                write(window, cx);
                true
            })
            .footer(footer("Write files"))
    });
}

fn render_file(file: &SetUpFile, cx: &App) -> impl IntoElement + use<> {
    /// Enough to see what it is. The whole text is in the file.
    const LINES: usize = 12;
    let lines = file.content.lines().count();
    let start: Vec<_> = file.content.lines().take(LINES).collect();
    let rest = lines.saturating_sub(LINES);
    v_flex()
        .gap_1()
        .child(
            h_flex()
                .gap_2()
                .child(div().flex_1().min_w_0().font_semibold().truncate().child(file.path.clone()))
                .children(file.replaces.then(|| parts::dim("replaces an older one", cx))),
        )
        .child(
            div()
                .p_2()
                .rounded(cx.theme().radius)
                .bg(cx.theme().muted)
                .font_family(cx.theme().mono_font_family.clone())
                .text_sm()
                .child(start.join("\n")),
        )
        .children((rest > 0).then(|| parts::dim(format!("and {}", format::count(rest, "more line")), cx)))
}

fn write(window: &mut Window, cx: &mut App) {
    let written = ask(&SetUp { preview: false }, cx);
    window
        .spawn(cx, async move |cx| {
            let written: Result<_, Refusal> = written.await;
            let note = match written {
                Ok(_) => Notification::success("opencode is set up. The chat starts in a moment."),
                Err(problem) => Notification::warning(problem.text),
            };
            let _ = cx.update(|window, cx| window.push_notification(note, cx));
        })
        .detach();
}
