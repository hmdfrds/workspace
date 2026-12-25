//! What every door works with: the data, the cache, the repositories and the chat (D1).
//!
//! Proof: `tests/doors.rs`.

use crate::{cache::Cache, features::repos::Repositories, opencode::Chat};
use std::{
    path::{Path, PathBuf},
    sync::{
        Mutex, PoisonError,
        mpsc::{Receiver, Sender, channel},
    },
};
use workspace_api::{Refusal, wire::Event};
use workspace_store::Store;

pub struct App {
    pub store: Store,
    pub cache: Cache,
    pub repositories: Repositories,
    pub chat: Chat,
    /// This program, as opencode and git have to start it.
    pub program: PathBuf,
    events: Sender<Event>,
    /// Taken by the door that passes events on. Without one they are dropped with the program.
    receiver: Mutex<Option<Receiver<Event>>>,
}

impl App {
    pub fn open(data: &Path) -> Result<Self, Refusal> {
        let data = std::path::absolute(data).map_err(unavailable("The data folder could not be used"))?;
        let (events, receiver) = channel();
        Ok(Self {
            store: Store::open(&data)?,
            cache: Cache::open(&data.with_file_name("cache.db"))?,
            repositories: Repositories::default(),
            chat: Chat::default(),
            program: std::env::current_exe().map_err(unavailable("This program could not find itself"))?,
            events,
            receiver: Mutex::new(Some(receiver)),
        })
    }

    /// The folder the data is in. Backups and hooks are beside it.
    pub fn folder(&self) -> &Path {
        self.store.path().parent().unwrap_or(Path::new("."))
    }

    pub fn emit(&self, event: Event) {
        // Fails only when nobody listens, and then nobody misses it: an event is a hint (D7).
        let _ = self.events.send(event);
    }

    pub fn take_events(&self) -> Option<Receiver<Event>> {
        self.receiver.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

/// `~/.workspace/workspace.db`. The same name on Windows and in WSL, so that instructions fit both.
pub fn default_data_file() -> Option<PathBuf> {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(home).join(".workspace").join("workspace.db"))
}

/// Turns an error of the system into words, with what was being done.
pub fn unavailable<E: std::fmt::Display>(doing: &str) -> impl Fn(E) -> Refusal + use<'_, E> {
    move |error| Refusal::new(workspace_api::Reason::Unavailable, format!("{doing}: {error}"))
}
