//! Small pieces that several pages are made of (D13).
//!
//! Proof: `tests/window.rs` looks at pages made of them.

use crate::data::Data;
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, ColorName, Icon, Sizable as _, StyledExt as _,
        button::{Button, ButtonVariants as _},
        dialog::{DialogAction, DialogClose, DialogFooter},
        empty::{Empty, EmptyDescription, EmptyHeader, EmptyTitle},
        h_flex,
        spinner::Spinner,
        tag::Tag,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use workspace_api::{
    Refusal, Role,
    documents::{Color, DocId, Fields, Priority, Status},
};

/// The heading of a part of a page.
pub fn heading(text: impl Into<SharedString>) -> Div {
    div().font_semibold().child(text.into())
}

/// Text that supports other text.
pub fn dim(text: impl Into<SharedString>, cx: &App) -> Div {
    div().text_sm().text_color(cx.theme().muted_foreground).child(text.into())
}

pub fn nothing(title: impl Into<SharedString>, description: impl Into<SharedString>) -> Empty {
    let (title, description) = (title.into(), description.into());
    Empty::new().header(
        EmptyHeader::new()
            .title(EmptyTitle::new().child(title))
            .description(EmptyDescription::new().child(description)),
    )
}

/// In place of something that has not arrived: a spinner, or why it will not.
pub fn waiting(problem: Option<&Refusal>, cx: &App) -> AnyElement {
    match problem {
        Some(problem) => div().p_4().child(trouble(problem, cx)).into_any_element(),
        None => h_flex().size_full().justify_center().child(Spinner::new()).into_any_element(),
    }
}

pub fn trouble(problem: &Refusal, cx: &App) -> Div {
    notice(problem.text.clone(), cx)
}

/// Something that needs attention, inside a page.
pub fn notice(text: impl Into<SharedString>, cx: &App) -> Div {
    h_flex()
        .items_start()
        .gap_2()
        .p_3()
        .rounded(cx.theme().radius)
        .border_1()
        .border_color(cx.theme().warning.opacity(0.4))
        .bg(cx.theme().warning.opacity(0.12))
        .child(Icon::new(IconName::TriangleAlert).small().mt_0p5().text_color(cx.theme().warning))
        .child(div().flex_1().min_w_0().child(text.into()))
}

/// A row that opens something. `lead` is drawn in front of the title and `trail` at its end.
pub fn row(id: impl Into<ElementId>, title: impl Into<SharedString>, detail: Option<SharedString>, cx: &App) -> Button {
    let title: SharedString = title.into();
    Button::new(id).ghost().w_full().h_auto().py_1p5().px_2().justify_start().accessibility_label(title.clone()).child(
        v_flex().flex_1().min_w_0().items_start().child(div().w_full().truncate().text_left().child(title)).when_some(
            detail,
            |this, detail| {
                this.child(
                    div()
                        .w_full()
                        .truncate()
                        .text_left()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(detail),
                )
            },
        ),
    )
}

/// The buttons of a dialog that does something. `action` names it.
pub fn footer(action: &'static str) -> DialogFooter {
    DialogFooter::new()
        .gap_2()
        .child(DialogClose::new().child(Button::new("cancel").label("Cancel").outline()))
        .child(DialogAction::new().child(Button::new("ok").label(action).primary()))
}

pub fn who(role: Role) -> &'static str {
    match role {
        Role::Owner => "you",
        Role::Ai => "the AI",
    }
}

fn color_name(color: Color) -> ColorName {
    match color {
        Color::Gray => ColorName::Gray,
        Color::Blue => ColorName::Blue,
        Color::Green => ColorName::Green,
        Color::Yellow => ColorName::Yellow,
        Color::Orange => ColorName::Orange,
        Color::Red => ColorName::Red,
        Color::Purple => ColorName::Purple,
        Color::Pink => ColorName::Pink,
    }
}

pub fn color_label(color: Color) -> &'static str {
    match color {
        Color::Gray => "Gray",
        Color::Blue => "Blue",
        Color::Green => "Green",
        Color::Yellow => "Yellow",
        Color::Orange => "Orange",
        Color::Red => "Red",
        Color::Purple => "Purple",
        Color::Pink => "Pink",
    }
}

/// The tags of a document. A tag that was archived is not shown.
pub fn tags(ids: &[DocId], cx: &App) -> Vec<Tag> {
    ids.iter().filter_map(|id| tag(id, cx)).collect()
}

fn tag(id: &DocId, cx: &App) -> Option<Tag> {
    let summary = Data::summary(id, cx)?;
    let color = match &summary.fields {
        Fields::Tag(tag) => tag.color,
        _ => Color::Gray,
    };
    Some(Tag::color(color_name(color)).outline().small().child(summary.title.clone()))
}

pub fn status_label(status: Status) -> &'static str {
    match status {
        Status::Backlog => "Backlog",
        Status::Todo => "To do",
        Status::Doing => "In progress",
        Status::Review => "In review",
        Status::Done => "Done",
    }
}

pub fn status_icon(status: Status) -> IconName {
    match status {
        Status::Backlog => IconName::CircleDashed,
        Status::Todo => IconName::Circle,
        Status::Doing => IconName::CircleDot,
        Status::Review => IconName::Eye,
        Status::Done => IconName::CircleCheck,
    }
}

pub fn priority_label(priority: Priority) -> &'static str {
    match priority {
        Priority::Low => "Low",
        Priority::Normal => "Normal",
        Priority::High => "High",
        Priority::Urgent => "Urgent",
    }
}

/// Only what differs from the usual is worth a mark.
pub fn priority_mark(priority: Priority, cx: &App) -> Option<Icon> {
    match priority {
        Priority::Normal => None,
        Priority::Low => Some(Icon::new(IconName::ArrowDown).small().text_color(cx.theme().muted_foreground)),
        Priority::High => Some(Icon::new(IconName::ArrowUp).small().text_color(cx.theme().warning)),
        Priority::Urgent => Some(Icon::new(IconName::ChevronsUp).small().text_color(cx.theme().danger)),
    }
}
