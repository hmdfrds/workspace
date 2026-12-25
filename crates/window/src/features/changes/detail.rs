//! One change: what is risky about it, which branches have it, and its files (R10, R11, R12).
//!
//! Everything here is read from git or worked out by fixed rules. Nothing on this page was written by an AI, and where
//! git cannot answer, the page says so.

use crate::{
    approval::{self, Subject},
    change::risk_name,
    data::Data,
    document::create_and_open,
    features::chat,
    format, markdown, parts,
    query::Query,
    route::{Route, go},
};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Disableable as _, Icon, Selectable as _, Sizable as _, StyledExt as _,
        button::{Button, ButtonVariants as _},
        diff::{Diff, DiffFile, DiffMode, DiffState},
        h_flex,
        scroll::ScrollableElement as _,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use std::collections::HashSet;
use workspace_api::{
    documents::{Create, Fields, Issue},
    repos::{
        Change, ChangeDetail, FileChange, FileStatus, GetChange, Habit, Landed, Landing, LineCount, Patch, Reading,
        Stage, change_target,
    },
};

pub struct ChangeView {
    detail: Entity<Query<GetChange>>,
    file: Option<OpenFile>,
    /// Files that were opened here, so that a long change can be read without losing the place.
    seen: HashSet<String>,
    side_by_side: bool,
    _detail: Subscription,
}

struct OpenFile {
    path: String,
    patch: Entity<Query<Patch>>,
    /// `None` until the patch is there, or when it is not text.
    diff: Option<Entity<DiffState>>,
    _patch: Subscription,
}

impl ChangeView {
    pub fn new(repo: String, commit: String, cx: &mut Context<Self>) -> Self {
        let call = GetChange { repo, commit };
        let detail = cx.new(|cx| Query::new(call, |_, event| crate::data::reads_git(event), cx));
        let subscription = cx.observe(&detail, |_, _, cx| cx.notify());
        Self { detail, file: None, seen: HashSet::new(), side_by_side: false, _detail: subscription }
    }

    pub fn is(&self, repo: &str, commit: &str, cx: &App) -> bool {
        let detail = self.detail.read(cx);
        let same = |id: &str| id == commit;
        detail.call().repo == repo
            && (same(&detail.call().commit)
                || detail.reply().is_some_and(|it| same(&it.part.change.id) || same(&it.part.change.tip)))
    }

    fn open_file(&mut self, path: String, cx: &mut Context<Self>) {
        let GetChange { repo, commit } = self.detail.read(cx).call().clone();
        // What a commit did never changes.
        let patch = cx.new(|cx| Query::new(Patch { repo, commit, path: path.clone() }, |_, _| false, cx));
        let subscription = cx.observe(&patch, |this, patch, cx| {
            let files = patch.read(cx).reply().and_then(|text| DiffFile::parse(text).ok()).filter(|it| !it.is_empty());
            let mode = this.mode();
            if let (Some(files), Some(file)) = (files, &mut this.file) {
                file.diff = Some(cx.new(|cx| DiffState::new(files, cx).with_mode(mode)));
            }
            cx.notify();
        });
        self.seen.insert(path.clone());
        self.file = Some(OpenFile { path, patch, diff: None, _patch: subscription });
        cx.notify();
    }

    fn mode(&self) -> DiffMode {
        if self.side_by_side { DiffMode::Split } else { DiffMode::Unified }
    }

    fn render_overview(&self, detail: &ChangeDetail, cx: &mut Context<Self>) -> AnyElement {
        let part = &detail.part;
        let change = &part.change;
        let head = v_flex()
            .gap_2()
            .child(div().text_2xl().font_semibold().child(change.title.clone()))
            .child(parts::dim(facts(detail), cx))
            .child(self.render_actions(detail, cx));
        let targets: Vec<_> =
            std::iter::once(&change.tip).chain(&change.head).map(|commit| change_target(&part.repo, commit)).collect();
        let subject = if part.risks.is_empty() || part.reading == Reading::Optional {
            Subject::Change
        } else {
            Subject::RiskyChange
        };
        div()
            .id("overview")
            .size_full()
            .overflow_y_scrollbar()
            .child(
                v_flex()
                    .p_6()
                    .gap_6()
                    .max_w(rems(64.))
                    .child(head)
                    .children(render_risks(detail, cx))
                    .child(approval::render(subject, &targets, cx))
                    .child(render_landed(detail, cx))
                    .children(render_habits(&detail.usually_also, cx))
                    .child(self.render_files(detail, cx)),
            )
            .into_any_element()
    }

    fn render_actions(&self, detail: &ChangeDetail, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let part = &detail.part;
        let short = short_id(&part.change.id);
        let about = format!("About the change \"{}\" ({} {short}): ", part.change.title, part.repo);
        let work =
            Data::of(cx).changes.read(cx).reply().into_iter().flatten().find(|work| {
                work.parts.iter().any(|other| other.repo == part.repo && other.change.id == part.change.id)
            });
        let issues = work.map(|work| work.issues.clone()).unwrap_or_default();
        let others: Vec<_> = work
            .into_iter()
            .flat_map(|work| &work.parts)
            .filter(|other| other.change.id != part.change.id)
            .map(|other| (other.repo.clone(), other.change.id.clone(), other.change.title.clone()))
            .collect();
        h_flex()
            .flex_wrap()
            .gap_2()
            .child(
                Button::new("ask")
                    .small()
                    .outline()
                    .icon(IconName::MessageSquare)
                    .label("Ask about this")
                    .on_click(move |_, _, cx| chat::mention(about.clone(), cx)),
            )
            .children(issues.into_iter().map(|id| {
                let title = Data::summary(&id, cx).map_or_else(|| id.to_string(), |issue| issue.title.clone());
                Button::new(SharedString::from(id.to_string()))
                    .small()
                    .outline()
                    .icon(IconName::SquareKanban)
                    .label(title)
                    .on_click(move |_, _, cx| go(Route::to(&id), cx))
            }))
            .children(others.into_iter().map(|(repo, commit, title)| {
                Button::new(SharedString::from(commit.clone()))
                    .small()
                    .outline()
                    .icon(IconName::GitCompareArrows)
                    .label(format!("Also in {repo}"))
                    .tooltip(title)
                    .on_click(move |_, _, cx| go(Route::Change { repo: repo.clone(), commit: commit.clone() }, cx))
            }))
    }

    fn render_files(&self, detail: &ChangeDetail, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let risky: HashSet<&String> = detail.part.risks.iter().flat_map(|risk| &risk.files).collect();
        let mut files: Vec<_> = detail.changed.iter().collect();
        // The ones worth reading first. The order of git stays within each group.
        files.sort_by_key(|file| !risky.contains(&file.path));
        let rows = files.into_iter().map(|file| {
            let path = file.path.clone();
            let is_seen = self.seen.contains(&path);
            let icon = match (is_seen, risky.contains(&file.path)) {
                (true, _) => Icon::new(IconName::Check).text_color(cx.theme().success),
                (false, true) => Icon::new(IconName::Eye).text_color(cx.theme().warning),
                (false, false) => Icon::new(IconName::FileText).text_color(cx.theme().muted_foreground),
            };
            h_flex()
                .gap_2()
                .child(icon.small())
                .child(
                    div().flex_1().min_w_0().child(
                        parts::row(SharedString::from(path.clone()), short_path(&path), status(&file.status), cx)
                            .on_click(cx.listener(move |this, _, _, cx| this.open_file(path.clone(), cx))),
                    ),
                )
                .child(render_lines(file.lines, cx))
        });
        let rows: Vec<_> = rows.collect();
        let title = format::count(detail.changed.len(), "file");
        v_flex()
            .gap_1()
            .child(h_flex().gap_2().child(parts::heading(title)).child(render_lines(Some(detail.part.lines), cx)))
            .children(rows)
    }

    fn render_file(&self, file: &OpenFile, detail: &ChangeDetail, cx: &mut Context<Self>) -> AnyElement {
        let place = detail.changed.iter().position(|it| it.path == file.path).unwrap_or(0);
        let path_at = |place: Option<usize>| place.and_then(|it| detail.changed.get(it)).map(|it| it.path.clone());
        let (previous, next) = (path_at(place.checked_sub(1)), path_at(place.checked_add(1)));
        let step = |id: &'static str, icon: IconName, label: &'static str, to: Option<String>| {
            Button::new(id)
                .small()
                .ghost()
                .icon(icon)
                .accessibility_label(label)
                .tooltip(label)
                .disabled(to.is_none())
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(path) = to.clone() {
                        this.open_file(path, cx);
                    }
                }))
        };
        let (repo, path) = (detail.part.repo.clone(), file.path.clone());
        let bar = h_flex()
            .flex_none()
            .px_3()
            .h(rems(2.75))
            .gap_1()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(Button::new("overview").small().ghost().icon(IconName::ArrowLeft).label("Overview").on_click(
                cx.listener(|this, _, _, cx| {
                    this.file = None;
                    cx.notify();
                }),
            ))
            .child(div().flex_1().min_w_0().truncate().child(file.path.clone()))
            .child(parts::dim(format!("{} of {}", place + 1, detail.changed.len()), cx))
            .child(step("previous", IconName::ChevronLeft, "Previous file", previous))
            .child(step("next", IconName::ChevronRight, "Next file", next))
            .child(
                Button::new("side-by-side")
                    .small()
                    .ghost()
                    .icon(IconName::Columns2)
                    .accessibility_label("Side by side")
                    .tooltip("Side by side")
                    .selected(self.side_by_side)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.side_by_side = !this.side_by_side;
                        let mode = this.mode();
                        if let Some(diff) = this.file.as_ref().and_then(|file| file.diff.as_ref()) {
                            diff.update(cx, |diff, cx| diff.set_mode(mode, cx));
                        }
                        cx.notify();
                    })),
            )
            .child(
                Button::new("show-file")
                    .small()
                    .ghost()
                    .icon(IconName::FolderOpen)
                    .accessibility_label("Show in folder")
                    .tooltip("Show in folder")
                    .on_click(move |_, window, cx| markdown::show_file(&repo, &path, window, cx)),
            );
        let patch = file.patch.read(cx);
        let content = match (&file.diff, patch.reply()) {
            // Long lines go on below, so that nobody approves what they did not see (R12).
            (Some(diff), _) => Diff::new(diff).size_full().header_visible(false).soft_wrap(true).into_any_element(),
            (None, None) => parts::waiting(patch.problem(), cx),
            (None, Some(_)) => {
                parts::nothing("Nothing to show", "This file is not text, or only its name changed.").into_any_element()
            }
        };
        v_flex().size_full().child(bar).child(div().flex_1().min_h_0().child(content)).into_any_element()
    }
}

fn short_id(commit: &str) -> &str {
    commit.get(..9).unwrap_or(commit)
}

/// `ui · Ada · 14:20 · #12 · feature/login · unfinished`.
fn facts(detail: &ChangeDetail) -> String {
    let Change { author, time, number, branch, stage, id, .. } = &detail.part.change;
    let mut facts = vec![detail.part.repo.clone(), author.clone(), format::when_seconds(*time)];
    facts.extend(number.map(|number| format!("#{number}")));
    facts.extend(branch.clone());
    facts.push(short_id(id).to_owned());
    facts.extend((*stage == Stage::Open).then(|| "unfinished".to_owned()));
    facts.join(" · ")
}

fn status(status: &FileStatus) -> Option<SharedString> {
    match status {
        FileStatus::Modified => None,
        FileStatus::Added => Some("new".into()),
        FileStatus::Deleted => Some("deleted".into()),
        FileStatus::Renamed { from } => Some(format!("was {from}").into()),
    }
}

/// The end of a long path says which file it is, so the beginning is what goes.
fn short_path(path: &str) -> String {
    const PARTS: usize = 3;
    let parts: Vec<_> = path.split('/').collect();
    match parts.len().checked_sub(PARTS) {
        Some(more @ 1..) => format!("… / {}", parts[more..].join(" / ")),
        _ => parts.join(" / "),
    }
}

fn render_lines(lines: Option<LineCount>, cx: &App) -> Div {
    let Some(LineCount { added, removed }) = lines else { return parts::dim("not text", cx) };
    h_flex()
        .flex_none()
        .gap_1p5()
        .text_sm()
        .child(div().text_color(cx.theme().success).child(format!("+{added}")))
        .child(div().text_color(cx.theme().danger).child(format!("−{removed}")))
}

fn render_risks(detail: &ChangeDetail, cx: &App) -> Option<Div> {
    const FILES: usize = 3;
    let risks = &detail.part.risks;
    (!risks.is_empty()).then(|| {
        v_flex()
            .gap_2()
            .p_4()
            .rounded(cx.theme().radius_lg)
            .bg(cx.theme().warning.opacity(0.12))
            .child(parts::heading("What is risky"))
            .children(risks.iter().map(|risk| {
                let more = risk.files.len().saturating_sub(FILES);
                let mut files: Vec<_> = risk
                    .files
                    .iter()
                    .take(FILES)
                    .map(|path| path.rsplit('/').next().unwrap_or(path).to_owned())
                    .collect();
                files.extend((more > 0).then(|| format!("{more} more")));
                h_flex()
                    .items_start()
                    .gap_3()
                    .child(div().w(rems(8.)).flex_none().child(risk_name(risk.kind)))
                    .child(div().flex_1().min_w_0().child(files.join(", ")))
            }))
            .child(parts::dim("Found by fixed rules on file names, not by the AI. They can miss something.", cx))
    })
}

fn render_landed(detail: &ChangeDetail, cx: &App) -> Div {
    let repos = Data::of(cx).repos.read(cx).reply();
    let state = repos.and_then(|all| all.iter().find(|state| state.repo.name == detail.part.repo));
    let fetched = state.and_then(|state| state.fetched).map_or_else(
        || "This repository was never fetched here, so only what is on this computer is known.".to_owned(),
        |time| format!("As of the last git fetch, {}. Decided by the text on each branch.", format::when_seconds(time)),
    );
    v_flex()
        .gap_2()
        .child(parts::heading("Where did it land?"))
        .children(detail.landed.iter().map(|landed| render_branch(landed, detail, cx)))
        .when(detail.landed.len() < 2, |this| {
            this.child(parts::dim("Add your release branches in the settings to see them here.", cx))
        })
        .child(parts::dim(fetched, cx))
}

fn render_branch(landed: &Landed, detail: &ChangeDetail, cx: &App) -> impl IntoElement + use<> {
    let (icon, color, text) = match landed.landing {
        Landing::Landed => (IconName::CircleCheck, cx.theme().success, "It is there".to_owned()),
        Landing::Check => (
            IconName::TriangleAlert,
            cx.theme().warning,
            format!("Look at this: {} of {} changed lines are there", landed.found, landed.total),
        ),
        Landing::NotThere => (IconName::CircleDashed, cx.theme().muted_foreground, "Not there".to_owned()),
        Landing::Unknown => (
            IconName::CircleQuestionMark,
            cx.theme().muted_foreground,
            "Cannot be told: it has no text to compare".to_owned(),
        ),
    };
    let is_missing =
        matches!(landed.landing, Landing::Check | Landing::NotThere) && detail.part.change.stage == Stage::Merged;
    let port = port_issue(detail, &landed.branch);
    let id = SharedString::from(format!("port-{}", landed.branch));
    h_flex()
        .gap_3()
        .child(Icon::new(icon).small().text_color(color))
        .child(div().w(rems(10.)).flex_none().truncate().child(landed.branch.clone()))
        .child(div().flex_1().min_w_0().child(text))
        .when(is_missing, |this| {
            this.child(
                Button::new(id)
                    .xsmall()
                    .outline()
                    .label("Create issue")
                    .tooltip("An issue to bring this change to the branch")
                    .on_click(move |_, window, cx| create_and_open(&port, window, cx)),
            )
        })
}

/// The issue for a change that a branch does not have. It names the exact commit, so nobody has to look for it.
fn port_issue(detail: &ChangeDetail, branch: &str) -> Create {
    let change = &detail.part.change;
    let repo = &detail.part.repo;
    let number = change.number.map(|number| format!(", #{number}")).unwrap_or_default();
    let body = format!(
        "Bring this change to `{branch}` in {repo}.\n\n- Change: {}{number}\n- Commit: `{}`\n- Files: {}\n",
        change.title,
        change.id,
        detail.changed.len(),
    );
    let fields =
        Fields::Issue(Issue { repos: vec![repo.clone()], key: change.keys.first().cloned(), ..Issue::default() });
    Create { title: format!("Port to {branch}: {}", change.title), body, fields, tags: Vec::new(), id: None }
}

fn render_habits(habits: &[Habit], cx: &App) -> Option<Div> {
    (!habits.is_empty()).then(|| {
        v_flex()
            .gap_2()
            .child(parts::heading("Usually changed together, not this time"))
            .children(habits.iter().map(|habit| {
                let name = |path: &str| path.rsplit('/').next().unwrap_or(path).to_owned();
                let detail =
                    format!("Changed with {} in {} of {} changes", name(&habit.with), habit.together, habit.times);
                v_flex().child(div().truncate().child(short_path(&habit.path))).child(parts::dim(detail, cx))
            }))
            .child(parts::dim("From the history in git. It may be fine this time.", cx))
    })
}

impl Render for ChangeView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.detail.read(cx);
        let Some(detail) = query.reply().cloned() else { return parts::waiting(query.problem(), cx) };
        match &self.file {
            Some(file) if detail.changed.iter().any(|it: &FileChange| it.path == file.path) => {
                self.render_file(file, &detail, cx)
            }
            _ => self.render_overview(&detail, cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // gpui brings a `test` of its own, for tests with a window.
    use std::prelude::v1::test;

    #[test]
    fn a_long_path_keeps_its_end() {
        assert_eq!(short_path("src/login.ts"), "src / login.ts");
        assert_eq!(short_path("a/b/c.ts"), "a / b / c.ts");
        assert_eq!(short_path("src/app/shared/login/login.ts"), "… / shared / login / login.ts");
    }
}
