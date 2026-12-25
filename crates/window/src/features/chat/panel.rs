//! The chat beside the pages: what the helpers do, what they ask, the messages, and the field to write in (R7, R9).
//!
//! Proof: `tests/window.rs`, `the_chat_is_beside_every_page`.

use super::{Chat, Mention, open_set_up, render_question, state, thread::Thread};
use crate::{
    backend::{Backend, Signal, ask},
    data::Data,
    document::tell_refusal,
    format, parts,
    preferences::Preferences,
};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Disableable as _, Icon, Sizable as _, StyledExt as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{InputEvent, Textarea, TextareaState},
        notification::Notification,
        spinner::Spinner,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use std::time::Duration;
use workspace_api::chat::{Helper, HelperState, Link, Stop};

/// A pause in the typing this long, and the message is kept for the next start of the window.
const PAUSE: Duration = Duration::from_secs(1);

pub struct ChatView {
    chat: Entity<Chat>,
    composer: Entity<TextareaState>,
    /// The chat of a helper, while Firda looks at one.
    helper: Option<Entity<Thread>>,
    shows_finished: bool,
    _keeping: Task<()>,
    _subscriptions: Vec<Subscription>,
}

fn is_finished(helper: &Helper) -> bool {
    !matches!(helper.state, HelperState::Working | HelperState::Waiting)
}

impl ChatView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let chat = state(cx);
        let composer = cx.new(|cx| {
            TextareaState::new(window, cx)
                .default_value(Preferences::of(cx).unsent.clone())
                .placeholder("Ask, or say what should be done")
                .auto_grow(2, 10)
                .submit_on_enter(true)
        });
        let settings = Data::of(cx).settings.clone();
        let subscriptions = vec![
            cx.observe(&chat, |_, _, cx| cx.notify()),
            cx.observe(&settings, |_, _, cx| cx.notify()),
            cx.subscribe_in(&composer, window, |this, _, event, window, cx| match event {
                // Shift+Enter starts a new line.
                InputEvent::PressEnter { shift: false, .. } => this.send(window, cx),
                InputEvent::Change => {
                    this.keep_after_a_pause(cx);
                    // The button is only for a text.
                    cx.notify();
                }
                _ => {}
            }),
            cx.subscribe_in(&chat, window, |this, _, Mention(text), window, cx| {
                this.helper = None;
                this.composer.update(cx, |composer, cx| {
                    composer.insert(text.clone(), window, cx);
                    composer.focus(window, cx);
                });
                cx.notify();
            }),
            cx.subscribe(&Backend::get(cx), |this, _, signal, cx| {
                if matches!(signal, Signal::Closing) {
                    this.keep(cx);
                }
            }),
        ];
        let _keeping = Task::ready(());
        Self { chat, composer, helper: None, shows_finished: false, _keeping, _subscriptions: subscriptions }
    }

    fn keep_after_a_pause(&mut self, cx: &mut Context<Self>) {
        self._keeping = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            let _ = this.update(cx, |this, cx| this.keep(cx));
        });
    }

    fn keep(&self, cx: &mut Context<Self>) {
        let unsent = self.composer.read(cx).value().to_string();
        Preferences::change(cx, |preferences| preferences.unsent = unsent);
    }

    pub fn show_message(&mut self, id: &str, cx: &mut Context<Self>) {
        self.helper = None;
        self.chat.read(cx).thread.clone().update(cx, |thread, cx| thread.show_message(id, cx));
        cx.notify();
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.composer.read(cx).value().trim().to_owned();
        if text.is_empty() {
            return;
        }
        self.composer.update(cx, |composer, cx| composer.set_value("", window, cx));
        // Now and not after a pause: a message that comes back after it was sent would be sent twice.
        self.keep(cx);
        self.chat.read(cx).thread.clone().update(cx, |thread, cx| thread.send(text, cx));
    }

    fn stop(session: Option<String>, window: &mut Window, cx: &mut App) {
        tell_refusal(ask(&Stop { session }, cx), window, cx);
    }

    /// The same chat works in a terminal (R8). The command is copied, because the terminal is Firda's choice.
    fn copy_command(window: &mut Window, cx: &mut App) {
        let Some((_, settings)) = Data::settings(cx) else { return };
        let Some(chat) = &settings.chat else { return };
        let (command, root) = (format!("opencode --session {chat}"), settings.root.clone());
        cx.write_to_clipboard(ClipboardItem::new_string(command));
        let text = format!("Copied the command. Run it in {root} to go on with this chat in a terminal.");
        window.push_notification(Notification::info(text), cx);
    }

    fn render_head(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let row = h_flex().px_3().h(rems(2.75)).flex_none().gap_2().border_b_1().border_color(cx.theme().border);
        if let Some(thread) = &self.helper {
            let session = thread.read(cx).session().unwrap_or_default().to_owned();
            let helper = self.chat.read(cx).helper(&session).cloned();
            let title = helper.as_ref().map_or_else(|| "Helper".to_owned(), |helper| helper.title.clone());
            return row
                .child(
                    Button::new("main-chat")
                        .small()
                        .ghost()
                        .icon(IconName::ArrowLeft)
                        .accessibility_label("Back to the chat")
                        .tooltip("Back to the chat")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.helper = None;
                            cx.notify();
                        })),
                )
                .child(div().flex_1().min_w_0().truncate().font_semibold().child(title))
                .when(helper.is_some_and(|helper| !is_finished(&helper)), |this| {
                    this.child(
                        Button::new("stop-helper")
                            .small()
                            .label("Stop helper")
                            .on_click(move |_, window, cx| Self::stop(Some(session.clone()), window, cx)),
                    )
                });
        }
        let state = &self.chat.read(cx).state;
        let text = match (&state.link, state.busy) {
            (Link::Live, true) => "Working",
            (Link::Live, false) => "",
            (Link::Loading, _) => "Connecting",
            (Link::Down { .. } | Link::NotSetUp, _) => "Not connected",
        };
        row.child(parts::heading("Chat"))
            .when(state.link == Link::Live && state.busy, |this| this.child(Spinner::new().xsmall()))
            .child(parts::dim(text, cx).flex_1())
            .when(state.link == Link::Live, |this| {
                this.child(
                    Button::new("terminal")
                        .small()
                        .ghost()
                        .icon(IconName::SquareTerminal)
                        .accessibility_label("Copy the command for a terminal")
                        .tooltip("Copy the command that opens this chat in a terminal")
                        .on_click(|_, window, cx| Self::copy_command(window, cx)),
                )
            })
    }

    fn render_helpers(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        /// Of the finished ones. Older reports are in the chat itself.
        const FINISHED: usize = 12;
        let (finished, active): (Vec<_>, Vec<_>) =
            self.chat.read(cx).state.helpers.iter().cloned().partition(is_finished);
        if finished.is_empty() && active.is_empty() {
            return None;
        }
        let shows_finished = self.shows_finished;
        let fold = (!finished.is_empty()).then(|| {
            Button::new("finished")
                .xsmall()
                .ghost()
                .icon(if shows_finished { IconName::ChevronDown } else { IconName::ChevronRight })
                .label(format::count(finished.len(), "finished helper"))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.shows_finished = !this.shows_finished;
                    cx.notify();
                }))
        });
        let active: Vec<_> = active.iter().map(|helper| Self::render_helper(helper, cx)).collect();
        let finished = finished.iter().take(if shows_finished { FINISHED } else { 0 });
        let finished: Vec<_> = finished.map(|helper| Self::render_helper(helper, cx)).collect();
        Some(
            v_flex()
                .id("helpers")
                .flex_none()
                .max_h(rems(16.))
                // Only as high as the helpers in it, which the variant with a scrollbar is not.
                .overflow_y_scroll()
                .items_start()
                .px_2()
                .py_1()
                .border_b_1()
                .border_color(cx.theme().border)
                .children(active)
                .children(fold)
                .children(finished)
                .into_any_element(),
        )
    }

    fn render_helper(helper: &Helper, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let mark = match helper.state {
            HelperState::Working => Spinner::new().xsmall().into_any_element(),
            HelperState::Waiting => mark(IconName::CircleQuestionMark, cx.theme().warning),
            HelperState::Done => mark(IconName::Check, cx.theme().success),
            HelperState::Failed => mark(IconName::X, cx.theme().danger),
            HelperState::Stopped => mark(IconName::CircleStop, cx.theme().muted_foreground),
        };
        let state = match helper.state {
            HelperState::Working => "working",
            HelperState::Waiting => "waits for you",
            HelperState::Done => "finished",
            HelperState::Failed => "failed",
            HelperState::Stopped => "stopped",
        };
        let detail = format!("{state}, {}", format::when(helper.updated));
        let session = helper.id.clone();
        h_flex().w_full().gap_2().pl_1().child(mark).child(div().flex_1().min_w_0().child(
            parts::row(SharedString::from(helper.id.clone()), helper.title.clone(), Some(detail.into()), cx).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.helper = Some(cx.new(|cx| Thread::new(Some(session.clone()), cx)));
                    cx.notify();
                }),
            ),
        ))
    }

    /// Instead of the messages, when there cannot be any.
    fn render_invitation(cx: &mut Context<Self>) -> impl IntoElement {
        let has_root = Data::settings(cx).is_some_and(|(_, settings)| !settings.root.is_empty());
        let text = if has_root {
            "The chat runs in opencode, with the model and the subscription you use there. It can also be opened in a \
             terminal."
        } else {
            "First choose the folder with your repositories, in the settings."
        };
        v_flex()
            .size_full()
            .justify_center()
            .items_center()
            .p_6()
            .gap_4()
            .child(parts::nothing("No AI yet", text).flex_none())
            .when(has_root, |this| {
                this.child(
                    Button::new("set-up")
                        .primary()
                        .label("Connect opencode…")
                        .on_click(|_, window, cx| open_set_up(window, cx)),
                )
            })
    }

    fn render_composer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = &self.chat.read(cx).state;
        let is_empty = self.composer.read(cx).value().trim().is_empty();
        let is_busy = state.busy;
        v_flex()
            .flex_none()
            .m_3()
            .p_1()
            .gap_1()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().input)
            .child(Textarea::new(&self.composer).appearance(false).aria_label("Message"))
            .child(
                h_flex()
                    .gap_2()
                    .px_1()
                    .pb_1()
                    .child(parts::dim(if is_busy { "It reads this between two steps." } else { "" }, cx).flex_1())
                    .when(is_busy, |this| {
                        this.child(
                            Button::new("stop")
                                .small()
                                .icon(IconName::Square)
                                .label("Stop")
                                .on_click(|_, window, cx| Self::stop(None, window, cx)),
                        )
                    })
                    .child(
                        Button::new("send")
                            .small()
                            .primary()
                            .label("Send")
                            .disabled(is_empty)
                            .on_click(cx.listener(|this, _, window, cx| this.send(window, cx))),
                    ),
            )
    }
}

fn mark(icon: IconName, color: Hsla) -> AnyElement {
    Icon::new(icon).small().text_color(color).into_any_element()
}

impl Render for ChatView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chat = self.chat.read(cx);
        let (link, main, questions) = (chat.state.link.clone(), chat.thread.clone(), chat.state.questions.clone());
        let view = v_flex().size_full().bg(cx.theme().sidebar).child(self.render_head(cx));
        if link == Link::NotSetUp {
            return view.child(div().flex_1().min_h_0().child(Self::render_invitation(cx)));
        }
        let down = match &link {
            Link::Down { why } => {
                Some(div().p_3().child(parts::notice(format!("opencode does not answer. {why}"), cx)))
            }
            _ => None,
        };
        let questions: Vec<_> = questions.iter().map(|question| render_question(question, cx)).collect();
        let is_main = self.helper.is_none();
        let thread = self.helper.clone().unwrap_or(main);
        view.when(is_main, |this| this.children(self.render_helpers(cx)))
            .children(down)
            .child(div().flex_1().min_h_0().child(thread))
            .when(!questions.is_empty(), |this| {
                this.child(
                    div()
                        .id("questions")
                        .flex_none()
                        .max_h(rems(24.))
                        .overflow_y_scroll()
                        .child(v_flex().p_3().gap_2().children(questions)),
                )
            })
            .when(is_main, |this| this.child(self.render_composer(cx)))
    }
}
