//! One request from a shell: `workspace-backend call list '{"kind":"issue"}'` (D4).
//!
//! It has the AI's rights, because an AI with a shell can start it too.
//!
//! Proof: `tests/doors.rs`, `a_shell_has_the_rights_of_the_ai`.

use crate::{app::App, features};
use serde_json::Value;
use std::{process::ExitCode, sync::Arc};
use workspace_api::Caller;

pub fn run(app: &Arc<App>, name: &str, params: Option<&str>) -> Result<ExitCode, String> {
    let params = params.map_or(Ok(Value::Null), serde_json::from_str);
    let params = params.map_err(|error| format!("The parameters are not JSON: {error}"))?;
    let registry = features::all();
    let caller = Caller::ai(None);
    match registry.run(app, &caller, name, params) {
        Some(Ok(answer)) => {
            println!("{answer:#}");
            Ok(ExitCode::SUCCESS)
        }
        Some(Err(refusal)) => Err(refusal.to_string()),
        None => {
            let names: Vec<_> = registry.offered_to(&caller).map(|entry| entry.name).collect();
            Err(format!("There is no request {name}. There are: {}.", names.join(", ")))
        }
    }
}
