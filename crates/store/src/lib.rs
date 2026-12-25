//! Keeps what is written down (decisions D2 to D5 in `docs/ARCHITECTURE.md`).
//!
//! One SQLite file, opened by every program that needs it: the window's backend and one tool server per AI folder. No
//! program owns it, so none has to be running for another to work. Every save adds a whole new version of a document
//! in one transaction; undo, history, sync and conflicts all come from that one table.
//!
//! Proof: `tests/`, and the measurements in `docs/ARCHITECTURE.md`.

mod backup;
mod day;
pub mod file;
mod links;
mod pictures;
mod read;
mod write;

pub use backup::Backup;
pub use day::day_of;
pub use read::words;

use file::Safety;
use rusqlite::{Connection, OpenFlags};
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
};
use workspace_api::{Reason, Refusal};

/// Counts up with every change of the tables. Older programs refuse a newer file.
const SCHEMA: i64 = 1;

pub struct Store {
    path: PathBuf,
    db: Mutex<Connection>,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Refused(#[from] Refusal),
    /// An update of the workspace ran while this program was open. It has to end and be started again.
    #[error("The workspace was updated. This older part of it has to restart.")]
    Outdated,
    #[error("The data file could not be used: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("The data folder could not be used: {0}")]
    Disk(#[from] std::io::Error),
    #[error("A saved document could not be read: {0}")]
    Content(#[from] serde_json::Error),
}

impl From<Error> for Refusal {
    fn from(error: Error) -> Self {
        match error {
            Error::Refused(refusal) => refusal,
            other => Self::new(Reason::Unavailable, other.to_string()),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;

impl Store {
    /// Opens the file, or creates it with its folder.
    pub fn open(path: &Path) -> Result<Self> {
        let db = file::open(path, Safety::Every, |change| match version(change)? {
            0 => {
                change.execute_batch(include_str!("schema.sql"))?;
                Ok(change.pragma_update(None, "user_version", SCHEMA)?)
            }
            SCHEMA => Ok(()),
            _ => Err(Error::Outdated),
        })?;
        Ok(Self { path: path.to_owned(), db: Mutex::new(db) })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Whether an update has changed the file since this program opened it. It can then no longer write.
    pub fn is_outdated(&self) -> bool {
        version(&self.db()).is_ok_and(|version| version != SCHEMA)
    }

    /// Moves the last saves out of the file beside the data (`-wal`) into the data itself, so that somebody who copies
    /// only `workspace.db` has everything. `PASSIVE` because it never waits for another program.
    pub fn gather(&self) -> Result<()> {
        Ok(self.db().query_row("PRAGMA wal_checkpoint(PASSIVE)", [], |_| Ok(()))?)
    }

    fn db(&self) -> MutexGuard<'_, Connection> {
        // A panic cannot leave a half-done write behind, because every write is a transaction.
        self.db.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn version(db: &Connection) -> Result<i64> {
    Ok(db.pragma_query_value(None, "user_version", |row| row.get(0))?)
}

/// Opens a file only to look at it, as a check of a backup does.
fn open_to_read(path: &Path) -> Result<Connection> {
    Ok(Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?)
}
