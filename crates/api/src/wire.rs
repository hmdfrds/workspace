//! How requests travel between the window and the backend: JSON-RPC 2.0, one message per line (D1).
//!
//! <https://www.jsonrpc.org/specification>. MCP uses the same envelope, so the AI's door reads its lines with this too.

use crate::{
    call::{Access, Call, Refusal},
    chat,
    documents::DocId,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Request {
    pub jsonrpc: Version,
    /// Without one it is a notification and gets no answer. For a write the window's id also stops it from being done
    /// twice, so it is never used again, not even by the next window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Value>,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Response {
    pub jsonrpc: Version,
    pub id: Value,
    #[serde(flatten)]
    pub outcome: Outcome,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Result(Value),
    Error(RpcError),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RpcError {
    pub code: i32,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Refusal>,
}

/// Codes from the specification, and one of ours for a request that was understood and refused.
pub mod code {
    pub const PARSE: i32 = -32700;
    pub const NO_METHOD: i32 = -32601;
    pub const PARAMS: i32 = -32602;
    pub const REFUSED: i32 = -32000;
}

/// Always `"2.0"`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Version {
    #[default]
    #[serde(rename = "2.0")]
    V2,
}

/// Sent by the backend without being asked, as the parameters of the method [`EVENT`]. An event says that something
/// changed. What it is now, a request says; so a missed event costs time and never correctness.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    /// These were written, by this window or by anyone else.
    Documents(Vec<DocId>),
    Repos,
    ChatState(chat::State),
    /// A new message, or a newer form of one.
    ChatMessage {
        session: String,
        message: chat::Message,
    },
    /// More text for the message that is being written. The whole message follows when it is complete.
    ChatText {
        session: String,
        message: String,
        text: String,
    },
    /// The messages have to be read again, because some may have been missed.
    ChatReload,
}

pub const EVENT: &str = "event";

/// The first request of a window. The two programs are updated separately when the backend runs inside WSL.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Hello {}

impl Call for Hello {
    /// The version of the backend.
    type Reply = String;
    const NAME: &'static str = "hello";
    const ACCESS: Access = Access::Owner;
    const ABOUT: &'static str = "Tells which version of the workspace this is.";
}

/// All parts of the workspace have the same version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_answer_has_either_a_result_or_an_error() {
        let good = Response { jsonrpc: Version::V2, id: json!(1), outcome: Outcome::Result(json!([1])) };
        assert_eq!(serde_json::to_value(&good).unwrap(), json!({"jsonrpc": "2.0", "id": 1, "result": [1]}));
        let bad: Response =
            serde_json::from_value(json!({"jsonrpc": "2.0", "id": "a", "error": {"code": -1, "message": "no"}}))
                .unwrap();
        assert!(matches!(bad.outcome, Outcome::Error(RpcError { code: -1, .. })));
        assert!(serde_json::from_value::<Request>(json!({"jsonrpc": "1.0", "method": "x"})).is_err());
    }
}
