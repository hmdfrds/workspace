//! Firda's answer to a plan or a change (R12), with a note if they want one.
//!
//! An answer belongs to one exact version, so a plan that is rewritten or a branch that grows asks again. The AI's
//! tools cannot write one; the store refuses it (`crates/store`, D4).

use crate::{
    backend::ask,
    data::Data,
    document::tell_refusal,
    features::chat,
    parts::{self, footer},
};
use gpui_kit::{
    component::{
        ActiveTheme as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{Textarea, TextareaState},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use workspace_api::documents::{Approval, Create, Decision, Fields, Kind};

/// What the answer is about, and with it how the question is put.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    Plan,
    /// Something in it is hard to take back.
    RiskyChange,
    Change,
}

impl Subject {
    fn question(self) -> &'static str {
        match self {
            Self::Plan => "The AI waits for your answer to this plan",
            Self::RiskyChange => "This is risky, and you have not read it yet",
            Self::Change => "Nothing in it is on the list of risky things",
        }
    }

    fn noun(self) -> &'static str {
        match self {
            Self::Plan => "plan",
            Self::RiskyChange | Self::Change => "change",
        }
    }
}

/// The last answer to one version of a plan or a change.
fn answer_to(targets: &[String], cx: &App) -> Option<(Decision, String)> {
    Data::all(Kind::Approval, cx).iter().find_map(|summary| match &summary.fields {
        Fields::Approval(approval) if targets.contains(&approval.target) => {
            // An answer without words has its target as title.
            let words = if summary.title == approval.target { String::new() } else { summary.title.clone() };
            Some((approval.decision, words))
        }
        _ => None,
    })
}

/// The question, or the answer when there is one. `targets` are names of the same thing; the first one is answered.
pub fn render(subject: Subject, targets: &[String], cx: &App) -> AnyElement {
    let answer = answer_to(targets, cx);
    let Some(target) = targets.first().cloned() else { return div().into_any_element() };
    let noun = subject.noun();
    let again = target.clone();
    let ask_for_changes = Button::new("reject").label("Ask for changes…").on_click(move |_, window, cx| {
        open(subject, again.clone(), Decision::Rejected, window, cx);
    });
    let approve = Button::new("approve").label("Approve…").on_click(move |_, window, cx| {
        open(subject, target.clone(), Decision::Approved, window, cx);
    });
    let border = if answer.is_none() && subject != Subject::Change {
        cx.theme().warning.opacity(0.5)
    } else {
        cx.theme().border
    };
    let card = v_flex().gap_2().p_4().rounded(cx.theme().radius_lg).border_1().border_color(border);
    match answer {
        Some((decision, words)) => card
            .child(parts::heading(match decision {
                Decision::Approved => format!("You approved this {noun}"),
                Decision::Rejected => format!("You asked for changes to this {noun}"),
            }))
            .when(!words.is_empty(), |this| this.child(words))
            // Firda may change their mind. The new answer is the one that counts.
            .child(h_flex().child(if decision == Decision::Approved { ask_for_changes } else { approve }))
            .into_any_element(),
        None => card
            .child(parts::heading(subject.question()))
            .child(h_flex().flex_wrap().gap_2().child(approve.primary()).child(ask_for_changes))
            .into_any_element(),
    }
}

fn open(subject: Subject, target: String, decision: Decision, window: &mut Window, cx: &mut App) {
    let noun = subject.noun();
    let (title, about, action) = match decision {
        Decision::Approved => (
            format!("Approve this {noun}"),
            "Add a note if you want. It is shown here from then on, and search finds it.",
            "Approve",
        ),
        Decision::Rejected => {
            (format!("Ask for changes to this {noun}"), "What should be different? The AI reads this.", "Send")
        }
    };
    let words = cx.new(|cx| TextareaState::new(window, cx).auto_grow(3, 10));
    let field = words.clone();
    window.open_dialog(cx, move |dialog, _, cx| {
        let (words, target) = (field.clone(), target.clone());
        dialog
            .title(title.clone())
            .child(v_flex().gap_2().child(parts::dim(about, cx)).child(Textarea::new(&field).aria_label("Your answer")))
            .on_ok(move |_, window, cx| {
                let words = words.read(cx).value();
                answer(&target, decision, words.trim(), window, cx);
                true
            })
            .footer(footer(action))
    });
    window.defer(cx, move |window, cx| words.update(cx, |words, cx| words.focus(window, cx)));
}

/// Writes the answer and tells the AI, which waits for it in the chat.
fn answer(target: &str, decision: Decision, words: &str, window: &mut Window, cx: &mut App) {
    /// A title is one line in a list. The whole text is the body.
    const TITLE: usize = 200;
    let first: String = words.lines().next().unwrap_or_default().chars().take(TITLE).collect();
    let title = if first.is_empty() { target.to_owned() } else { first };
    let fields = Fields::Approval(Approval { target: target.to_owned(), decision });
    let create = Create { title, body: words.to_owned(), fields, tags: Vec::new(), id: None };
    tell_refusal(ask(&create, cx), window, cx);
    let said = match decision {
        Decision::Approved => format!("I approved {target}."),
        Decision::Rejected if words.is_empty() => format!("I did not approve {target}."),
        Decision::Rejected => format!("I did not approve {target}. {words}"),
    };
    chat::say(said, cx);
}
