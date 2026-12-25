//! What the workspace reads from git: repositories, changes, and where a change has landed (R10, R11, R12).

use crate::{
    call::{Access, Call},
    documents::{Decision, DocId},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Repo {
    /// Folder name, unique below the root in practice: ui, backend.
    pub name: String,
    /// The main worktree, or the repository itself when it is bare.
    pub path: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Worktree {
    pub path: String,
    pub head: Option<String>,
    /// `None` when no branch is checked out.
    pub branch: Option<String>,
    /// The folder is gone but git still lists it.
    pub missing: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Change {
    /// The commit that brought it in, or the newest commit of the branch.
    pub id: String,
    /// The change is everything between `base` and `tip`.
    pub base: String,
    pub tip: String,
    /// For a merge, the last commit of the branch that was merged. An approval of the branch counts for the merge.
    pub head: Option<String>,
    pub title: String,
    pub author: String,
    /// Seconds since 1970.
    pub time: i64,
    pub branch: Option<String>,
    /// Number of the pull request.
    pub number: Option<u32>,
    /// Issue keys such as `SHOP-142`, from the title and the branch name. They connect changes across repositories.
    pub keys: Vec<String>,
    pub stage: Stage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// On the main branch or on a release.
    Merged,
    /// On a branch of its own.
    Open,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FileStatus {
    Added,
    Modified,
    Deleted,
    Renamed { from: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FileChange {
    pub path: String,
    pub status: FileStatus,
    /// `None` for files that are not text.
    pub lines: Option<LineCount>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LineCount {
    pub added: u32,
    pub removed: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RiskKind {
    /// Data that has been changed cannot be brought back by reverting a commit.
    Database,
    Security,
    /// Programs that call it break without being changed themselves.
    Api,
    /// Differs between machines, so tests rarely cover it.
    Configuration,
    /// A mistake is no longer noticed.
    RemovedTests,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Risk {
    pub kind: RiskKind,
    pub files: Vec<String>,
}

/// Whether a change is on a branch, by its text and not by its commits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Landing {
    Landed,
    /// Parts of it are there. Somebody has to look.
    Check,
    NotThere,
    /// It has no text that could be compared, such as a picture.
    Unknown,
}

/// The repositories of the workspace and their worktrees.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Repos {}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RepoState {
    pub repo: Repo,
    /// The branch finished work goes to.
    pub main: Option<String>,
    /// Its other branches, the newest first.
    pub branches: Vec<String>,
    pub worktrees: Vec<WorktreeState>,
    /// When the server was last asked for news, in seconds since 1970. What happened after it is not known here.
    pub fetched: Option<i64>,
    /// Why this repository could not be read.
    pub problem: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct WorktreeState {
    #[serde(flatten)]
    pub worktree: Worktree,
    /// Files that are changed but not committed.
    pub uncommitted: Option<u32>,
}

impl Call for Repos {
    type Reply = Vec<RepoState>;
    const NAME: &'static str = "repos";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Lists the repositories, their worktrees and branches, and how many files are changed \
        but not committed in each.";
}

/// The last changes over all repositories. Changes with the same issue key or branch are one piece of work.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Changes {
    pub limit: u32,
}

/// One piece of work, in one or several repositories.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Work {
    pub title: String,
    /// Issues it belongs to: by their key, or by a branch that is named after them, such as `issue-12-login`.
    pub issues: Vec<DocId>,
    /// The newest first.
    pub parts: Vec<Part>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Part {
    pub repo: String,
    #[serde(flatten)]
    pub change: Change,
    pub risks: Vec<Risk>,
    pub files: u32,
    pub lines: LineCount,
    pub reading: Reading,
}

/// Whether Firda has to read a change, and whether that happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Reading {
    /// Nothing in it is risky, or it is from before the workspace.
    Optional,
    Needed,
    Approved,
    Rejected,
}

impl From<Decision> for Reading {
    fn from(decision: Decision) -> Self {
        match decision {
            Decision::Approved => Self::Approved,
            Decision::Rejected => Self::Rejected,
        }
    }
}

impl Call for Changes {
    type Reply = Vec<Work>;
    const NAME: &'static str = "changes";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Lists the last merged changes and the unfinished work of all repositories, read from \
        git, with what is risky about each and whether Firda has read it.";
}

/// One change with its files and the branches it has reached.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GetChange {
    pub repo: String,
    /// The `id` or the first characters of it.
    pub commit: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ChangeDetail {
    #[serde(flatten)]
    pub part: Part,
    pub changed: Vec<FileChange>,
    /// For the main branch and every release branch.
    pub landed: Vec<Landed>,
    /// Files that nearly always changed together with these, and did not this time.
    pub usually_also: Vec<Habit>,
    pub approval: Option<DocId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Landed {
    pub branch: String,
    pub landing: Landing,
    /// Lines of the change that are on the branch, and how many it has.
    pub found: u32,
    pub total: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Habit {
    /// The file that did not change.
    pub path: String,
    /// The file in this change it usually goes with.
    pub with: String,
    /// It changed `together` of the last `times` times.
    pub together: u32,
    pub times: u32,
}

impl Call for GetChange {
    type Reply = ChangeDetail;
    const NAME: &'static str = "change";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Reads one change: its files, its risks and which release branches it has reached. \
        Whether it reached a branch is decided by the text on that branch, so rewritten ports count too.";
}

/// The changed lines of one file.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Patch {
    pub repo: String,
    pub commit: String,
    pub path: String,
}

impl Call for Patch {
    type Reply = String;
    const NAME: &'static str = "patch";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Shows the changed lines of one file of a change, as a unified diff.";
}

/// The name an approval uses for a change.
pub fn change_target(repo: &str, tip: &str) -> String {
    format!("change:{repo}@{tip}")
}
