//! Where did it land? (R11)
//!
//! The question is not "is the commit there" but "is the text there": are the lines the change added in the branch's
//! files, and the lines it removed gone. A port that was rewritten by hand or by an AI has new commits, and commit
//! history alone missed 8 of 148 real ports. This rule missed none of them. Measurement, limits and what it cannot
//! know: `docs/design/where-did-it-land.md`.

use crate::{blobs, detail, run::Result};
use std::{collections::HashMap, path::Path};
use workspace_api::repos::{Change, Landing};

/// How much of a change is in a branch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Share {
    pub found: u32,
    pub total: u32,
}

/// Chosen on 198 real cases: every port but one reached 89 %, and no port was below 25 %.
const LANDED_PERCENT: u32 = 85;
const CHECK_PERCENT: u32 = 25;

/// A line with fewer letters and digits, such as `}` or `*/`, is in every file and proves nothing.
const MIN_SIGNS: usize = 6;

impl Share {
    pub fn landing(self) -> Landing {
        if self.total == 0 {
            return Landing::Unknown;
        }
        match self.found.saturating_mul(100) / self.total {
            LANDED_PERCENT.. => Landing::Landed,
            CHECK_PERCENT.. => Landing::Check,
            _ => Landing::NotThere,
        }
    }

    fn add(&mut self, found: bool) {
        self.total += 1;
        self.found += u32::from(found);
    }
}

/// The share of `change` in each branch, in the order of `branches`.
pub fn landing(dir: &Path, change: &Change, branches: &[String]) -> Result<Vec<Share>> {
    let files = detail::raw(dir, &change.base, &change.tip)?;
    let mut names = Vec::with_capacity(files.len() * (2 + branches.len()));
    for file in &files {
        names.push(file.old_blob.clone());
        names.push(file.new_blob.clone());
        names.extend(branches.iter().map(|branch| format!("{branch}:{}", file.path)));
    }
    let blobs = blobs::read(dir, &names)?;
    let mut shares = vec![Share::default(); branches.len()];
    for versions in blobs.chunks(2 + branches.len()) {
        let [old, new, there @ ..] = versions else {
            continue;
        };
        if [old, new].into_iter().flatten().any(|content| is_binary(content)) {
            continue;
        }
        let (old, new) = (old.as_deref().map(lines), new.as_deref().map(lines));
        for (share, there) in shares.iter_mut().zip(there) {
            compare(old.as_ref(), new.as_ref(), there.as_deref().map(lines).as_ref(), share);
        }
    }
    Ok(shares)
}

type Lines<'a> = HashMap<&'a [u8], u32>;

fn compare(old: Option<&Lines>, new: Option<&Lines>, there: Option<&Lines>, share: &mut Share) {
    let count = |side: Option<&Lines>, line: &[u8]| side.and_then(|lines| lines.get(line)).copied().unwrap_or(0);
    for line in new.into_iter().flat_map(HashMap::keys) {
        // A line the file already had proves nothing, even when the change repeats it.
        if count(old, line) == 0 {
            share.add(count(there, line) > 0);
        }
    }
    for (line, &before) in old.into_iter().flatten() {
        if count(new, line) >= before {
            continue;
        }
        match (new, there) {
            // The change removed the whole file: the branch has it or it does not.
            (None, _) => share.add(there.is_none()),
            // The change edited a file the branch does not have: nothing to learn from what is missing.
            (Some(_), None) => {}
            (Some(_), Some(_)) => share.add(count(there, line) < before),
        }
    }
}

fn lines(content: &[u8]) -> Lines<'_> {
    let mut lines = Lines::new();
    for line in content.split(|&b| b == b'\n').map(<[u8]>::trim_ascii) {
        // Letters outside ASCII count as well, or a translation file would have no lines at all.
        if line.iter().filter(|b| b.is_ascii_alphanumeric() || !b.is_ascii()).count() >= MIN_SIGNS {
            *lines.entry(line).or_default() += 1;
        }
    }
    lines
}

/// Git's own rule: a zero byte in the first 8,000 bytes (git source, `buffer_is_binary`).
fn is_binary(content: &[u8]) -> bool {
    content.iter().take(8000).any(|&b| b == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn share(old: Option<&str>, new: Option<&str>, there: Option<&str>) -> Share {
        let mut share = Share::default();
        let [old, new, there] = [old, new, there].map(|side| side.map(|text| lines(text.as_bytes())));
        compare(old.as_ref(), new.as_ref(), there.as_ref(), &mut share);
        share
    }

    #[test]
    fn added_lines_must_be_there_and_removed_lines_gone() {
        let (old, new) = ("keep this\nold value = 1", "keep this\nnew value = 2\nand another line");
        assert_eq!(share(Some(old), Some(new), Some(new)), Share { found: 3, total: 3 });
        assert_eq!(share(Some(old), Some(new), Some(old)), Share { found: 0, total: 3 });
    }

    #[test]
    fn spaces_and_small_signs_do_not_count() {
        assert_eq!(
            share(Some("{\n}"), Some("{\n  long enough line\n}\n}"), Some("\tlong enough line")),
            Share { found: 1, total: 1 }
        );
    }

    #[test]
    fn a_removed_file_has_landed_when_the_branch_lacks_it() {
        assert_eq!(share(Some("something here"), None, None).landing(), Landing::Landed);
        assert_eq!(share(Some("something here"), None, Some("something here")).landing(), Landing::NotThere);
    }

    #[test]
    fn a_file_the_branch_never_had_is_not_a_landed_removal() {
        assert_eq!(share(Some("old text here"), Some("new text here"), None), Share { found: 0, total: 1 });
    }

    #[test]
    fn limits_are_where_the_measurement_put_them() {
        let at = |found, total| Share { found, total }.landing();
        assert_eq!(
            [at(85, 100), at(84, 100), at(25, 100), at(24, 100), at(0, 0)],
            [Landing::Landed, Landing::Check, Landing::Check, Landing::NotThere, Landing::Unknown]
        );
    }

    #[test]
    fn text_without_latin_letters_counts() {
        assert_eq!(share(None, Some("日本語"), Some("日本語")), Share { found: 1, total: 1 });
    }
}
