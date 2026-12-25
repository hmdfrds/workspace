//! Everything that waits for Firda, in one place, and what the AI did lately (R12). The start page.
//!
//! Proof: `tests/window.rs`, `a_risky_change_is_read_and_approved`.

use super::{Page, changes, chat};
use crate::{
    change::risk_names,
    data::Data,
    document::{icon, name},
    format, parts,
    query::Query,
    route::{Route, go},
};
use gpui_kit::{
    assets::IconName,
    component::{ActiveTheme as _, Icon, Sizable as _, StyledExt as _, h_flex, scroll::ScrollableElement as _, v_flex},
    prelude::FluentBuilder as _,
    *,
};
use workspace_api::{
    Role,
    chat::HelperState,
    documents::{Activity, Approval, Fields, Kind, Status, Version},
    wire::Event,
};

/// Something that waits.
struct Item {
    icon: IconName,
    title: String,
    detail: String,
    to: Route,
}

fn waiting_plans(cx: &App) -> Vec<Item> {
    let answered = |target: &str| {
        Data::all(Kind::Approval, cx)
            .iter()
            .any(|it| matches!(&it.fields, Fields::Approval(Approval { target: t, .. }) if t == target))
    };
    let plans = Data::all(Kind::Plan, cx).iter().filter(|plan| !answered(&format!("{}@{}", plan.id, plan.rev)));
    let item = |plan: &workspace_api::documents::Summary| Item {
        icon: icon(Kind::Plan),
        title: name(plan),
        detail: format!("Plan, {}", format::when(plan.updated)),
        to: Route::to(&plan.id),
    };
    plans.map(item).collect()
}

fn issues_in_review(cx: &App) -> Vec<Item> {
    let in_review = |fields: &Fields| matches!(fields, Fields::Issue(issue) if issue.status == Status::Review);
    let issues = Data::all(Kind::Issue, cx).iter().filter(|issue| in_review(&issue.fields));
    let item = |issue: &workspace_api::documents::Summary| Item {
        icon: icon(Kind::Issue),
        title: name(issue),
        detail: format!("{}, {}", issue.id, format::when(issue.updated)),
        to: Route::to(&issue.id),
    };
    issues.map(item).collect()
}

fn unread_changes(cx: &App) -> Vec<Item> {
    let item = |part: &workspace_api::repos::Part| Item {
        icon: IconName::GitCompareArrows,
        title: part.change.title.clone(),
        detail: format!("{}: {}", part.repo, risk_names(&part.risks)),
        to: Route::Change { repo: part.repo.clone(), commit: part.change.id.clone() },
    };
    changes::to_read(cx).map(item).collect()
}

fn written(version: &Version) -> Item {
    Item {
        icon: icon(version.document.kind()),
        title: if version.title.is_empty() { version.document.to_string() } else { version.title.clone() },
        detail: format!("{} {}, {}", version.document, version.what, format::when(version.time)),
        to: Route::to(&version.document),
    }
}

pub fn count(cx: &App) -> usize {
    let questions = chat::state(cx).read(cx).state.questions.len();
    questions + waiting_plans(cx).len() + issues_in_review(cx).len() + unread_changes(cx).len()
}

/// In each group. Enough to choose from, and the rest is on the page of its own.
const SHOWN: usize = 8;

pub struct NeedsYou {
    activity: Entity<Query<Activity>>,
    _subscriptions: Vec<Subscription>,
}

impl Page for NeedsYou {
    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let activity = cx.new(|cx| {
            let call = Activity { limit: SHOWN as u32, by: Some(Role::Ai) };
            Query::new(call, |_, event| matches!(event, Event::Documents(_)), cx)
        });
        let data = Data::of(cx);
        let (issues, plans) = (data.issues.clone(), data.plans.clone());
        let (approvals, all_changes) = (data.approvals.clone(), data.changes.clone());
        let subscriptions = vec![
            cx.observe(&activity, |_, _, cx| cx.notify()),
            cx.observe(&issues, |_, _, cx| cx.notify()),
            cx.observe(&plans, |_, _, cx| cx.notify()),
            cx.observe(&approvals, |_, _, cx| cx.notify()),
            cx.observe(&all_changes, |_, _, cx| cx.notify()),
            cx.observe(&chat::state(cx), |_, _, cx| cx.notify()),
        ];
        Self { activity, _subscriptions: subscriptions }
    }

    fn open(&mut self, _: &Route, _: &mut Window, _: &mut Context<Self>) {}
}

fn group(title: &'static str, items: Vec<Item>, cx: &App) -> Option<Div> {
    let more = items.len().saturating_sub(SHOWN);
    let rows = items.into_iter().take(SHOWN).enumerate().map(|(place, item)| {
        h_flex().gap_2().child(Icon::new(item.icon).small().text_color(cx.theme().muted_foreground)).child(
            div().flex_1().min_w_0().child(
                parts::row((title, place), item.title, Some(item.detail.into()), cx)
                    .on_click(move |_, _, cx| go(item.to.clone(), cx)),
            ),
        )
    });
    let rows: Vec<_> = rows.collect();
    (!rows.is_empty()).then(|| {
        v_flex()
            .gap_1()
            .child(parts::heading(title))
            .children(rows)
            .when(more > 0, |this| this.child(parts::dim(format!("and {more} more"), cx).pl_8()))
    })
}

impl Render for NeedsYou {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chat = chat::state(cx);
        let state = chat.read(cx).state.clone();
        let questions = state.questions.iter().map(|question| chat::render_question(question, cx)).collect::<Vec<_>>();
        let waits = [
            group("Plans to approve", waiting_plans(cx), cx),
            group("Changes to read", unread_changes(cx), cx),
            group("Issues to check", issues_in_review(cx), cx),
        ];
        let is_empty = questions.is_empty() && waits.iter().all(Option::is_none);
        let working = state.helpers.iter().filter(|helper| helper.state == HelperState::Working).count();
        let activity = self.activity.read(cx).reply().into_iter().flatten().map(written).collect();
        div().size_full().overflow_y_scrollbar().child(
            v_flex()
                .p_6()
                .gap_6()
                .max_w(rems(60.))
                .child(v_flex().gap_1().child(div().text_2xl().font_semibold().child("Needs you")).child(parts::dim(
                    match (is_empty, working) {
                        (true, 0) => "Nothing waits for you.".to_owned(),
                        (true, working) => {
                            format!("Nothing waits for you. {} at work.", format::count(working, "helper"))
                        }
                        (false, 0) => "The AI goes on when you have looked at these.".to_owned(),
                        (false, working) => format!("{} at work meanwhile.", format::count(working, "helper")),
                    },
                    cx,
                )))
                .when(!questions.is_empty(), |this| {
                    this.child(v_flex().gap_2().child(parts::heading("Questions")).children(questions))
                })
                .children(waits.into_iter().flatten())
                .children(group("What the AI wrote lately", activity, cx)),
        )
    }
}
