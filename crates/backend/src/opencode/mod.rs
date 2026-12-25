//! The one chat, through opencode (R7 to R9, D7). Nothing outside of this module knows an address, a name or a shape
//! of opencode. All of its chat routes are marked experimental, so what breaks with a new version breaks here, and
//! issues, wiki, notes, search and changes go on working.
//!
//! | Module | Job |
//! |---|---|
//! | [`find`] | where opencode's own server is, and starting it |
//! | [`http`] | requests to it and its stream of events |
//! | [`read`] | its messages, sessions and questions, in our words |
//! | [`follow`] | keeps the chat up to date: signals say that something changed, a read says what it is now |
//! | [`setup`] | the files that give opencode our tools, the lead's rules and the guard for pushes |
//!
//! Proof: `tests/opencode.rs` runs against the real opencode with a stand-in for the model.

mod find;
mod follow;
mod http;
mod read;
pub mod setup;

pub use follow::start;

use http::Server;
use serde_json::json;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use workspace_api::{
    Reason, Refusal,
    chat::{Link, State},
};

/// The name of the main AI in opencode's settings. It hands out work and checks it, and writes no code itself (R9).
pub const LEAD: &str = "lead";

pub struct Chat {
    known: Mutex<Known>,
    /// Told when there is a reason to try the connection again at once.
    wake: Condvar,
}

struct Known {
    state: State,
    server: Option<Arc<Server>>,
    /// The id of the main chat.
    session: Option<String>,
    again: bool,
}

impl Default for Chat {
    fn default() -> Self {
        let state = State { link: Link::NotSetUp, busy: false, helpers: Vec::new(), questions: Vec::new() };
        Self { known: Mutex::new(Known { state, server: None, session: None, again: false }), wake: Condvar::new() }
    }
}

impl Chat {
    fn known(&self) -> MutexGuard<'_, Known> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn state(&self) -> State {
        self.known().state.clone()
    }

    /// The server and the main chat, while there is a connection.
    fn connected(&self) -> Result<(Arc<Server>, String), Refusal> {
        let known = self.known();
        match (&known.server, &known.session) {
            (Some(server), Some(session)) => Ok((server.clone(), session.clone())),
            _ => Err(Refusal::new(Reason::Unavailable, "opencode is not connected.")),
        }
    }

    pub fn send(&self, id: &str, text: &str) -> Result<(), Refusal> {
        let (server, session) = self.connected()?;
        server.post(&format!("/api/session/{session}/prompt"), &json!({ "id": id, "text": text }))?;
        Ok(())
    }

    pub fn stop(&self, session: Option<&str>) -> Result<(), Refusal> {
        let (server, main) = self.connected()?;
        server.post(&format!("/api/session/{}/interrupt", session.unwrap_or(&main)), &json!({}))?;
        Ok(())
    }

    pub fn answer(&self, session: &str, question: &str, allow: bool, why: Option<&str>) -> Result<(), Refusal> {
        let (server, _) = self.connected()?;
        // Never "always": what is allowed without asking is decided in the settings, where it can be seen.
        let mut body = json!({ "decision": if allow { "once" } else { "reject" } });
        if let Some(why) = why.filter(|why| !why.trim().is_empty()) {
            body["message"] = json!(why);
        }
        server.post(&format!("/api/session/{session}/permission/{question}/reply"), &body)?;
        Ok(())
    }

    /// Tries the connection again without waiting.
    pub fn wake(&self) {
        self.known().again = true;
        self.wake.notify_all();
    }

    fn rest(&self, time: Duration) {
        let known = self.known();
        let (mut known, _) =
            self.wake.wait_timeout_while(known, time, |known| !known.again).unwrap_or_else(PoisonError::into_inner);
        known.again = false;
    }
}
