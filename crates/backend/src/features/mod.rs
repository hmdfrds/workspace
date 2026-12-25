//! What the workspace can do (D6). Each feature is one module with a function `add`; this list is the only other place
//! that knows it. The map will be the next line here.
//!
//! Proof: the tests of [`crate::registry`].

pub mod chat;
pub mod documents;
pub mod pictures;
pub mod repos;
pub mod search;

use crate::registry::Registry;
use workspace_api::wire::{Hello, VERSION};

pub fn all() -> Registry {
    let mut registry = Registry::default();
    registry.on::<Hello>(|_, _, _| Ok(VERSION.to_owned()));
    documents::add(&mut registry);
    pictures::add(&mut registry);
    search::add(&mut registry);
    repos::add(&mut registry);
    chat::add(&mut registry);
    registry
}
