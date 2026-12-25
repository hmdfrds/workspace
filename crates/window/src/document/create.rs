//! Makes a document and opens it (R1, R2). Only the title is asked for: everything else is filled in where it is read.
//!
//! Proof: `tests/window.rs` makes an issue and a page this way.

use crate::{
    backend::ask,
    parts::footer,
    route::{Route, go},
};
use gpui_kit::{
    component::{
        WindowExt as _,
        input::{Input, InputState},
        notification::Notification,
    },
    *,
};
use workspace_api::documents::{Create, Fields};

/// `what` names it in the heading, `hint` says what a good title is.
pub fn ask_title(what: &'static str, hint: &'static str, fields: Fields, window: &mut Window, cx: &mut App) {
    let title = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
    let focus = title.clone();
    window.open_dialog(cx, move |dialog, _, _| {
        let (input, fields) = (title.clone(), fields.clone());
        dialog
            .title(what)
            .child(Input::new(&title).aria_label("Title"))
            .on_ok(move |_, window, cx| {
                let title = input.read(cx).value().trim().to_owned();
                if title.is_empty() {
                    return false;
                }
                let create = Create { title, body: String::new(), fields: fields.clone(), tags: Vec::new(), id: None };
                create_and_open(&create, window, cx);
                true
            })
            .footer(footer("Create"))
    });
    window.defer(cx, move |window, cx| focus.update(cx, |title, cx| title.focus(window, cx)));
}

pub fn create_and_open(create: &Create, window: &mut Window, cx: &mut App) {
    let created = ask(create, cx);
    window
        .spawn(cx, async move |cx| {
            let created = created.await;
            let _ = cx.update(|window, cx| match created {
                Ok(document) => go(Route::to(&document.id), cx),
                Err(problem) => window.push_notification(Notification::warning(problem.text), cx),
            });
        })
        .detach();
}
