//! The list of changes as plain data (R10). Parts of one piece of work stand together, below its title.
//!
//! Proof: the tests below.

use workspace_api::{
    documents::DocId,
    repos::{Part, Reading, Stage, Work},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Show {
    All,
    /// What Firda has to read.
    ToRead,
    /// Not on the main branch yet.
    Unfinished,
}

pub struct Filter {
    pub words: String,
    pub show: Show,
}

pub enum Row {
    /// A piece of work with changes in more than one place.
    Work {
        title: String,
        issue: Option<DocId>,
        repos: Vec<String>,
    },
    Part {
        part: Box<Part>,
        is_inside: bool,
    },
}

pub fn rows(works: &[Work], filter: &Filter) -> Vec<Row> {
    let words: Vec<String> = filter.words.to_lowercase().split_whitespace().map(str::to_owned).collect();
    let mut rows = Vec::new();
    for work in works {
        let parts: Vec<_> = work.parts.iter().filter(|part| is_shown(part, filter.show) && has(part, &words)).collect();
        if let [part] = parts[..] {
            rows.push(Row::Part { part: Box::new(part.clone()), is_inside: false });
        } else if !parts.is_empty() {
            let mut repos: Vec<_> = parts.iter().map(|part| part.repo.clone()).collect();
            repos.sort_unstable();
            repos.dedup();
            rows.push(Row::Work { title: work.title.clone(), issue: work.issues.first().cloned(), repos });
            rows.extend(parts.into_iter().map(|part| Row::Part { part: Box::new(part.clone()), is_inside: true }));
        }
    }
    rows
}

fn is_shown(part: &Part, show: Show) -> bool {
    match show {
        Show::All => true,
        Show::ToRead => part.reading == Reading::Needed,
        Show::Unfinished => part.change.stage == Stage::Open,
    }
}

/// Every word has to occur in what the row says or in the names a colleague would use for the change.
fn has(part: &Part, words: &[String]) -> bool {
    let change = &part.change;
    let number = change.number.map(|number| format!("#{number}")).unwrap_or_default();
    let branch = change.branch.as_deref().unwrap_or_default();
    let keys = change.keys.join(" ");
    let text = format!("{} {} {number} {branch} {keys} {} {}", change.title, part.repo, change.author, change.id);
    let text = text.to_lowercase();
    words.iter().all(|word| text.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;
    use workspace_api::repos::{Change, LineCount};

    fn part(repo: &str, title: &str, stage: Stage, reading: Reading) -> Part {
        let change = Change {
            id: format!("{repo}-{title}"),
            base: String::new(),
            tip: String::new(),
            head: None,
            title: title.to_owned(),
            author: "Ada".to_owned(),
            time: 0,
            branch: Some("feature/login".to_owned()),
            number: Some(12),
            keys: vec!["SHOP-1".to_owned()],
            stage,
        };
        Part { repo: repo.to_owned(), change, risks: Vec::new(), files: 1, lines: LineCount::default(), reading }
    }

    fn shown(words: &str, show: Show) -> String {
        let works = [
            Work {
                title: "Login".to_owned(),
                issues: Vec::new(),
                parts: vec![
                    part("ui", "Login form", Stage::Open, Reading::Optional),
                    part("backend", "Login check", Stage::Merged, Reading::Needed),
                ],
            },
            Work {
                title: "Typo".to_owned(),
                issues: Vec::new(),
                parts: vec![part("ui", "Typo", Stage::Merged, Reading::Optional)],
            },
        ];
        let name = |row: Row| match row {
            Row::Work { title, repos, .. } => format!("[{title}: {}]", repos.join("+")),
            Row::Part { part, is_inside } => format!("{}{}", if is_inside { "-" } else { "" }, part.change.title),
        };
        rows(&works, &Filter { words: words.to_owned(), show }).into_iter().map(name).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn parts_of_one_piece_of_work_stand_together() {
        assert_eq!(shown("", Show::All), "[Login: backend+ui] -Login form -Login check Typo");
    }

    #[test]
    fn a_filter_leaves_no_empty_headings() {
        assert_eq!(shown("", Show::ToRead), "Login check");
        assert_eq!(shown("", Show::Unfinished), "Login form");
        assert_eq!(shown("shop-1 ui #12 ADA", Show::All), "Login form Typo");
        assert_eq!(shown("nobody", Show::All), "");
    }
}
