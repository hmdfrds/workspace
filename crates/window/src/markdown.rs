//! Markdown as the workspace writes it: `[[issue-12]]` and `[[ui:src/login.ts]]` become links that open here (R1, R2).
//!
//! The text may come from an AI, which may have copied it from anywhere. So a link opens a web page, a place in the
//! workspace, or shows where a file is. It never starts a file.
//!
//! Proof: the tests below.

use crate::{data::Data, pictures, route};
use gpui_kit::{
    component::{WindowExt as _, notification::Notification, text::TextView},
    *,
};
use std::path::Path;
use workspace_api::{
    documents::DocId,
    links::{Target, brackets},
};

const SCHEME: &str = "workspace:";

/// Renders `text` with the links of the workspace. `id` keeps the reader's selection when the text changes.
pub fn view(id: impl Into<ElementId>, text: &str, cx: &App) -> TextView {
    let text = with_links(text, |id| Data::summary(id, cx).map(|summary| summary.title.clone()));
    TextView::markdown(id, text)
        .selectable(true)
        .image_source(pictures::source)
        .on_link_click(|url, _, window, cx| open(url, window, cx))
}

/// Writes every link in double brackets as an ordinary Markdown link.
fn with_links(body: &str, title: impl Fn(&DocId) -> Option<String>) -> String {
    let mut out = String::with_capacity(body.len());
    let mut done = 0;
    for range in brackets(body) {
        let Some(target) = Target::parse(&body[range.clone()]) else { continue };
        let label = match &target {
            Target::Document(id) => match title(id) {
                Some(title) => format!("{title} ({id})"),
                None => id.to_string(),
            },
            Target::Code { path, .. } => path.rsplit('/').next().unwrap_or(path).to_owned(),
        };
        let label: String =
            label.chars().flat_map(|c| "[]\\`*_<>".contains(c).then_some('\\').into_iter().chain([c])).collect();
        out.push_str(&body[done..range.start - 2]);
        out.push_str(&format!("[{label}](<{SCHEME}{target}>)"));
        done = range.end + 2;
    }
    out.push_str(&body[done..]);
    out
}

fn open(url: &str, window: &mut Window, cx: &mut App) {
    if let Some(target) = url.strip_prefix(SCHEME) {
        if let Some((repo, path)) = target.strip_prefix("code:").and_then(|code| code.split_once('/')) {
            show_file(repo, path, window, cx);
        } else if let Ok(id) = target.parse() {
            route::go(route::Route::to(&id), cx);
        }
    } else if ["https://", "http://", "mailto:"].iter().any(|start| url.starts_with(start)) {
        cx.open_url(url);
    }
}

/// Selects the file in the file manager, or copies its place when it is on another system, such as inside WSL.
pub fn show_file(repo: &str, path: &str, window: &mut Window, cx: &mut App) {
    let repos = Data::of(cx).repos.read(cx);
    let folder = repos.reply().and_then(|all| all.iter().find(|state| state.repo.name == repo));
    let file = folder.map(|state| Path::new(&state.repo.path).join(path));
    match file {
        Some(file) if file.exists() => cx.reveal_path(&file),
        _ => {
            cx.write_to_clipboard(ClipboardItem::new_string(format!("{repo}/{path}")));
            window.push_notification(Notification::info(format!("Copied {repo}/{path}")), cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // gpui brings a `test` of its own, for tests with a window.
    use std::prelude::v1::test;

    #[test]
    fn double_brackets_become_links() {
        let title = |id: &DocId| (id.as_str() == "issue-12").then(|| "Fix [login]".to_owned());
        let text = with_links("See [[issue-12]], [[page-3]], [[ui:src/a b (1).ts]] and [[Not written]].", title);
        assert_eq!(
            text,
            "See [Fix \\[login\\] (issue-12)](<workspace:issue-12>), [page-3](<workspace:page-3>), \
             [a b (1).ts](<workspace:code:ui/src/a b (1).ts>) and [[Not written]]."
        );
        assert_eq!(with_links("`[[issue-12]]` é", title), "`[[issue-12]]` é");
    }
}
