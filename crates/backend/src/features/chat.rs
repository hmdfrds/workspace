//! The one chat with the main AI, its helpers and their questions (R7, R8, R9, R12).

use crate::{opencode::setup, registry::Registry};
use workspace_api::{
    Refusal,
    chat::{Answer, GetState, Messages, Send, SetUp, Stop},
};

pub fn add(registry: &mut Registry) {
    registry.on::<GetState>(|app, _, _| Ok(app.chat.state()));
    // From the cache and not from opencode, so that the chat can be read while opencode is not running.
    registry.on::<Messages>(|app, _, call| {
        let main = app.store.settings()?.and_then(|settings| settings.chat);
        let Some(session) = call.session.or(main) else { return Ok(Vec::new()) };
        app.cache.messages(&session, call.before.as_deref(), call.limit.min(200))
    });
    registry.on::<Send>(|app, _, call| {
        if call.text.trim().is_empty() {
            return Err(Refusal::invalid("There is nothing to send."));
        }
        app.chat.send(&call.id, &call.text)
    });
    registry.on::<Stop>(|app, _, call| app.chat.stop(call.session.as_deref()));
    registry
        .on::<Answer>(|app, _, call| app.chat.answer(&call.session, &call.question, call.allow, call.why.as_deref()));
    registry.on::<SetUp>(|app, caller, call| setup::run(app, caller, call.preview));
}
