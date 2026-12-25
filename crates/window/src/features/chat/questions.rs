//! An AI wants to do something that needs a yes (R12). The screen shows exactly what would happen, and the answer
//! counts once: there is no "always", because what is allowed without asking belongs where it can be seen.

use super::state;
use crate::{
    backend::ask,
    document::tell_refusal,
    parts::{self, footer},
};
use gpui_kit::{
    component::{
        ActiveTheme as _, Sizable as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{Textarea, TextareaState},
        v_flex,
    },
    *,
};
use workspace_api::chat::{Answer, Question};

fn heading(question: &Question, cx: &App) -> String {
    let who = state(cx).read(cx).helper(&question.session).map_or_else(|| "The AI".to_owned(), |it| it.title.clone());
    match question.action.as_str() {
        "shell" => format!("{who} wants to run this command"),
        "edit" => format!("{who} wants to change these files"),
        other => format!("{who} asks for permission: {other}"),
    }
}

pub fn render_question(question: &Question, cx: &App) -> AnyElement {
    let (yes, no) = (question.clone(), question.clone());
    let id = question.id.clone();
    let mono = cx.theme().mono_font_family.clone();
    v_flex()
        .id(SharedString::from(format!("question-{id}")))
        .gap_2()
        .p_3()
        .rounded(cx.theme().radius)
        .border_1()
        .border_color(cx.theme().warning.opacity(0.5))
        .bg(cx.theme().group_box)
        .child(parts::heading(heading(question, cx)))
        .children(question.about.iter().map(|line| {
            div()
                .w_full()
                .px_2()
                .py_1()
                .rounded(cx.theme().radius)
                .bg(cx.theme().muted)
                .font_family(mono.clone())
                .text_sm()
                .child(line.clone())
        }))
        .children(question.why.clone().map(|why| parts::dim(why, cx)))
        .child(
            h_flex()
                .gap_2()
                .child(
                    Button::new(SharedString::from(format!("allow-{id}")))
                        .small()
                        .primary()
                        .label("Allow once")
                        .on_click(move |_, window, cx| answer(&yes, true, None, window, cx)),
                )
                .child(
                    Button::new(SharedString::from(format!("refuse-{id}")))
                        .small()
                        .label("Refuse…")
                        .on_click(move |_, window, cx| refuse(no.clone(), window, cx)),
                ),
        )
        .into_any_element()
}

fn answer(question: &Question, allow: bool, why: Option<String>, window: &mut Window, cx: &mut App) {
    let answer = Answer { session: question.session.clone(), question: question.id.clone(), allow, why };
    tell_refusal(ask(&answer, cx), window, cx);
}

/// A reason saves the AI a second wrong try.
fn refuse(question: Question, window: &mut Window, cx: &mut App) {
    let why = cx.new(|cx| {
        TextareaState::new(window, cx)
            .placeholder("What should it do instead? You can leave this empty.")
            .auto_grow(2, 8)
    });
    window.open_dialog(cx, move |dialog, _, _| {
        let (reason, question) = (why.clone(), question.clone());
        dialog
            .title("Refuse this")
            .child(Textarea::new(&why).aria_label("Reason"))
            .on_ok(move |_, window, cx| {
                let why = reason.read(cx).value().trim().to_owned();
                answer(&question, false, (!why.is_empty()).then_some(why), window, cx);
                true
            })
            .footer(footer("Refuse"))
    });
}
