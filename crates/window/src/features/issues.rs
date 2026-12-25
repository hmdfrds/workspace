//! The private board (R1): issues by status, moved by dragging or in the issue itself.

use super::Page;
use crate::{
    backend::ask,
    data::Data,
    document::{DocumentView, ask_title, name, tell_refusal},
    format, parts,
    preferences::Preferences,
    route::{Route, go},
};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, Selectable as _, Sizable as _, StyledExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{Input, InputEvent, InputState},
        scroll::ScrollableElement as _,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use serde_json::{Map, json};
use workspace_api::documents::{DocId, Fields, Issue, Kind, Patch, Status, Summary, Update};

pub struct Issues {
    filter: Entity<InputState>,
    open: Option<Entity<DocumentView>>,
    _subscriptions: Vec<Subscription>,
}

/// An issue that is being dragged to another column.
#[derive(Clone)]
struct Dragged {
    id: DocId,
    rev: u32,
    title: SharedString,
}

impl Render for Dragged {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(rems(16.))
            .p_2()
            .rounded(cx.theme().radius)
            .border_1()
            .border_color(cx.theme().primary)
            .bg(cx.theme().secondary)
            .child(self.title.clone())
    }
}

impl Page for Issues {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder("Filter by words, tag or repository"));
        let (issues, tags) = (Data::of(cx).issues.clone(), Data::of(cx).tags.clone());
        let subscriptions = vec![
            cx.subscribe(&filter, |_, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
            cx.observe(&issues, |_, _, cx| cx.notify()),
            cx.observe(&tags, |_, _, cx| cx.notify()),
        ];
        Self { filter, open: None, _subscriptions: subscriptions }
    }

    fn open(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        self.open = match route {
            Route::Document(id) => match self.open.take() {
                Some(open) if open.read(cx).id() == id => Some(open),
                _ => Some(cx.new(|cx| DocumentView::new(id.clone(), window, cx))),
            },
            _ => None,
        };
        cx.notify();
    }
}

fn issue(summary: &Summary) -> Option<&Issue> {
    match &summary.fields {
        Fields::Issue(issue) => Some(issue),
        _ => None,
    }
}

/// Every word has to occur somewhere on the card: in the title, the number, the key, a tag or a repository.
fn matches(summary: &Summary, words: &str, tag_names: &[String]) -> bool {
    let Some(issue) = issue(summary) else { return false };
    let mut text = format!("{} {} {}", summary.title, summary.id, issue.key.as_deref().unwrap_or_default());
    for more in issue.repos.iter().chain(tag_names) {
        text.push(' ');
        text.push_str(more);
    }
    let text = text.to_lowercase();
    words.to_lowercase().split_whitespace().all(|word| text.contains(word))
}

impl Issues {
    fn found(&self, cx: &App) -> Vec<Summary> {
        let words = self.filter.read(cx).value();
        let tag_names = |summary: &Summary| -> Vec<String> {
            summary.tags.iter().filter_map(|id| Data::summary(id, cx)).map(|tag| tag.title.clone()).collect()
        };
        let mut found: Vec<Summary> =
            Data::all(Kind::Issue, cx).iter().filter(|it| matches(it, &words, &tag_names(it))).cloned().collect();
        // Urgent ones first. Within that the order of the list stays: changed last, shown first.
        found.sort_by_key(|summary| std::cmp::Reverse(issue(summary).map(|issue| issue.priority)));
        found
    }

    fn render_card(&self, summary: &Summary, cx: &App) -> impl IntoElement + use<> {
        let Some(issue) = issue(summary) else { return div().into_any_element() };
        let id = summary.id.clone();
        let dragged = Dragged { id: id.clone(), rev: summary.rev, title: name(summary).into() };
        let mark = parts::priority_mark(issue.priority, cx);
        let tags = parts::tags(&summary.tags, cx);
        let foot = h_flex()
            .gap_2()
            .child(parts::dim(issue.key.clone().unwrap_or_else(|| id.to_string()), cx))
            .children((!issue.repos.is_empty()).then(|| parts::dim(issue.repos.join(", "), cx).min_w_0().truncate()));
        div()
            .id(SharedString::from(format!("card-{id}")))
            .on_drag(dragged, |dragged, _, _, cx| {
                let dragged = dragged.clone();
                cx.new(|_| dragged)
            })
            .child(
                Button::new(SharedString::from(id.to_string()))
                    .w_full()
                    .h_auto()
                    .p_2()
                    .justify_start()
                    .accessibility_label(name(summary))
                    .child(
                        v_flex()
                            .w_full()
                            .gap_1p5()
                            .items_start()
                            .child(
                                h_flex()
                                    .w_full()
                                    .items_start()
                                    .gap_1p5()
                                    .child(
                                        div().flex_1().min_w_0().text_left().whitespace_normal().child(name(summary)),
                                    )
                                    .children(mark),
                            )
                            .when(!tags.is_empty(), |this| this.child(h_flex().flex_wrap().gap_1().children(tags)))
                            .child(foot),
                    )
                    .on_click(move |_, _, cx| go(Route::to(&id), cx)),
            )
            .into_any_element()
    }

    fn render_board(&self, issues: &[Summary], cx: &mut Context<Self>) -> impl IntoElement {
        let columns = Status::ALL.into_iter().map(|status| {
            let cards: Vec<_> =
                issues.iter().filter(|summary| issue(summary).is_some_and(|issue| issue.status == status)).collect();
            v_flex()
                .id(parts::status_label(status))
                .flex_1()
                .min_w(rems(11.))
                .h_full()
                .rounded(cx.theme().radius_lg)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().group_box)
                .drag_over::<Dragged>(|style, _, _, cx| style.border_color(cx.theme().primary))
                .on_drop(cx.listener(move |_, dragged: &Dragged, window, cx| move_to(dragged, status, window, cx)))
                .child(
                    h_flex()
                        .p_3()
                        .gap_2()
                        .child(Icon::new(parts::status_icon(status)).small().text_color(cx.theme().muted_foreground))
                        .child(parts::heading(parts::status_label(status)))
                        .child(parts::dim(cards.len().to_string(), cx)),
                )
                .child(
                    div().flex_1().min_h_0().overflow_y_scrollbar().child(
                        v_flex()
                            .px_2()
                            .pb_2()
                            .gap_2()
                            .children(cards.into_iter().map(|card| self.render_card(card, cx)).collect::<Vec<_>>()),
                    ),
                )
        });
        // A narrow window scrolls sideways, so that no column is out of reach.
        div()
            .id("board-columns")
            .size_full()
            .overflow_x_scroll()
            .child(h_flex().h_full().min_w_full().items_stretch().gap_3().children(columns.collect::<Vec<_>>()))
    }

    fn render_list(&self, issues: &[Summary], cx: &App) -> impl IntoElement + use<> {
        let rows = issues.iter().filter_map(|summary| {
            let issue = issue(summary)?;
            let id = summary.id.clone();
            let detail = format!("{id}, changed {}", format::when(summary.updated));
            Some(
                h_flex()
                    .gap_2()
                    .child(Icon::new(parts::status_icon(issue.status)).small().text_color(cx.theme().muted_foreground))
                    .child(div().w(rems(6.5)).flex_none().child(parts::dim(parts::status_label(issue.status), cx)))
                    .child(div().w_4().flex_none().children(parts::priority_mark(issue.priority, cx)))
                    .child(
                        div().flex_1().min_w_0().child(
                            parts::row(SharedString::from(id.to_string()), name(summary), Some(detail.into()), cx)
                                .on_click(move |_, _, cx| go(Route::to(&id), cx)),
                        ),
                    )
                    .child(h_flex().gap_1().flex_none().children(parts::tags(&summary.tags, cx))),
            )
        });
        let rows: Vec<_> = rows.collect();
        div().size_full().overflow_y_scrollbar().child(v_flex().gap_0p5().children(rows))
    }
}

pub fn create(window: &mut Window, cx: &mut App) {
    ask_title("New issue", "What should be done?", Fields::Issue(Issue::default()), window, cx);
}

fn move_to(dragged: &Dragged, status: Status, window: &mut Window, cx: &mut App) {
    let fields = Map::from_iter([("status".to_owned(), json!(status))]);
    let update = Update { id: dragged.id.clone(), base: dragged.rev, patch: Patch { fields, ..Patch::default() } };
    tell_refusal(ask(&update, cx), window, cx);
}

impl Render for Issues {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(open) = &self.open {
            return open.clone().into_any_element();
        }
        let query = Data::of(cx).issues.read(cx);
        if query.reply().is_none() {
            return parts::waiting(query.problem(), cx);
        }
        let issues = self.found(cx);
        let as_list = Preferences::of(cx).issues_as_list;
        let view = |id: &'static str, label: &'static str, icon: IconName, list: bool| {
            Button::new(id)
                .small()
                .ghost()
                .icon(icon)
                .label(label)
                .selected(as_list == list)
                .on_click(move |_, _, cx| Preferences::change(cx, |preferences| preferences.issues_as_list = list))
        };
        let bar = h_flex()
            .gap_2()
            .child(div().text_2xl().font_semibold().child("Issues"))
            .child(div().flex_1())
            .child(Input::new(&self.filter).small().cleanable(true).aria_label("Filter").w(rems(20.)))
            .child(view("board", "Board", IconName::SquareKanban, false))
            .child(view("list", "List", IconName::List, true))
            .child(Button::new("new").small().icon(IconName::Plus).label("New issue…").on_click(|_, window, cx| {
                create(window, cx);
            }));
        let content = if issues.is_empty() && as_list {
            parts::nothing("No issues", "Create one, or change the filter.").into_any_element()
        } else if as_list {
            self.render_list(&issues, cx).into_any_element()
        } else {
            self.render_board(&issues, cx).into_any_element()
        };
        v_flex().size_full().p_6().gap_4().child(bar).child(div().flex_1().min_h_0().child(content)).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // gpui brings a `test` of its own, for tests with a window.
    use std::prelude::v1::test;
    use workspace_api::{Role, documents::Priority};

    #[test]
    fn the_filter_finds_every_part_of_a_card() {
        let issue = Issue {
            status: Status::Doing,
            priority: Priority::High,
            repos: vec!["backend".to_owned()],
            key: Some("SHOP-142".to_owned()),
        };
        let summary = Summary {
            id: "issue-12".parse().unwrap(),
            rev: 1,
            title: "Login times out".to_owned(),
            fields: Fields::Issue(issue),
            tags: Vec::new(),
            archived: false,
            updated: 0,
            by: Role::Owner,
        };
        let tags = ["Urgent fix".to_owned()];
        for found in ["", "login", "LOGIN backend", "shop-142", "issue-12", "urgent times"] {
            assert!(matches(&summary, found, &tags), "{found}");
        }
        for missing in ["logout", "login frontend"] {
            assert!(!matches(&summary, missing, &tags), "{missing}");
        }
    }
}
