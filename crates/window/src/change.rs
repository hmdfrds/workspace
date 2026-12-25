//! How a change is named and shown in a list (R10, R12). The changes page and the issue it belongs to show the same
//! row.
//!
//! Proof: `tests/window.rs`, `a_risky_change_is_read_and_approved`.

use crate::{
    format, parts,
    route::{Route, go},
};
use gpui_kit::{
    assets::IconName,
    component::{ActiveTheme as _, Icon, Selectable as _, Sizable as _, h_flex},
    *,
};
use workspace_api::repos::{Part, Reading, Risk, RiskKind, Stage};

pub fn risk_name(kind: RiskKind) -> &'static str {
    match kind {
        RiskKind::Database => "Database",
        RiskKind::Security => "Security",
        RiskKind::Api => "API",
        RiskKind::Configuration => "Configuration",
        RiskKind::RemovedTests => "Removed tests",
    }
}

/// `Database, API`.
pub fn risk_names(risks: &[Risk]) -> String {
    risks.iter().map(|risk| risk_name(risk.kind)).collect::<Vec<_>>().join(", ")
}

/// A line that opens the change. The mark at its end says whether it was read.
pub fn row(part: &Part, is_open: bool, cx: &App) -> Div {
    let change = &part.change;
    let route = Route::Change { repo: part.repo.clone(), commit: change.id.clone() };
    let mut detail = vec![part.repo.clone(), format::when_seconds(change.time)];
    detail.extend(change.number.map(|number| format!("#{number}")));
    detail.extend((change.stage == Stage::Open).then(|| "unfinished".to_owned()));
    detail.extend((!part.risks.is_empty()).then(|| risk_names(&part.risks)));
    let mark = match part.reading {
        Reading::Optional => None,
        Reading::Needed => Some((IconName::Eye, cx.theme().warning)),
        Reading::Approved => Some((IconName::Check, cx.theme().success)),
        Reading::Rejected => Some((IconName::X, cx.theme().danger)),
    };
    let id = SharedString::from(format!("{}@{}", part.repo, change.id));
    h_flex()
        .child(
            div().flex_1().min_w_0().child(
                parts::row(id, change.title.clone(), Some(detail.join(" · ").into()), cx)
                    .selected(is_open)
                    .on_click(move |_, _, cx| go(route.clone(), cx)),
            ),
        )
        .child(div().w_6().flex_none().children(mark.map(|(icon, color)| Icon::new(icon).small().text_color(color))))
}
