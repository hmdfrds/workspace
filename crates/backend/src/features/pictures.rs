//! Pictures in issues, pages and notes (R1). The rules are in the store.

use crate::registry::Registry;
use workspace_api::pictures::{AddPicture, Bytes, GetPicture};

pub fn add(registry: &mut Registry) {
    registry.on::<AddPicture>(|app, _, call| Ok(app.store.add_picture(&call.data.0)?));
    registry.on::<GetPicture>(|app, _, call| Ok(Bytes(app.store.picture(call.id)?)));
}
