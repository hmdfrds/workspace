//! The daily note (R3): what Firda writes for their own memory. The AI can read it and never writes it.

use super::Page;
use crate::{
    data::Data,
    document::DocumentView,
    format, parts,
    query::Query,
    route::{Route, go},
};
use gpui_kit::{
    component::{ActiveTheme as _, Selectable as _, h_flex, scroll::ScrollableElement as _, v_flex},
    *,
};
use std::time::Duration;
use workspace_api::documents::{DocId, Kind, Today};

pub struct Notes {
    /// Which day it is. A new one starts at 6:30, so it is asked and not worked out here.
    today: Entity<Query<Today>>,
    /// `None` for today, so that the page moves on with the day.
    chosen: Option<DocId>,
    note: Option<Entity<DocumentView>>,
    _clock: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl Page for Notes {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let today = cx.new(|cx| Query::new(Today {}, |_, _| false, cx));
        let days = Data::of(cx).days.clone();
        let subscriptions = vec![
            cx.observe_in(&today, window, |this, _, window, cx| this.show(window, cx)),
            cx.observe(&days, |_, _, cx| cx.notify()),
        ];
        let clock = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(60)).await;
                if this.update(cx, |this: &mut Self, cx| this.today.update(cx, Query::reload)).is_err() {
                    return;
                }
            }
        });
        Self { today, chosen: None, note: None, _clock: clock, _subscriptions: subscriptions }
    }

    fn open(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        if let Route::Note(day) = route {
            self.chosen.clone_from(day);
            self.show(window, cx);
        }
    }
}

impl Notes {
    fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(day) = self.chosen.clone().or_else(|| self.today.read(cx).reply().cloned()) else { return };
        if self.note.as_ref().is_none_or(|note| *note.read(cx).id() != day) {
            self.note = Some(cx.new(|cx| DocumentView::new(day, window, cx)));
            cx.notify();
        }
    }

    fn render_days(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let today = self.today.read(cx).reply().cloned();
        let shown = self.note.as_ref().map(|note| note.read(cx).id().clone());
        let mut days: Vec<DocId> = Data::all(Kind::Day, cx).iter().map(|day| day.id.clone()).collect();
        days.extend(today.clone());
        days.sort_unstable_by(|a, b| b.cmp(a));
        days.dedup();
        let rows = days.into_iter().map(|day| {
            let is_today = today.as_ref() == Some(&day);
            let title = if is_today { "Today".to_owned() } else { format::short_day(day.short()) };
            let to = Route::Note((!is_today).then(|| day.clone()));
            parts::row(SharedString::from(day.to_string()), title, None, cx)
                .selected(shown.as_ref() == Some(&day))
                .on_click(move |_, _, cx| go(to.clone(), cx))
        });
        let rows: Vec<_> = rows.collect();
        div()
            .w(rems(12.))
            .flex_none()
            .bg(cx.theme().sidebar)
            .border_r_1()
            .border_color(cx.theme().border)
            .overflow_y_scrollbar()
            .child(v_flex().p_2().children(rows))
    }
}

impl Render for Notes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let note = match &self.note {
            Some(note) => note.clone().into_any_element(),
            None => parts::waiting(self.today.read(cx).problem(), cx),
        };
        h_flex().size_full().items_stretch().child(self.render_days(cx)).child(div().flex_1().min_w_0().child(note))
    }
}
