//! The lists that several parts of the screen use (D11). Each is asked for once.
//!
//! Proof: `tests/window.rs`.

use crate::query::Query;
use gpui_kit::*;
use workspace_api::{
    documents::{DocId, Fields, Kind, List, Settings, Summary},
    repos::{Changes, Repos},
    wire::Event,
};

/// Work of the last months. Older changes are found by search.
const CHANGES: u32 = 200;

pub struct Data {
    pub issues: Entity<Query<List>>,
    pub pages: Entity<Query<List>>,
    pub days: Entity<Query<List>>,
    pub plans: Entity<Query<List>>,
    pub approvals: Entity<Query<List>>,
    pub tags: Entity<Query<List>>,
    pub settings: Entity<Query<List>>,
    pub repos: Entity<Query<Repos>>,
    pub changes: Entity<Query<Changes>>,
}

impl Global for Data {}

impl Data {
    pub fn install(cx: &mut App) {
        let data = Self {
            issues: list(Kind::Issue, cx),
            pages: list(Kind::Page, cx),
            days: list(Kind::Day, cx),
            plans: list(Kind::Plan, cx),
            approvals: list(Kind::Approval, cx),
            tags: list(Kind::Tag, cx),
            settings: list(Kind::Settings, cx),
            repos: cx.new(|cx| Query::new(Repos {}, |_, event| reads_git(event), cx)),
            changes: cx.new(|cx| Query::new(Changes { limit: CHANGES }, |_, event| reads_git(event), cx)),
        };
        cx.set_global(data);
    }

    pub fn of(cx: &App) -> &Self {
        cx.global::<Self>()
    }

    fn list(&self, kind: Kind) -> &Entity<Query<List>> {
        match kind {
            Kind::Issue => &self.issues,
            Kind::Page => &self.pages,
            Kind::Day => &self.days,
            Kind::Plan => &self.plans,
            Kind::Approval => &self.approvals,
            Kind::Tag => &self.tags,
            Kind::Settings => &self.settings,
        }
    }

    /// All documents of a kind that are not archived. Empty until they are loaded.
    pub fn all(kind: Kind, cx: &App) -> &[Summary] {
        Self::of(cx).list(kind).read(cx).reply().map_or(&[], Vec::as_slice)
    }

    pub fn summary<'a>(id: &DocId, cx: &'a App) -> Option<&'a Summary> {
        Self::all(id.kind(), cx).iter().find(|summary| summary.id == *id)
    }

    /// `None` before the first start is finished.
    pub fn settings(cx: &App) -> Option<(&Summary, &Settings)> {
        let summary = Self::all(Kind::Settings, cx).first()?;
        match &summary.fields {
            Fields::Settings(settings) => Some((summary, settings)),
            _ => None,
        }
    }
}

fn list(kind: Kind, cx: &mut App) -> Entity<Query<List>> {
    cx.new(|cx| {
        let depends = |call: &List, event: &Event| matches!(event, Event::Documents(ids) if has(ids, &[call.kind]));
        Query::new(List { kind, archived: false }, depends, cx)
    })
}

fn has(ids: &[DocId], kinds: &[Kind]) -> bool {
    ids.iter().any(|id| kinds.contains(&id.kind()))
}

/// Settings say which folder is read, issues connect the parts of one piece of work, and approvals are part of the
/// answer too.
pub fn reads_git(event: &Event) -> bool {
    match event {
        Event::Repos => true,
        Event::Documents(ids) => has(ids, &[Kind::Settings, Kind::Issue, Kind::Approval]),
        _ => false,
    }
}
