//! What one change did: its files, their line counts, and the patch of one file (R10).
//!
//! Proof: `tests/history.rs`.

use crate::run::{self, Error, Result};
use std::{collections::HashMap, path::Path};
use workspace_api::repos::{Change, FileChange, FileStatus, LineCount};

/// The files of a change, with renames recognised, as a person wants to read them.
pub fn files(dir: &Path, change: &Change) -> Result<Vec<FileChange>> {
    let range = [change.base.as_str(), change.tip.as_str()];
    let raw = run::text(dir, &["diff", "--raw", "-z", "-M", "--no-ext-diff", range[0], range[1], "--"])?;
    let numbers = run::text(dir, &["diff", "--numstat", "-z", "-M", "--no-ext-diff", range[0], range[1], "--"])?;
    let counts = line_counts(&numbers)?;
    let mut fields = raw.split_terminator('\0');
    let mut files = Vec::new();
    while let Some(head) = fields.next() {
        let first = next(&mut fields, "--raw")?;
        let letter = head.rsplit(' ').next().and_then(|word| word.chars().next());
        let (path, status) = match letter {
            Some('A') => (first, FileStatus::Added),
            Some('D') => (first, FileStatus::Deleted),
            Some('R') => (next(&mut fields, "--raw")?, FileStatus::Renamed { from: first }),
            Some('C') => (next(&mut fields, "--raw")?, FileStatus::Added),
            _ => (first, FileStatus::Modified),
        };
        files.push(FileChange { lines: counts.get(&path).copied().flatten(), path, status });
    }
    Ok(files)
}

/// The patch of one file. A renamed file needs both names, or git shows it as new.
pub fn patch(dir: &Path, change: &Change, file: &FileChange) -> Result<String> {
    let mut args = vec!["diff", "-M", "--no-ext-diff", &change.base, &change.tip, "--", &file.path];
    if let FileStatus::Renamed { from } = &file.status {
        args.push(from);
    }
    // Names from git are names, not patterns: a file called `*.md` must not select every Markdown file.
    args.insert(0, "--literal-pathspecs");
    run::text(dir, &args)
}

/// One file of a change with the ids of its two versions, for [`crate::landing`]. Renames are kept as "removed there,
/// added here", because the question there is about text and not about names.
pub(crate) struct RawFile {
    pub path: String,
    pub old_blob: String,
    pub new_blob: String,
}

pub(crate) fn raw(dir: &Path, base: &str, tip: &str) -> Result<Vec<RawFile>> {
    let args = ["diff", "--raw", "-z", "--no-renames", "--no-abbrev", "--no-ext-diff", base, tip, "--"];
    let out = run::text(dir, &args)?;
    let mut fields = out.split_terminator('\0');
    let mut files = Vec::new();
    while let Some(head) = fields.next() {
        let path = next(&mut fields, "--raw")?;
        // ":<old mode> <new mode> <old id> <new id> <letter>"
        let words: Vec<_> = head.trim_start_matches(':').split(' ').collect();
        let [old_mode, new_mode, old_blob, new_blob, _] = words[..] else {
            return Err(Error::Unexpected { command: "diff --raw", detail: head.to_owned() });
        };
        const SUBMODULE: &str = "160000";
        if old_mode != SUBMODULE && new_mode != SUBMODULE {
            files.push(RawFile { path, old_blob: old_blob.to_owned(), new_blob: new_blob.to_owned() });
        }
    }
    Ok(files)
}

fn line_counts(out: &str) -> Result<HashMap<String, Option<LineCount>>> {
    let mut fields = out.split_terminator('\0');
    let mut counts = HashMap::new();
    while let Some(entry) = fields.next() {
        let mut parts = entry.splitn(3, '\t');
        let (added, removed) = (parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
        let path = match parts.next().unwrap_or_default() {
            // A rename has an empty name here, then the old and the new name as fields of their own.
            "" => {
                next(&mut fields, "--numstat")?;
                next(&mut fields, "--numstat")?
            }
            path => path.to_owned(),
        };
        // Files that are not text have "-" instead of numbers.
        let count = added.parse().ok().zip(removed.parse().ok());
        counts.insert(path, count.map(|(added, removed)| LineCount { added, removed }));
    }
    Ok(counts)
}

fn next<'a>(fields: &mut impl Iterator<Item = &'a str>, command: &'static str) -> Result<String> {
    let missing = || Error::Unexpected { command, detail: "a file name is missing".to_owned() };
    fields.next().map(str::to_owned).ok_or_else(missing)
}
