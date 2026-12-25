//! Everything that is written down: issues, wiki pages, daily notes, plans, approvals, tags and the settings.
//!
//! They are all one shape (D3), so history, undo, tags, links, search, conflicts and the AI's tools exist once. What
//! differs between kinds is in [`Fields`]. A new kind is one entry there and in [`Kind`]; the compiler then lists every
//! place that has to decide something about it.

use crate::call::{Access, Call, Role};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::{fmt, str::FromStr};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Issue,
    Page,
    Day,
    Plan,
    Approval,
    Tag,
    Settings,
}

impl Kind {
    pub const ALL: [Self; 7] =
        [Self::Issue, Self::Page, Self::Day, Self::Plan, Self::Approval, Self::Tag, Self::Settings];

    pub fn name(self) -> &'static str {
        match self {
            Self::Issue => "issue",
            Self::Page => "page",
            Self::Day => "day",
            Self::Plan => "plan",
            Self::Approval => "approval",
            Self::Tag => "tag",
            Self::Settings => "settings",
        }
    }

    /// Who may write it. The daily note is Firda's own text (R3). An approval by the AI would approve nothing (R12).
    pub fn writers(self) -> Access {
        match self {
            Self::Issue | Self::Page | Self::Plan | Self::Tag => Access::Everyone,
            Self::Day | Self::Approval | Self::Settings => Access::Owner,
        }
    }

    /// Whether search shows it as a result of its own.
    pub fn is_searchable(self) -> bool {
        match self {
            Self::Issue | Self::Page | Self::Day | Self::Plan | Self::Approval => true,
            Self::Tag | Self::Settings => false,
        }
    }
}

/// `issue-12`, `page-7`, `day-2026-12-24`, `settings`. Never changes, so links survive a new title.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
pub struct DocId {
    kind: Kind,
    text: String,
}

impl DocId {
    pub fn numbered(kind: Kind, number: u32) -> Self {
        Self { kind, text: format!("{}-{number}", kind.name()) }
    }

    /// The note of one day, `date` as `2026-12-24`.
    pub fn day(date: &str) -> Result<Self, String> {
        format!("day-{date}").parse()
    }

    pub fn settings() -> Self {
        Self { kind: Kind::Settings, text: Kind::Settings.name().to_owned() }
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// `12` for `issue-12`, `2026-12-24` for a day.
    pub fn short(&self) -> &str {
        self.text.split_once('-').map_or(&self.text, |(_, rest)| rest)
    }
}

impl FromStr for DocId {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let wrong = || format!("{text:?} is not an id such as issue-12, page-7 or day-2026-12-24");
        let (name, rest) = text.split_once('-').unwrap_or((text, ""));
        let kind = *Kind::ALL.iter().find(|kind| kind.name() == name).ok_or_else(wrong)?;
        let digits = |s: &str, length: usize| s.len() == length && s.bytes().all(|b| b.is_ascii_digit());
        let fits = match kind {
            Kind::Settings => rest.is_empty() && !text.contains('-'),
            Kind::Day => {
                let parts: Vec<_> = rest.split('-').collect();
                matches!(parts[..], [year, month, day] if digits(year, 4) && digits(month, 2) && digits(day, 2))
            }
            _ => !rest.starts_with('0') && rest.len() < 10 && digits(rest, rest.len().max(1)),
        };
        if fits { Ok(Self { kind, text: text.to_owned() }) } else { Err(wrong()) }
    }
}

impl TryFrom<String> for DocId {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        text.parse()
    }
}

impl From<DocId> for String {
    fn from(id: DocId) -> Self {
        id.text
    }
}

impl fmt::Display for DocId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// What only one kind has. Every field needs a default, so that documents written before it existed can still be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Fields {
    Issue(Issue),
    Page(Page),
    Day,
    Plan(Plan),
    Approval(Approval),
    Tag(Tag),
    Settings(Settings),
}

impl Fields {
    pub fn kind(&self) -> Kind {
        match self {
            Self::Issue(_) => Kind::Issue,
            Self::Page(_) => Kind::Page,
            Self::Day => Kind::Day,
            Self::Plan(_) => Kind::Plan,
            Self::Approval(_) => Kind::Approval,
            Self::Tag(_) => Kind::Tag,
            Self::Settings(_) => Kind::Settings,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Issue {
    pub status: Status,
    pub priority: Priority,
    /// Names of the repositories it touches: ui, backend.
    pub repos: Vec<String>,
    /// Its number in the company's tracker, such as SHOP-142. Connects it to branches and pull requests.
    pub key: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Backlog,
    #[default]
    Todo,
    Doing,
    /// Finished by whoever did it, not yet checked.
    Review,
    Done,
}

impl Status {
    pub const ALL: [Self; 5] = [Self::Backlog, Self::Todo, Self::Doing, Self::Review, Self::Done];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    Low,
    #[default]
    Normal,
    High,
    Urgent,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Page {
    /// The page it is listed under.
    pub parent: Option<DocId>,
}

/// What an AI intends to do. Work starts when Firda approves this exact version of it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Plan {
    pub issue: Option<DocId>,
}

/// Firda's answer to one exact version of something. The body is what Firda understood of it, in their own words.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Approval {
    /// `plan-3@2` for a plan in its second version, `change:ui@<commit>` for a commit. A newer version needs a new one.
    pub target: String,
    pub decision: Decision,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Approved,
    /// The default, because a missing answer must never read as a yes.
    #[default]
    Rejected,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Tag {
    pub color: Color,
}

/// Names and not values: what each looks like is the theme's business.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Color {
    #[default]
    Gray,
    Blue,
    Green,
    Yellow,
    Orange,
    Red,
    Purple,
    Pink,
}

impl Color {
    pub const ALL: [Self; 8] =
        [Self::Gray, Self::Blue, Self::Green, Self::Yellow, Self::Orange, Self::Red, Self::Purple, Self::Pink];
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Settings {
    /// The folder that holds the repositories, as the backend sees it.
    pub root: String,
    /// Branches a finished change may have to reach as well: release-9, release-8.
    pub branches: Vec<String>,
    /// Changes from before this moment, in seconds since 1970, are not presented for reading.
    pub read_since: i64,
    /// Where the daily copy of the data goes in addition to its own folder.
    pub backup_folder: Option<String>,
    /// The id of the one chat, chosen when opencode is set up. `opencode --session <id>` opens it in a terminal.
    pub chat: Option<String>,
    /// The opencode program, when it is not found by its name.
    pub opencode: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Document {
    pub id: DocId,
    /// Counts up with every change. A change names the one it was made on.
    pub rev: u32,
    pub title: String,
    /// Markdown. `[[issue-12]]`, `[[page-7]]` and `[[ui:src/app/login.ts]]` are links.
    pub body: String,
    pub fields: Fields,
    /// Ids of tags.
    pub tags: Vec<DocId>,
    pub archived: bool,
    /// Milliseconds since 1970.
    pub created: i64,
    pub updated: i64,
    /// Who made this version.
    pub by: Role,
}

/// A document in a list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Summary {
    pub id: DocId,
    pub rev: u32,
    pub title: String,
    pub fields: Fields,
    pub tags: Vec<DocId>,
    pub archived: bool,
    pub updated: i64,
    pub by: Role,
}

/// Lists documents of one kind, the ones changed last first.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct List {
    pub kind: Kind,
    /// Also the archived ones.
    #[serde(default)]
    pub archived: bool,
}

impl Call for List {
    type Reply = Vec<Summary>;
    const NAME: &'static str = "list";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Lists all documents of one kind with their fields, newest change first: issues, wiki \
        pages, daily notes (day), plans, approvals, tags or the settings.";
}

/// Reads one document with everything it is connected to.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Get {
    pub id: DocId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Opened {
    pub document: Document,
    /// Documents it links to.
    pub links: Vec<Summary>,
    /// Documents that link to it.
    pub backlinks: Vec<Summary>,
}

impl Call for Get {
    type Reply = Opened;
    const NAME: &'static str = "get";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Reads one document: its Markdown text, fields, tags, the documents it links to and the \
        ones that link to it.";
}

/// Which daily note is being written now. The day starts at 6:30 in the morning.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Today {}

impl Call for Today {
    type Reply = DocId;
    const NAME: &'static str = "today";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Gives the id of today's daily note. The day starts at 6:30 in the morning. The note \
        does not exist until Firda writes something.";
}

/// Writes a new document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Create {
    pub title: String,
    /// Markdown.
    #[serde(default)]
    pub body: String,
    /// The kind, and what belongs to it.
    pub fields: Fields,
    /// Names or ids of existing tags.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Only for the daily note, whose id is its date.
    #[serde(default)]
    pub id: Option<DocId>,
}

impl Call for Create {
    type Reply = Document;
    const NAME: &'static str = "create";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Creates an issue, a wiki page, a plan or a tag. Search first, so that nothing is \
        written twice. Tags must exist: list them, and create a new one only when none fits.";
}

/// Changes parts of a document. What is left out stays as it is.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Update {
    pub id: DocId,
    /// The `rev` of the version this change was made on.
    pub base: u32,
    #[serde(flatten)]
    pub patch: Patch,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Patch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The whole new text. To change a passage, use `replace` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Only the fields to change, such as {"status": "done"}.
    #[serde(skip_serializing_if = "Map::is_empty")]
    pub fields: Map<String, Value>,
    /// Names or ids of existing tags. Replaces the whole list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
}

/// A document after a save, and what happened if someone else had changed it in the meantime.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Saved {
    pub document: Document,
    pub merge: Merge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Merge {
    /// Nobody else had changed it.
    NotNeeded,
    /// Both changes are in the text.
    Both,
    /// Both had changed the same lines. Firda's are in the text, the others are in the history.
    Overlap,
}

impl Call for Update {
    type Reply = Saved;
    const NAME: &'static str = "update";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Changes the title, fields, tags or whole text of a document. `base` is the rev you \
        read. Refused as stale when someone changed it since: read it again. Set archived to true instead of deleting.";
}

/// Replaces one passage in the text of a document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Replace {
    pub id: DocId,
    /// The exact passage, which must occur once. Empty to add at the end.
    pub old: String,
    pub new: String,
}

impl Call for Replace {
    type Reply = Saved;
    const NAME: &'static str = "replace";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Replaces one exact passage in the text of a document, or adds text at its end when \
        `old` is empty. The safest way to edit a page: everything else in it stays untouched.";
}

/// Lists the versions of a document, the newest first.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct History {
    pub id: DocId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Version {
    pub document: DocId,
    pub rev: u32,
    pub title: String,
    pub by: Role,
    pub session: Option<String>,
    pub time: i64,
    /// `created`, `updated`, `restored version 3`.
    pub what: String,
}

impl Call for History {
    type Reply = Vec<Version>;
    const NAME: &'static str = "history";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Lists every version of a document: who changed it, when and what they did.";
}

/// Reads a document as it was in one version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GetVersion {
    pub id: DocId,
    pub rev: u32,
}

impl Call for GetVersion {
    type Reply = Document;
    const NAME: &'static str = "version";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Reads a document as it was in an earlier version.";
}

/// Makes an old version the current one again, as a new version. Nothing is lost by it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Restore {
    pub id: DocId,
    pub rev: u32,
}

impl Call for Restore {
    type Reply = Document;
    const NAME: &'static str = "restore";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Brings back an earlier version of a document as its newest version.";
}

/// The last changes to all documents, newest first.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Activity {
    pub limit: u32,
    /// Only changes by Firda, or only by the AI.
    #[serde(default)]
    pub by: Option<Role>,
}

impl Call for Activity {
    type Reply = Vec<Version>;
    const NAME: &'static str = "activity";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Lists the last changes to all documents: what was written, by whom and when.";
}

/// Finds documents and chat messages by their words.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Search {
    pub text: String,
    #[serde(default = "Search::default_limit")]
    pub limit: u32,
}

impl Search {
    pub fn default_limit() -> u32 {
        20
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Hit {
    pub place: Place,
    pub title: String,
    /// The passage around the match. Matching words stand between U+0002 and U+0003.
    pub passage: String,
    pub time: i64,
}

/// Where a search result can be opened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Document(DocId),
    /// A message in the chat, by its id.
    Message(String),
    Change {
        repo: String,
        commit: String,
    },
}

impl Call for Search {
    type Reply = Vec<Hit>;
    const NAME: &'static str = "search";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Finds issues, wiki pages, daily notes, plans, changes and old chat messages by their \
        words. This is your long-term memory: use it before you answer from the chat alone.";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_read_strictly() {
        for good in ["issue-1", "page-1204", "day-2026-12-24", "settings", "tag-9"] {
            let id: DocId = good.parse().unwrap();
            assert_eq!(id.as_str(), good);
        }
        let bad =
            ["", "issue", "issue-", "issue-0", "issue-01", "issue-x", "day-1", "day-2026-1-2", "settings-1", "x-1"];
        for bad in bad {
            assert!(bad.parse::<DocId>().is_err(), "{bad:?}");
        }
        assert!("issue-99999999999".parse::<DocId>().is_err(), "does not fit a number");
    }

    #[test]
    fn a_document_from_before_a_field_existed_can_be_read() {
        let old: Fields = serde_json::from_str(r#"{"kind":"issue","status":"doing"}"#).unwrap();
        assert_eq!(old, Fields::Issue(Issue { status: Status::Doing, ..Issue::default() }));
        let none: Fields = serde_json::from_str(r#"{"kind":"approval"}"#).unwrap();
        assert_eq!(none, Fields::Approval(Approval { target: String::new(), decision: Decision::Rejected }));
    }

    #[test]
    fn the_day_and_approvals_belong_to_firda() {
        let owned: Vec<_> = Kind::ALL.into_iter().filter(|kind| kind.writers() == Access::Owner).collect();
        assert_eq!(owned, [Kind::Day, Kind::Approval, Kind::Settings]);
    }
}
