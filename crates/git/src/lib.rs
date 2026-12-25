//! Reads what happened in the repositories, with the git program itself.
//!
//! Requirements R10 (changes come from git, over several repositories, worktrees and branches), R11 (where did it
//! land) and R12 (what is risky). Nothing here writes to a repository, and nothing here asks the AI: these are the
//! facts the AI's words are compared with.
//!
//! Why the git program and not a library: worktrees, shallow clones, partial clones and the user's own git settings
//! then behave exactly as on the command line. Zed and VS Code do the same.
//!
//! | Module | Job | Proven by |
//! |---|---|---|
//! | [`discover`] | repositories and worktrees below one root folder | `tests/discover.rs` |
//! | [`history`] | merged changes and unfinished work | `tests/history.rs` |
//! | [`detail`] | files, line counts, patches of one change | `tests/history.rs` |
//! | [`landing`] | is a change's text in a branch | `tests/landing.rs`, `docs/design/where-did-it-land.md` |
//! | [`habits`] | files that usually change together | `tests/history.rs` |
//! | [`risk`] | which changes must be read first | tests in the module |

mod blobs;
pub mod detail;
pub mod discover;
pub mod habits;
pub mod history;
pub mod landing;
pub mod risk;
mod run;

pub use landing::Share;
pub use run::{Error, Result, no_window};
