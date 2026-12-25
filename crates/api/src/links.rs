//! Links inside Markdown: `[[issue-12]]`, `[[A title]]`, `[[ui:src/app/login.ts]]` (R1, R2).
//!
//! The store resolves and records them, and the window draws them. Both use this, so a link means the same in both.
//!
//! Proof: the tests below.

use crate::documents::DocId;
use std::{fmt, ops::Range};

/// What a link points at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Document(DocId),
    /// A file, by the name of its repository and the path inside it.
    Code {
        repo: String,
        path: String,
    },
}

impl Target {
    /// `None` for a title.
    pub fn parse(text: &str) -> Option<Self> {
        if let Ok(id) = text.parse() {
            return Some(Self::Document(id));
        }
        // `ui:src/login.ts`. A title such as "Release: notes" has a space there and is not a file.
        let (repo, path) = text.split_once(':')?;
        let is_name = !repo.is_empty() && repo.chars().all(|c| c.is_alphanumeric() || "-_.".contains(c));
        (is_name && !path.is_empty() && !path.starts_with([' ', '/']))
            .then(|| Self::Code { repo: repo.to_owned(), path: path.to_owned() })
    }
}

/// As it is kept in the table of links: an id, or `code:ui/src/app/login.ts`.
impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Document(id) => id.fmt(f),
            Self::Code { repo, path } => write!(f, "code:{repo}/{path}"),
        }
    }
}

/// Turns `[[A title]]` into `[[page-7]]` where `find` knows the title, so that the link survives a new title.
/// A title nobody has written yet stays as it is.
pub fn resolve(body: &str, find: impl Fn(&str) -> Option<DocId>) -> String {
    let mut resolved = String::with_capacity(body.len());
    let mut done = 0;
    for range in brackets(body) {
        let text = &body[range.clone()];
        if let Some(id) = Target::parse(text).is_none().then(|| find(text)).flatten() {
            resolved.push_str(&body[done..range.start]);
            resolved.push_str(id.as_str());
            done = range.end;
        }
    }
    resolved.push_str(&body[done..]);
    resolved
}

/// Where the texts between `[[` and `]]` are. Code is left out: `if [[ -f x ]]` is no link.
pub fn brackets(body: &str) -> impl Iterator<Item = Range<usize>> {
    let mut found = Vec::new();
    let mut in_block = false;
    let mut start = 0;
    for line in body.split_inclusive('\n') {
        if line.trim_start().starts_with("```") {
            in_block = !in_block;
        } else if !in_block {
            // Every second part between backticks is code.
            let mut at = start;
            for (number, part) in line.split('`').enumerate() {
                if number % 2 == 0 {
                    let mut rest = 0;
                    while let Some(open) = part[rest..].find("[[").map(|i| rest + i + 2) {
                        let Some(close) = part[open..].find("]]").map(|i| open + i) else { break };
                        if !part[open..close].trim().is_empty() {
                            found.push(at + open..at + close);
                        }
                        rest = close + 2;
                    }
                }
                at += part.len() + 1;
            }
        }
        start += line.len();
    }
    found.into_iter()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::Kind;

    #[test]
    fn finds_documents_and_files_and_no_code() {
        let body = "See [[issue-12]] and [[ui:src/app/login.ts]], [[Not written yet]], [[Release: notes]].\n\
            `[[page-1]]` ü [[page-2]]\n```sh\nif [[ -f x ]]; then [[page-3]]\n```\n[[page-4]] [[ ]] [[open";
        let found: Vec<_> =
            brackets(body).filter_map(|range| Target::parse(&body[range])).map(|target| target.to_string()).collect();
        assert_eq!(found, ["issue-12", "code:ui/src/app/login.ts", "page-2", "page-4"]);
    }

    #[test]
    fn a_known_title_becomes_an_id_and_an_unknown_one_stays() {
        let find = |title: &str| (title == "Deploying").then(|| DocId::numbered(Kind::Page, 7));
        assert_eq!(
            resolve("a [[Deploying]] b [[Later]] c [[issue-1]]", find),
            "a [[page-7]] b [[Later]] c [[issue-1]]"
        );
    }
}
