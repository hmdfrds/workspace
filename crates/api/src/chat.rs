//! The one chat, the helpers that work for it, and the questions they wait on (R7, R8, R9).
//!
//! These types say what the screen needs and nothing about opencode, whose own shapes change often. Only the backend's
//! `opencode` module knows those (D7).

use crate::call::{Access, Call};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Whether the chat on the screen can be trusted to be current.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Link {
    /// The files that give opencode the workspace's tools are not in the root folder yet.
    NotSetUp,
    /// Set up, but opencode is not running or does not answer.
    Down {
        why: String,
    },
    /// Connected, and still reading what was missed.
    Loading,
    Live,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Message {
    /// Ids sort by time.
    pub id: String,
    /// Milliseconds since 1970.
    pub time: i64,
    pub from: Speaker,
    pub parts: Vec<Part>,
    /// Still being written.
    pub open: bool,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Speaker {
    Owner,
    Ai,
    /// The report of a helper, by its name.
    Helper(String),
    /// A note by opencode itself, such as "the older part was summarised".
    System,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    /// Markdown.
    Text(String),
    Thinking(String),
    Step(Step),
}

/// Something the AI did on the way to its answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Step {
    pub id: String,
    /// `workspace_create`, `read`, `subagent`.
    pub tool: String,
    /// What it was about, in a few words: a title, a file, a command.
    pub about: String,
    pub state: StepState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StepState {
    Running,
    Done,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Helper {
    /// Its own chat.
    pub id: String,
    pub title: String,
    /// The kind of helper, as opencode names it.
    pub agent: String,
    pub state: HelperState,
    pub started: i64,
    pub updated: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HelperState {
    Working,
    /// It asked something and waits for Firda.
    Waiting,
    Done,
    Failed,
    Stopped,
}

/// An AI wants to do something its rules do not allow without a yes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Question {
    pub id: String,
    /// The chat it comes from: the main one or a helper's.
    pub session: String,
    /// `shell`, `edit`.
    pub action: String,
    /// The command or the files, exactly as they would be used.
    pub about: Vec<String>,
    pub why: Option<String>,
}

/// Everything about the chat but its messages.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GetState {}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct State {
    pub link: Link,
    /// The main AI is working on an answer.
    pub busy: bool,
    pub helpers: Vec<Helper>,
    pub questions: Vec<Question>,
}

impl Call for GetState {
    type Reply = State;
    const NAME: &'static str = "chat_state";
    const ACCESS: Access = Access::Owner;
    const ABOUT: &'static str = "Whether opencode is connected, which helpers work, and what they ask.";
}

/// Reads messages, the oldest first.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Messages {
    /// A helper's chat. The main one when left out.
    #[serde(default)]
    pub session: Option<String>,
    /// Only messages older than this one.
    #[serde(default)]
    pub before: Option<String>,
    pub limit: u32,
}

impl Call for Messages {
    type Reply = Vec<Message>;
    const NAME: &'static str = "chat_messages";
    const ACCESS: Access = Access::Owner;
    const ABOUT: &'static str = "Reads the messages of the chat or of a helper.";
}

/// Says something in the chat.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Send {
    /// `msg_…`, chosen by the sender. Sending the same one again does not say it twice.
    pub id: String,
    pub text: String,
}

impl Call for Send {
    type Reply = ();
    const NAME: &'static str = "chat_send";
    const ACCESS: Access = Access::Owner;
    const ABOUT: &'static str = "Sends a message to the main AI.";
}

/// Stops the main AI, or one helper.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Stop {
    #[serde(default)]
    pub session: Option<String>,
}

impl Call for Stop {
    type Reply = ();
    const NAME: &'static str = "chat_stop";
    const ACCESS: Access = Access::Owner;
    const ABOUT: &'static str = "Stops the AI in the middle of its work.";
}

/// Answers a [`Question`].
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Answer {
    pub session: String,
    pub question: String,
    pub allow: bool,
    /// Told to the AI with a no.
    #[serde(default)]
    pub why: Option<String>,
}

impl Call for Answer {
    type Reply = ();
    const NAME: &'static str = "chat_answer";
    const ACCESS: Access = Access::Owner;
    const ABOUT: &'static str = "Allows or refuses what an AI asked for.";
}

/// Puts the workspace's tools and the rules of the main AI into the root folder, where opencode reads them.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SetUp {
    /// Only say which files would be written.
    pub preview: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SetUpFile {
    pub path: String,
    pub content: String,
    /// It is there already and says something else.
    pub replaces: bool,
}

impl Call for SetUp {
    type Reply = Vec<SetUpFile>;
    const NAME: &'static str = "chat_set_up";
    const ACCESS: Access = Access::Owner;
    const ABOUT: &'static str = "Writes the opencode settings of the workspace into its root folder.";
}

/// An id for a new message, in the form opencode gives its own (`packages/schema/src/identifier.ts`, v2.6.4): the time,
/// so that messages sort, and then something that makes it the only one.
pub fn message_id(milliseconds: i64, unique: u64) -> String {
    const SIGNS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    let time = (milliseconds.unsigned_abs() * 0x1000 + 1) & 0xffff_ffff_ffff;
    let mut rest = u128::from(unique);
    // Two runs of a multiplication spread 64 bits over the 14 signs opencode expects.
    let tail: String = (0..14)
        .map(|place| {
            rest = rest.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(place + 1);
            let sign = usize::try_from((rest >> 64) % 62).unwrap_or(0);
            char::from(SIGNS[sign])
        })
        .collect();
    format!("msg_{time:012x}{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_ids_sort_by_time_and_look_like_those_of_opencode() {
        // Taken from a real chat: this message was created at 1798042711196.
        let id = message_id(1_798_042_711_196, 7);
        assert_eq!(&id[..16], "msg_2a3b2749c001");
        assert_eq!(id.len(), "msg_2a3b27488001ylK9KgO5IUZTiP".len());
        assert!(message_id(1_798_042_711_197, 1) > id && message_id(1_798_042_711_196, 8) != id);
    }
}
