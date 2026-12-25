//! Repositories and changes, read from git (R10, R11, R12).
//!
//! What a commit did never changes, so it is worked out once and kept in the cache (D8). Only which commits there are
//! is read again every time.

use crate::{
    app::{App, unavailable},
    registry::Registry,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};
use workspace_api::{
    Reason, Refusal,
    documents::{Approval, DocId, Fields, Kind, Settings, Summary},
    repos::{
        Change, ChangeDetail, Changes, FileChange, GetChange, Habit, Landed, Landing, LineCount, Part, Patch, Reading,
        Repo, RepoState, Repos, Stage, Work, WorktreeState, change_target,
    },
};
use workspace_git::{
    detail, discover, habits,
    history::{self, Branch},
    landing, risk,
};

/// Where the last list of changes is kept, for the search.
pub const LAST_LIST: &str = "changes";
/// How many repositories are read at the same time. Each is mostly waiting for git.
const AT_ONCE: usize = 4;

pub fn add(registry: &mut Registry) {
    registry.on::<Repos>(|app, _, _| states(app));
    registry.on::<Changes>(|app, _, call| changes(app, call.limit.clamp(1, 300)));
    registry.on::<GetChange>(|app, _, call| change(app, &call.repo, &call.commit));
    registry.on::<Patch>(|app, _, call| patch(app, &call));
}

/// The repositories found last. Looking for them again takes a walk through the root folder.
#[derive(Default)]
pub struct Repositories {
    found: Mutex<Vec<Repo>>,
}

impl Repositories {
    fn find(&self, settings: &Settings) -> Result<Vec<Repo>, Refusal> {
        if settings.root.is_empty() {
            return Ok(Vec::new());
        }
        let repos = discover::repos(Path::new(&settings.root)).map_err(git)?;
        self.found.lock().unwrap_or_else(PoisonError::into_inner).clone_from(&repos);
        Ok(repos)
    }

    fn named(&self, settings: &Settings, name: &str) -> Result<Repo, Refusal> {
        let known = self.found.lock().unwrap_or_else(PoisonError::into_inner).iter().find(|r| r.name == name).cloned();
        match known {
            Some(repo) => Ok(repo),
            None => self
                .find(settings)?
                .into_iter()
                .find(|repo| repo.name == name)
                .ok_or_else(|| Refusal::not_found(format!("repository {name}"))),
        }
    }
}

fn git(error: workspace_git::Error) -> Refusal {
    unavailable("git could not answer")(error)
}

fn settings(app: &App) -> Result<Settings, Refusal> {
    Ok(app.store.settings()?.unwrap_or_default())
}

/// Does `work` for every item, a few at a time, and keeps the order.
fn each<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, R)>> = Mutex::new(Vec::with_capacity(items.len()));
    std::thread::scope(|scope| {
        for _ in 0..AT_ONCE.min(items.len()) {
            scope.spawn(|| {
                while let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                    && let Some(item) = items.get(index)
                {
                    let result = work(item);
                    done.lock().unwrap_or_else(PoisonError::into_inner).push((index, result));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap_or_else(PoisonError::into_inner);
    done.sort_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, result)| result).collect()
}

fn states(app: &App) -> Result<Vec<RepoState>, Refusal> {
    let repos = app.repositories.find(&settings(app)?)?;
    Ok(each(&repos, |repo| match state(repo) {
        Ok(state) => state,
        // One repository that cannot be read must not hide the others.
        Err(error) => RepoState {
            repo: repo.clone(),
            main: None,
            branches: Vec::new(),
            worktrees: Vec::new(),
            fetched: None,
            problem: Some(error.to_string()),
        },
    }))
}

fn state(repo: &Repo) -> workspace_git::Result<RepoState> {
    let dir = Path::new(&repo.path);
    let main = history::main_branch(dir)?;
    let mut branches: Vec<String> = Vec::new();
    for branch in history::branches(dir)? {
        let short = branch.short().to_owned();
        if main.as_deref() != Some(&branch.name) && !branches.contains(&short) {
            branches.push(short);
        }
    }
    branches.retain(|branch| main.as_deref().is_none_or(|main| main.trim_start_matches("origin/") != branch));
    let worktrees = discover::worktrees(dir)?
        .into_iter()
        .map(|worktree| WorktreeState { uncommitted: discover::uncommitted(Path::new(&worktree.path)).ok(), worktree })
        .collect();
    Ok(RepoState { repo: repo.clone(), main, branches, worktrees, fetched: discover::fetched(dir), problem: None })
}

/// What a change did, in the form that is kept.
#[derive(Serialize, Deserialize)]
struct Facts {
    files: Vec<FileChange>,
}

fn facts(app: &App, repo: &Repo, change: &Change) -> Result<Facts, Refusal> {
    // The two commits say everything; the path is there because two repositories can share an empty tree.
    let key = format!("files:{}:{}:{}", repo.path, change.base, change.tip);
    app.cache.remember(&key, || Ok(Facts { files: detail::files(Path::new(&repo.path), change).map_err(git)? }))
}

fn part(app: &App, settings: &Settings, repo: &Repo, change: Change, files: &[FileChange]) -> Result<Part, Refusal> {
    let risks = risk::risks(files);
    let mut lines = LineCount::default();
    for count in files.iter().filter_map(|file| file.lines) {
        lines.added = lines.added.saturating_add(count.added);
        lines.removed = lines.removed.saturating_add(count.removed);
    }
    let reading = match answer(app, repo, &change)? {
        Some((_, approval)) => approval.decision.into(),
        None if risks.is_empty() || change.time < settings.read_since => Reading::Optional,
        None => Reading::Needed,
    };
    let files = u32::try_from(files.len()).unwrap_or(u32::MAX);
    Ok(Part { repo: repo.name.clone(), change, risks, files, lines, reading })
}

/// Firda's answer to this exact commit, or to the branch before it was merged.
fn answer(app: &App, repo: &Repo, change: &Change) -> Result<Option<(DocId, Approval)>, Refusal> {
    for commit in std::iter::once(&change.tip).chain(&change.head) {
        if let Some(answer) = app.store.approval_of(&change_target(&repo.name, commit))? {
            return Ok(Some(answer));
        }
    }
    Ok(None)
}

fn changes(app: &App, limit: u32) -> Result<Vec<Work>, Refusal> {
    let settings = settings(app)?;
    let repos = app.repositories.find(&settings)?;
    let limit = usize::try_from(limit).unwrap_or(usize::MAX);
    // A repository that cannot be read shows its problem in the list of repositories. Here it has no changes.
    let found = each(&repos, |repo| changes_of(repo, &settings, limit).unwrap_or_default());
    let mut all: Vec<_> = repos
        .iter()
        .zip(found)
        .flat_map(|(repo, changes)| changes.into_iter().map(move |change| (repo, change)))
        .collect();
    all.sort_by_key(|(_, change)| std::cmp::Reverse(change.time));
    all.truncate(limit);
    let parts = each(&all, |(repo, change)| {
        let facts = facts(app, repo, change)?;
        part(app, &settings, repo, change.clone(), &facts.files)
    });
    let mut works = group(parts.into_iter().collect::<Result<_, _>>()?);
    let issues = app.store.list(Kind::Issue, true)?;
    for work in &mut works {
        work.issues = issues.iter().filter(|issue| belongs(work, issue)).map(|issue| issue.id.clone()).collect();
    }
    app.cache.put(LAST_LIST, &works)?;
    Ok(works)
}

fn changes_of(repo: &Repo, settings: &Settings, limit: usize) -> workspace_git::Result<Vec<Change>> {
    let dir = Path::new(&repo.path);
    let shared = history::shared(dir, &settings.branches)?;
    let Some(main) = shared.first() else { return Ok(Vec::new()) };
    // git counts in seconds. Of two changes in the same one, the unfinished one is the newer.
    let mut changes = history::open(dir, &shared, limit)?;
    changes.extend(history::merged(dir, &main.name, limit)?);
    Ok(changes)
}

/// Puts changes with a common issue key or branch name together, over all repositories. The order stays: the newest
/// change decides the place of its group.
fn group(parts: Vec<Part>) -> Vec<Work> {
    let mut works: Vec<Work> = Vec::new();
    let mut place: HashMap<String, usize> = HashMap::new();
    for part in parts {
        let mut names: Vec<_> = part.change.keys.iter().map(|key| format!("key {key}")).collect();
        // Only between repositories: in one, a branch name such as `fix` is used again for something else.
        names.extend(part.change.branch.iter().map(|branch| format!("branch {branch}")));
        let group = names.iter().find_map(|name| {
            let index = *place.get(name)?;
            let other = &works[index].parts;
            (name.starts_with("key") || other.iter().all(|other| other.repo != part.repo)).then_some(index)
        });
        let index = group.unwrap_or(works.len());
        for name in names {
            place.entry(name).or_insert(index);
        }
        match works.get_mut(index) {
            Some(work) => work.parts.push(part),
            None => works.push(Work { title: part.change.title.clone(), issues: Vec::new(), parts: vec![part] }),
        }
    }
    works
}

/// Whether a piece of work is about an issue: a branch starts with its id, or both have the same key.
fn belongs(work: &Work, issue: &Summary) -> bool {
    let Fields::Issue(fields) = &issue.fields else { return false };
    work.parts.iter().any(|part| {
        let named = |branch: &String| {
            // `issue-1` must not match `issue-12-login`.
            let name = branch.rsplit('/').next().unwrap_or(branch);
            name.strip_prefix(issue.id.as_str()).is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_digit()))
        };
        part.change.branch.as_ref().is_some_and(named)
            || fields.key.as_ref().is_some_and(|key| part.change.keys.contains(key))
    })
}

fn change(app: &App, name: &str, commit: &str) -> Result<ChangeDetail, Refusal> {
    let settings = settings(app)?;
    let repo = app.repositories.named(&settings, name)?;
    let dir = PathBuf::from(&repo.path);
    let shared = history::shared(&dir, &settings.branches).map_err(git)?;
    let main = shared.first().ok_or_else(|| Refusal::not_found("main branch"))?;
    let change = history::get(&dir, &shared, commit)
        .map_err(git)?
        .ok_or_else(|| Refusal::not_found(format!("change {commit} in {name}")))?;
    let files = facts(app, &repo, &change)?.files;
    let landed = landed(app, &repo, &shared, &change)?;
    let usually_also = usually_also(app, &repo, main, &files)?;
    let approval = answer(app, &repo, &change)?.map(|(id, _)| id);
    Ok(ChangeDetail {
        part: part(app, &settings, &repo, change, &files)?,
        changed: files,
        landed,
        usually_also,
        approval,
    })
}

fn landed(app: &App, repo: &Repo, shared: &[Branch], change: &Change) -> Result<Vec<Landed>, Refusal> {
    let dir = Path::new(&repo.path);
    let mut landed = Vec::new();
    for branch in shared {
        let name = branch.short().to_owned();
        if history::keeps(dir, &branch.tip, &change.id) {
            // It is part of the branch's history. Later changes to the same lines do not take that back.
            landed.push(Landed { branch: name, landing: Landing::Landed, found: 0, total: 0 });
            continue;
        }
        let key = format!("landing:{}:{}:{}", change.base, change.tip, branch.tip);
        // Without the name of the branch: two branches can be at the same commit.
        let (landing, found, total) = app.cache.remember(&key, || {
            let shares = landing::landing(dir, change, std::slice::from_ref(&branch.tip)).map_err(git)?;
            let share = shares.first().copied().unwrap_or_default();
            Ok((share.landing(), share.found, share.total))
        })?;
        landed.push(Landed { branch: name, landing, found, total });
    }
    Ok(landed)
}

fn usually_also(app: &App, repo: &Repo, main: &Branch, files: &[FileChange]) -> Result<Vec<Habit>, Refusal> {
    let dir = Path::new(&repo.path);
    // Under one name for the repository, so that the last version replaces the one before.
    let key = format!("habits:{}", repo.path);
    let known: Option<(String, Vec<Vec<String>>)> = app.cache.get(&key)?;
    let commits = match known {
        Some((known, commits)) if known == main.tip => commits,
        _ => {
            let commits = habits::commits(dir, &main.name).map_err(git)?;
            app.cache.put(&key, &(&main.tip, &commits))?;
            commits
        }
    };
    let changed: Vec<_> = files.iter().map(|file| file.path.clone()).collect();
    let mut missed = habits::missed(dir, &main.name, &commits, &changed).map_err(git)?;
    missed.truncate(5);
    Ok(missed)
}

fn patch(app: &App, call: &Patch) -> Result<String, Refusal> {
    /// Longer ones are generated files. Nobody reads them, and they would stop the window for seconds.
    const LIMIT: usize = 400_000;
    let settings = settings(app)?;
    let repo = app.repositories.named(&settings, &call.repo)?;
    let dir = Path::new(&repo.path);
    let shared = history::shared(dir, &settings.branches).map_err(git)?;
    let change = history::get(dir, &shared, &call.commit).map_err(git)?;
    let change = change.ok_or_else(|| Refusal::not_found(format!("change {}", call.commit)))?;
    let files = facts(app, &repo, &change)?.files;
    let file = files.iter().find(|file| file.path == call.path);
    let file = file.ok_or_else(|| Refusal::not_found(format!("file {} in this change", call.path)))?;
    let mut patch = detail::patch(dir, &change, file).map_err(git)?;
    if patch.len() > LIMIT {
        let end = (0..=LIMIT).rev().find(|&end| patch.is_char_boundary(end)).unwrap_or(0);
        patch.truncate(end);
        patch.push_str("\n… the rest is not shown, because it is too long.\n");
    }
    Ok(patch)
}

/// The risky changes among commits that are about to be pushed and that nobody approved (R12). `known` is what the
/// server has of the branch already. What cannot be judged is refused, so that it does not pass unseen.
pub fn unread(app: &App, repo: &Repo, commit: &str, known: Option<&str>) -> Result<Vec<Part>, Refusal> {
    let settings = settings(app)?;
    let dir = Path::new(&repo.path);
    // Only what the server has. A commit that is on the release branch here may be the AI's own.
    let mut shared = history::shared(dir, &settings.branches).map_err(git)?;
    shared.retain(|branch| branch.remote);
    if shared.is_empty() {
        let text = "The server's main branch is not known here, so nobody can tell what is new in this push. Firda can \
            push it, or run `git remote set-head origin --auto` first.";
        return Err(Refusal::new(Reason::Unavailable, text));
    }
    let Some(mut change) = history::get(dir, &shared, commit).map_err(git)? else {
        let text =
            "This branch has nothing in common with the main one, so it cannot be compared. Only Firda pushes it.";
        return Err(Refusal::new(Reason::Unavailable, text));
    };
    match known {
        // Judged before, when it was pushed.
        Some(known) if history::keeps(dir, commit, known) => known.clone_into(&mut change.base),
        // A new name for something the server has, such as a tag on a release.
        None if change.stage == Stage::Merged => return Ok(Vec::new()),
        _ => {}
    }
    // Pushed after today's start of the workspace, whatever date the commit carries.
    change.time = i64::MAX;
    let files = detail::files(dir, &change).map_err(git)?;
    let part = part(app, &settings, repo, change, &files)?;
    Ok(if part.reading == Reading::Optional || part.reading == Reading::Approved { Vec::new() } else { vec![part] })
}

/// Whether a push would take commits off a branch that others use too: the main one or a release (R12). `branch` is the
/// server's full name for it, `commit` is `None` when the push deletes the branch.
pub fn loses_work(app: &App, repo: &Repo, branch: &str, commit: Option<&str>, known: &str) -> Result<bool, Refusal> {
    let dir = Path::new(&repo.path);
    let Some(name) = branch.strip_prefix("refs/heads/") else { return Ok(false) };
    let main = history::main_branch(dir).map_err(git)?;
    let is_shared = main.is_some_and(|main| main.trim_start_matches("origin/") == name)
        || settings(app)?.branches.iter().any(|branch| branch == name);
    Ok(is_shared && !commit.is_some_and(|commit| history::keeps(dir, commit, known)))
}

/// The repository a folder belongs to, by its main worktree.
pub fn repo_at(app: &App, folder: &Path) -> Result<Repo, Refusal> {
    let trees = discover::worktrees(folder).map_err(git)?;
    let main = trees.first().ok_or_else(|| Refusal::not_found("repository here"))?;
    let repos = app.repositories.find(&settings(app)?)?;
    repos
        .into_iter()
        .find(|repo| repo.path == main.path)
        .ok_or_else(|| Refusal::not_found(format!("repository {} in the workspace", main.path)))
}

/// Changes when a branch or a worktree changes, and costs one short git command per repository.
pub fn fingerprint(app: &App) -> Result<Vec<(String, String)>, Refusal> {
    let known = app.repositories.found.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let print = |repo: &Repo| {
        let branches = history::branches(Path::new(&repo.path)).unwrap_or_default();
        let tips: Vec<_> = branches.iter().map(|branch| format!("{} {}", branch.name, branch.tip)).collect();
        (repo.name.clone(), tips.join("\n"))
    };
    Ok(each(&known, print))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(repo: &str, title: &str, branch: Option<&str>, keys: &[&str]) -> Part {
        let change = Change {
            id: title.to_owned(),
            base: String::new(),
            tip: title.to_owned(),
            head: None,
            title: title.to_owned(),
            author: String::new(),
            time: 0,
            branch: branch.map(str::to_owned),
            number: None,
            keys: keys.iter().map(|key| (*key).to_owned()).collect(),
            stage: Stage::Open,
        };
        let (risks, lines) = (Vec::new(), LineCount::default());
        Part { repo: repo.to_owned(), change, risks, files: 0, lines, reading: Reading::Optional }
    }

    #[test]
    fn one_piece_of_work_spans_repositories() {
        let works = group(vec![
            part("ui", "a", Some("feature/login"), &["SHOP-1"]),
            part("backend", "b", Some("shop-1-server"), &["SHOP-1"]),
            part("tests", "c", Some("feature/login"), &[]),
            part("ui", "d", Some("fix"), &[]),
            part("ui", "e", Some("fix"), &[]),
            part("backend", "f", None, &[]),
        ]);
        let titles: Vec<Vec<_>> =
            works.iter().map(|work| work.parts.iter().map(|part| part.change.title.as_str()).collect()).collect();
        assert_eq!(titles, [vec!["a", "b", "c"], vec!["d"], vec!["e"], vec!["f"]]);
    }

    #[test]
    fn work_in_parallel_keeps_its_order() {
        let items: Vec<u32> = (0..50).collect();
        assert_eq!(each(&items, |item| item * 2), items.iter().map(|item| item * 2).collect::<Vec<_>>());
        assert!(each(&[] as &[u32], |item| *item).is_empty());
    }
}
