//! A copy of the data every day (C4). A copy counts only after it was opened and checked.

use crate::{Error, Result, Store, open_to_read};
use std::path::{Path, PathBuf};
use workspace_api::{Reason, Refusal};

/// A week. Every copy holds the whole history, so older ones add nothing but size: a year of heavy use is about 0.3 GB
/// (measured by the council with 109,500 versions of 2 KB). Several, in case one is damaged and nobody notices at once.
const KEEP: usize = 7;
const PREFIX: &str = "workspace-";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Backup {
    Done(PathBuf),
    /// This day has its copy already.
    NotDue,
}

impl Store {
    /// Copies the data into `folder` as `workspace-<day>.db`, unless this day has a copy.
    pub fn back_up(&self, folder: &Path, day: &str) -> Result<Backup> {
        let target = folder.join(format!("{PREFIX}{day}.db"));
        if target.exists() {
            return Ok(Backup::NotDue);
        }
        std::fs::create_dir_all(folder)?;
        // Under another name first, so that a copy that was cut off is never taken for a good one.
        let unfinished = folder.join(format!("unfinished-{}.db", std::process::id()));
        if unfinished.exists() {
            std::fs::remove_file(&unfinished)?;
        }
        self.db().execute("VACUUM INTO ?1", [unfinished.to_string_lossy()])?;
        let answer: String = {
            let copy = open_to_read(&unfinished)?;
            copy.query_row("PRAGMA integrity_check", [], |row| row.get(0))?
        };
        if answer != "ok" {
            let text = format!("The backup is damaged and was not kept: {answer}");
            return Err(Error::Refused(Refusal::new(Reason::Unavailable, text)));
        }
        std::fs::rename(&unfinished, &target)?;
        remove_old(folder)?;
        Ok(Backup::Done(target))
    }
}

/// Removes the oldest of our own copies. The date in the name sorts them, and nothing else in the folder is touched.
fn remove_old(folder: &Path) -> Result<()> {
    let mut copies: Vec<_> = std::fs::read_dir(folder)?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.file_name().and_then(|name| name.to_str()).is_some_and(is_copy))
        .collect();
    copies.sort();
    copies.truncate(copies.len().saturating_sub(KEEP));
    for old in copies {
        std::fs::remove_file(old)?;
    }
    Ok(())
}

/// `workspace-2026-12-24.db`
fn is_copy(name: &str) -> bool {
    name.strip_prefix(PREFIX)
        .and_then(|rest| rest.strip_suffix(".db"))
        .is_some_and(|date| date.len() == 10 && date.bytes().all(|b| b.is_ascii_digit() || b == b'-'))
}
