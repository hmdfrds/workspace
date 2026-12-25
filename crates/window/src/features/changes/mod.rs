//! What changed, over all repositories, read from git (R10). Nobody has to write anything down for it.
//!
//! | Module | Job |
//! |---|---|
//! | [`rows`] | which changes are in the list, as plain data |
//! | [`detail`] | one change: its risks, where it landed, its files |

mod detail;
mod rows;

use super::Page;
use crate::{change, data::Data, format, parts, route::Route};
use detail::ChangeView;
use gpui_kit::{
    component::{
        ActiveTheme as _, Selectable as _, Sizable as _, StyledExt as _,
        button::{Button, ButtonGroup},
        h_flex,
        input::{Input, InputEvent, InputState},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use rows::{Filter, Row, Show, rows};
use workspace_api::repos::{Part, Reading};

fn all_parts(cx: &App) -> impl Iterator<Item = &Part> {
    Data::of(cx).changes.read(cx).reply().into_iter().flatten().flat_map(|work| &work.parts)
}

pub fn to_read(cx: &App) -> impl Iterator<Item = &Part> {
    all_parts(cx).filter(|part| part.reading == Reading::Needed)
}

pub fn unread(cx: &App) -> usize {
    to_read(cx).count()
}

pub struct ChangesPage {
    words: Entity<InputState>,
    show: Show,
    open: Option<Entity<ChangeView>>,
    _subscriptions: Vec<Subscription>,
}

impl Page for ChangesPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let words = cx.new(|cx| InputState::new(window, cx).placeholder("Filter"));
        let (changes, repos) = (Data::of(cx).changes.clone(), Data::of(cx).repos.clone());
        let subscriptions = vec![
            cx.subscribe(&words, |_, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
            cx.observe(&changes, |_, _, cx| cx.notify()),
            cx.observe(&repos, |_, _, cx| cx.notify()),
        ];
        Self { words, show: Show::All, open: None, _subscriptions: subscriptions }
    }

    fn open(&mut self, route: &Route, _: &mut Window, cx: &mut Context<Self>) {
        // Going back to the list keeps the change that was open, because the list is still beside it.
        if let Route::Change { repo, commit } = route
            && self.open.as_ref().is_none_or(|open| !open.read(cx).is(repo, commit, cx))
        {
            self.open = Some(cx.new(|cx| ChangeView::new(repo.clone(), commit.clone(), cx)));
        }
        cx.notify();
    }
}

impl ChangesPage {
    fn render_filters(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let choice = |show: Show, label: &'static str| {
            Button::new(label).label(label).selected(self.show == show).on_click(cx.listener(move |this, _, _, cx| {
                this.show = show;
                cx.notify();
            }))
        };
        v_flex()
            .p_2()
            .gap_2()
            .child(Input::new(&self.words).small().cleanable(true).aria_label("Filter changes"))
            .child(
                ButtonGroup::new("show")
                    .small()
                    .outline()
                    .child(choice(Show::All, "All"))
                    .child(choice(Show::ToRead, "To read"))
                    .child(choice(Show::Unfinished, "Unfinished")),
            )
    }

    fn render_row(&self, row: &Row, cx: &App) -> AnyElement {
        // All rows are equally high, so that a long list costs no more than a short one.
        let frame = div().w_full().h(rems(3.6));
        match row {
            Row::Work { title, issue, repos } => frame
                .child(
                    v_flex()
                        .size_full()
                        .justify_end()
                        .px_3()
                        .pb_1()
                        .child(
                            // The issue says what the work is about, a commit only what one part of it did.
                            div().truncate().font_semibold().child(
                                issue
                                    .as_ref()
                                    .and_then(|id| Data::summary(id, cx))
                                    .map_or(title, |issue| &issue.title)
                                    .clone(),
                            ),
                        )
                        .child(parts::dim(format!("One piece of work in {}", repos.join(" and ")), cx).truncate()),
                )
                .into_any_element(),
            Row::Part { part, is_inside } => {
                let is_open = self.open.as_ref().is_some_and(|open| open.read(cx).is(&part.repo, &part.change.id, cx));
                let row = change::row(part, is_open, cx).size_full();
                frame.px_1().child(if *is_inside { row.pl_4() } else { row }).into_any_element()
            }
        }
    }

    /// Work that is in no commit yet, which no list of changes can show.
    fn render_uncommitted(cx: &App) -> Option<Div> {
        const SHOWN: usize = 6;
        let repos = Data::of(cx).repos.read(cx).reply()?;
        let lines = repos.iter().flat_map(|state| {
            state.worktrees.iter().filter_map(|worktree| {
                let files = worktree.uncommitted.filter(|files| *files > 0)?;
                let branch = worktree.worktree.branch.as_deref().unwrap_or("no branch");
                let files = format::count(usize::try_from(files).unwrap_or(usize::MAX), "file");
                Some(format!("{}, {branch}: {files} not committed", state.repo.name))
            })
        });
        let lines: Vec<_> = lines.take(SHOWN).collect();
        (!lines.is_empty()).then(|| {
            v_flex().px_3().pb_2().gap_1().children(lines.into_iter().map(|line| parts::dim(line, cx).truncate()))
        })
    }

    fn render_list(&self, cx: &mut Context<Self>) -> AnyElement {
        let query = Data::of(cx).changes.read(cx);
        let Some(works) = query.reply() else { return parts::waiting(query.problem(), cx) };
        let filter = Filter { words: self.words.read(cx).value().to_string(), show: self.show };
        let rows = rows(works, &filter);
        if rows.is_empty() {
            let has_root = Data::settings(cx).is_some_and(|(_, settings)| !settings.root.is_empty());
            let (title, text) = match (has_root, self.show) {
                (false, _) => ("No repositories", "Choose the folder with your repositories in the settings."),
                (true, Show::ToRead) => ("Nothing to read", "Risky changes wait here until you have read them."),
                (true, _) => ("No changes", "Nothing fits the filter."),
            };
            return parts::nothing(title, text).into_any_element();
        }
        let list = uniform_list(
            "changes",
            rows.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                rows[range].iter().map(|row| this.render_row(row, cx)).collect::<Vec<_>>()
            }),
        );
        list.size_full().into_any_element()
    }

    /// Repositories that could not be read. They have no changes in the list, which would look like peace.
    fn render_problems(cx: &App) -> Vec<Div> {
        let repos = Data::of(cx).repos.read(cx).reply().into_iter().flatten();
        let problem = |state: &workspace_api::repos::RepoState| {
            let why = state.problem.as_ref()?;
            Some(div().p_2().child(parts::notice(format!("{} could not be read. {why}", state.repo.name), cx)))
        };
        repos.filter_map(problem).collect()
    }
}

impl Render for ChangesPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list = v_flex()
            .w(rems(22.))
            .flex_none()
            .h_full()
            .bg(cx.theme().sidebar)
            .border_r_1()
            .border_color(cx.theme().border)
            .child(self.render_filters(cx))
            .when(self.show == Show::Unfinished, |this| this.children(Self::render_uncommitted(cx)))
            .children(Self::render_problems(cx))
            .child(div().flex_1().min_h_0().child(self.render_list(cx)));
        let open = match &self.open {
            Some(open) => open.clone().into_any_element(),
            None => v_flex()
                .size_full()
                .child(parts::nothing("No change selected", "Choose one to see what it did and where it landed."))
                .into_any_element(),
        };
        h_flex().size_full().items_stretch().child(list).child(div().flex_1().min_w_0().child(open))
    }
}
