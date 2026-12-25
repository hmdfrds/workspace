//! Every version of a document, and the way back to one (C4).

use crate::{backend::ask, document::tell_refusal, format, markdown, parts, query::Query};
use gpui_kit::{
    component::{
        ActiveTheme as _, Selectable as _, StyledExt as _, WindowExt as _, button::Button, h_flex,
        scroll::ScrollableElement as _, v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use workspace_api::{
    documents::{DocId, GetVersion, History, Restore, Version},
    wire::Event,
};

struct HistoryView {
    versions: Entity<Query<History>>,
    shown: Option<Entity<Query<GetVersion>>>,
    _versions: Subscription,
    _shown: Option<Subscription>,
}

pub fn open(id: DocId, window: &mut Window, cx: &mut App) {
    let title = format!("History of {id}");
    let view = cx.new(|cx| HistoryView::new(id, cx));
    window.open_sheet(cx, move |sheet, _, _| sheet.title(title.clone()).size(rems(56.)).child(view.clone()));
}

impl HistoryView {
    fn new(id: DocId, cx: &mut Context<Self>) -> Self {
        let depends = |call: &History, event: &Event| matches!(event, Event::Documents(ids) if ids.contains(&call.id));
        let versions = cx.new(|cx| Query::new(History { id }, depends, cx));
        let observed = cx.observe(&versions, |this, versions, cx| {
            let newest = versions.read(cx).reply().and_then(|all| all.first().cloned());
            if let (None, Some(newest)) = (&this.shown, newest) {
                this.show(&newest, cx);
            }
            cx.notify();
        });
        Self { versions, shown: None, _versions: observed, _shown: None }
    }

    fn show(&mut self, version: &Version, cx: &mut Context<Self>) {
        let call = GetVersion { id: version.document.clone(), rev: version.rev };
        // A version never changes.
        let shown = cx.new(|cx| Query::new(call, |_, _| false, cx));
        self._shown = Some(cx.observe(&shown, |_, _, cx| cx.notify()));
        self.shown = Some(shown);
        cx.notify();
    }

    fn render_shown(&self, newest: u32, cx: &mut Context<Self>) -> AnyElement {
        let Some(shown) = &self.shown else { return div().into_any_element() };
        let query = shown.read(cx);
        let Some(document) = query.reply() else { return parts::waiting(query.problem(), cx) };
        let (id, rev) = (document.id.clone(), document.rev);
        let title = document.title.clone();
        let text = markdown::view("version", &document.body, cx);
        v_flex()
            .size_full()
            .child(h_flex().p_3().gap_2().child(div().flex_1().min_w_0().truncate().font_semibold().child(title)).when(
                rev != newest,
                |this| {
                    this.child(Button::new("restore").label("Restore this version").on_click(move |_, window, cx| {
                        tell_refusal(ask(&Restore { id: id.clone(), rev }, cx), window, cx);
                        window.close_sheet(cx);
                    }))
                },
            ))
            .child(div().flex_1().min_h_0().overflow_y_scrollbar().child(div().p_3().child(text)))
            .into_any_element()
    }
}

impl Render for HistoryView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.versions.read(cx);
        let Some(versions) = query.reply().cloned() else { return parts::waiting(query.problem(), cx) };
        let newest = versions.first().map_or(0, |version| version.rev);
        let shown = self.shown.as_ref().map(|shown| shown.read(cx).call().rev);
        let list = versions.into_iter().map(|version| {
            let title = format!("{} by {}", format::when(version.time), parts::who(version.by));
            let detail = format!("Version {}, {}", version.rev, version.what);
            parts::row(("version", version.rev as usize), title, Some(detail.into()), cx)
                .selected(shown == Some(version.rev))
                .on_click(cx.listener(move |this, _, _, cx| this.show(&version, cx)))
        });
        let list = v_flex().p_1().children(list.collect::<Vec<_>>());
        h_flex()
            .size_full()
            .items_stretch()
            .child(div().w(rems(17.)).flex_none().overflow_y_scrollbar().child(list))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .border_l_1()
                    .border_color(cx.theme().border)
                    .child(self.render_shown(newest, cx)),
            )
            .into_any_element()
    }
}
