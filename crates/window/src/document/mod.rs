//! One view for everything that is written: issues, pages, plans and daily notes (D3).
//!
//! It shows the text as it will be read and turns into an editor at a click. There is no save button: a change is
//! saved a moment after the typing stops ([`draft`]). What only one kind has is in [`properties`].
//!
//! Proof: `tests/window.rs` types into an issue, a page and the daily note, and reads them back from the backend.

mod create;
mod draft;
mod edit;
mod history;
mod properties;

pub use create::{ask_title, create_and_open};
pub use properties::icon;

use crate::{
    approval::{self, Subject},
    backend::{Backend, Signal, ask},
    data::Data,
    format, markdown, parts, pictures,
    query::Query,
    route::{self, Route},
};
use draft::Draft;
use edit::Edit;
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Disableable as _, Icon, Selectable as _, Sizable as _, StyledExt as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{Input, InputEvent, InputState, Paste, Textarea, TextareaState},
        notification::Notification,
        scroll::ScrollableElement as _,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use serde_json::{Map, Value};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use workspace_api::{
    Reason, Refusal,
    documents::{Create, DocId, Document, Fields, Get, Kind, Merge, Opened, Patch, Saved, Summary, Update},
    wire::Event,
};

/// A pause in the typing this long means that a thought is finished.
const PAUSE: Duration = Duration::from_millis(900);
/// Someone who types without a pause is saved this often.
const AT_MOST: Duration = Duration::from_secs(10);

pub struct DocumentView {
    id: DocId,
    opened: Entity<Query<Get>>,
    title: Entity<InputState>,
    body: Entity<TextareaState>,
    draft: Draft,
    /// The first answer has arrived, or the document does not exist yet.
    loaded: bool,
    editing: bool,
    /// Since when there is something unsaved.
    ahead_since: Option<Instant>,
    /// Runs out when it is time to save.
    timer: Option<Task<()>>,
    problem: Option<Refusal>,
    _subscriptions: Vec<Subscription>,
}

impl DocumentView {
    pub fn new(id: DocId, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let opened = cx.new(|cx| {
            // Any change can add a link to it, and reading one document takes the backend less than a millisecond.
            Query::new(Get { id: id.clone() }, |_, event| matches!(event, Event::Documents(_)), cx)
        });
        let title = cx.new(|cx| InputState::new(window, cx).placeholder("Title"));
        let body = cx.new(|cx| TextareaState::new(window, cx).placeholder(placeholder(id.kind())));
        let changes = Data::of(cx).changes.clone();
        let subscriptions = vec![
            cx.observe_in(&opened, window, Self::on_read),
            cx.observe(&changes, |_, _, cx| cx.notify()),
            cx.subscribe_in(&title, window, |this, _, event, _, cx| {
                if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    this.save_title(cx);
                }
            }),
            cx.subscribe_in(&body, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.on_typed(window, cx);
                }
            }),
            cx.subscribe_in(&Backend::get(cx), window, |this, _, signal, window, cx| {
                if matches!(signal, Signal::Closing) {
                    this.save_title(cx);
                    this.save(window, cx);
                }
            }),
            // The page was left. What was typed a moment ago still goes out.
            cx.on_release(|this, cx| {
                this.save_title_from(cx);
                let editor = this.body.read(cx).value();
                if let Some((base, body)) = this.draft.start_saving(&editor) {
                    drop(send(&this.id, base, body, cx));
                }
            }),
        ];
        Self {
            editing: id.kind() == Kind::Day,
            id,
            opened,
            title,
            body,
            draft: Draft::new(0, ""),
            loaded: false,
            ahead_since: None,
            timer: None,
            problem: None,
            _subscriptions: subscriptions,
        }
    }

    pub fn id(&self) -> &DocId {
        &self.id
    }

    fn reply<'a>(&self, cx: &'a App) -> Option<&'a Opened> {
        self.opened.read(cx).reply()
    }

    fn on_read(&mut self, query: Entity<Query<Get>>, window: &mut Window, cx: &mut Context<Self>) {
        let query = query.read(cx);
        if let Some(opened) = query.reply() {
            let Document { rev, title, body, .. } = opened.document.clone();
            if !self.title.read(cx).focus_handle(cx).is_focused(window) {
                self.title.update(cx, |input, cx| input.set_value(title, window, cx));
            }
            if !self.loaded {
                self.draft = Draft::new(0, "");
                self.loaded = true;
            }
            self.show(|draft, editor| draft.read(rev, &body, editor), window, cx);
        } else if query.problem().is_some_and(|problem| problem.reason == Reason::NotFound) {
            // A day exists from its first word on.
            self.loaded = self.loaded || self.id.kind() == Kind::Day;
        }
        cx.notify();
    }

    /// Lets the draft decide whether the editor shows something else now.
    fn show(
        &mut self,
        decide: impl FnOnce(&mut Draft, &str) -> Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let editor = self.body.read(cx).value();
        if let Some(text) = decide(&mut self.draft, &editor) {
            self.body.update(cx, |body, cx| {
                if !body.focus_handle(cx).is_focused(window) {
                    body.set_value(text, window, cx);
                    return;
                }
                // Somebody is writing here. A new value would move the page and forget what can be undone.
                let edit = Edit::between(&editor, &text);
                let selection = body.selected_range();
                body.replace_text_in_range(Some(edit.utf16(&editor)), edit.text, window, cx);
                body.set_selected_range(edit.moved(selection.start)..edit.moved(selection.end), cx);
            });
        }
    }

    fn on_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.loaded || !self.draft.is_ahead(&self.body.read(cx).value()) {
            return;
        }
        let since = *self.ahead_since.get_or_insert_with(Instant::now);
        let wait = PAUSE.min(AT_MOST.saturating_sub(since.elapsed()));
        self.timer = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let _ = this.update_in(cx, |this, window, cx| this.save(window, cx));
        }));
        cx.notify();
    }

    pub fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.timer = None;
        let editor = self.body.read(cx).value();
        if !self.loaded {
            return;
        }
        let Some((base, body)) = self.draft.start_saving(&editor) else { return };
        let answer = send(&self.id, base, body, cx);
        cx.spawn_in(window, async move |this, cx| {
            let answer = answer.await;
            let _ = this.update_in(cx, |this, window, cx| this.on_saved(answer, window, cx));
        })
        .detach();
        cx.notify();
    }

    fn on_saved(&mut self, answer: Result<Saved, Refusal>, window: &mut Window, cx: &mut Context<Self>) {
        self.ahead_since = None;
        match answer {
            Ok(Saved { document, merge }) => {
                self.problem = None;
                self.show(|draft, editor| draft.finish_saving(document.rev, &document.body, editor), window, cx);
                if merge == Merge::Overlap {
                    let text = "The AI changed the same lines. Yours were kept, and its version is in the history.";
                    window.push_notification(Notification::info(text), cx);
                }
                // What was typed during the save.
                self.on_typed(window, cx);
            }
            Err(problem) => {
                self.draft.fail_saving();
                self.problem = Some(problem);
            }
        }
        cx.notify();
    }

    fn save_title(&mut self, cx: &mut Context<Self>) {
        self.save_title_from(cx);
    }

    fn save_title_from(&self, cx: &mut App) {
        let title = self.title.read(cx).value().trim().to_owned();
        let Some(document) = self.reply(cx).map(|opened| &opened.document) else { return };
        if self.id.kind() != Kind::Day && !title.is_empty() && title != document.title {
            let patch = Patch { title: Some(title), ..Patch::default() };
            drop(ask(&Update { id: self.id.clone(), base: document.rev, patch }, cx));
        }
    }

    /// Changes something other than the text, and says so when it is refused.
    fn patch(&mut self, patch: Patch, window: &mut Window, cx: &mut Context<Self>) {
        let Some(rev) = self.reply(cx).map(|opened| opened.document.rev) else { return };
        tell_refusal(ask(&Update { id: self.id.clone(), base: rev, patch }, cx), window, cx);
    }

    fn patch_field(&mut self, name: &str, value: Value, window: &mut Window, cx: &mut Context<Self>) {
        let fields = Map::from_iter([(name.to_owned(), value)]);
        self.patch(Patch { fields, ..Patch::default() }, window, cx);
    }

    fn set_editing(&mut self, editing: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.editing = editing;
        if editing {
            self.body.update(cx, |body, cx| body.focus(window, cx));
        } else {
            self.save(window, cx);
        }
        cx.notify();
    }

    fn archive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let archived = self.reply(cx).is_some_and(|opened| opened.document.archived);
        self.patch(Patch { archived: Some(!archived), ..Patch::default() }, window, cx);
        if !archived {
            route::go(if self.id.kind() == Kind::Page { Route::Wiki } else { Route::Issues }, cx);
        }
    }

    fn state_text(&self, cx: &App) -> SharedString {
        if self.draft.is_saving() || self.draft.is_ahead(&self.body.read(cx).value()) {
            return "Saving…".into();
        }
        match self.reply(cx) {
            Some(Opened { document, .. }) => {
                format!("Saved {} by {}", format::when(document.updated), parts::who(document.by)).into()
            }
            None => "".into(),
        }
    }

    fn render_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let is_day = self.id.kind() == Kind::Day;
        h_flex()
            .gap_1()
            .child(parts::dim(self.state_text(cx), cx).flex_1().min_w_0().truncate())
            .children(self.render_request(cx))
            .when(self.editing, |this| {
                this.child(
                    Button::new("picture")
                        .small()
                        .ghost()
                        .icon(IconName::ImagePlus)
                        .label("Picture…")
                        .tooltip("A picture can also be pasted or dropped here")
                        .on_click(cx.listener(|this, _, window, cx| this.choose_pictures(window, cx))),
                )
            })
            .when(!is_day, |this| {
                let (label, icon) =
                    if self.editing { ("Done", IconName::Check) } else { ("Edit", IconName::PencilLine) };
                this.child(
                    Button::new("edit")
                        .small()
                        .ghost()
                        .icon(icon)
                        .label(label)
                        .selected(self.editing)
                        .on_click(cx.listener(|this, _, window, cx| this.set_editing(!this.editing, window, cx))),
                )
            })
            .child(
                Button::new("history")
                    .small()
                    .ghost()
                    .icon(IconName::RotateCcwClock)
                    .label("History…")
                    .disabled(self.reply(cx).is_none())
                    .on_click(cx.listener(|this, _, window, cx| history::open(this.id.clone(), window, cx))),
            )
            .when(!is_day, |this| {
                let archived = self.reply(cx).is_some_and(|opened| opened.document.archived);
                this.child(
                    Button::new("archive")
                        .small()
                        .ghost()
                        .icon(IconName::Archive)
                        .label(if archived { "Bring back" } else { "Archive" })
                        .on_click(cx.listener(|this, _, window, cx| this.archive(window, cx))),
                )
            })
    }

    /// A picture goes into the text. Everything else in the clipboard is left to the editor.
    fn on_paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        let pictures = cx.read_from_clipboard().map(|item| pictures::New::from_clipboard(&item)).unwrap_or_default();
        if !pictures.is_empty() {
            cx.stop_propagation();
            self.insert(pictures, window, cx);
        }
    }

    fn insert_files(&mut self, files: &[PathBuf], window: &mut Window, cx: &mut Context<Self>) {
        let pictures: Vec<_> = files.iter().filter_map(|file| pictures::New::from_file(file)).collect();
        if pictures.len() < files.len() {
            let text = "Only PNG, JPEG, GIF and WebP pictures up to 10 MB can be shown.";
            window.push_notification(Notification::warning(text), cx);
        }
        self.insert(pictures, window, cx);
    }

    /// Keeps the pictures and writes their names where the cursor is.
    fn insert(&mut self, pictures: Vec<pictures::New>, window: &mut Window, cx: &mut Context<Self>) {
        let names: Vec<_> = pictures.into_iter().map(|picture| picture.keep(cx)).collect();
        cx.spawn_in(window, async move |this, cx| {
            for name in names {
                let name = name.await;
                let _ = this.update_in(cx, |this, window, cx| match name {
                    Ok(name) => this.body.update(cx, |body, cx| body.insert(format!("{name}\n"), window, cx)),
                    Err(problem) => window.push_notification(Notification::warning(problem.text), cx),
                });
            }
        })
        .detach();
    }

    fn choose_pictures(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let options = PathPromptOptions { files: true, directories: false, multiple: true, prompt: None };
        let chosen = cx.prompt_for_paths(options);
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(files))) = chosen.await {
                let _ = this.update_in(cx, |this, window, cx| this.insert_files(&files, window, cx));
            }
        })
        .detach();
    }

    fn render_text(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.editing {
            return div()
                .size_full()
                .capture_action(cx.listener(Self::on_paste))
                .on_drop(cx.listener(|this, files: &ExternalPaths, window, cx| {
                    this.insert_files(files.paths(), window, cx);
                }))
                .child(Textarea::new(&self.body).h(relative(1.)).aria_label("Text"))
                .into_any_element();
        }
        let text = self.body.read(cx).value();
        if text.trim().is_empty() {
            return Button::new("write")
                .ghost()
                .icon(IconName::PencilLine)
                .label("Write something")
                .on_click(cx.listener(|this, _, window, cx| this.set_editing(true, window, cx)))
                .into_any_element();
        }
        markdown::view(("text", cx.entity_id()), &text, cx).into_any_element()
    }

    /// A plan is answered in this exact version: one that changes needs a new answer (R12).
    fn plan_version(&self, cx: &App) -> Option<String> {
        let document = &self.reply(cx)?.document;
        matches!(document.fields, Fields::Plan(_)).then(|| format!("{}@{}", document.id, document.rev))
    }

    fn render_links(&self, cx: &App) -> Option<AnyElement> {
        let Opened { links, backlinks, .. } = self.reply(cx)?;
        let shown = |all: &[Summary]| -> Vec<Summary> {
            all.iter().filter(|summary| !matches!(summary.id.kind(), Kind::Tag | Kind::Settings)).cloned().collect()
        };
        let (links, backlinks) = (shown(links), shown(backlinks));
        if links.is_empty() && backlinks.is_empty() {
            return None;
        }
        let list = |title: &'static str, all: Vec<Summary>| {
            (!all.is_empty()).then(|| {
                v_flex().flex_1().min_w_0().gap_1().child(parts::dim(title, cx)).children(all.into_iter().map(
                    |summary| {
                        let (id, title) = (summary.id.clone(), name(&summary));
                        parts::row(SharedString::from(format!("{title}-{id}")), title, None, cx)
                            .on_click(move |_, _, cx| route::go(Route::to(&id), cx))
                    },
                ))
            })
        };
        let row = h_flex().items_start().gap_4().pt_4().border_t_1().border_color(cx.theme().border);
        Some(row.children(list("Links to", links)).children(list("Mentioned in", backlinks)).into_any_element())
    }
}

/// How a document is called in a list. Notes and approvals have no title of their own.
pub fn name(summary: &Summary) -> String {
    match summary.id.kind() {
        Kind::Day => format!("Note of {}", format::short_day(summary.id.short())),
        _ if summary.title.trim().is_empty() => summary.id.to_string(),
        _ => summary.title.clone(),
    }
}

fn placeholder(kind: Kind) -> &'static str {
    match kind {
        Kind::Day => "What happened today? Only you write here.",
        Kind::Plan => "What should be done, step by step?",
        _ => "Markdown. Link with [[issue-12]] or [[A page title]].",
    }
}

fn send(id: &DocId, base: u32, body: String, cx: &mut App) -> Task<Result<Saved, Refusal>> {
    if base > 0 {
        let patch = Patch { body: Some(body), ..Patch::default() };
        return ask(&Update { id: id.clone(), base, patch }, cx);
    }
    let create = Create { title: String::new(), body, fields: Fields::Day, tags: Vec::new(), id: Some(id.clone()) };
    let created = ask(&create, cx);
    cx.background_spawn(async move { Ok(Saved { document: created.await?, merge: Merge::NotNeeded }) })
}

/// Shows why something was not done. Nothing is said when it was, because the screen shows that.
pub fn tell_refusal<T: 'static>(answer: Task<Result<T, Refusal>>, window: &mut Window, cx: &mut App) {
    window
        .spawn(cx, async move |cx| {
            if let Err(problem) = answer.await {
                let _ = cx.update(|window, cx| window.push_notification(Notification::warning(problem.text), cx));
            }
        })
        .detach();
}

impl Render for DocumentView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.loaded {
            let problem = self.opened.read(cx).problem().cloned();
            return parts::waiting(problem.as_ref(), cx);
        }
        let is_day = self.id.kind() == Kind::Day;
        let head = v_flex()
            .gap_2()
            .child(self.render_bar(cx))
            .when(is_day, |this| this.child(div().text_2xl().font_semibold().child(format::day(self.id.short()))))
            .when(!is_day, |this| {
                this.child(
                    h_flex()
                        .gap_2()
                        .child(Icon::new(properties::icon(self.id.kind())).text_color(cx.theme().muted_foreground))
                        .child(parts::dim(self.id.to_string(), cx)),
                )
                .child(
                    Input::new(&self.title)
                        .appearance(false)
                        .aria_label("Title")
                        .px_0()
                        .h_auto()
                        .text_2xl()
                        // The input keeps the line of its usual size, which cuts off the lower part of a "g".
                        .line_height(rems(2.))
                        .font_semibold(),
                )
                .child(self.render_properties(cx))
            })
            .children(self.problem.as_ref().map(|problem| {
                parts::trouble(problem, cx).child(
                    Button::new("again")
                        .small()
                        .label("Save again")
                        .on_click(cx.listener(|this, _, window, cx| this.save(window, cx))),
                )
            }));
        let text = self.render_text(cx);
        // An editor scrolls inside itself and takes the height that is left. A text to read scrolls with its page.
        if self.editing {
            return v_flex()
                .size_full()
                .p_6()
                .gap_4()
                .child(head)
                .child(div().flex_1().min_h_0().child(text))
                .into_any_element();
        }
        div()
            .size_full()
            .overflow_y_scrollbar()
            .child(
                v_flex()
                    .p_6()
                    .gap_4()
                    .max_w(rems(60.))
                    .child(head)
                    .children(self.plan_version(cx).map(|version| approval::render(Subject::Plan, &[version], cx)))
                    .child(text)
                    .children(self.render_changes(cx))
                    .children(self.render_links(cx)),
            )
            .into_any_element()
    }
}
