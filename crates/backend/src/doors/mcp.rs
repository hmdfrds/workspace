//! The AI's door: a Model Context Protocol server over standard input and output, started by opencode (D4, D6).
//!
//! The four methods below are all that a server with only tools has to answer (<https://modelcontextprotocol.io>,
//! revision 2025-06-18, "Lifecycle" and "Tools"). The official Rust library would bring an async runtime and about 80
//! packages for them, and is at its 17th version of the third major one. Proof that opencode accepts this: the test
//! with the real opencode in `tests/opencode.rs`.

use crate::{app::App, features, registry::Registry};
use serde::Deserialize as _;
use serde_json::{Value, json};
use std::{
    io::{BufRead, Write},
    process::ExitCode,
    sync::Arc,
};
use workspace_api::{
    Call as _, Caller,
    pictures::{Bytes, Format, GetPicture},
    wire::{Outcome, Request, Response, RpcError, Version, code},
};

const REVISION: &str = "2025-06-18";

/// Told to the AI with the tools.
const INSTRUCTIONS: &str = "The workspace of Firda: issues, a wiki, plans, daily notes, and the changes in all \
    repositories. It is your memory between conversations. Search it before you answer from memory, and write down \
    what should be remembered. The daily note is Firda's and read-only for you.";

pub fn run(app: &Arc<App>) -> Result<ExitCode, String> {
    let registry = features::all();
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|error| format!("The connection broke: {error}"))?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(answer) = answer(app, &registry, &line) {
            let text = serde_json::to_string(&answer).map_err(|error| error.to_string())?;
            writeln!(out, "{text}")
                .and_then(|()| out.flush())
                .map_err(|error| format!("The connection broke: {error}"))?;
        }
        // An update changed the data file. opencode starts the new program in place of this one.
        if app.store.is_outdated() {
            return Err("The workspace was updated.".to_owned());
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn answer(app: &App, registry: &Registry, line: &str) -> Option<Response> {
    let request: Request = match serde_json::from_str(line) {
        Ok(request) => request,
        Err(error) => return Some(failure(Value::Null, code::PARSE, error.to_string())),
    };
    // A notification, such as `notifications/initialized`, gets no answer.
    let id = request.id?;
    let result = match request.method.as_str() {
        "initialize" => json!({
            "protocolVersion": REVISION,
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "workspace", "version": env!("CARGO_PKG_VERSION") },
            "instructions": INSTRUCTIONS,
        }),
        "ping" => json!({}),
        "tools/list" => {
            let caller = Caller::ai(None);
            let tools = registry
                .offered_to(&caller)
                .map(|entry| json!({ "name": entry.name, "description": entry.about, "inputSchema": entry.schema() }));
            json!({ "tools": tools.collect::<Vec<_>>() })
        }
        "tools/call" => {
            let params = request.params;
            let name = params["name"].as_str().unwrap_or_default().to_owned();
            // Documented by opencode for every call it makes for a session.
            let session = params["_meta"]["ai.opencode/sessionID"].as_str().map(str::to_owned);
            match registry.run(app, &Caller::ai(session), &name, params["arguments"].clone()) {
                Some(Ok(value)) => json!({ "content": [content(&name, value)] }),
                // Not a protocol error: the AI reads the reason and can correct itself.
                Some(Err(refusal)) => {
                    json!({ "content": [{ "type": "text", "text": refusal.text }], "isError": true })
                }
                None => return Some(failure(id, code::PARAMS, format!("There is no tool {name}"))),
            }
        }
        other => return Some(failure(id, code::NO_METHOD, format!("There is no method {other}"))),
    };
    Some(Response { jsonrpc: Version::V2, id, outcome: Outcome::Result(result) })
}

/// What the AI gets to see. A picture as text would be a million letters that say nothing. opencode makes large ones
/// smaller before the model gets them (`packages/core/src/tool.ts`, v2.6.4).
fn content(name: &str, value: Value) -> Value {
    if name == GetPicture::NAME
        && let Ok(picture) = Bytes::deserialize(&value)
        && let Some(format) = Format::of(&picture.0)
    {
        return json!({ "type": "image", "data": value, "mimeType": format.mime() });
    }
    json!({ "type": "text", "text": value.to_string() })
}

fn failure(id: Value, code: i32, message: String) -> Response {
    Response { jsonrpc: Version::V2, id, outcome: Outcome::Error(RpcError { code, message, data: None }) }
}
