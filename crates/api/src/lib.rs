//! The contract of the workspace (decisions D1 and D6 in `docs/ARCHITECTURE.md`).
//!
//! The window, the AI and the command line can only do what is written here, and all three do it the same way. This
//! crate has no input or output, so the window can depend on it without reaching the database, git or opencode.
//!
//! A new feature adds its requests in a module of its own. Each names who may make it and what comes back.

pub mod call;
pub mod chat;
pub mod documents;
pub mod links;
pub mod pictures;
pub mod repos;
pub mod wire;

pub use call::{Access, Call, Caller, Reason, Refusal, Role};
