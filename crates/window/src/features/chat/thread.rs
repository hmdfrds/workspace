//! The messages of one chat on the screen: the main one, or a helper's (R7, R9).
//!
//! Proof: `tests/window.rs` sends a message and reads the answer of a stand-in model; the order of messages is proven
//! in [`super::conversation`].

use super::{
    conversation::{Conversation, Delivery, Difference, Entry},
    steps,
};
use crate::{
    backend::{Backend, Signal, ask},
    data::Data,
    format, markdown, parts,
};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, Sizable as _,
        bubble::{Bubble, BubbleVariant},
        button::{Button, ButtonVariants as _},
        h_flex,
        marker::{Marker, MarkerContent, MarkerVariant},
        message::MessageAlignment,
        message_scroller::{MessageScroller, MessageScrollerState},
        spinner::Spinner,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use std::{
    collections::HashSet,
    hash::{BuildHasher as _, RandomState},
};
use workspace_api::{
    Refusal,
    chat::{Message, Messages, Part, Send, Speaker, Step, StepState, message_id},
    wire::Event,
};

/// Messages read at once. A screen shows about ten.
const PAGE: u32 = 60;
/// While a far away message is looked for.
const LONG_PAGE: u32 = 200;
/// More steps in a row than this are folded, because they say how and not what.
const STEPS: usize = 3;

pub struct Thread {
    /// `None` is the main chat.
    session: Option<String>,
    conversation: Conversation,
    /// There may be older messages than the first one here. They are one row at the top.
    has_older: bool,
    loaded: bool,
    problem: Option<Refusal>,
    scroller: Entity<MessageScrollerState>,
    /// What the reader unfolded: a message and the number of a part of it.
    unfolded: HashSet<(String, usize)>,
    /// A search led to this message.
    marked: Option<String>,
    loading: Option<Task<()>>,
    _signals: Subscription,
}

impl Thread {
    pub fn new(session: Option<String>, cx: &mut Context<Self>) -> Self {
        let signals = cx.subscribe(&Backend::get(cx), |this, _, signal, cx| match signal {
            Signal::Connected | Signal::Event(Event::ChatReload) => this.reload(cx),
            Signal::Event(Event::ChatMessage { session, message }) if this.is_mine(session, cx) => {
                let difference = this.conversation.put(message.clone());
                this.show(difference, cx);
            }
            Signal::Event(Event::ChatText { session, message, text }) if this.is_mine(session, cx) => {
                let difference = this.conversation.write(message, text, now());
                this.show(difference, cx);
            }
            Signal::Event(_) | Signal::Closing => {}
        });
        let mut thread = Self {
            session,
            conversation: Conversation::default(),
            has_older: false,
            loaded: false,
            problem: None,
            scroller: cx.new(|cx| MessageScrollerState::new(0, cx)),
            unfolded: HashSet::new(),
            marked: None,
            loading: None,
            _signals: signals,
        };
        thread.reload(cx);
        thread
    }

    pub fn session(&self) -> Option<&str> {
        self.session.as_deref()
    }

    fn is_mine(&self, session: &str, cx: &App) -> bool {
        match &self.session {
            Some(own) => own == session,
            None => Data::settings(cx).is_some_and(|(_, settings)| settings.chat.as_deref() == Some(session)),
        }
    }

    fn row(&self, place: usize) -> usize {
        place + usize::from(self.has_older)
    }

    fn show(&mut self, difference: Difference, cx: &mut Context<Self>) {
        match difference {
            Difference::New(place) => {
                let row = self.row(place);
                self.scroller.update(cx, |scroller, cx| scroller.splice(row..row, 1, cx));
            }
            Difference::Changed(place) => {
                let row = self.row(place);
                self.scroller.update(cx, |scroller, cx| scroller.remeasure_items(row..row + 1, cx));
            }
        }
        cx.notify();
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        let answer = ask(&Messages { session: self.session.clone(), before: None, limit: PAGE }, cx);
        self.loading = Some(cx.spawn(async move |this, cx| {
            let answer = answer.await;
            let _ = this.update(cx, |this, cx| {
                this.loading = None;
                match answer {
                    Ok(messages) => {
                        let is_first = !std::mem::replace(&mut this.loaded, true);
                        this.problem = None;
                        this.has_older = is_full(&messages, PAGE);
                        this.conversation.replace(messages);
                        let rows = this.row(this.conversation.entries().len());
                        this.scroller.update(cx, |scroller, cx| scroller.reset(rows, cx));
                        // It was asked for before there was anything to look through.
                        if is_first {
                            this.look_for_marked(cx);
                        }
                    }
                    Err(problem) => this.problem = Some(problem),
                }
                cx.notify();
            });
        }));
    }

    fn load_older(&mut self, limit: u32, cx: &mut Context<Self>) {
        let Some(first) = self.conversation.entries().first().map(|entry| entry.message.id.clone()) else { return };
        if self.loading.is_some() || !self.has_older {
            return;
        }
        let answer = ask(&Messages { session: self.session.clone(), before: Some(first), limit }, cx);
        self.loading = Some(cx.spawn(async move |this, cx| {
            let answer = answer.await;
            let _ = this.update(cx, |this, cx| {
                this.loading = None;
                match answer {
                    Ok(messages) => {
                        let has_older = is_full(&messages, limit);
                        let new = this.conversation.older(messages);
                        this.scroller.update(cx, |scroller, cx| {
                            scroller.splice(1..1, new, cx);
                            if !has_older {
                                scroller.splice(0..1, 0, cx);
                            }
                        });
                        this.has_older = has_older;
                        this.look_for_marked(cx);
                    }
                    Err(problem) => this.problem = Some(problem),
                }
                cx.notify();
            });
        }));
    }

    /// Goes to a message, however old it is.
    pub fn show_message(&mut self, id: &str, cx: &mut Context<Self>) {
        self.marked = Some(id.to_owned());
        self.look_for_marked(cx);
        cx.notify();
    }

    fn look_for_marked(&mut self, cx: &mut Context<Self>) {
        let Some(id) = &self.marked else { return };
        if let Some(place) = self.conversation.place(id) {
            let row = self.row(place);
            self.scroller.update(cx, |scroller, cx| scroller.scroll_to_item(row, cx));
        } else {
            self.load_older(LONG_PAGE, cx);
        }
    }

    /// Says something in the main chat. It is on the screen at once.
    pub fn send(&mut self, text: String, cx: &mut Context<Self>) {
        let now = now();
        let id = message_id(now, RandomState::new().hash_one(now));
        self.marked = None;
        let difference = self.conversation.say(id.clone(), text.clone(), now);
        self.show(difference, cx);
        self.scroller.update(cx, MessageScrollerState::scroll_to_end);
        self.deliver(id, text, cx);
    }

    /// Sending the same one twice says it once, because opencode knows its id.
    fn deliver(&mut self, id: String, text: String, cx: &mut Context<Self>) {
        let answer = ask(&Send { id: id.clone(), text }, cx);
        cx.spawn(async move |this, cx| {
            if let Err(problem) = answer.await {
                let _ = this.update(cx, |this, cx| {
                    if let Some(difference) = this.conversation.refuse(&id, problem.text) {
                        this.show(difference, cx);
                    }
                });
            }
        })
        .detach();
    }

    fn send_again(&mut self, id: &str, cx: &mut Context<Self>) {
        let entry = self.conversation.place(id).map(|place| &self.conversation.entries()[place]);
        let Some(Part::Text(text)) = entry.and_then(|entry| entry.message.parts.first()).cloned() else { return };
        let difference = self.conversation.say(id.to_owned(), text.clone(), now());
        self.show(difference, cx);
        self.deliver(id.to_owned(), text, cx);
    }

    fn toggle(&mut self, id: &str, part: usize, cx: &mut Context<Self>) {
        let key = (id.to_owned(), part);
        if !self.unfolded.remove(&key) {
            self.unfolded.insert(key);
        }
        if let Some(place) = self.conversation.place(id) {
            self.show(Difference::Changed(place), cx);
        }
    }

    fn render_row(&mut self, row: usize, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.has_older && row == 0 {
            return h_flex()
                .justify_center()
                .child(
                    Button::new("older")
                        .small()
                        .ghost()
                        .label("Show earlier messages")
                        .on_click(cx.listener(|this, _, _, cx| this.load_older(PAGE, cx))),
                )
                .into_any_element();
        }
        let place = row - usize::from(self.has_older);
        let entries = self.conversation.entries();
        let Some(entry) = entries.get(place).cloned() else { return div().into_any_element() };
        let is_new_speaker = place == 0 || entries[place - 1].message.from != entry.message.from;
        let is_marked = self.marked.as_ref() == Some(&entry.message.id);
        let content = match &entry.message.from {
            Speaker::Owner => self.render_own(&entry, cx),
            Speaker::Ai => self.render_answer(&entry, is_new_speaker, cx),
            Speaker::Helper(name) => self.render_report(name, &entry, cx),
            Speaker::System => render_note(&entry.message),
        };
        div()
            .px_3()
            .py_1()
            // One answer is several messages, one for every step. Only a change of speaker makes a gap.
            .when(is_new_speaker && place > 0, |this| this.pt_5())
            .when(is_marked, |this| this.bg(cx.theme().accent).rounded(cx.theme().radius))
            .child(content)
            .into_any_element()
    }

    fn render_own(&self, entry: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let id = entry.message.id.clone();
        let bubble = Bubble::new()
            .alignment(MessageAlignment::End)
            .with_variant(BubbleVariant::Secondary)
            .child(markdown::view(SharedString::from(id.clone()), &all_text(entry), cx));
        let state = match &entry.delivery {
            Delivery::Arrived => parts::dim(format::when(entry.message.time), cx).into_any_element(),
            Delivery::OnItsWay => parts::dim("Waiting until the AI reads it", cx).into_any_element(),
            Delivery::Refused(why) => h_flex()
                .gap_2()
                .child(div().text_sm().text_color(cx.theme().danger).child(format!("Not sent. {why}")))
                .child(
                    Button::new(SharedString::from(format!("again-{id}")))
                        .xsmall()
                        .label("Send again")
                        .on_click(cx.listener(move |this, _, _, cx| this.send_again(&id, cx))),
                )
                .into_any_element(),
        };
        v_flex().w_full().items_end().gap_1().child(bubble).child(state).into_any_element()
    }

    fn render_answer(&self, entry: &Entry, is_new_speaker: bool, cx: &mut Context<Self>) -> AnyElement {
        let message = &entry.message;
        let mut column = v_flex().w_full().gap_2();
        if is_new_speaker {
            column = column.child(parts::dim(format::when(message.time), cx));
        }
        let mut number = 0;
        while let Some(part) = message.parts.get(number) {
            match part {
                Part::Text(text) => {
                    if !text.trim().is_empty() {
                        let id = SharedString::from(format!("{}-{number}", message.id));
                        column = column.child(markdown::view(id, text, cx));
                    }
                    number += 1;
                }
                Part::Thinking(text) => {
                    if !text.trim().is_empty() {
                        column = column.child(self.render_thinking(&message.id, number, text, cx));
                    }
                    number += 1;
                }
                Part::Step(_) => {
                    let steps: Vec<_> = message.parts[number..]
                        .iter()
                        .map_while(|part| if let Part::Step(step) = part { Some(step) } else { None })
                        .collect();
                    column = column.child(self.render_steps(&message.id, number, &steps, cx));
                    number += steps.len();
                }
            }
        }
        if !entry.tail.trim().is_empty() {
            let id = SharedString::from(format!("{}-{number}", message.id));
            column = column.child(markdown::view(id, &entry.tail, cx));
        }
        if let Some(error) = &message.error {
            column = column.child(parts::notice(error.clone(), cx));
        }
        column.into_any_element()
    }

    /// A line that opens and closes what is below it.
    fn fold(&self, id: &str, part: usize, label: String, cx: &mut Context<Self>) -> (bool, Button) {
        let is_open = self.unfolded.contains(&(id.to_owned(), part));
        let icon = if is_open { IconName::ChevronDown } else { IconName::ChevronRight };
        let id = id.to_owned();
        let button = Button::new(SharedString::from(format!("fold-{id}-{part}")))
            .xsmall()
            .ghost()
            .icon(icon)
            .label(label)
            .on_click(cx.listener(move |this, _, _, cx| this.toggle(&id, part, cx)));
        (is_open, button)
    }

    fn render_thinking(&self, id: &str, part: usize, text: &str, cx: &mut Context<Self>) -> Div {
        let (is_open, button) = self.fold(id, part, "Thought about it".to_owned(), cx);
        v_flex().items_start().gap_1().child(button).when(is_open, |this| {
            let id = SharedString::from(format!("{id}-{part}"));
            this.child(div().pl_4().text_color(cx.theme().muted_foreground).child(markdown::view(id, text, cx)))
        })
    }

    fn render_steps(&self, id: &str, part: usize, steps: &[&Step], cx: &mut Context<Self>) -> Div {
        let is_running = steps.iter().any(|step| step.state == StepState::Running);
        let failed = steps.iter().filter(|step| step.state == StepState::Failed).count();
        let (is_open, button) = self.fold(
            id,
            part,
            match failed {
                0 => format::count(steps.len(), "step"),
                _ => format!("{}, {failed} failed", format::count(steps.len(), "step")),
            },
            cx,
        );
        let folds = steps.len() > STEPS;
        let shown = match (folds && !is_open, is_running) {
            (false, _) => steps,
            // While it works, the last one says what is going on.
            (true, true) => &steps[steps.len() - 1..],
            (true, false) => &[],
        };
        v_flex().items_start().gap_0p5().when(folds, |this| this.child(button)).children(shown.iter().map(|step| {
            let icon = match step.state {
                StepState::Running => Spinner::new().xsmall().into_any_element(),
                StepState::Done => {
                    Icon::new(IconName::Check).xsmall().text_color(cx.theme().muted_foreground).into_any_element()
                }
                StepState::Failed => Icon::new(IconName::X).xsmall().text_color(cx.theme().warning).into_any_element(),
            };
            h_flex()
                .w_full()
                .gap_2()
                .child(icon)
                .child(parts::dim(steps::words(step), cx).flex_1().min_w_0().truncate())
        }))
    }

    /// Written by a helper for the main AI, so it is there to look up and not in the way.
    fn render_report(&self, name: &str, entry: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let id = &entry.message.id;
        let (is_open, button) = self.fold(id, 0, format!("Report: {name}"), cx);
        v_flex()
            .items_start()
            .gap_2()
            .child(button)
            .when(is_open, |this| {
                let text = markdown::view(SharedString::from(id.clone()), &all_text(entry), cx);
                this.child(div().w_full().pl_4().child(text))
            })
            .into_any_element()
    }
}

/// Something opencode says about the chat itself.
fn render_note(message: &Message) -> AnyElement {
    let text = message.parts.iter().find_map(|part| if let Part::Text(text) = part { Some(text) } else { None });
    let line = text.and_then(|text| text.lines().next()).unwrap_or_default().to_owned();
    Marker::new().with_variant(MarkerVariant::Separator).content(MarkerContent::new().text(line)).into_any_element()
}

fn all_text(entry: &Entry) -> String {
    let texts = entry.message.parts.iter().filter_map(|part| match part {
        Part::Text(text) => Some(text.as_str()),
        Part::Thinking(_) | Part::Step(_) => None,
    });
    texts.collect::<Vec<_>>().join("\n\n")
}

/// A page that is not full was the last one.
fn is_full(messages: &[Message], limit: u32) -> bool {
    u32::try_from(messages.len()).is_ok_and(|count| count >= limit)
}

fn now() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

impl Render for Thread {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.loaded {
            return parts::waiting(self.problem.as_ref(), cx);
        }
        if self.conversation.entries().is_empty() {
            return div().into_any_element();
        }
        let rows = cx.processor(Self::render_row);
        MessageScroller::new("messages", self.scroller.clone(), rows)
            .with_row_style(StyleRefinement::default().pb_0())
            .size_full()
            .into_any_element()
    }
}
