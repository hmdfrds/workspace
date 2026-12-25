//! Finds the repositories below one root folder, and every worktree they have (R10).
//!
//! Firda's root folder is not a repository itself. It holds several (ui, backend, tests), and the AIs add worktrees,
//! inside or outside of it. Measured on seven repositories: 72 extra worktrees, so a worktree is never shown as a
//! repository of its own.
//!
//! Proof: `tests/discover.rs`.

use crate::run::{self, Result};
use std::{collections::BTreeMap, path::Path};
use workspace_api::repos::{Repo, Worktree};

/// Root, `root/ui`, `root/group/ui`. Deeper folders belong to a project and would only cost time.
const DEPTH: usize = 3;

pub fn repos(root: &Path) -> Result<Vec<Repo>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![(root.to_owned(), 1)];
    while let Some((folder, depth)) = folders.pop() {
        // `.git` is a folder in a repository and a file in a worktree.
        if folder.join(".git").exists() {
            // A folder that only looks like a repository must not hide the others.
            if let Ok(repo) = repo(&folder) {
                found.insert(repo.path.clone(), repo);
            }
            continue;
        }
        if depth < DEPTH {
            // A folder that may not be read is skipped for the same reason.
            let entries = std::fs::read_dir(&folder).into_iter().flatten().flatten();
            let is_project = |name: &str| !name.starts_with('.') && name != "node_modules" && name != "target";
            folders.extend(
                entries
                    .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
                    .filter(|entry| is_project(&entry.file_name().to_string_lossy()))
                    .map(|entry| (entry.path(), depth + 1)),
            );
        }
    }
    let mut repos: Vec<_> = found.into_values().collect();
    repos.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.path.cmp(&b.path)));
    Ok(repos)
}

/// The repository a folder belongs to. For a worktree this is its main one: git always lists that first.
fn repo(folder: &Path) -> Result<Repo> {
    let first = worktrees(folder)?.into_iter().next();
    let path = first.map_or_else(|| folder.to_string_lossy().into_owned(), |main| main.path);
    let name = Path::new(&path).file_name().map(|name| name.to_string_lossy().trim_end_matches(".git").to_owned());
    Ok(Repo { name: name.unwrap_or_else(|| path.clone()), path })
}

/// Every worktree of a repository, the main one first (git docs, `git worktree list`).
pub fn worktrees(dir: &Path) -> Result<Vec<Worktree>> {
    let out = run::text(dir, &["worktree", "list", "--porcelain", "-z"])?;
    Ok(parse_worktrees(&out))
}

fn parse_worktrees(out: &str) -> Vec<Worktree> {
    let mut list: Vec<Worktree> = Vec::new();
    for line in out.split('\0') {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        if word == "worktree" {
            list.push(Worktree { path: rest.to_owned(), head: None, branch: None, missing: false });
        } else if let Some(tree) = list.last_mut() {
            match word {
                "HEAD" => tree.head = Some(rest.to_owned()),
                "branch" => tree.branch = Some(rest.trim_start_matches("refs/heads/").to_owned()),
                "prunable" => tree.missing = true,
                _ => {}
            }
        }
    }
    list
}

/// How many files in a worktree are changed but not committed. An AI's unfinished work is often only here.
pub fn uncommitted(worktree: &Path) -> Result<u32> {
    let out = run::text(worktree, &["status", "--porcelain=v2", "-z", "--untracked-files=normal"])?;
    // A renamed file adds a second field with its old name, which has no type letter in front.
    let is_entry = |field: &&str| ["1 ", "2 ", "u ", "? "].iter().any(|start| field.starts_with(start));
    Ok(u32::try_from(out.split_terminator('\0').filter(is_entry).count()).unwrap_or(u32::MAX))
}

/// When the server was last asked for news, in seconds since 1970. What happened there since then is not known here.
pub fn fetched(dir: &Path) -> Option<i64> {
    // git writes this file at every fetch, in the folder that all worktrees of the repository share.
    let folder = run::text(dir, &["rev-parse", "--path-format=absolute", "--git-common-dir"]).ok()?;
    let time = std::fs::metadata(Path::new(folder.trim()).join("FETCH_HEAD")).ok()?.modified().ok()?;
    i64::try_from(time.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs()).ok()
}
