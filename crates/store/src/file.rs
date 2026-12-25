//! Opens an SQLite file that several programs use at the same time (D2).
//!
//! Proof: `tests/store.rs`, `many_programs_can_open_a_new_file_at_once`.

use rusqlite::{Connection, Transaction, TransactionBehavior};
use std::{fs::File, path::Path, time::Duration};

#[derive(Clone, Copy, Debug)]
pub enum Safety {
    /// Every save is on the disk before it is answered. The power has failed on this PC before.
    Every,
    /// The last writes may be lost with the power. For what can be read again.
    Most,
}

/// Opens the file and brings its tables up to date with `prepare`, while no other program does the same.
pub fn open<E: From<rusqlite::Error> + From<std::io::Error>>(
    path: &Path,
    safety: Safety,
    prepare: impl FnOnce(&Transaction) -> Result<(), E>,
) -> Result<Connection, E> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    // SQLite does not wait when two programs switch a new file to WAL at once; one gets "database is locked" whatever
    // the timeout. So this part has a lock of its own, released with `lock` at the end, also after a crash.
    let lock = File::create(path.with_extension("lock"))?;
    lock.lock()?;
    let mut db = Connection::open(path)?;
    // Another program may be writing. Its transactions take milliseconds, so this is long.
    db.busy_timeout(Duration::from_secs(10))?;
    db.pragma_update(None, "journal_mode", "wal")?;
    let synchronous = match safety {
        Safety::Every => "full",
        Safety::Most => "normal",
    };
    db.pragma_update(None, "synchronous", synchronous)?;
    let change = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    prepare(&change)?;
    change.commit()?;
    Ok(db)
}
