//! What is around the pages: the title bar, the navigation, the chat beside them, and the keys that work everywhere
//! (D13).
//!
//! Proof: `tests/window.rs`.

use crate::{
    backend::{Backend, Connection, Signal},
    data::Data,
    features::{self, AnyPage, chat, search},
    parts,
    preferences::Preferences,
    route::{self, Route, Section, Trail},
};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Disableable as _, Icon, Selectable as _, Sizable as _, StyledExt as _, TitleBar,
        button::{Button, ButtonVariants as _},
        h_flex,
        kbd::Kbd,
        resizable::{h_resizable, resizable_panel},
        sidebar::{Sidebar, SidebarMenu, SidebarMenuItem},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use std::{collections::HashMap, time::Duration};

actions!(workspace, [OpenSearch, ToggleChat, GoBack, GoForward, NewIssue, NewPage, OpenToday]);

/// Goes to the page at this place in [`features::pages`].
#[derive(Clone, PartialEq, Eq, Action, serde::Deserialize)]
#[action(namespace = workspace, no_json)]
pub struct OpenPage(pub usize);

const CONTEXT: &str = "Workspace";

pub fn bind_keys(cx: &mut App) {
    let mut bindings = vec![
        KeyBinding::new("ctrl-k", OpenSearch, Some(CONTEXT)),
        KeyBinding::new("ctrl-j", ToggleChat, Some(CONTEXT)),
        KeyBinding::new("alt-left", GoBack, Some(CONTEXT)),
        KeyBinding::new("alt-right", GoForward, Some(CONTEXT)),
        KeyBinding::new("ctrl-n", NewIssue, Some(CONTEXT)),
        KeyBinding::new("ctrl-shift-n", NewPage, Some(CONTEXT)),
        KeyBinding::new("ctrl-t", OpenToday, Some(CONTEXT)),
    ];
    for (place, page) in features::pages().enumerate() {
        bindings.push(KeyBinding::new(page.keys, OpenPage(place), Some(CONTEXT)));
    }
    cx.bind_keys(bindings);
}

pub struct Shell {
    trail: Entity<Trail>,
    /// Made when they are first opened, and kept, so that a page is as it was left.
    pages: HashMap<Section, Box<dyn AnyPage>>,
    section: Section,
    chat: Entity<chat::ChatView>,
    focus: FocusHandle,
    is_closing: bool,
    _subscriptions: Vec<Subscription>,
}

impl Shell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let trail = route::install(Route::NeedsYou, cx);
        let data = Data::of(cx);
        let (settings, issues, plans, approvals, changes) = (
            data.settings.clone(),
            data.issues.clone(),
            data.plans.clone(),
            data.approvals.clone(),
            data.changes.clone(),
        );
        let subscriptions = vec![
            cx.observe_in(&trail, window, |this, _, window, cx| this.follow(window, cx)),
            cx.observe(&Backend::get(cx), |_, _, cx| cx.notify()),
            // What had the keyboard is gone from the screen. Without this the keys below would do nothing.
            cx.on_focus_lost(window, |this, window, cx| this.focus.focus(window, cx)),
            // The first start: there is nothing to show before the folder with the repositories is known.
            cx.observe(&settings, |_, settings, cx| {
                if settings.read(cx).reply().is_some_and(Vec::is_empty) {
                    cx.defer(|cx| route::go(Route::Settings, cx));
                }
            }),
            // What the numbers in the navigation are made of.
            cx.observe(&issues, |_, _, cx| cx.notify()),
            cx.observe(&plans, |_, _, cx| cx.notify()),
            cx.observe(&approvals, |_, _, cx| cx.notify()),
            cx.observe(&changes, |_, _, cx| cx.notify()),
            cx.observe(&chat::state(cx), |_, _, cx| cx.notify()),
        ];
        let this = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            this.update(cx, |this, cx| this.close(window, cx)).unwrap_or(true)
        });
        let mut shell = Self {
            trail,
            pages: HashMap::new(),
            section: Section::NeedsYou,
            chat: cx.new(|cx| chat::ChatView::new(window, cx)),
            focus: cx.focus_handle(),
            is_closing: false,
            _subscriptions: subscriptions,
        };
        shell.focus.focus(window, cx);
        shell.follow(window, cx);
        shell
    }

    /// Shows the place the trail is at.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let route = self.trail.read(cx).now().clone();
        if let Route::Message(id) = &route {
            Preferences::change(cx, |preferences| preferences.chat = true);
            self.chat.update(cx, |chat, cx| chat.show_message(id, cx));
        }
        if let Some(section) = route.section() {
            self.section = section;
            if !self.pages.contains_key(&section)
                && let Some(entry) = features::pages().find(|it| it.section == section)
            {
                self.pages.insert(section, (entry.build)(window, cx));
            }
            if let Some(page) = self.pages.get(&section) {
                page.open(&route, window, cx);
            }
        }
        cx.notify();
    }

    /// Lets every editor save first. Returns whether the window may close now.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        const PATIENCE: usize = 30;
        const LOOK: Duration = Duration::from_millis(100);
        if self.is_closing {
            return true;
        }
        self.is_closing = true;
        let backend = Backend::get(cx);
        backend.update(cx, |_, cx| cx.emit(Signal::Closing));
        cx.spawn_in(window, async move |_, cx| {
            for _ in 0..PATIENCE {
                cx.background_executor().timer(LOOK).await;
                if backend.read_with(cx, |backend, _| backend.is_idle() || *backend.connection() != Connection::Up) {
                    break;
                }
            }
            let _ = cx.update(|_, cx| cx.quit());
        })
        .detach();
        false
    }

    fn render_title(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let trail = self.trail.read(cx);
        let (has_past, has_ahead) = (trail.has_past(), trail.has_ahead());
        let chat = Preferences::of(cx).chat;
        TitleBar::new().h(rems(2.9)).child(
            h_flex()
                .size_full()
                .gap_2()
                .pr_2()
                .child(div().w(rems(11.)).font_semibold().child("Workspace"))
                .child(
                    Button::new("back")
                        .small()
                        .ghost()
                        .icon(IconName::ArrowLeft)
                        .accessibility_label("Back")
                        .tooltip_with_action("Back", &GoBack, Some(CONTEXT))
                        .disabled(!has_past)
                        .on_click(|_, _, cx| route::back(cx)),
                )
                .child(
                    Button::new("forward")
                        .small()
                        .ghost()
                        .icon(IconName::ArrowRight)
                        .accessibility_label("Forward")
                        .tooltip_with_action("Forward", &GoForward, Some(CONTEXT))
                        .disabled(!has_ahead)
                        .on_click(|_, _, cx| route::forward(cx)),
                )
                .child(
                    h_flex().flex_1().justify_center().child(
                        Button::new("search")
                            .outline()
                            .small()
                            .w(rems(30.))
                            .justify_between()
                            .accessibility_label("Search everything")
                            .child(
                                h_flex()
                                    .gap_2()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(Icon::new(IconName::Search).small())
                                    .child("Search everything"),
                            )
                            .children(Kbd::binding_for_action(&OpenSearch, Some(CONTEXT), window))
                            .on_click(|_, window, cx| search::open(window, cx)),
                    ),
                )
                .child(
                    Button::new("chat")
                        .small()
                        .ghost()
                        .icon(IconName::MessageSquare)
                        .label("Chat")
                        .selected(chat)
                        .tooltip_with_action("Show or hide the chat", &ToggleChat, Some(CONTEXT))
                        .on_click(|_, _, cx| toggle_chat(cx)),
                ),
        )
    }

    fn render_navigation(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let section = self.section;
        let items = features::PAGES.iter().map(|entry| {
            let count = (entry.count)(cx);
            let to = entry.route.clone();
            SidebarMenuItem::new(entry.label)
                .id(entry.label)
                .icon(Icon::new(entry.icon))
                .active(entry.section == section)
                .when(count > 0, |item| {
                    item.suffix(move |_, cx| div().text_sm().text_color(cx.theme().warning).child(count.to_string()))
                })
                .on_click(move |_, _, cx| route::go(to.clone(), cx))
        });
        let main = SidebarMenu::new().children(items.collect::<Vec<_>>());
        let footer = Button::new("settings")
            .ghost()
            .w_full()
            .px_2()
            .justify_start()
            .accessibility_label("Settings")
            .child(h_flex().flex_1().gap_2().child(Icon::new(IconName::Settings).small()).child("Settings"))
            .selected(section == Section::Settings)
            .on_click(|_, _, cx| route::go(Route::Settings, cx));
        Sidebar::new("navigation").collapsible(false).w(rems(13.)).h_full().child(main).footer(footer)
    }

    fn render_connection(&self, cx: &App) -> Option<Div> {
        let backend = Backend::get(cx);
        let backend = backend.read(cx);
        let text = match backend.connection() {
            Connection::Down(why) => {
                format!("The backend stopped and is started again. Nothing you type is lost. {why}")
            }
            Connection::Starting | Connection::Up => backend.mismatch()?.to_owned(),
        };
        Some(div().px_3().py_2().child(parts::notice(text, cx)))
    }
}

pub fn toggle_chat(cx: &mut App) {
    Preferences::change(cx, |preferences| preferences.chat = !preferences.chat);
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Preferences { chat, chat_width, .. } = Preferences::of(cx).clone();
        let page = self.pages.get(&self.section).map(|page| page.view());
        let page = div().size_full().min_w_0().overflow_hidden().children(page);
        let content = h_resizable("content")
            .child(resizable_panel().size_range(px(420.)..Pixels::MAX).child(page))
            .when(chat, |this| {
                this.child(
                    resizable_panel()
                        .size(px(chat_width))
                        .size_range(px(280.)..px(900.))
                        .child(div().size_full().border_l_1().border_color(cx.theme().border).child(self.chat.clone())),
                )
            })
            .on_resize(|state, _, cx| {
                if let Some(width) = state.read(cx).sizes().get(1).map(|width| f32::from(*width)) {
                    Preferences::change(cx, |preferences| preferences.chat_width = width);
                }
            });
        v_flex()
            .size_full()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .on_action(|_: &OpenSearch, window, cx| search::open(window, cx))
            .on_action(|_: &ToggleChat, _, cx| toggle_chat(cx))
            .on_action(|_: &GoBack, _, cx| route::back(cx))
            .on_action(|_: &GoForward, _, cx| route::forward(cx))
            .on_action(|_: &OpenToday, _, cx| route::go(Route::Note(None), cx))
            .on_action(|_: &NewIssue, window, cx| features::issues::create(window, cx))
            .on_action(|_: &NewPage, window, cx| features::wiki::create(None, window, cx))
            .on_action(|action: &OpenPage, _, cx| {
                if let Some(entry) = features::pages().nth(action.0) {
                    route::go(entry.route.clone(), cx);
                }
            })
            .child(self.render_title(window, cx))
            .children(self.render_connection(cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .child(self.render_navigation(cx))
                    .child(div().flex_1().min_w_0().child(content)),
            )
    }
}
