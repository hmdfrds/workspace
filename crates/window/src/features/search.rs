//! One field that finds everything (R6), goes to every page, and hands to the AI what no search can answer.

use super::{chat, issues, pages, wiki};
use crate::{
    backend::ask,
    document, format,
    route::{Route, go},
};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, IndexPath, Sizable as _, WindowExt as _,
        command::{Command, CommandGroup, CommandItem, CommandState},
        h_flex, v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use std::ops::Range;
use workspace_api::documents::{Hit, Kind, Place, Search};

/// More than one screen of them means that the words were too general.
const HITS: u32 = 40;

#[derive(Clone)]
enum Action {
    Go(Route),
    NewIssue,
    NewPage,
    Ask(String),
}

#[derive(Clone)]
struct Item {
    icon: IconName,
    title: SharedString,
    detail: SharedString,
    /// Which parts of the detail are the words that were searched.
    found: Vec<Range<usize>>,
    action: Action,
}

struct Group {
    label: &'static str,
    items: Vec<Item>,
}

struct Palette {
    command: Entity<CommandState>,
    groups: Vec<Group>,
    /// Dropped when the next letter is typed, so that a late answer cannot replace a newer one.
    searching: Option<Task<()>>,
}

pub fn open(window: &mut Window, cx: &mut App) {
    let palette = cx.new(|cx| Palette {
        command: cx.new(|cx| CommandState::new(window, cx)),
        groups: vec![commands("")],
        searching: None,
    });
    let command = palette.read(cx).command.clone();
    window.open_dialog(cx, move |dialog, window, _| {
        let palette = palette.clone();
        let width = rems(44.).to_pixels(window.rem_size());
        dialog.close_button(false).p_0().w(width).content(move |content, _, _| content.child(palette.clone()))
    });
    window.defer(cx, move |window, cx| command.read(cx).focus_handle(cx).focus(window, cx));
}

/// Pages and things to do whose name fits the words.
fn commands(words: &str) -> Group {
    let item = |icon: IconName, title: &str, action: Action| Item {
        icon,
        title: title.to_owned().into(),
        detail: SharedString::default(),
        found: Vec::new(),
        action,
    };
    let mut items: Vec<_> = pages().map(|page| item(page.icon, page.label, Action::Go(page.route.clone()))).collect();
    items.push(item(IconName::Plus, "New issue…", Action::NewIssue));
    items.push(item(IconName::Plus, "New page…", Action::NewPage));
    let words = words.to_lowercase();
    items.retain(|item| item.title.to_lowercase().contains(&words));
    Group { label: "Go to", items }
}

/// What was found, by where it is. The order of the groups is the order in which people look.
fn group(hits: Vec<Hit>) -> Vec<Group> {
    const LABELS: [&str; 7] = ["Issues", "Wiki", "Changes", "Daily notes", "Plans", "Approvals", "Chat"];
    let mut groups: Vec<_> = LABELS.into_iter().map(|label| Group { label, items: Vec::new() }).collect();
    for hit in hits {
        let (place, icon) = match &hit.place {
            Place::Document(id) => (
                match id.kind() {
                    Kind::Issue => 0,
                    Kind::Day => 3,
                    Kind::Plan => 4,
                    Kind::Approval => 5,
                    Kind::Page | Kind::Tag | Kind::Settings => 1,
                },
                document::icon(id.kind()),
            ),
            Place::Change { .. } => (2, IconName::GitCompareArrows),
            Place::Message(_) => (6, IconName::MessageSquare),
        };
        let title = match &hit.place {
            Place::Document(id) if id.kind() == Kind::Day => format::day(id.short()),
            Place::Document(id) if hit.title.trim().is_empty() => id.to_string(),
            Place::Message(_) => format!("Chat, {}", format::when(hit.time)),
            _ => hit.title,
        };
        let (detail, found) = marked(&hit.passage);
        let action = Action::Go(hit.place.into());
        groups[place].items.push(Item { icon, title: title.into(), detail: detail.into(), found, action });
    }
    groups
}

/// The passage as one line without its marks, and where the marked words are in it.
fn marked(passage: &str) -> (String, Vec<Range<usize>>) {
    let mut text = String::with_capacity(passage.len());
    let mut found = Vec::new();
    let mut start = None;
    for letter in passage.chars() {
        match letter {
            '\u{2}' => start = Some(text.len()),
            '\u{3}' => found.extend(start.take().map(|start| start..text.len())),
            '\n' | '\r' | '\t' => text.push(' '),
            letter => text.push(letter),
        }
    }
    (text, found)
}

impl Palette {
    fn search(&mut self, words: &str, cx: &mut Context<Self>) {
        let words = words.trim().to_owned();
        if words.is_empty() {
            self.searching = None;
            self.groups = vec![commands("")];
            cx.notify();
            return;
        }
        // The last results stay until the new ones are there, so nothing flickers while typing.
        let answer = ask(&Search { text: words.clone(), limit: HITS }, cx);
        self.searching = Some(cx.spawn(async move |this, cx| {
            let hits = answer.await.unwrap_or_default();
            let _ = this.update(cx, |this, cx| {
                let mut groups = group(hits);
                groups.push(commands(&words));
                groups.push(Group {
                    label: "Ask",
                    items: vec![Item {
                        icon: IconName::MessageSquare,
                        title: "Ask the AI".into(),
                        detail: words.clone().into(),
                        found: Vec::new(),
                        action: Action::Ask(words),
                    }],
                });
                groups.retain(|group| !group.items.is_empty());
                this.groups = groups;
                cx.notify();
            });
        }));
    }

    fn choose(&mut self, at: IndexPath, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.groups.get(at.section).and_then(|group| group.items.get(at.row)) else { return };
        let action = item.action.clone();
        window.close_dialog(cx);
        // After the palette is gone, because two of them open the next dialog or move the cursor.
        window.defer(cx, move |window, cx| match action {
            Action::Go(route) => go(route, cx),
            Action::NewIssue => issues::create(window, cx),
            Action::NewPage => wiki::create(None, window, cx),
            Action::Ask(words) => chat::mention(words, cx),
        });
    }
}

fn render_item(item: &Item, cx: &App) -> impl IntoElement + use<> {
    let bold = HighlightStyle {
        font_weight: Some(FontWeight::SEMIBOLD),
        color: Some(cx.theme().foreground),
        ..HighlightStyle::default()
    };
    let detail =
        StyledText::new(item.detail.clone()).with_highlights(item.found.iter().cloned().map(|range| (range, bold)));
    h_flex().w_full().gap_3().child(Icon::new(item.icon).small().text_color(cx.theme().muted_foreground)).child(
        v_flex()
            .flex_1()
            .min_w_0()
            .child(div().truncate().child(item.title.clone()))
            .when(!item.detail.is_empty(), |this| {
                this.child(div().truncate().text_sm().text_color(cx.theme().muted_foreground).child(detail))
            }),
    )
}

impl Render for Palette {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (query, confirm) = (cx.weak_entity(), cx.weak_entity());
        let command = Command::new(&self.command)
            .bordered(false)
            // The backend searched already, over texts that are not here.
            .filterable(false)
            .placeholder("Search issues, wiki, notes, changes and the chat")
            .aria_label("Search everything")
            .max_h(rems(28.))
            .on_query(move |words, _, cx| {
                let _ = query.update(cx, |this, cx| this.search(words, cx));
            })
            .on_confirm(move |at, window, cx| {
                let _ = confirm.update(cx, |this, cx| this.choose(at, window, cx));
            });
        self.groups.iter().fold(command, |command, group| {
            let items = group.items.iter().map(|item| {
                let row = item.clone();
                CommandItem::new().label(item.title.clone()).child(move |_, cx| render_item(&row, cx))
            });
            command.group(CommandGroup::new().label(group.label).items(items))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // gpui brings a `test` of its own, for tests with a window.
    use std::prelude::v1::test;

    #[test]
    fn the_searched_words_are_found_in_the_passage() {
        let (text, found) = marked("the \u{2}login\u{3} é\n\u{2}cookie\u{3} expires");
        assert_eq!(text, "the login é cookie expires");
        assert_eq!(found.iter().map(|range| &text[range.clone()]).collect::<Vec<_>>(), ["login", "cookie"]);
    }

    #[test]
    fn results_stand_with_their_kind() {
        let hit = |place: Place, title: &str| Hit { place, title: title.to_owned(), passage: String::new(), time: 0 };
        let groups = group(vec![
            hit(Place::Message("msg_1".to_owned()), "Chat"),
            hit(Place::Document("page-1".parse().unwrap()), "Login"),
            hit(Place::Document("issue-1".parse().unwrap()), ""),
        ]);
        let shown: Vec<_> = groups
            .iter()
            .flat_map(|group| group.items.iter().map(move |item| format!("{}: {}", group.label, item.title)))
            .collect();
        assert_eq!(shown[..2], ["Issues: issue-1", "Wiki: Login"]);
        assert!(shown[2].starts_with("Chat: Chat, "));
    }

    #[test]
    fn a_page_is_found_by_a_part_of_its_name() {
        let names: Vec<_> = commands("iss").items.into_iter().map(|item| item.title).collect();
        assert_eq!(names, ["Issues", "New issue…"]);
    }
}
