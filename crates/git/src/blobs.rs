//! Reads many file versions with one git process (D8).
//!
//! One process per file took 46 s for 1,495 files (`docs/design/where-did-it-land.md`); `git cat-file --batch` is git's
//! own way to read many objects in one go.
//!
//! Proof: `tests/landing.rs`.

use crate::run::{self, Error, Result};
use std::path::Path;

/// Returns the content of each object, in order. `None` means that it does not exist, for example a file that a branch
/// does not have. Names are object ids or `branch:path`.
pub(crate) fn read(dir: &Path, names: &[String]) -> Result<Vec<Option<Vec<u8>>>> {
    // A line break would end the name early and shift every answer after it. Such a file counts as missing.
    let usable: Vec<_> = names.iter().filter(|name| !name.contains('\n')).collect();
    if usable.is_empty() {
        return Ok(vec![None; names.len()]);
    }
    let mut input = Vec::new();
    for name in &usable {
        input.extend_from_slice(name.as_bytes());
        input.push(b'\n');
    }
    let out = run::with_input(dir, &["cat-file", "--batch"], input)?;
    let mut answers = parse(&out, usable.len())?.into_iter();
    Ok(names.iter().map(|name| if name.contains('\n') { None } else { answers.next().flatten() }).collect())
}

fn parse(mut out: &[u8], count: usize) -> Result<Vec<Option<Vec<u8>>>> {
    let unexpected = |detail: &str| Error::Unexpected { command: "cat-file --batch", detail: detail.to_owned() };
    let mut found = Vec::with_capacity(count);
    for _ in 0..count {
        let end = out.iter().position(|&b| b == b'\n').ok_or_else(|| unexpected("the output ended early"))?;
        let head = String::from_utf8_lossy(&out[..end]).into_owned();
        out = &out[end + 1..];
        // "<id> <type> <size>", or "<name> missing", or "<name> ambiguous". A name may contain spaces.
        let mut words = head.rsplitn(3, ' ');
        let (last, kind) = (words.next().unwrap_or_default(), words.next().unwrap_or_default());
        let Ok(size) = last.parse::<usize>() else {
            found.push(None);
            continue;
        };
        let body = out.get(..size).ok_or_else(|| unexpected("a file ended early"))?;
        found.push((kind == "blob").then(|| body.to_vec()));
        out = out.get(size + 1..).ok_or_else(|| unexpected("a file ended early"))?;
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_keep_their_order_when_some_are_missing() {
        let out = b"aa blob 3\na\nb\nmain:no such file missing\nbb tree 2\nxy\ncc blob 0\n\n";
        let found = parse(out, 4).unwrap();
        assert_eq!(found, vec![Some(b"a\nb".to_vec()), None, None, Some(Vec::new())]);
    }

    #[test]
    fn a_cut_off_answer_is_an_error_and_not_a_short_file() {
        assert!(parse(b"aa blob 30\nabc\n", 1).is_err());
        assert!(parse(b"", 1).is_err());
    }
}
