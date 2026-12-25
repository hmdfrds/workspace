//! Files that usually change together. When one of them is missing from a change, it may have been forgotten (R10).
//!
//! This is the "change coupling" of CodeScene (<https://codescene.io/docs/guides/technical/change-coupling.html>). It
//! says what people did so far, not what is right, so it is shown as a hint and never stops anything.
//!
//! Proof: `tests/history.rs`.

use crate::{
    blobs,
    run::{self, Result},
};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};
use workspace_api::repos::Habit;

/// Enough to know the last year or two of a busy repository. Older habits belong to older code.
const COMMITS: &str = "--max-count=2000";
/// A commit with more files is a mass change, such as a new licence header, and says nothing about pairs.
const LARGE: usize = 30;
/// Fewer times are chance.
const TIMES: u32 = 5;
const PERCENT: u32 = 80;

/// The files of each of the last commits.
pub fn commits(dir: &Path, main: &str) -> Result<Vec<Vec<String>>> {
    // Byte 1 before every commit; its names follow, each ended by byte 0.
    let args = ["log", COMMITS, "--no-merges", "--name-only", "--no-renames", "-z", "--format=%x01", main, "--"];
    let out = run::text(dir, &args)?;
    let files = |commit: &str| {
        let names = commit.split('\0').map(|name| name.trim_start_matches('\n'));
        names.filter(|name| !name.is_empty()).map(str::to_owned).collect::<Vec<_>>()
    };
    Ok(out.split('\u{1}').map(files).filter(|files| (2..=LARGE).contains(&files.len())).collect())
}

/// Files that are not in `changed`, although they nearly always changed together with one that is.
pub fn missed(dir: &Path, main: &str, commits: &[Vec<String>], changed: &[String]) -> Result<Vec<Habit>> {
    let changed: HashSet<_> = changed.iter().map(String::as_str).collect();
    let mut times: HashMap<&str, u32> = HashMap::new();
    let mut together: HashMap<(&str, &str), u32> = HashMap::new();
    for files in commits {
        for with in files.iter().map(String::as_str).filter(|file| changed.contains(file)) {
            *times.entry(with).or_default() += 1;
            for path in files.iter().map(String::as_str).filter(|file| !changed.contains(file)) {
                *together.entry((path, with)).or_default() += 1;
            }
        }
    }
    let mut habits: Vec<_> = together
        .into_iter()
        .map(|((path, with), together)| (path, with, together, times.get(with).copied().unwrap_or(together)))
        .filter(|(_, _, together, times)| *times >= TIMES && together * 100 >= times * PERCENT)
        .map(|(path, with, together, times)| Habit { path: path.to_owned(), with: with.to_owned(), together, times })
        .collect();
    // The strongest habit first, and each file once.
    habits.sort_by(|a, b| (b.together, &a.path, &a.with).cmp(&(a.together, &b.path, &b.with)));
    let mut seen = HashSet::new();
    habits.retain(|habit| seen.insert(habit.path.clone()));
    // A file that is gone cannot have been forgotten.
    let names: Vec<_> = habits.iter().map(|habit| format!("{main}:{}", habit.path)).collect();
    let exists = blobs::read(dir, &names)?;
    let mut exists = exists.iter().map(Option::is_some);
    habits.retain(|_| exists.next().unwrap_or(false));
    Ok(habits)
}
