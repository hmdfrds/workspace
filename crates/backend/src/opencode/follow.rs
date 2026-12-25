//! Keeps the chat up to date (D7).
//!
//! ```text
//! NotSetUp ──set up──▶ Down ──connected──▶ Loading ──caught up──▶ Live
//!                       ▲                                           │
//!                       └──────────── connection lost ◀─────────────┘
//! ```
//!
//! `Live` is reached only through `Loading`, which first waits until the AI has its tools. opencode does not repeat what
//! was missed, so after every gap the messages are read again back to the last one that is known. The stream is opened
//! first and read second, so nothing falls between the two. An event only says which message to read; the text of an
//! answer in progress is the one exception, and it is replaced by the complete message at the end.

use super::{LEAD, find, http::Server, read, setup};
use crate::app::App;
use serde_json::{Value, json};
use std::{
    collections::{BTreeSet, HashSet},
    sync::{
        Arc,
        mpsc::{Receiver, RecvTimeoutError, channel},
    },
    time::{Duration, Instant},
};
use workspace_api::{
    Reason, Refusal,
    chat::{HelperState, Link, State},
    documents::{Fields, Kind, Settings, Status},
    wire::Event,
};

/// opencode sends a sign of life every few seconds. Silence for this long means that the connection is dead, which
/// happens without any error when the laptop sleeps.
const SILENCE: Duration = Duration::from_secs(45);
/// Events come in bursts. Waiting this long turns ten reads of the same message into one, and nobody sees it.
const GATHER: Duration = Duration::from_millis(60);
/// How long the tools of the workspace may take to start. A cold start inside WSL is the slow case, and nobody measured
/// it yet. After this the reason is shown, and the connection is tried again.
const TOOLS: Duration = Duration::from_secs(30);
const PAGE: usize = 100;
/// Helpers beyond these are old and finished.
const HELPERS: usize = 30;

pub fn start(app: Arc<App>) {
    std::thread::spawn(move || {
        loop {
            let link = match connect(&app) {
                Ok(()) => Link::Down { why: "The connection to opencode ended.".to_owned() },
                Err(End::NotSetUp) => Link::NotSetUp,
                Err(End::Failed(refusal)) => Link::Down { why: refusal.text },
            };
            // Before it is set up nothing happens by itself. After a lost connection it tries again soon.
            let rest = if link == Link::NotSetUp { Duration::from_secs(3600) } else { Duration::from_secs(5) };
            change(&app, |known| {
                known.server = None;
                known.state.link = link;
                known.state.busy = false;
                // They cannot be answered now, and may be gone when the connection is back.
                known.state.questions.clear();
            });
            app.chat.rest(rest);
        }
    });
}

enum End {
    NotSetUp,
    Failed(Refusal),
}

impl From<Refusal> for End {
    fn from(refusal: Refusal) -> Self {
        Self::Failed(refusal)
    }
}

/// Changes what is known and tells the window when it can see a difference.
fn change(app: &App, work: impl FnOnce(&mut super::Known)) {
    let mut known = app.chat.known();
    let before = known.state.clone();
    work(&mut known);
    let after = known.state.clone();
    drop(known);
    if before != after {
        app.emit(Event::ChatState(after));
    }
}

fn connect(app: &Arc<App>) -> Result<(), End> {
    let settings = app.store.settings().map_err(Refusal::from)?.unwrap_or_default();
    let Some(main) = settings.chat.clone().filter(|_| setup::is_done(app, &settings)) else {
        return Err(End::NotSetUp);
    };
    let server = Arc::new(find::server(&settings)?);
    let (signals, waiting) = channel();
    let events = server.events()?;
    std::thread::spawn(move || {
        for event in events {
            if signals.send(event).is_err() {
                return;
            }
        }
    });
    change(app, |known| {
        known.server = Some(server.clone());
        known.session = Some(main.clone());
        known.state.link = Link::Loading;
    });
    // Answers with the chat that is there already, if there is one.
    let body = json!({ "id": main, "title": "Workspace", "agent": LEAD, "location": { "directory": settings.root } });
    server.post("/api/session", &body)?;
    wait_for_tools(&server, &settings)?;
    let mut follower = Follower { app, server, main, helpers: HashSet::new(), brief: None };
    follower.catch_up(&follower.main)?;
    follower.look()?;
    follower.close_cut_off()?;
    follower.tell(&settings)?;
    app.emit(Event::ChatReload);
    change(app, |known| known.state.link = Link::Live);
    follower.follow(&waiting, &settings)
}

/// opencode waits 2 s for a tool server that is starting and then asks the model without its tools
/// (`packages/core/src/mcp/index.ts:174`, v2.6.4). On a slow start that would be Firda's first message of the day, so
/// the chat cannot be used before the tools are there.
fn wait_for_tools(server: &Server, settings: &Settings) -> Result<(), Refusal> {
    let start = Instant::now();
    loop {
        let answer = server.get_at("/api/mcp", &settings.root)?;
        let ours = answer["data"].as_array().into_iter().flatten().find(|server| server["name"] == setup::TOOLS);
        let status = ours.map_or(&Value::Null, |server| &server["status"]);
        match status["status"].as_str() {
            Some("connected") => return Ok(()),
            Some("failed") => {
                let why = status["error"].as_str().unwrap_or("no reason was given");
                let text = format!("opencode could not start the tools of the workspace: {why}");
                return Err(Refusal::new(Reason::Unavailable, text));
            }
            _ if start.elapsed() > TOOLS => {
                let text = "The tools of the workspace did not start in opencode, so the AI could do nothing here.";
                return Err(Refusal::new(Reason::Unavailable, text));
            }
            _ => std::thread::sleep(Duration::from_millis(200)),
        }
    }
}

struct Follower<'a> {
    app: &'a App,
    server: Arc<Server>,
    main: String,
    /// The chats of the helpers.
    helpers: HashSet<String>,
    /// The note about the workspace that the main AI was given last.
    brief: Option<String>,
}

/// What has to be read again after a burst of events.
#[derive(Default)]
struct Due {
    messages: BTreeSet<(String, String)>,
    /// Chats whose last messages have to be read, because an event did not say which one is new.
    ends: BTreeSet<String>,
    /// Chats in which messages were taken back.
    reverted: BTreeSet<String>,
    state: bool,
}

impl Follower<'_> {
    fn follow(&mut self, waiting: &Receiver<Value>, settings: &Settings) -> Result<(), End> {
        loop {
            let mut due = Due::default();
            match waiting.recv_timeout(SILENCE) {
                Ok(event) => self.note(&event, &mut due),
                Err(RecvTimeoutError::Timeout) => {
                    return Err(Refusal::new(Reason::Unavailable, "opencode went silent.").into());
                }
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            }
            while let Ok(event) = waiting.recv_timeout(GATHER) {
                self.note(&event, &mut due);
            }
            self.read(due)?;
            self.tell(settings)?;
        }
    }

    fn is_ours(&self, session: &str) -> bool {
        session == self.main || self.helpers.contains(session)
    }

    /// Works out what an event means. Unknown ones mean nothing.
    fn note(&mut self, event: &Value, due: &mut Due) {
        let kind = event["type"].as_str().unwrap_or_default();
        let data = &event["data"];
        let Some(session) = data["sessionID"].as_str().or_else(|| data["info"]["id"].as_str()) else { return };
        // A new helper is known only after the list of helpers was read.
        if kind.starts_with("session.created") || kind.starts_with("permission.") {
            due.state = true;
        }
        if !self.is_ours(session) {
            return;
        }
        if kind == "session.text.delta" {
            if let (Some(message), Some(text)) = (data["assistantMessageID"].as_str(), data["delta"].as_str()) {
                let (session, message, text) = (session.to_owned(), message.to_owned(), text.to_owned());
                self.app.emit(Event::ChatText { session, message, text });
            }
            return;
        }
        // Other pieces of an answer are read when they are complete.
        if kind.ends_with(".delta") || kind.ends_with(".progress") {
            return;
        }
        if let Some(message) = data["assistantMessageID"].as_str() {
            due.messages.insert((session.to_owned(), message.to_owned()));
        }
        if kind.starts_with("session.execution.") {
            due.state = true;
        }
        if kind.starts_with("session.execution.")
            || matches!(kind, "session.inbox.delivered" | "session.synthetic" | "session.compaction.ended")
        {
            due.ends.insert(session.to_owned());
        }
        if kind == "session.revert.committed" {
            due.reverted.insert(session.to_owned());
        }
    }

    fn read(&mut self, due: Due) -> Result<(), Refusal> {
        if due.state {
            self.look()?;
        }
        for session in &due.reverted {
            self.app.cache.forget_messages(session)?;
            self.catch_up(session)?;
            self.app.emit(Event::ChatReload);
        }
        for session in &due.ends {
            for value in self.page(session, 10, None)?.0.iter().rev() {
                self.keep(session, value)?;
            }
        }
        for (session, id) in &due.messages {
            match self.server.get(&format!("/api/session/{session}/message/{id}")) {
                Ok(answer) => self.keep(session, &answer["data"])?,
                // Taken back between the event and now.
                Err(refusal) if refusal.reason == Reason::NotFound => {}
                Err(refusal) => return Err(refusal),
            }
        }
        Ok(())
    }

    /// Keeps a message and shows it.
    fn keep(&self, session: &str, value: &Value) -> Result<(), Refusal> {
        if let Some(message) = read::message(value)
            && self.app.cache.put_message(session, &message, &read::words(&message))?
        {
            self.app.emit(Event::ChatMessage { session: session.to_owned(), message });
        }
        Ok(())
    }

    /// Ends the answers that were cut off when opencode ended: unfinished, in a chat that does not run. opencode itself
    /// notices them only when something new is said there. One that was finished since it was read is not lost: its end
    /// is an event that waits already, and is read after this.
    fn close_cut_off(&self) -> Result<(), Refusal> {
        let State { busy, helpers, .. } = self.app.chat.state();
        let still =
            helpers.iter().filter(|helper| !matches!(helper.state, HelperState::Working | HelperState::Waiting));
        for session in still.map(|helper| &helper.id).chain((!busy).then_some(&self.main)) {
            for message in self.app.cache.open_messages(session)? {
                let message = read::cut_off(message);
                self.app.cache.put_message(session, &message, &read::words(&message))?;
            }
        }
        Ok(())
    }

    /// Messages, the newest first, and the mark to continue with.
    fn page(&self, session: &str, limit: usize, cursor: Option<&str>) -> Result<(Vec<Value>, Option<String>), Refusal> {
        let rest = cursor.map_or_else(|| "&order=desc".to_owned(), |cursor| format!("&cursor={cursor}"));
        let answer = self.server.get(&format!("/api/session/{session}/message?limit={limit}{rest}"))?;
        let messages = answer["data"].as_array().cloned().unwrap_or_default();
        Ok((messages, answer["cursor"]["next"].as_str().map(str::to_owned)))
    }

    /// Reads everything after the last message that is known in its final form.
    fn catch_up(&self, session: &str) -> Result<(), Refusal> {
        let known = self.app.cache.last_finished(session)?;
        let mut cursor = None;
        loop {
            let (messages, next) = self.page(session, PAGE, cursor.as_deref())?;
            for value in &messages {
                if let Some(message) = read::message(value) {
                    self.app.cache.put_message(session, &message, &read::words(&message))?;
                }
            }
            let reached = messages.iter().any(|value| value["id"].as_str() == known.as_deref());
            if reached || messages.len() < PAGE || next.is_none() {
                return Ok(());
            }
            cursor = next;
        }
    }

    /// Reads which helpers there are, what they do, and what they ask.
    fn look(&mut self) -> Result<(), Refusal> {
        let active = self.server.get("/api/session/active")?;
        let is_active = |id: &str| active["data"].get(id).is_some();
        let list = self.server.get(&format!("/api/session?parentID={}&limit={HELPERS}", self.main))?;
        let list = list["data"].as_array().cloned().unwrap_or_default();
        let known = self.app.chat.state();
        let mut questions = Vec::new();
        for id in std::iter::once(self.main.as_str()).chain(list.iter().filter_map(|helper| helper["id"].as_str())) {
            // Only a chat that runs can wait for an answer.
            if is_active(id) {
                let asked = self.server.get(&format!("/api/session/{id}/permission"))?;
                questions.extend(asked["data"].as_array().into_iter().flatten().filter_map(read::question));
            }
        }
        let helpers: Vec<_> = list
            .iter()
            .filter_map(|value| {
                let id = value["id"].as_str()?;
                read::helper(value, is_active(id), questions.iter().any(|question| question.session == id))
            })
            .collect();
        let ids: HashSet<String> = helpers.iter().map(|helper| helper.id.clone()).collect();
        // What a new one said until now went by unseen. It is read before anybody can open its chat.
        for id in ids.difference(&self.helpers) {
            self.catch_up(id)?;
        }
        self.helpers = ids;
        let state = State { link: known.link, busy: is_active(&self.main), helpers, questions };
        change(self.app, |known| known.state = State { link: known.state.link.clone(), ..state });
        Ok(())
    }

    /// Gives the main AI a short note about the workspace, which stays when opencode summarises the chat. It is sent
    /// only when it changed, because every new one is added to the conversation.
    fn tell(&mut self, settings: &Settings) -> Result<(), Refusal> {
        let brief = brief(self.app, settings)?;
        if self.brief.as_ref() != Some(&brief) {
            let path = format!("/api/experimental/session/{}/instructions/entries/workspace", self.main);
            self.server.put(&path, &json!({ "value": brief }))?;
            self.brief = Some(brief);
        }
        Ok(())
    }
}

/// What the main AI has to know at any time. Everything else it can search.
fn brief(app: &App, settings: &Settings) -> Result<String, Refusal> {
    const MOST: usize = 15;
    let mut text = String::from("Issues in progress or in review:\n");
    let issues = app.store.list(Kind::Issue, false)?;
    let mut current: Vec<_> = issues
        .iter()
        .filter_map(|issue| match &issue.fields {
            Fields::Issue(fields) if matches!(fields.status, Status::Doing | Status::Review) => {
                let status = if fields.status == Status::Doing { "in progress" } else { "in review" };
                Some(format!("- {}: {} ({status})", issue.id, issue.title))
            }
            _ => None,
        })
        .take(MOST)
        .collect();
    // By name, so that an edit of an issue does not change the order and with it the note.
    current.sort();
    text.push_str(if current.is_empty() { "- none" } else { "" });
    text.push_str(&current.join("\n"));
    if !settings.branches.is_empty() {
        text.push_str(&format!("\n\nRelease branches: {}.", settings.branches.join(", ")));
    }
    Ok(text)
}
