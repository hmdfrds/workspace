//! Where the window is, and how every part of it goes somewhere else: [`go`] (D11).
//!
//! A place is plain data. Search results, links in a text, buttons and the AI's messages can all name one without
//! knowing the page that shows it.
//!
//! Proof: the tests below.

use crate::data::Data;
use gpui_kit::*;
use workspace_api::documents::{DocId, Fields, Kind, Place};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    NeedsYou,
    /// Today when there is no day.
    Note(Option<DocId>),
    Issues,
    Changes,
    Change {
        repo: String,
        commit: String,
    },
    Wiki,
    Settings,
    /// An issue, a page or a plan. An answer of Firda's has no page: [`go`] opens what it is about.
    Document(DocId),
    /// A message in the chat.
    Message(String),
}

/// The parts of the window. One of them is marked in the navigation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    NeedsYou,
    Note,
    Issues,
    Changes,
    Wiki,
    Settings,
}

impl Route {
    pub fn to(id: &DocId) -> Self {
        match id.kind() {
            Kind::Day => Self::Note(Some(id.clone())),
            Kind::Tag | Kind::Settings => Self::Settings,
            Kind::Issue | Kind::Page | Kind::Plan | Kind::Approval => Self::Document(id.clone()),
        }
    }

    /// `None` when it is beside the pages: the chat.
    pub fn section(&self) -> Option<Section> {
        Some(match self {
            Self::NeedsYou => Section::NeedsYou,
            Self::Note(_) => Section::Note,
            Self::Issues => Section::Issues,
            Self::Changes | Self::Change { .. } => Section::Changes,
            Self::Wiki => Section::Wiki,
            Self::Settings => Section::Settings,
            Self::Document(id) if id.kind() == Kind::Page => Section::Wiki,
            Self::Document(_) => Section::Issues,
            Self::Message(_) => return None,
        })
    }
}

impl From<Place> for Route {
    fn from(place: Place) -> Self {
        match place {
            Place::Document(id) => Self::to(&id),
            Place::Message(id) => Self::Message(id),
            Place::Change { repo, commit } => Self::Change { repo, commit },
        }
    }
}

/// Where the window was and where it is. Going somewhere new forgets what was ahead, as in a browser.
#[derive(Debug)]
pub struct Trail {
    past: Vec<Route>,
    now: Route,
    ahead: Vec<Route>,
}

impl Trail {
    pub fn new(start: Route) -> Self {
        Self { past: Vec::new(), now: start, ahead: Vec::new() }
    }

    pub fn now(&self) -> &Route {
        &self.now
    }

    pub fn has_past(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn has_ahead(&self) -> bool {
        !self.ahead.is_empty()
    }

    fn go(&mut self, route: Route) {
        if route != self.now {
            self.past.push(std::mem::replace(&mut self.now, route));
            self.ahead.clear();
        }
    }

    fn back(&mut self) {
        if let Some(route) = self.past.pop() {
            self.ahead.push(std::mem::replace(&mut self.now, route));
        }
    }

    fn forward(&mut self) {
        if let Some(route) = self.ahead.pop() {
            self.past.push(std::mem::replace(&mut self.now, route));
        }
    }
}

struct Current(Entity<Trail>);
impl Global for Current {}

pub fn install(start: Route, cx: &mut App) -> Entity<Trail> {
    let trail = cx.new(|_| Trail::new(start));
    cx.set_global(Current(trail.clone()));
    trail
}

fn change(cx: &mut App, step: impl FnOnce(&mut Trail)) {
    let trail = cx.global::<Current>().0.clone();
    trail.update(cx, |trail, cx| {
        step(trail);
        cx.notify();
    });
}

pub fn go(route: Route, cx: &mut App) {
    let route = match &route {
        Route::Document(id) if id.kind() == Kind::Approval => {
            Data::summary(id, cx).and_then(|answer| match &answer.fields {
                Fields::Approval(approval) => about(&approval.target),
                _ => None,
            })
        }
        _ => Some(route),
    };
    if let Some(route) = route {
        change(cx, |trail| trail.go(route));
    }
}

/// Where the thing is that an answer names: a change, or a version of a plan (`Approval::target`).
fn about(target: &str) -> Option<Route> {
    let (thing, version) = target.rsplit_once('@')?;
    match thing.strip_prefix("change:") {
        Some(repo) => Some(Route::Change { repo: repo.to_owned(), commit: version.to_owned() }),
        None => thing.parse().ok().map(Route::Document),
    }
}

pub fn back(cx: &mut App) {
    change(cx, Trail::back);
}

pub fn forward(cx: &mut App) {
    change(cx, Trail::forward);
}

#[cfg(test)]
mod tests {
    use super::*;
    // gpui brings a `test` of its own, for tests with a window.
    use std::prelude::v1::test;

    #[test]
    fn back_and_forward_work_as_in_a_browser() {
        let mut trail = Trail::new(Route::NeedsYou);
        trail.go(Route::Issues);
        trail.go(Route::Issues);
        trail.go(Route::Wiki);
        trail.back();
        assert_eq!((trail.now(), trail.has_ahead()), (&Route::Issues, true));
        trail.back();
        trail.back();
        assert_eq!((trail.now(), trail.has_past()), (&Route::NeedsYou, false));
        trail.forward();
        assert_eq!(trail.now(), &Route::Issues);
        trail.go(Route::Changes);
        assert!(!trail.has_ahead());
    }

    #[test]
    fn an_answer_leads_to_what_it_is_about() {
        let change = Route::Change { repo: "ui".to_owned(), commit: "331fdc24a".to_owned() };
        assert_eq!(about(&workspace_api::repos::change_target("ui", "331fdc24a")), Some(change));
        assert_eq!(about("plan-3@2"), Some(Route::Document("plan-3".parse().unwrap())));
        assert_eq!(about("nothing"), None);
    }

    #[test]
    fn every_kind_of_document_can_be_opened() {
        for kind in Kind::ALL {
            let text = match kind {
                Kind::Settings => "settings".to_owned(),
                Kind::Day => "day-2026-12-24".to_owned(),
                _ => format!("{}-1", kind.name()),
            };
            assert!(Route::to(&text.parse().unwrap()).section().is_some());
        }
    }
}
