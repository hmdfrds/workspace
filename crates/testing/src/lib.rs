//! What the tests of several crates need (D12): a test project, the running program, a stand-in for the AI model, and a
//! real opencode that knows nothing of its user. Only tests depend on this crate.
//!
//! The programs are taken from the folder the tests were built into. `cargo test --workspace` builds them all first;
//! after a change in one crate alone, build the programs before testing another.

#![allow(clippy::unwrap_used, clippy::panic, reason = "a test stops at the first thing that goes wrong")]

mod door;
mod model;
mod opencode;
mod work;

pub use door::Door;
pub use model::Model;
pub use opencode::OpenCode;
pub use work::Work;

use std::path::{Path, PathBuf};
use workspace_api::documents::{Create, Fields, Issue, Settings};

/// The program `name` that was built with the test that is running.
pub fn program(name: &str) -> PathBuf {
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let test = std::env::current_exe().unwrap();
    let found = test.ancestors().skip(1).map(|folder| folder.join(&file)).find(|program| program.is_file());
    found.unwrap_or_else(|| panic!("{file} is not built yet: cargo build --workspace"))
}

pub fn issue(title: &str) -> Create {
    let fields = Fields::Issue(Issue::default());
    Create { title: title.to_owned(), body: String::new(), fields, tags: Vec::new(), id: None }
}

pub fn settings(root: &Path) -> Create {
    let root = root.to_string_lossy().into_owned();
    let settings = Settings { root, branches: vec!["release-1".to_owned()], ..Settings::default() };
    Create { fields: Fields::Settings(settings), ..issue("Settings") }
}
