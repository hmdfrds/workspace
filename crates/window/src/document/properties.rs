//! What only one kind of document has: an issue's status, a page's parent, the issue of a plan, and what the AI is asked
//! about it (R1, R2, R4).
//!
//! Proof: `tests/window.rs`, `what_is_typed_is_kept` and `the_chat_is_beside_every_page`.

use super::DocumentView;
use crate::{
    change,
    data::Data,
    features::chat,
    parts::{self, footer},
    route,
};
use gpui_kit::{
    assets::IconName,
    component::{
        Icon, Sizable as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{Input, InputState},
        menu::{DropdownMenu as _, PopupMenu, PopupMenuItem},
        v_flex,
    },
    *,
};
use serde_json::{Value, json};
use workspace_api::documents::{DocId, Fields, Issue, Kind, Page, Patch, Priority, Status};

pub fn icon(kind: Kind) -> IconName {
    match kind {
        Kind::Issue => IconName::SquareKanban,
        Kind::Page => IconName::BookOpen,
        Kind::Day => IconName::NotebookPen,
        Kind::Plan => IconName::ListChecks,
        Kind::Approval => IconName::BadgeCheck,
        Kind::Tag => IconName::Tag,
        Kind::Settings => IconName::Settings,
    }
}

/// The button that brings the AI in, and the beginning of the message it puts into the chat. Firda ends it and sends it
/// (R4, R9), so nothing starts by a click alone.
fn request(id: &DocId, fields: &Fields) -> (&'static str, String) {
    match fields {
        Fields::Day => ("Make issues from this", format!("Read [[{id}]] and make issues for what has to be done. ")),
        Fields::Issue(Issue { status: Status::Backlog | Status::Todo, .. }) => {
            ("Give to the AI", format!("Work on [[{id}]]. "))
        }
        _ => ("Ask about this", format!("About [[{id}]]: ")),
    }
}

type Act = Box<dyn Fn(&mut DocumentView, &mut Window, &mut Context<DocumentView>)>;
/// One line of a menu that changes a document: its name, whether it is the current value, and what it does.
type Choice = (SharedString, bool, Act);

fn field(name: &'static str, value: Value) -> Act {
    Box::new(move |view, window, cx| view.patch_field(name, value.clone(), window, cx))
}

impl DocumentView {
    /// A button that shows the value and opens the choices. They are made when the menu opens, so they are current.
    fn chooser<F: Fn(&App) -> Vec<Choice> + 'static>(
        &self,
        id: &'static str,
        label: String,
        icon: IconName,
        choices: F,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<F> {
        let view = cx.entity().downgrade();
        Button::new(id).small().outline().icon(Icon::new(icon)).label(label).dropdown_menu(
            move |menu: PopupMenu, _: &mut Window, cx: &mut Context<PopupMenu>| {
                choices(cx).into_iter().fold(menu.scrollable(true), |menu, (label, checked, choose)| {
                    let view = view.clone();
                    menu.item(PopupMenuItem::new(label).checked(checked).on_click(move |_, window, cx| {
                        let _ = view.update(cx, |view, cx| choose(view, window, cx));
                    }))
                })
            },
        )
    }

    /// Not for an empty note, which has nothing to ask about.
    pub(super) fn render_request(&self, cx: &App) -> Option<Button> {
        let document = &self.reply(cx)?.document;
        if document.fields == Fields::Day && document.body.trim().is_empty() {
            return None;
        }
        let (label, start) = request(&document.id, &document.fields);
        let button = Button::new("request").small().ghost().icon(IconName::MessageSquare).label(label);
        Some(button.on_click(move |_, _, cx| chat::mention(start.clone(), cx)))
    }

    pub(super) fn render_properties(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let Some(document) = self.reply(cx).map(|opened| opened.document.clone()) else { return div() };
        let row = h_flex().flex_wrap().gap_2();
        let row = match document.fields {
            Fields::Issue(issue) => self.issue_properties(row, issue, cx),
            Fields::Page(page) => row.child(self.parent_chooser(&page, cx)),
            Fields::Plan(plan) => row.children(plan.issue.map(|issue| {
                let title = Data::summary(&issue, cx).map_or(issue.to_string(), |summary| summary.title.clone());
                Button::new("issue")
                    .small()
                    .outline()
                    .icon(icon(Kind::Issue))
                    .label(title)
                    .on_click(move |_, _, cx| route::go(route::Route::to(&issue), cx))
            })),
            Fields::Day | Fields::Approval(_) | Fields::Tag(_) | Fields::Settings(_) => row,
        };
        row.child(self.tag_chooser(document.tags.clone(), cx)).children(parts::tags(&document.tags, cx))
    }

    fn issue_properties(&self, row: Div, issue: Issue, cx: &mut Context<Self>) -> Div {
        let Issue { status, priority, repos, key } = issue;
        let statuses = move |_: &App| {
            let choice = |it: Status| (parts::status_label(it).into(), it == status, field("status", json!(it)));
            Status::ALL.into_iter().map(choice).collect()
        };
        let priorities = move |_: &App| {
            let all = [Priority::Urgent, Priority::High, Priority::Normal, Priority::Low];
            let choice =
                |it: Priority| (parts::priority_label(it).into(), it == priority, field("priority", json!(it)));
            all.into_iter().map(choice).collect()
        };
        let label = if repos.is_empty() { "Repositories".to_owned() } else { repos.join(", ") };
        let choose_repos = move |cx: &App| {
            let known = Data::of(cx).repos.read(cx).reply().cloned().unwrap_or_default();
            let mut names: Vec<String> = known.into_iter().map(|state| state.repo.name).collect();
            names.extend(repos.iter().filter(|name| !names.contains(name)).cloned().collect::<Vec<_>>());
            let choice = |name: String| {
                let has = repos.contains(&name);
                let mut next = repos.clone();
                if has {
                    next.retain(|other| *other != name)
                } else {
                    next.push(name.clone())
                }
                (name.into(), has, field("repos", json!(next)))
            };
            names.into_iter().map(choice).collect()
        };
        row.child(self.chooser(
            "status",
            parts::status_label(status).to_owned(),
            parts::status_icon(status),
            statuses,
            cx,
        ))
        .child(self.chooser("priority", parts::priority_label(priority).to_owned(), IconName::Flag, priorities, cx))
        .child(self.chooser("repositories", label, IconName::GitBranch, choose_repos, cx))
        .child(
            Button::new("key")
                .small()
                .outline()
                .icon(IconName::Hash)
                .label(key.clone().unwrap_or_else(|| "Key…".to_owned()))
                .tooltip("Its number in another tracker, such as SHOP-142. It connects branches to this issue.")
                .on_click(cx.listener(move |_, _, window, cx| ask_key(key.as_deref(), window, cx))),
        )
    }

    /// What was done for an issue, in every repository.
    pub(super) fn render_changes(&self, cx: &App) -> Option<Div> {
        let works = Data::of(cx).changes.read(cx).reply()?;
        let mut parts =
            works.iter().filter(|work| work.issues.contains(self.id())).flat_map(|work| &work.parts).peekable();
        parts.peek()?;
        let rows = parts.map(|part| change::row(part, false, cx));
        Some(v_flex().gap_1().child(parts::heading("Changes")).children(rows))
    }

    fn parent_chooser(&self, page: &Page, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let current = page.parent.clone();
        let title = current.as_ref().and_then(|id| Data::summary(id, cx)).map(|parent| format!("In {}", parent.title));
        let own = self.id().clone();
        let choices = move |cx: &App| {
            let mut choices: Vec<Choice> =
                vec![("No parent page".into(), current.is_none(), field("parent", Value::Null))];
            for page in Data::all(Kind::Page, cx).iter().filter(|page| !is_inside(&page.id, &own, cx)) {
                let chosen = current.as_ref() == Some(&page.id);
                choices.push((page.title.clone().into(), chosen, field("parent", json!(page.id))));
            }
            choices
        };
        self.chooser("parent", title.unwrap_or_else(|| "No parent page".to_owned()), IconName::FolderTree, choices, cx)
    }

    fn tag_chooser(&self, tags: Vec<DocId>, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let choices = move |cx: &App| {
            let mut choices: Vec<Choice> = Vec::new();
            for tag in Data::all(Kind::Tag, cx) {
                let has = tags.contains(&tag.id);
                let mut next: Vec<String> = tags.iter().map(ToString::to_string).collect();
                if has {
                    next.retain(|id| *id != tag.id.as_str())
                } else {
                    next.push(tag.id.to_string())
                }
                choices.push((
                    tag.title.clone().into(),
                    has,
                    Box::new(move |view, window, cx| {
                        view.patch(Patch { tags: Some(next.clone()), ..Patch::default() }, window, cx);
                    }),
                ));
            }
            choices.push(("Edit tags…".into(), false, Box::new(|_, _, cx| route::go(route::Route::Settings, cx))));
            choices
        };
        self.chooser("tags", "Tags".to_owned(), IconName::Tag, choices, cx)
    }
}

/// Whether `page` is `other` or somewhere below it. A page below itself would disappear from the tree.
fn is_inside(page: &DocId, other: &DocId, cx: &App) -> bool {
    let mut at = Some(page.clone());
    // As many steps as there are pages, in case a circle was written by an older version.
    for _ in 0..=Data::all(Kind::Page, cx).len() {
        match at {
            None => return false,
            Some(id) if id == *other => return true,
            Some(id) => {
                at = Data::summary(&id, cx).and_then(|summary| match &summary.fields {
                    Fields::Page(page) => page.parent.clone(),
                    _ => None,
                });
            }
        }
    }
    true
}

fn ask_key(key: Option<&str>, window: &mut Window, cx: &mut Context<DocumentView>) {
    let input = cx.new(|cx| {
        InputState::new(window, cx).placeholder("SHOP-142").default_value(key.unwrap_or_default().to_owned())
    });
    let view = cx.entity().downgrade();
    window.open_dialog(cx, move |dialog, _, _| {
        let (input, view) = (input.clone(), view.clone());
        dialog
            .title("Key in another tracker")
            .child(Input::new(&input).aria_label("Key"))
            .on_ok(move |_, window, cx| {
                let key = input.read(cx).value().trim().to_owned();
                let key = if key.is_empty() { Value::Null } else { json!(key) };
                let _ = view.update(cx, |view, cx| view.patch_field("key", key, window, cx));
                true
            })
            .footer(footer("Save"))
    });
}
