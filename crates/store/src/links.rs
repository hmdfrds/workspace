//! What a document is connected to (D3).
//!
//! They are kept in a table of their own, so that a page knows what points at it, and so that the map can later show
//! issues and pages on the code they are about.
//!
//! Proof: `tests/store.rs`, `links_work_in_both_directions_and_survive_a_new_title`.

use workspace_api::{
    documents::{DocId, Document, Fields},
    links::{Target, brackets},
};

/// Everything a document points at, as it is stored: an id, or `code:ui/src/app/login.ts`.
pub fn targets(document: &Document) -> Vec<String> {
    let mut targets: Vec<String> = document.tags.iter().map(ToString::to_string).collect();
    match &document.fields {
        Fields::Page(page) => targets.extend(page.parent.iter().map(ToString::to_string)),
        Fields::Plan(plan) => targets.extend(plan.issue.iter().map(ToString::to_string)),
        Fields::Approval(approval) => {
            // An approval names a version, `plan-3@2`. It is linked to the plan.
            let id = approval.target.split('@').next().and_then(|id| id.parse::<DocId>().ok());
            targets.push(id.map_or_else(|| approval.target.clone(), |id| id.to_string()));
        }
        Fields::Issue(_) | Fields::Day | Fields::Tag(_) | Fields::Settings(_) => {}
    }
    targets.extend(
        brackets(&document.body)
            .filter_map(|range| Target::parse(&document.body[range]))
            .map(|target| target.to_string()),
    );
    targets.sort();
    targets.dedup();
    targets.retain(|target| target != document.id.as_str());
    targets
}
