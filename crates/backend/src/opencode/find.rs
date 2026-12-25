//! Where opencode's server is.
//!
//! opencode runs one server for all of a user's clients and writes its address and password to a file. Its own desktop
//! app finds it the same way (`packages/desktop/crates/opencode-kit/src/local_service.rs`, v2.6.4). Using that one
//! server is what makes the chat in the window and in the terminal the same chat (R8).

use super::http::Server;
use crate::app::unavailable;
use serde_json::Value;
use std::{path::PathBuf, process::Command};
use workspace_api::{Reason, Refusal, documents::Settings};

/// The running server. Starts it when it is not there.
pub fn server(settings: &Settings) -> Result<Server, Refusal> {
    // For tests, and for a server that is not the shared one.
    if let Ok(address) = std::env::var("WORKSPACE_OPENCODE_URL") {
        let server = Server::new(&address, &std::env::var("WORKSPACE_OPENCODE_PASSWORD").unwrap_or_default());
        server.check()?;
        return Ok(server);
    }
    if let Some(server) = registered()
        && server.check().is_ok()
    {
        return Ok(server);
    }
    start(settings)?;
    let server = registered().ok_or_else(|| Refusal::new(Reason::Unavailable, "opencode did not say where it is."))?;
    server.check()?;
    Ok(server)
}

fn registered() -> Option<Server> {
    let state = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from).or_else(|| {
        let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
        Some(PathBuf::from(home).join(".local").join("state"))
    })?;
    let text = std::fs::read_to_string(state.join("opencode").join("service.json")).ok()?;
    let service: Value = serde_json::from_str(&text).ok()?;
    Some(Server::new(service["url"].as_str()?, service["password"].as_str().unwrap_or_default()))
}

/// `opencode service start` returns when the server answers.
fn start(settings: &Settings) -> Result<(), Refusal> {
    let program = settings.opencode.clone().unwrap_or_else(|| "opencode".to_owned());
    let mut command = Command::new(&program);
    command.args(["service", "start"]).stdin(std::process::Stdio::null());
    workspace_git::no_window(&mut command);
    let out = command.output().map_err(unavailable(&format!("{program} could not be started")))?;
    if out.status.success() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&out.stderr);
    let last = text.lines().rfind(|line| !line.trim().is_empty()).unwrap_or("it did not say why");
    Err(Refusal::new(Reason::Unavailable, format!("opencode did not start: {}", last.trim())))
}
