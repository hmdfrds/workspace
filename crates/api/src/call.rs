//! What a request is, who makes it, and how it is refused (D4, D6).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::fmt;

/// One thing that can be asked of the workspace. The type is the request itself.
pub trait Call: Serialize + DeserializeOwned + JsonSchema + Send + 'static {
    type Reply: Serialize + DeserializeOwned + Send + 'static;
    /// `issues` in `workspace_issues`, as the AI sees it.
    const NAME: &'static str;
    const ACCESS: Access;
    /// What it is for, in one or two sentences. The AI chooses its tools by this text.
    const ABOUT: &'static str;
}

/// Who may make a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Everyone,
    /// Only Firda, in the window. Not even offered to the AI.
    Owner,
}

/// Decided by the program that received the request and never by the request, which could claim anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Owner,
    Ai,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caller {
    pub role: Role,
    /// The chat an AI is working in, so that a change can be traced to the helper that made it. A label, not a right:
    /// opencode's docs say it proves nothing.
    pub session: Option<String>,
    /// Chosen by the sender. A write that is sent again with the same id is not done twice.
    pub request: Option<String>,
}

impl Caller {
    pub fn owner() -> Self {
        Self { role: Role::Owner, session: None, request: None }
    }

    pub fn ai(session: Option<String>) -> Self {
        Self { role: Role::Ai, session, request: None }
    }

    pub fn may(&self, access: Access) -> bool {
        access == Access::Everyone || self.role == Role::Owner
    }
}

/// Why a request was not done. `text` is written for the reader: Firda in the window, or an AI that can correct itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refusal {
    pub reason: Reason,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    NotFound,
    NotAllowed,
    /// The request itself is wrong, and will be wrong again.
    Invalid,
    /// Somebody else changed it in the meantime. Read it again.
    Stale,
    /// Something the workspace needs is not there: git, opencode, the disk.
    Unavailable,
}

impl Refusal {
    pub fn new(reason: Reason, text: impl Into<String>) -> Self {
        Self { reason, text: text.into() }
    }

    pub fn not_found(what: impl fmt::Display) -> Self {
        Self::new(Reason::NotFound, format!("There is no {what}."))
    }

    pub fn invalid(text: impl Into<String>) -> Self {
        Self::new(Reason::Invalid, text)
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl std::error::Error for Refusal {}
