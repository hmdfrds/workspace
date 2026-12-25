//! Which changes there are: merged ones, and work that is still on a branch (R10).
//!
//! A change is what a person would call one: a merged pull request, or a commit made directly on the main branch. The
//! first parent of `main` is not enough to find them: in DSpace 37 of 81 pull requests are not on it, because the
//! branch was once updated by merging in the other direction (`docs/design/evidence/score.mjs`).
//!
//! Proof: `tests/history.rs`.

use crate::run::{self, Error, Result};
use std::{collections::HashSet, path::Path};
use workspace_api::repos::{Change, Stage};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Branch {
    /// `origin/main` or `main`, as git needs it.
    pub name: String,
    pub remote: bool,
    pub tip: String,
    pub time: i64,
}

impl Branch {
    /// `main` for `origin/main`.
    pub fn short(&self) -> &str {
        if self.remote { self.name.split_once('/').map_or(&self.name, |(_, short)| short) } else { &self.name }
    }
}

/// All branches, the newest first.
pub fn branches(dir: &Path) -> Result<Vec<Branch>> {
    list_branches(dir, &[])
}

fn list_branches(dir: &Path, not_merged_into: &[Branch]) -> Result<Vec<Branch>> {
    // %00 is a separator git itself writes here; a branch name can hold neither it nor a line break.
    let format = "--format=%(refname)%00%(objectname)%00%(committerdate:unix)%00%(symref)";
    let mut args = vec!["for-each-ref".to_owned(), "--sort=-committerdate".to_owned(), format.to_owned()];
    args.extend(not_merged_into.iter().map(|branch| format!("--no-merged={}", branch.tip)));
    args.extend(["refs/heads".to_owned(), "refs/remotes".to_owned()]);
    let out = run::text(dir, &args)?;
    let branch = |line: &str| {
        let mut fields = line.split('\0');
        let (name, tip, time, link) = (fields.next()?, fields.next()?, fields.next()?, fields.next()?);
        let (name, remote) = match name.strip_prefix("refs/heads/") {
            Some(name) => (name, false),
            None => (name.strip_prefix("refs/remotes/")?, true),
        };
        // `origin/HEAD` only points at another branch.
        link.is_empty().then(|| Branch {
            name: name.to_owned(),
            remote,
            tip: tip.to_owned(),
            time: time.parse().unwrap_or(0),
        })
    };
    Ok(out.lines().filter_map(branch).collect())
}

/// The branch finished work goes to. The server's own setting first, then the usual names.
pub fn main_branch(dir: &Path) -> Result<Option<String>> {
    if let Ok(name) = run::text(dir, &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"]) {
        return Ok(Some(name.trim().to_owned()));
    }
    let all = branches(dir)?;
    let usual = ["origin/main", "origin/master", "origin/develop", "main", "master", "develop"];
    Ok(usual.iter().find(|name| all.iter().any(|b| b.name == **name)).map(|name| (*name).to_owned()))
}

/// Where finished work ends up: the main branch first, then those of `releases` that exist. The server's copy where
/// there is one, because that is what the team has. Empty without a main branch.
pub fn shared(dir: &Path, releases: &[String]) -> Result<Vec<Branch>> {
    let (main, all) = (main_branch(dir)?, branches(dir)?);
    let Some(main) = all.iter().find(|branch| Some(&branch.name) == main.as_ref()) else { return Ok(Vec::new()) };
    let release = |name: &String| {
        let named: Vec<_> = all.iter().filter(|branch| branch.short() == name || branch.name == *name).collect();
        named.iter().find(|branch| branch.remote).or(named.first()).copied()
    };
    Ok(std::iter::once(main).chain(releases.iter().filter_map(release)).cloned().collect())
}

/// The newest `limit` changes that are on `main`, newest first.
pub fn merged(dir: &Path, main: &str, limit: usize) -> Result<Vec<Change>> {
    let mut seen = HashSet::new();
    let mut changes = Vec::new();
    let count = format!("--max-count={limit}");
    for (walk, only_requests) in [("--first-parent", false), ("--merges", true)] {
        for commit in log(dir, &[walk, &count, main, "--"])? {
            // Off the first parent, a merge without a request number only brought a branch up to date.
            if (!only_requests || merge_of(&commit).number.is_some()) && seen.insert(commit.id.clone()) {
                changes.push(commit);
            }
        }
    }
    changes.sort_by_key(|commit| std::cmp::Reverse(commit.time));
    changes.truncate(limit);
    let empty = if changes.iter().any(|c| c.parent.is_none()) { empty_tree(dir)? } else { String::new() };
    Ok(changes.into_iter().map(|commit| change_of(commit, &empty)).collect())
}

/// Work that is on none of the [`shared`] branches yet, newest first.
pub fn open(dir: &Path, shared: &[Branch], limit: usize) -> Result<Vec<Change>> {
    let mut seen = HashSet::new();
    let mut changes = Vec::new();
    for branch in list_branches(dir, shared)? {
        let short = branch.short().to_owned();
        // The same branch here and on the server is one piece of work. The newer one comes first.
        if shared.iter().any(|shared| shared.short() == short) || !seen.insert(short.clone()) {
            continue;
        }
        let Some(commit) = log(dir, &["--max-count=1", &branch.tip, "--"])?.pop() else { continue };
        changes.extend(change_at(dir, shared, commit, Some(short))?);
        if changes.len() == limit {
            break;
        }
    }
    Ok(changes)
}

/// One change by its commit or the first characters of it, whether it is on a [`shared`] branch or not.
pub fn get(dir: &Path, shared: &[Branch], commit: &str) -> Result<Option<Change>> {
    let name = format!("{commit}^{{commit}}");
    // The name may come from an AI. After `--end-of-options` it cannot be read as one.
    let Ok(id) = run::text(dir, &["rev-parse", "--verify", "--quiet", "--end-of-options", &name]) else {
        return Ok(None);
    };
    let Some(commit) = log(dir, &["--max-count=1", id.trim(), "--"])?.pop() else { return Ok(None) };
    let branch = branches(dir)?.into_iter().find(|branch| branch.tip == commit.id);
    change_at(dir, shared, commit, branch.map(|branch| branch.short().to_owned()))
}

/// Whether `commit` still has everything that `before` had. False for a commit that is not known here, such as one a
/// teammate pushed a minute ago.
pub fn keeps(dir: &Path, commit: &str, before: &str) -> bool {
    run::text(dir, &["merge-base", "--is-ancestor", before, commit]).is_ok()
}

/// What `last` stands for: the change it made, if a shared branch has it, or everything that no shared branch has.
/// `None` without a common commit, because then there is nothing to compare it with.
fn change_at(dir: &Path, shared: &[Branch], last: Commit, branch: Option<String>) -> Result<Option<Change>> {
    if shared.is_empty() {
        return Ok(None);
    }
    // The nearest common commit with any of them (git-merge-base, "Discussion"). With main alone, a small port that was
    // cut from a release would show everything the release has and main has not.
    let mut args = vec!["merge-base", &last.id];
    args.extend(shared.iter().map(|branch| branch.tip.as_str()));
    let Ok(base) = run::text(dir, &args) else { return Ok(None) };
    let base = base.trim();
    if base == last.id {
        let empty = if last.parent.is_none() { empty_tree(dir)? } else { String::new() };
        return Ok(Some(change_of(last, &empty)));
    }
    Ok(Some(Change {
        keys: keys(&[&last.subject, branch.as_deref().unwrap_or_default()]),
        base: base.to_owned(),
        tip: last.id.clone(),
        head: None,
        id: last.id,
        title: last.subject,
        author: last.author,
        time: last.time,
        branch,
        number: None,
        stage: Stage::Open,
    }))
}

struct Commit {
    id: String,
    parent: Option<String>,
    /// The branch that was merged.
    second_parent: Option<String>,
    author: String,
    time: i64,
    subject: String,
    body: String,
}

fn log(dir: &Path, args: &[&str]) -> Result<Vec<Commit>> {
    // Fields end with byte 1 and commits with byte 0. Neither can be typed into a commit message by accident.
    let mut all = vec!["log", "-z", "--format=%H%x01%P%x01%an%x01%ct%x01%s%x01%b"];
    all.extend(args);
    let out = run::text(dir, &all)?;
    out.split_terminator('\0').map(commit).collect()
}

fn commit(record: &str) -> Result<Commit> {
    let fields: Vec<_> = record.splitn(6, '\u{1}').collect();
    let [id, parents, author, time, subject, body] = fields[..] else {
        return Err(Error::Unexpected { command: "log", detail: record.chars().take(80).collect() });
    };
    Ok(Commit {
        id: id.trim().to_owned(),
        parent: parents.split(' ').next().filter(|p| !p.is_empty()).map(str::to_owned),
        second_parent: parents.split(' ').nth(1).map(str::to_owned),
        author: author.to_owned(),
        time: time.parse().unwrap_or(0),
        subject: subject.to_owned(),
        body: body.trim().to_owned(),
    })
}

fn change_of(commit: Commit, empty_tree: &str) -> Change {
    let merge = merge_of(&commit);
    let branch = merge.branch.as_deref().unwrap_or_default();
    Change {
        keys: keys(&[&merge.title, branch]),
        base: commit.parent.unwrap_or_else(|| empty_tree.to_owned()),
        tip: commit.id.clone(),
        head: commit.second_parent,
        id: commit.id,
        title: merge.title,
        author: commit.author,
        time: commit.time,
        branch: merge.branch,
        number: merge.number,
        stage: Stage::Merged,
    }
}

/// The first commit of a repository is compared with "no files". The id of that differs between SHA-1 and SHA-256.
fn empty_tree(dir: &Path) -> Result<String> {
    let id = run::with_input(dir, &["hash-object", "-t", "tree", "--stdin"], Vec::new())?;
    Ok(String::from_utf8_lossy(&id).trim().to_owned())
}

struct Merge {
    title: String,
    branch: Option<String>,
    number: Option<u32>,
}

/// Reads the messages that GitHub, Bitbucket, GitLab and git itself write when a branch is merged.
fn merge_of(commit: &Commit) -> Merge {
    let subject = commit.subject.trim();
    let body_title =
        || commit.body.lines().map(str::trim).find(|line| !line.is_empty() && !line.starts_with(['*', '-']));
    let named = |branch: &str, number: Option<u32>, title: Option<&str>| Merge {
        title: title.map_or_else(|| words_of(branch), str::to_owned),
        branch: Some(branch.to_owned()),
        number,
    };
    if commit.second_parent.is_some() {
        // GitHub: "Merge pull request #12 from owner/branch", title in the body
        if let Some((number, from)) = subject.strip_prefix("Merge pull request #").and_then(|s| s.split_once(" from "))
        {
            return named(from.split_once('/').map_or(from, |(_, branch)| branch), number.parse().ok(), body_title());
        }
        // Bitbucket Cloud: "Merged in branch (pull request #12)", title in the body
        if let Some((branch, rest)) = subject.strip_prefix("Merged in ").and_then(|s| s.split_once(" (pull request #"))
        {
            return named(branch, rest.trim_end_matches(')').parse().ok(), body_title());
        }
        // Bitbucket Data Center: "Pull request #12: Title", then "Merge in PROJECT/repo from branch to main"
        if let Some((number, title)) = subject.strip_prefix("Pull request #").and_then(|s| s.split_once(": ")) {
            let from = commit.body.lines().find_map(|line| line.trim().strip_prefix("Merge in ")?.split_once(" from "));
            let branch = from.map(|(_, rest)| rest.split(" to ").next().unwrap_or(rest).to_owned());
            return Merge { title: title.to_owned(), branch, number: number.parse().ok() };
        }
        // GitLab and git: "Merge branch 'branch' into 'main'"; GitLab adds "See merge request group/project!12"
        let quoted = ["Merge branch '", "Merge remote-tracking branch 'origin/"];
        if let Some(rest) = quoted.iter().find_map(|start| subject.strip_prefix(start)) {
            let request = commit.body.lines().find_map(|line| line.trim().strip_prefix("See merge request "));
            let number = request.and_then(|line| line.rsplit('!').next()?.parse().ok());
            let title = body_title().filter(|line| number.is_some() && !line.starts_with("See merge request "));
            return named(rest.split('\'').next().unwrap_or(rest), number, title);
        }
    }
    // A squashed pull request: "Title (#12)"
    let squashed =
        subject.strip_suffix(')').and_then(|s| s.rsplit_once(" (#")).and_then(|(t, n)| Some((t, n.parse().ok()?)));
    match squashed {
        Some((title, number)) => Merge { title: title.to_owned(), branch: None, number: Some(number) },
        None => Merge { title: subject.to_owned(), branch: None, number: None },
    }
}

/// `fix/login-cookie` reads as "login cookie".
fn words_of(branch: &str) -> String {
    branch.rsplit('/').next().unwrap_or(branch).replace(['-', '_'], " ")
}

/// Written like an issue key, but a standard or an algorithm.
const NOT_KEYS: [&str; 12] = ["UTF", "SHA", "ISO", "CVE", "RFC", "UTC", "GMT", "HTTP", "TLS", "AES", "RSA", "MD"];

/// Finds issue keys such as `SHOP-142`: capitals and digits, a dash, a number. Branch names often have them in small
/// letters (`feature/shop-142-login`), but `log4j-2` looks the same, so only capitals count.
fn keys(texts: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    for word in texts.iter().flat_map(|text| text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-')) {
        let mut parts = word.split('-').peekable();
        while let Some(project) = parts.next() {
            let named = project.len() >= 2
                && project.starts_with(|c: char| c.is_ascii_uppercase())
                && project.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                && !NOT_KEYS.contains(&project);
            let number =
                parts.peek().filter(|n| !n.is_empty() && n.len() <= 7 && n.chars().all(|c| c.is_ascii_digit()));
            if let (true, Some(number)) = (named, number) {
                let key = format!("{project}-{number}");
                if !found.contains(&key) {
                    found.push(key);
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn merge(subject: &str, body: &str, is_merge: bool) -> (String, Option<String>, Option<u32>) {
        let (subject, body) = (subject.to_owned(), body.to_owned());
        let commit = Commit {
            id: String::new(),
            parent: None,
            second_parent: is_merge.then(String::new),
            author: String::new(),
            time: 0,
            subject,
            body,
        };
        let merge = merge_of(&commit);
        (merge.title, merge.branch, merge.number)
    }

    #[test]
    fn reads_the_merge_messages_of_every_server() {
        let expect = |title: &str, branch: &str, number| (title.to_owned(), Some(branch.to_owned()), number);
        let cases = [
            (
                "Merge pull request #6699 from alanorth/upstream/dspace-10_x",
                "Update isbot",
                expect("Update isbot", "upstream/dspace-10_x", Some(6699)),
            ),
            (
                "Merged in feature/SHOP-1-login (pull request #12)",
                "Fix login\n\n* a commit",
                expect("Fix login", "feature/SHOP-1-login", Some(12)),
            ),
            (
                "Pull request #7: Fix cart",
                "Merge in SHOP/ui from bugfix/cart to develop\n\n* commit",
                expect("Fix cart", "bugfix/cart", Some(7)),
            ),
            (
                "Merge branch 'fix-menu' into 'main'",
                "Fix the menu\n\nSee merge request web/ui!31",
                expect("Fix the menu", "fix-menu", Some(31)),
            ),
            ("Merge branch 'fix-menu'", "", expect("fix menu", "fix-menu", None)),
        ];
        for (subject, body, expected) in cases {
            assert_eq!(merge(subject, body, true), expected, "{subject}");
        }
    }

    #[test]
    fn a_squashed_request_keeps_its_number_and_a_plain_commit_has_none() {
        assert_eq!(merge("Fix cart (#88)", "", false), ("Fix cart".to_owned(), None, Some(88)));
        assert_eq!(merge("Fix cart (again)", "", false), ("Fix cart (again)".to_owned(), None, None));
    }

    #[test]
    fn finds_issue_keys_and_leaves_standards_alone() {
        assert_eq!(keys(&["SHOP-142: read UTF-8 names", "feature/SHOP-142-names-PAY-7"]), ["SHOP-142", "PAY-7"]);
        assert!(keys(&["log4j-2 update", "Merge X-ray", "SHA-256", "A-1"]).is_empty());
    }
}
