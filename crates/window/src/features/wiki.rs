//! The wiki (R2): pages in a tree, written by Firda and the AI, linked with each other and with issues.

use super::Page;
use crate::{
    data::Data,
    document::{DocumentView, ask_title},
    parts,
    route::{Route, go},
};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, Sizable as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        list::ListItem,
        tree::{TreeEvent, TreeItem, TreeState, tree},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use std::collections::{HashMap, HashSet};
use workspace_api::documents::{DocId, Fields, Kind, Page as PageFields, Summary};

pub struct Wiki {
    tree: Entity<TreeState>,
    /// Pages whose children are hidden.
    closed: HashSet<SharedString>,
    open: Option<Entity<DocumentView>>,
    _subscriptions: Vec<Subscription>,
}

impl Page for Wiki {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tree = cx.new(|cx| TreeState::new(cx));
        let pages = Data::of(cx).pages.clone();
        let subscriptions = vec![
            cx.observe_in(&pages, window, |this, _, window, cx| {
                this.read_pages(cx);
                this.open_first(window, cx);
            }),
            cx.subscribe(&tree, |this, _, event, _| match event {
                TreeEvent::Expanded(id) => {
                    this.closed.remove(id);
                }
                TreeEvent::Collapsed(id) => {
                    this.closed.insert(id.clone());
                }
            }),
        ];
        let mut wiki = Self { tree, closed: HashSet::new(), open: None, _subscriptions: subscriptions };
        wiki.read_pages(cx);
        wiki
    }

    fn open(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        if let Route::Document(id) = route {
            self.show(id, window, cx);
        }
        self.open_first(window, cx);
    }
}

/// The pages as a tree, by title. A page whose parent is gone, or which is its own ancestor, is at the top, so that
/// no page can disappear.
fn arrange(pages: &[Summary], closed: &HashSet<SharedString>) -> Vec<TreeItem> {
    let known: HashSet<&DocId> = pages.iter().map(|page| &page.id).collect();
    let mut below: HashMap<Option<&DocId>, Vec<&Summary>> = HashMap::new();
    for page in pages {
        let parent = match &page.fields {
            Fields::Page(fields) => fields.parent.as_ref().filter(|parent| known.contains(parent)),
            _ => None,
        };
        below.entry(parent).or_default().push(page);
    }
    for siblings in below.values_mut() {
        siblings.sort_by_key(|page| page.title.to_lowercase());
    }
    let mut placed = HashSet::new();
    let mut items = place(below.get(&None).map_or(&[], Vec::as_slice), &below, closed, &mut placed);
    for page in pages {
        if !placed.contains(&page.id) {
            items.extend(place(&[page], &below, closed, &mut placed));
        }
    }
    items
}

fn place<'a>(
    pages: &[&'a Summary],
    below: &HashMap<Option<&'a DocId>, Vec<&'a Summary>>,
    closed: &HashSet<SharedString>,
    placed: &mut HashSet<&'a DocId>,
) -> Vec<TreeItem> {
    let mut items = Vec::new();
    for page in pages {
        if placed.insert(&page.id) {
            let id = SharedString::from(page.id.to_string());
            let children = below.get(&Some(&page.id)).map_or(&[] as &[_], Vec::as_slice);
            let children = place(children, below, closed, placed);
            let is_open = !closed.contains(&id);
            items.push(TreeItem::new(id, page.title.clone()).expanded(is_open).children(children));
        }
    }
    items
}

impl Wiki {
    fn read_pages(&mut self, cx: &mut Context<Self>) {
        let items = arrange(Data::all(Kind::Page, cx), &self.closed);
        self.tree.update(cx, |tree, cx| tree.set_items(items, cx));
        self.mark(cx);
        cx.notify();
    }

    fn mark(&self, cx: &mut Context<Self>) {
        let id = self.open.as_ref().map(|open| SharedString::from(open.read(cx).id().to_string()));
        self.tree.update(cx, |tree, cx| {
            let place = id.and_then(|id| tree.index_of(&id));
            tree.set_selected_index(place, cx);
        });
    }

    fn show(&mut self, id: &DocId, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.as_ref().is_none_or(|open| open.read(cx).id() != id) {
            self.open = Some(cx.new(|cx| DocumentView::new(id.clone(), window, cx)));
        }
        self.mark(cx);
        cx.notify();
    }

    /// Without a chosen page there is still something to read.
    fn open_first(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.is_none()
            && let Some(id) = self.tree.read(cx).entry(0).and_then(|entry| entry.item().id.parse().ok())
        {
            self.show(&id, window, cx);
        }
    }

    fn render_tree(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let parent = self.open.as_ref().map(|open| open.read(cx).id().clone());
        let new = h_flex()
            .p_2()
            .gap_1()
            .child(div().flex_1().px_1().child(parts::heading("Wiki")))
            .child(
                Button::new("new-page")
                    .small()
                    .ghost()
                    .icon(IconName::Plus)
                    .label("New page…")
                    .on_click(|_, window, cx| create(None, window, cx)),
            )
            .when_some(parent, |this, parent| {
                this.child(
                    Button::new("new-below")
                        .small()
                        .ghost()
                        .icon(IconName::CornerDownRight)
                        .accessibility_label("New page below this one")
                        .tooltip("New page below this one")
                        .on_click(move |_, window, cx| create(Some(parent.clone()), window, cx)),
                )
            });
        let pages = tree(&self.tree, |place, entry, selected, _, _| {
            let id = entry.item().id.clone();
            let icon = match (entry.is_folder(), entry.is_expanded()) {
                (false, _) => IconName::FileText,
                (true, true) => IconName::ChevronDown,
                (true, false) => IconName::ChevronRight,
            };
            // One step in for every level.
            let inset = rems(0.5 + 0.9 * f32::from(u8::try_from(entry.depth()).unwrap_or(u8::MAX)));
            ListItem::new(("page", place))
                .selected(selected)
                .pl(inset)
                .py_1()
                .on_click(move |_, _, cx| {
                    if let Ok(id) = id.parse() {
                        go(Route::Document(id), cx);
                    }
                })
                .child(
                    h_flex()
                        .gap_2()
                        .text_sm()
                        .child(Icon::new(icon).small())
                        .child(div().flex_1().min_w_0().truncate().child(entry.item().label.clone())),
                )
        });
        v_flex()
            .w(rems(17.))
            .flex_none()
            .h_full()
            .bg(cx.theme().sidebar)
            .border_r_1()
            .border_color(cx.theme().border)
            .child(new)
            .child(div().flex_1().min_h_0().px_1().child(pages))
    }
}

pub fn create(parent: Option<DocId>, window: &mut Window, cx: &mut App) {
    ask_title("New page", "What is it about?", Fields::Page(PageFields { parent }), window, cx);
}

impl Render for Wiki {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = Data::of(cx).pages.read(cx);
        let page = match (&self.open, query.reply()) {
            (Some(open), _) => open.clone().into_any_element(),
            (None, None) => parts::waiting(query.problem(), cx),
            (None, Some(_)) => {
                let text = "Write down what the code does not say: why it is so, how it fits together, how to deploy it. The AI reads and writes here too.";
                parts::nothing("No pages yet", text).into_any_element()
            }
        };
        h_flex().size_full().items_stretch().child(self.render_tree(cx)).child(div().flex_1().min_w_0().child(page))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // gpui brings a `test` of its own, for tests with a window.
    use std::prelude::v1::test;
    use workspace_api::Role;

    fn page(number: u32, title: &str, parent: Option<u32>) -> Summary {
        let id = |number| DocId::numbered(Kind::Page, number);
        Summary {
            id: id(number),
            rev: 1,
            title: title.to_owned(),
            fields: Fields::Page(PageFields { parent: parent.map(id) }),
            tags: Vec::new(),
            archived: false,
            updated: 0,
            by: Role::Owner,
        }
    }

    fn outline(items: &[TreeItem], depth: usize) -> String {
        items
            .iter()
            .map(|item| format!("{}{} ", "-".repeat(depth), item.label) + &outline(&item.children, depth + 1))
            .collect()
    }

    #[test]
    fn every_page_is_in_the_tree_once() {
        let pages = [
            page(1, "backend", None),
            page(2, "API", Some(1)),
            page(3, "Login", Some(2)),
            page(4, "Deploying", None),
            page(5, "Lost", Some(99)),
            page(6, "Circle a", Some(7)),
            page(7, "Circle b", Some(6)),
        ];
        let tree = arrange(&pages, &HashSet::new());
        assert_eq!(outline(&tree, 0), "backend -API --Login Deploying Lost Circle a -Circle b ");
    }
}
