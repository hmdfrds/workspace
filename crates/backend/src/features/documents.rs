//! Issues, wiki, daily note, plans, approvals, tags and settings (R1 to R5, R12, R13).
//!
//! The rules are in the store. Here each request only finds its function there.

use crate::registry::Registry;
use jiff::{Timestamp, tz::TimeZone};
use workspace_api::{
    Refusal,
    documents::{Activity, Create, DocId, Get, GetVersion, History, List, Replace, Restore, Today, Update},
};
use workspace_store::day_of;

pub fn add(registry: &mut Registry) {
    registry.on::<List>(|app, _, call| Ok(app.store.list(call.kind, call.archived)?));
    registry.on::<Get>(|app, _, call| Ok(app.store.open_document(&call.id)?));
    registry.on::<Today>(|_, _, _| today());
    registry.on::<Create>(|app, caller, call| Ok(app.store.create(caller, call)?));
    registry.on::<Update>(|app, caller, call| Ok(app.store.update(caller, &call.id, call.base, call.patch)?));
    registry.on::<Replace>(|app, caller, call| Ok(app.store.replace(caller, &call.id, &call.old, &call.new)?));
    registry.on::<History>(|app, _, call| Ok(app.store.history(&call.id)?));
    registry.on::<GetVersion>(|app, _, call| Ok(app.store.version(&call.id, call.rev)?));
    registry.on::<Restore>(|app, caller, call| Ok(app.store.restore(caller, &call.id, call.rev)?));
    registry.on::<Activity>(|app, _, call| Ok(app.store.activity(call.limit.min(500), call.by)?));
}

pub fn today() -> Result<DocId, Refusal> {
    day_of(Timestamp::now(), &TimeZone::system()).map_err(Refusal::invalid)
}
