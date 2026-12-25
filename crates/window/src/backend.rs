//! The connection to the backend (D1): starts it, asks it, and passes on what it reports.
//!
//! | State | Meaning | Next |
//! |---|---|---|
//! | `Starting` | the program was started and has not answered yet | `Up` at its first answer, `Down` when it ends |
//! | `Up` | requests are answered | `Down` when it ends |
//! | `Down` | it ended, and why | `Starting` after a pause |
//!
//! One that is silent without ending is ended by us ([`Pulse`]). That is what a connection into WSL can look like after
//! the laptop slept. Zed asks its server in the same way (`remote_client.rs`, `HEARTBEAT_INTERVAL`).
//!
//! A request that was not answered is sent again to the next backend. That is safe: every request carries an id that is
//! never used twice, and the store does a write with a known id only once (`written_by` in `crates/store`).
//!
//! Proof: `tests/window.rs` ends the backend while the window is open and saves afterwards.

use futures::{
    StreamExt as _,
    channel::{mpsc, oneshot},
};
use gpui_kit::*;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    ffi::OsString,
    io::{BufRead as _, BufReader, Read as _, Write as _},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{Arc, Mutex, PoisonError},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use workspace_api::{
    Call, Reason, Refusal,
    wire::{EVENT, Event, Hello, Outcome, Request, Response, VERSION, Version},
};

/// The pause grows to this, so that a backend that cannot start does not keep the computer busy.
const LONGEST_PAUSE: Duration = Duration::from_secs(10);
/// How often it is made sure that the backend is still there. The computer is woken up for it, so not more often.
const BEAT: Duration = Duration::from_secs(10);

/// Notices a backend that is silent. It counts beats and not time, because time goes on while the laptop sleeps.
#[derive(Debug, Default)]
struct Pulse {
    silent: u32,
    given_up: bool,
}

impl Pulse {
    /// One beat has passed. True when the backend has to be given up.
    fn beat(&mut self, is_up: bool) -> bool {
        self.silent += 1;
        // The first start inside WSL starts Linux too.
        self.given_up = self.silent > if is_up { 3 } else { 6 };
        self.given_up
    }

    fn heard(&mut self) {
        self.silent = 0;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Connection {
    Starting,
    Up,
    Down(String),
}

/// What the views listen to.
pub enum Signal {
    Event(Event),
    /// A new backend answers. What was read from the last one may be old.
    Connected,
    /// The window is about to close. Whoever has something unsaved sends it now.
    Closing,
}

struct Waiting {
    line: String,
    reply: oneshot::Sender<Result<Value, Refusal>>,
}

/// What the thread that reads the backend's output found.
enum Incoming {
    Answer(Response),
    Event(Event),
    Ended(String),
}

pub struct Backend {
    command: Vec<OsString>,
    connection: Connection,
    /// Why the versions do not fit, when they do not.
    mismatch: Option<String>,
    /// To the thread that writes, because a full pipe would hold up the screen.
    lines: Option<std::sync::mpsc::Sender<String>>,
    /// Kept in the order they were asked.
    waiting: BTreeMap<u64, Waiting>,
    /// Makes the ids of this window different from those of every other one.
    prefix: String,
    next: u64,
    pause: Duration,
    pulse: Pulse,
    /// The program itself, to end it when it is silent.
    child: Option<Arc<Mutex<Child>>>,
    _listening: Task<()>,
    _beating: Task<()>,
}

impl EventEmitter<Signal> for Backend {}

struct Current(Entity<Backend>);
impl Global for Current {}

impl Backend {
    /// Starts `command` and makes it the backend of all views.
    pub fn install(command: Vec<OsString>, cx: &mut App) {
        let started = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        let backend = cx.new(|cx| {
            let mut backend = Self {
                command,
                connection: Connection::Starting,
                mismatch: None,
                lines: None,
                waiting: BTreeMap::new(),
                prefix: format!("window-{}-{started}", std::process::id()),
                next: 0,
                pause: Duration::ZERO,
                pulse: Pulse::default(),
                child: None,
                _listening: Task::ready(()),
                _beating: Task::ready(()),
            };
            backend.start(cx);
            backend
        });
        cx.set_global(Current(backend));
    }

    pub fn get(cx: &App) -> Entity<Self> {
        cx.global::<Current>().0.clone()
    }

    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    pub fn mismatch(&self) -> Option<&str> {
        self.mismatch.as_deref()
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        self.connection = Connection::Starting;
        let (found, mut incoming) = mpsc::unbounded();
        self.pulse = Pulse::default();
        (self.lines, self.child) = match spawn(&self.command, found.clone()) {
            Ok((lines, child)) => (Some(lines), Some(child)),
            Err(error) => {
                let program = self.command.first().map(|program| program.to_string_lossy()).unwrap_or_default();
                let _ = found.unbounded_send(Incoming::Ended(format!("{program} could not be started: {error}")));
                (None, None)
            }
        };
        if let Some(lines) = &self.lines {
            for waiting in self.waiting.values() {
                let _ = lines.send(waiting.line.clone());
            }
        }
        self._listening = cx.spawn(async move |this, cx| {
            while let Some(incoming) = incoming.next().await {
                if this.update(cx, |this, cx| this.take(incoming, cx)).is_err() {
                    return;
                }
            }
        });
        self._beating = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(BEAT).await;
                if this.update(cx, |this, cx| this.beat(cx)).is_err() {
                    return;
                }
            }
        });
        let hello = self.ask(&Hello {});
        cx.spawn(async move |this, cx| {
            let version = hello.await;
            let _ = this.update(cx, |this, cx| {
                this.mismatch = match version {
                    Ok(version) if version == VERSION => None,
                    Ok(version) => Some(format!("The window is version {VERSION} and the backend is {version}.")),
                    Err(refusal) => Some(refusal.text),
                };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn beat(&mut self, cx: &mut Context<Self>) {
        let Some(child) = &self.child else { return };
        if self.pulse.beat(self.connection == Connection::Up) {
            // Its output ends with it, and the rest goes as after any other end.
            let _ = child.lock().unwrap_or_else(PoisonError::into_inner).kill();
        } else if self.pulse.silent > 1 {
            let hello = self.ask(&Hello {});
            cx.background_spawn(async move { drop(hello.await) }).detach();
        }
    }

    fn take(&mut self, incoming: Incoming, cx: &mut Context<Self>) {
        self.pulse.heard();
        match incoming {
            Incoming::Answer(response) => {
                if self.connection != Connection::Up {
                    self.connection = Connection::Up;
                    self.pause = Duration::ZERO;
                    cx.emit(Signal::Connected);
                    cx.notify();
                }
                let number = response.id.as_str().and_then(|id| id.rsplit_once('-')?.1.parse().ok());
                let Some(waiting) = number.and_then(|number: u64| self.waiting.remove(&number)) else { return };
                let _ = waiting.reply.send(match response.outcome {
                    Outcome::Result(value) => Ok(value),
                    Outcome::Error(error) => {
                        Err(error.data.unwrap_or_else(|| Refusal::new(Reason::Invalid, error.message)))
                    }
                });
            }
            Incoming::Event(event) => cx.emit(Signal::Event(event)),
            Incoming::Ended(why) => {
                let why = if self.pulse.given_up { "It stopped answering.".to_owned() } else { why };
                self.connection = Connection::Down(why);
                (self.lines, self.child) = (None, None);
                self.pause = (self.pause * 2).clamp(Duration::from_millis(250), LONGEST_PAUSE);
                let pause = cx.background_executor().timer(self.pause);
                cx.spawn(async move |this, cx| {
                    pause.await;
                    let _ = this.update(cx, |this, cx| this.start(cx));
                })
                .detach();
                cx.notify();
            }
        }
    }

    fn ask<C: Call>(&mut self, call: &C) -> impl Future<Output = Result<C::Reply, Refusal>> + use<C> {
        self.next += 1;
        let request = Request {
            jsonrpc: Version::V2,
            id: Some(Value::String(format!("{}-{}", self.prefix, self.next))),
            method: C::NAME.to_owned(),
            params: serde_json::to_value(call).unwrap_or_default(),
        };
        let (reply, answer) = oneshot::channel();
        if let Ok(line) = serde_json::to_string(&request) {
            if let Some(lines) = &self.lines {
                let _ = lines.send(line.clone());
            }
            self.waiting.insert(self.next, Waiting { line, reply });
        }
        async move {
            let value = answer.await.map_err(|_| Refusal::new(Reason::Unavailable, "The window is closing."))??;
            serde_json::from_value(value).map_err(|error| {
                Refusal::new(Reason::Unavailable, format!("The answer to {} was not understood: {error}", C::NAME))
            })
        }
    }

    /// Whether everything that was asked has been answered. The window waits for this before it closes.
    pub fn is_idle(&self) -> bool {
        self.waiting.is_empty()
    }
}

/// Asks the backend. The request is sent now, even when the task is dropped later.
pub fn ask<C: Call>(call: &C, cx: &mut App) -> Task<Result<C::Reply, Refusal>> {
    let answer = Backend::get(cx).update(cx, |backend, _| backend.ask(call));
    // Away from the screen's thread: a long chat takes a moment to unpack.
    cx.background_spawn(answer)
}

fn spawn(
    command: &[OsString],
    found: mpsc::UnboundedSender<Incoming>,
) -> std::io::Result<(std::sync::mpsc::Sender<String>, Arc<Mutex<Child>>)> {
    let [program, arguments @ ..] = command else {
        return Err(std::io::Error::other("no command was given"));
    };
    #[expect(clippy::disallowed_methods, reason = "the backend itself")]
    let mut command = Command::new(program);
    command.args(arguments).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn()?;
    let (Some(input), Some(output), Some(errors)) = (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        return Err(std::io::Error::other("its input and output are not connected"));
    };
    let child = Arc::new(Mutex::new(child));
    let running = child.clone();
    let (lines, to_write) = std::sync::mpsc::channel();
    std::thread::spawn(move || write(input, &to_write));
    let last_words = std::thread::spawn(move || last_words(errors));
    std::thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if let Some(incoming) = understand(&line)
                && found.unbounded_send(incoming).is_err()
            {
                break;
            }
        }
        // Not before its output ended, so that it can be ended from outside until then.
        let status = running.lock().unwrap_or_else(PoisonError::into_inner).wait();
        let why = last_words.join().ok().filter(|words| !words.is_empty());
        let why = why.unwrap_or_else(|| status.map_or_else(|error| error.to_string(), |status| status.to_string()));
        let _ = found.unbounded_send(Incoming::Ended(why));
    });
    Ok((lines, child))
}

/// Ends, and with it the backend's input and the backend, when the window drops its side.
fn write(mut input: ChildStdin, lines: &std::sync::mpsc::Receiver<String>) {
    for line in lines {
        if writeln!(input, "{line}").and_then(|()| input.flush()).is_err() {
            return;
        }
    }
}

/// The end of what the program wrote about its errors, which is where it says why it stopped.
fn last_words(errors: impl std::io::Read) -> String {
    const ENOUGH: usize = 600;
    let mut words = Vec::new();
    let mut piece = [0; 1024];
    let mut errors = BufReader::new(errors);
    while let Ok(length @ 1..) = errors.read(&mut piece) {
        words.extend_from_slice(&piece[..length]);
        let surplus = words.len().saturating_sub(ENOUGH);
        words.drain(..surplus);
    }
    String::from_utf8_lossy(&words).trim().to_owned()
}

fn understand(line: &str) -> Option<Incoming> {
    let mut value: Value = serde_json::from_str(line).ok()?;
    if value.get("method").and_then(Value::as_str) == Some(EVENT) {
        return serde_json::from_value(value["params"].take()).ok().map(Incoming::Event);
    }
    serde_json::from_value(value).ok().map(Incoming::Answer)
}

#[cfg(test)]
mod tests {
    use super::*;
    // gpui brings a `test` of its own, for tests with a window.
    use std::prelude::v1::test;

    #[test]
    fn lines_are_answers_events_or_nothing() {
        let answer = r#"{"jsonrpc":"2.0","id":"window-1-2-3","result":[]}"#;
        assert!(matches!(understand(answer), Some(Incoming::Answer(_))));
        let event = r#"{"jsonrpc":"2.0","method":"event","params":{"documents":["issue-1"]}}"#;
        assert!(matches!(understand(event), Some(Incoming::Event(Event::Documents(ids))) if ids.len() == 1));
        assert!(understand("Fatal: something printed by a shell").is_none());
        let newer = r#"{"jsonrpc":"2.0","method":"event","params":{"weather":1}}"#;
        assert!(understand(newer).is_none(), "an event this version does not know is passed over");
    }

    #[test]
    fn a_silent_backend_is_given_up_and_a_slow_start_is_not() {
        let mut pulse = Pulse::default();
        assert_eq!([(); 5].map(|()| pulse.beat(true)), [false, false, false, true, true]);
        pulse.heard();
        assert!(!pulse.beat(true), "one word is enough");
        let mut pulse = Pulse::default();
        assert_eq!((1..=7).find(|_| pulse.beat(false)), Some(7));
    }

    #[test]
    fn only_the_end_of_the_errors_is_kept() {
        let errors = "noise\n".repeat(1000) + "The file is from a newer version.\n";
        let words = last_words(errors.as_bytes());
        assert!(words.ends_with("newer version.") && words.len() <= 600);
    }
}
