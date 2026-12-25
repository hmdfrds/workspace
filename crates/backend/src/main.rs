//! The program beside the repositories (D1). It has four doors, and all of them lead to the same table of requests:
//!
//! | Command | Who starts it | Rights |
//! |---|---|---|
//! | `serve` | the window, over a pipe | Firda's |
//! | `mcp` | opencode, once per folder an AI works in | the AI's |
//! | `call <request> [json]` | a shell | the AI's, because an AI has a shell too |
//! | `guard <remote> <url>` | git, before a push by an AI | none: it only looks up approvals |
//!
//! Which door it is decides the rights (D4). A request cannot ask for more. `serve` does not open in a shell that an AI
//! uses, which our plugin marks with [`AI_SHELL`]. That stops mistakes, not intent: a shell can unset a variable.
//!
//! Proof: `tests/doors.rs` runs this program as the window, opencode and git do.

mod app;
mod cache;
mod doors;
mod features;
mod opencode;
mod registry;

use app::App;
use std::{path::PathBuf, process::ExitCode, sync::Arc};

/// Set by `opencode/plugin.js` for every shell command of an AI.
const AI_SHELL: &str = "WORKSPACE_AI_SHELL";

const USAGE: &str =
    "usage: workspace-backend [--data <file>] serve | mcp | call <request> [json] | guard <remote> <url>";

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(code) => code,
        Err(text) => {
            eprintln!("{text}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Vec<String>) -> Result<ExitCode, String> {
    let mut args: Vec<&str> = args.iter().map(String::as_str).collect();
    let data = match args[..] {
        ["--data", file, ..] => {
            args.drain(..2);
            PathBuf::from(file)
        }
        _ => app::default_data_file().ok_or("The home folder is not known. Name the data file with --data.")?,
    };
    let open = || App::open(&data).map(Arc::new).map_err(|refusal| refusal.to_string());
    match args[..] {
        ["serve"] if std::env::var_os(AI_SHELL).is_some() => {
            Err("Only the window uses this. An AI uses the tools of the workspace, or `call`.".to_owned())
        }
        ["serve"] => doors::serve::run(&open()?),
        ["mcp"] => doors::mcp::run(&open()?),
        ["call", name, ref rest @ ..] if rest.len() < 2 => doors::call::run(&open()?, name, rest.first().copied()),
        ["guard", _remote, url] => doors::guard::run(&open()?, url),
        _ => Err(USAGE.to_owned()),
    }
}
