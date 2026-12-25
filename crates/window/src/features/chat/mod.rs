//! The one chat with the AI that leads (R7, R8, R9). It is beside every page, because every page is a reason to ask.
//!
//! | Module | Job |
//! |---|---|
//! | [`conversation`] | the messages, whatever order they come in |
//! | [`thread`] | one chat on the screen, the main one or a helper's |
//! | [`steps`] | what the AI did, in words |
//! | [`panel`] | everything around it: helpers, questions, the text field |
//! | [`set_up`] | connecting opencode for the first time |

mod conversation;
mod panel;
mod questions;
mod set_up;
mod steps;
mod thread;

pub use panel::ChatView;
pub use questions::render_question;
pub use set_up::open as open_set_up;

use crate::{
    backend::{Backend, Signal, ask},
    preferences::Preferences,
};
use gpui_kit::*;
use thread::Thread;
use workspace_api::{
    chat::{GetState, Helper, Link, State},
    wire::Event,
};

/// What is known about the chat besides its messages. There is one for the whole window.
pub struct Chat {
    pub state: State,
    thread: Entity<Thread>,
    loading: Option<Task<()>>,
    _signals: Subscription,
}

/// Text for the field in which Firda writes.
pub struct Mention(String);

impl EventEmitter<Mention> for Chat {}

struct Current(Entity<Chat>);
impl Global for Current {}

pub fn install(cx: &mut App) {
    let chat = cx.new(|cx| {
        let signals = cx.subscribe(&Backend::get(cx), |this: &mut Chat, _, signal, cx| match signal {
            Signal::Connected => this.load(cx),
            Signal::Event(Event::ChatState(state)) => {
                this.state.clone_from(state);
                // An answer that is still on its way is older than this.
                this.loading = None;
                cx.notify();
            }
            Signal::Event(_) | Signal::Closing => {}
        });
        // Until the backend says otherwise, nothing is claimed that would ask Firda to do something.
        let state = State { link: Link::Loading, busy: false, helpers: Vec::new(), questions: Vec::new() };
        Chat { state, thread: cx.new(|cx| Thread::new(None, cx)), loading: None, _signals: signals }
    });
    cx.set_global(Current(chat));
}

impl Chat {
    fn load(&mut self, cx: &mut Context<Self>) {
        let answer = ask(&GetState {}, cx);
        self.loading = Some(cx.spawn(async move |this, cx| {
            if let Ok(state) = answer.await {
                let _ = this.update(cx, |this, cx| {
                    this.state = state;
                    cx.notify();
                });
            }
        }));
    }

    fn helper(&self, session: &str) -> Option<&Helper> {
        self.state.helpers.iter().find(|helper| helper.id == session)
    }
}

pub fn state(cx: &App) -> Entity<Chat> {
    cx.global::<Current>().0.clone()
}

/// Says something to the AI. Without opencode there is nobody to hear it, and nothing is lost: what the AI has to know
/// is written in the workspace.
pub fn say(text: String, cx: &mut App) {
    let chat = state(cx);
    if chat.read(cx).state.link != Link::NotSetUp {
        chat.read(cx).thread.clone().update(cx, |thread, cx| thread.send(text, cx));
    }
}

/// Opens the chat with the beginning of a question, which Firda finishes.
pub fn mention(text: String, cx: &mut App) {
    Preferences::change(cx, |preferences| preferences.chat = true);
    state(cx).update(cx, |_, cx| cx.emit(Mention(text)));
}
