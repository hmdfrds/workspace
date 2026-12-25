//! What the workspace has to know: the folder with the repositories, the release branches, opencode, the tags, and how
//! the window looks (R5, R10, L3). The first page Firda sees, and rarely seen again.
//!
//! Proof: the tests below.

use super::{Page, chat};
use crate::{
    backend::ask,
    data::Data,
    document::tell_refusal,
    format,
    parts::{self, footer},
    preferences::{Appearance, Preferences},
    route::Route,
};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, Selectable as _, Sizable as _, StyledExt as _, WindowExt as _,
        button::{Button, ButtonGroup, ButtonVariants as _},
        h_flex,
        input::{Input, InputEvent, InputState},
        menu::{DropdownMenu as _, PopupMenuItem},
        scroll::ScrollableElement as _,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use serde_json::{Map, Value, json};
use workspace_api::{
    chat::Link,
    documents::{Color, Create, DocId, Fields, Kind, Patch, Settings, Summary, Tag, Update},
};

/// One setting that is a line of text.
struct Line {
    name: &'static str,
    label: &'static str,
    help: &'static str,
    placeholder: &'static str,
    read: fn(&Settings) -> String,
    /// What is saved, or what is wrong with the text.
    write: fn(&str) -> Result<Value, &'static str>,
}

/// An empty text means that there is no such thing.
fn optional(text: &str) -> Result<Value, &'static str> {
    Ok(if text.is_empty() { Value::Null } else { json!(text) })
}

const LINES: [Line; 5] = [
    Line {
        name: "root",
        label: "Folder with your repositories",
        help: "Every git repository in it is read, also in folders below. Nothing in them is changed.",
        placeholder: "/home/you/projects",
        read: |settings| settings.root.clone(),
        write: |text| Ok(json!(text)),
    },
    Line {
        name: "branches",
        label: "Release branches",
        help: "Branches a change may have to reach besides the main one, separated by commas.",
        placeholder: "release-9, release-8",
        read: |settings| settings.branches.join(", "),
        write: |text| Ok(json!(names(text))),
    },
    Line {
        name: "read_since",
        label: "Ask me to read risky changes since",
        help: "Older ones are shown and never wait for you.",
        placeholder: "2026-12-24",
        read: |settings| {
            if settings.read_since == 0 { String::new() } else { format::seconds_to_day(settings.read_since) }
        },
        write: |text| match text {
            "" => Ok(json!(0)),
            text => format::day_to_seconds(text).map(|time| json!(time)).ok_or("Write the day like this: 2026-12-24"),
        },
    },
    Line {
        name: "backup_folder",
        label: "Second place for the daily copy",
        help: "The workspace copies its data every day beside itself. A copy on another disk survives this one.",
        placeholder: "Optional",
        read: |settings| settings.backup_folder.clone().unwrap_or_default(),
        write: optional,
    },
    Line {
        name: "opencode",
        label: "opencode program",
        help: "Only needed when it is not found by itself.",
        placeholder: "Optional",
        read: |settings| settings.opencode.clone().unwrap_or_default(),
        write: optional,
    },
];

fn names(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for name in text.split([',', ' ']).map(str::trim).filter(|name| !name.is_empty()) {
        if !names.iter().any(|known| known == name) {
            names.push(name.to_owned());
        }
    }
    names
}

pub struct SettingsPage {
    inputs: Vec<Entity<InputState>>,
    /// What is wrong with a line, by its place in [`LINES`].
    problems: [Option<&'static str>; LINES.len()],
    _subscriptions: Vec<Subscription>,
}

impl Page for SettingsPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let inputs: Vec<_> =
            LINES.iter().map(|line| cx.new(|cx| InputState::new(window, cx).placeholder(line.placeholder))).collect();
        let data = Data::of(cx);
        let (settings, repos, tags) = (data.settings.clone(), data.repos.clone(), data.tags.clone());
        let mut subscriptions = vec![
            cx.observe_in(&settings, window, |this, _, window, cx| this.read(window, cx)),
            cx.observe(&repos, |_, _, cx| cx.notify()),
            cx.observe(&tags, |_, _, cx| cx.notify()),
            cx.observe(&chat::state(cx), |_, _, cx| cx.notify()),
        ];
        subscriptions.extend(inputs.iter().enumerate().map(|(place, input)| {
            cx.subscribe_in(input, window, move |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    this.save_line(place, window, cx);
                }
            })
        }));
        let mut page = Self { inputs, problems: Default::default(), _subscriptions: subscriptions };
        page.read(window, cx);
        page
    }

    fn open(&mut self, _: &Route, _: &mut Window, _: &mut Context<Self>) {}
}

/// Writes one setting. The first one that is written makes the document.
fn save(name: &'static str, value: Value, window: &mut Window, cx: &mut App) {
    let current = Data::settings(cx).map(|(summary, _)| (summary.id.clone(), summary.rev));
    let mut fields = Map::from_iter([(name.to_owned(), value)]);
    let Some((id, base)) = current else {
        // Everything from before the workspace counts as known. Otherwise the first thing it does is ask Firda to read
        // the history of all repositories.
        fields.entry("read_since").or_insert_with(|| json!(jiff::Timestamp::now().as_second()));
        let Ok(settings) = serde_json::from_value::<Settings>(Value::Object(fields)) else { return };
        let fields = Fields::Settings(settings);
        let create = Create { title: "Settings".to_owned(), body: String::new(), fields, tags: Vec::new(), id: None };
        return tell_refusal(ask(&create, cx), window, cx);
    };
    tell_refusal(ask(&Update { id, base, patch: Patch { fields, ..Patch::default() } }, cx), window, cx);
}

impl SettingsPage {
    /// Shows what is saved, except in the line that is being typed.
    fn read(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let settings = Data::settings(cx).map(|(_, settings)| settings.clone()).unwrap_or_default();
        for (line, input) in LINES.iter().zip(&self.inputs) {
            let text = (line.read)(&settings);
            let is_typing = input.read(cx).focus_handle(cx).is_focused(window);
            if !is_typing && input.read(cx).value() != text.as_str() {
                input.update(cx, |input, cx| input.set_value(text, window, cx));
            }
        }
        cx.notify();
    }

    fn save_line(&mut self, place: usize, window: &mut Window, cx: &mut Context<Self>) {
        let line = &LINES[place];
        let text = self.inputs[place].read(cx).value().trim().to_owned();
        let saved = Data::settings(cx).map(|(_, settings)| settings.clone()).unwrap_or_default();
        self.problems[place] = None;
        if text != (line.read)(&saved) {
            match (line.write)(&text) {
                Ok(value) => save(line.name, value, window, cx),
                Err(problem) => self.problems[place] = Some(problem),
            }
        }
        cx.notify();
    }

    fn render_line(&self, place: usize, cx: &mut Context<Self>) -> Div {
        let line = &LINES[place];
        v_flex()
            .gap_1()
            .child(parts::heading(line.label))
            .child(
                h_flex()
                    .gap_2()
                    .child(Input::new(&self.inputs[place]).aria_label(line.label).max_w(rems(36.)))
                    .when(line.name == "root", |this| {
                        this.child(Button::new("browse").label("Browse…").on_click(cx.listener(
                            move |_, _, window, cx| {
                                Self::browse(window, cx);
                            },
                        )))
                    })
                    .when(line.name == "branches", |this| this.children(render_known_branches(cx))),
            )
            .children(self.problems[place].map(|problem| div().text_sm().text_color(cx.theme().danger).child(problem)))
            .child(parts::dim(line.help, cx))
    }

    fn browse(window: &mut Window, cx: &mut Context<Self>) {
        let options = PathPromptOptions { files: false, directories: true, multiple: false, prompt: None };
        let chosen = cx.prompt_for_paths(options);
        cx.spawn_in(window, async move |_, cx| {
            if let Ok(Ok(Some(paths))) = chosen.await
                && let Some(path) = paths.first()
            {
                let path = json!(path.to_string_lossy());
                let _ = cx.update(|window, cx| save("root", path, window, cx));
            }
        })
        .detach();
    }

    fn render_repos(cx: &App) -> Div {
        let query = Data::of(cx).repos.read(cx);
        let has_root = Data::settings(cx).is_some_and(|(_, settings)| !settings.root.is_empty());
        let repos = query.reply().map_or(&[][..], Vec::as_slice);
        let rows = repos.iter().map(|state| {
            let detail = match (&state.problem, state.fetched) {
                (Some(problem), _) => problem.clone(),
                (None, Some(time)) => format!("last git fetch {}", format::when_seconds(time)),
                (None, None) => "never fetched here".to_owned(),
            };
            let main = state.main.as_deref().unwrap_or("no main branch").to_owned();
            h_flex()
                .gap_3()
                .child(Icon::new(IconName::GitBranch).small().text_color(cx.theme().muted_foreground))
                .child(div().w(rems(14.)).flex_none().truncate().child(state.repo.name.clone()))
                .child(div().w(rems(10.)).flex_none().truncate().child(main))
                .child(parts::dim(detail, cx).flex_1().min_w_0().truncate())
        });
        let rows: Vec<_> = rows.collect();
        let is_empty = rows.is_empty();
        let problem = query.problem().cloned();
        v_flex()
            .gap_1()
            .when(has_root, |this| {
                this.child(parts::heading(format::count(rows.len(), "repository").replace("ys", "ies")))
            })
            .children(rows)
            .when(has_root && is_empty && problem.is_none(), |this| {
                this.child(parts::dim("No git repository was found in this folder.", cx))
            })
            .children(problem.map(|problem| parts::trouble(&problem, cx)))
    }

    fn render_opencode(cx: &App) -> Div {
        let chat = chat::state(cx);
        let link = &chat.read(cx).state.link;
        let (text, action) = match link {
            Link::NotSetUp => ("Not connected. The chat and the AI's tools need it.".to_owned(), "Connect opencode…"),
            Link::Down { why } => (format!("It does not answer. {why}"), "Set up again…"),
            Link::Loading => ("Connecting".to_owned(), "Set up again…"),
            Link::Live => ("Connected".to_owned(), "Set up again…"),
        };
        v_flex().gap_2().child(parts::heading("opencode")).child(
            h_flex()
                .gap_3()
                .child(parts::dim(text, cx).flex_1())
                .child(Button::new("set-up").label(action).on_click(|_, window, cx| chat::open_set_up(window, cx))),
        )
    }

    fn render_tags(cx: &App) -> Div {
        let tags = Data::all(Kind::Tag, cx);
        let rows = tags.iter().map(|tag| {
            let (renamed, archived) = (tag.clone(), tag.clone());
            let name = SharedString::from(tag.id.to_string());
            h_flex()
                .gap_2()
                .child(div().flex_1().child(h_flex().children(parts::tags(std::slice::from_ref(&tag.id), cx))))
                .child(render_color(tag))
                .child(
                    Button::new(SharedString::from(format!("rename-{name}")))
                        .small()
                        .ghost()
                        .label("Rename…")
                        .on_click(move |_, window, cx| name_tag(Some(renamed.clone()), window, cx)),
                )
                .child(
                    Button::new(SharedString::from(format!("archive-{name}")))
                        .small()
                        .ghost()
                        .label("Archive")
                        .on_click(move |_, window, cx| {
                            let patch = Patch { archived: Some(true), ..Patch::default() };
                            let update = Update { id: archived.id.clone(), base: archived.rev, patch };
                            tell_refusal(ask(&update, cx), window, cx);
                        }),
                )
        });
        v_flex()
            .gap_2()
            .max_w(rems(36.))
            .child(
                h_flex().child(parts::heading("Tags").flex_1()).child(
                    Button::new("new-tag")
                        .small()
                        .icon(IconName::Plus)
                        .label("New tag…")
                        .on_click(|_, window, cx| name_tag(None, window, cx)),
                ),
            )
            .children(rows)
            .child(parts::dim("One set for the whole workspace: issues, pages, notes and plans.", cx))
    }

    fn render_look(cx: &App) -> Div {
        let Preferences { appearance, text_size, .. } = *Preferences::of(cx);
        let look = |value: Appearance, label: &'static str| {
            Button::new(label)
                .label(label)
                .selected(appearance == value)
                .on_click(move |_, _, cx| Preferences::change(cx, |preferences| preferences.appearance = value))
        };
        let size = |value: f32| {
            Button::new(SharedString::from(format!("size-{value}")))
                .label(value.to_string())
                .selected((text_size - value).abs() < f32::EPSILON)
                .on_click(move |_, _, cx| Preferences::change(cx, |preferences| preferences.text_size = value))
        };
        v_flex()
            .gap_2()
            .child(parts::heading("Look"))
            .child(
                h_flex()
                    .gap_4()
                    .child(
                        ButtonGroup::new("appearance")
                            .outline()
                            .child(look(Appearance::Dark, "Dark"))
                            .child(look(Appearance::Light, "Light")),
                    )
                    .child(h_flex().gap_2().child(parts::dim("Text size", cx)).child(
                        ButtonGroup::new("text-size").outline().children(Preferences::TEXT_SIZES.into_iter().map(size)),
                    )),
            )
            .child(parts::dim("Only for this computer.", cx))
    }
}

/// The branches that are there, to choose from instead of typing.
fn render_known_branches(cx: &App) -> Option<impl IntoElement + use<>> {
    let mut known: Vec<String> =
        Data::of(cx).repos.read(cx).reply()?.iter().flat_map(|state| state.branches.clone()).collect();
    known.sort_unstable();
    known.dedup();
    (!known.is_empty()).then(|| {
        Button::new("known-branches").label("Choose").dropdown_caret(true).dropdown_menu(move |menu, _, cx| {
            let chosen = Data::settings(cx).map(|(_, settings)| settings.branches.clone()).unwrap_or_default();
            known.iter().fold(menu.scrollable(true), |menu, branch| {
                let has = chosen.contains(branch);
                let mut next = chosen.clone();
                if has {
                    next.retain(|other| other != branch)
                } else {
                    next.push(branch.clone())
                }
                menu.item(PopupMenuItem::new(branch.clone()).checked(has).on_click(move |_, window, cx| {
                    save("branches", json!(next), window, cx);
                }))
            })
        })
    })
}

fn render_color(tag: &Summary) -> impl IntoElement + use<> {
    let (id, rev) = (tag.id.clone(), tag.rev);
    let current = match &tag.fields {
        Fields::Tag(tag) => tag.color,
        _ => Color::default(),
    };
    Button::new(SharedString::from(format!("color-{id}")))
        .small()
        .ghost()
        .label(parts::color_label(current))
        .dropdown_caret(true)
        .dropdown_menu(move |menu, _, _| {
            Color::ALL.into_iter().fold(menu, |menu, color| {
                let id: DocId = id.clone();
                menu.item(PopupMenuItem::new(parts::color_label(color)).checked(color == current).on_click(
                    move |_, window, cx| {
                        let fields = Map::from_iter([("color".to_owned(), json!(color))]);
                        let patch = Patch { fields, ..Patch::default() };
                        tell_refusal(ask(&Update { id: id.clone(), base: rev, patch }, cx), window, cx);
                    },
                ))
            })
        })
}

/// Asks for the name of a new tag, or a new name for `tag`.
fn name_tag(tag: Option<Summary>, window: &mut Window, cx: &mut App) {
    let current = tag.as_ref().map(|tag| tag.title.clone()).unwrap_or_default();
    let name = cx.new(|cx| InputState::new(window, cx).placeholder("Name").default_value(current));
    let field = name.clone();
    let (title, action) = if tag.is_some() { ("Rename tag", "Rename") } else { ("New tag", "Create") };
    window.open_dialog(cx, move |dialog, _, _| {
        let (name, tag) = (field.clone(), tag.clone());
        dialog
            .title(title)
            .child(Input::new(&field).aria_label("Name"))
            .on_ok(move |_, window, cx| {
                let title = name.read(cx).value().trim().to_owned();
                if title.is_empty() {
                    return false;
                }
                match &tag {
                    Some(tag) => {
                        let patch = Patch { title: Some(title), ..Patch::default() };
                        tell_refusal(ask(&Update { id: tag.id.clone(), base: tag.rev, patch }, cx), window, cx);
                    }
                    None => {
                        // Different from the last one, so that two new tags can be told apart at once.
                        let color = Color::ALL[Data::all(Kind::Tag, cx).len() % Color::ALL.len()];
                        let fields = Fields::Tag(Tag { color });
                        let create = Create { title, body: String::new(), fields, tags: Vec::new(), id: None };
                        tell_refusal(ask(&create, cx), window, cx);
                    }
                }
                true
            })
            .footer(footer(action))
    });
    window.defer(cx, move |window, cx| name.update(cx, |name, cx| name.focus(window, cx)));
}

impl Render for SettingsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_new = Data::of(cx).settings.read(cx).reply().is_some_and(Vec::is_empty);
        let intro = "Choose the folder that holds your repositories. Everything else can wait.";
        let lines: Vec<_> = (0..LINES.len()).map(|place| self.render_line(place, cx)).collect();
        let mut lines = lines.into_iter();
        div().id("settings").size_full().overflow_y_scrollbar().child(
            v_flex()
                .p_6()
                .gap_8()
                .max_w(rems(60.))
                .child(
                    v_flex()
                        .gap_1()
                        .child(div().text_2xl().font_semibold().child(if is_new { "Welcome" } else { "Settings" }))
                        .when(is_new, |this| this.child(parts::dim(intro, cx))),
                )
                .children(lines.next())
                .child(Self::render_repos(cx))
                .child(Self::render_opencode(cx))
                .children(lines)
                .child(Self::render_tags(cx))
                .child(Self::render_look(cx)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // gpui brings a `test` of its own, for tests with a window.
    use std::prelude::v1::test;

    /// A name that does not exist would be saved as nothing.
    #[test]
    fn every_line_writes_the_setting_it_reads() {
        for (line, text) in
            LINES.iter().zip(["/home/me/work", "release-9, release-8", "2026-12-24", "/backup", "/opencode"])
        {
            let fields = Map::from_iter([(line.name.to_owned(), (line.write)(text).unwrap())]);
            let settings: Settings = serde_json::from_value(Value::Object(fields)).unwrap();
            assert_eq!((line.read)(&settings), text, "{}", line.name);
        }
    }

    #[test]
    fn an_empty_line_takes_the_setting_away() {
        for line in &LINES {
            let fields = Map::from_iter([(line.name.to_owned(), (line.write)("").unwrap())]);
            let settings: Settings = serde_json::from_value(Value::Object(fields)).unwrap();
            assert_eq!(settings, Settings::default(), "{}", line.name);
        }
        assert!((LINES[2].write)("24.12.2026").is_err());
    }
}
