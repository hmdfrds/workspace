//! The parts of the window that do something, one module each (D11, L1). [`PAGES`] is the only place that knows all
//! pages; the map will be the next line there.
//!
//! Proof: `tests/window.rs` opens every page.

pub mod changes;
pub mod chat;
pub mod issues;
mod needs_you;
mod notes;
pub mod search;
mod settings;
pub mod wiki;

use crate::route::{Route, Section};
use gpui_kit::{assets::IconName, *};

/// A page of the window.
pub trait Page: Render + Sized {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self;

    /// Shows a place on this page.
    fn open(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>);
}

/// A page without its type, so that the shell can keep all of them in one list.
pub trait AnyPage {
    fn view(&self) -> AnyView;
    fn open(&self, route: &Route, window: &mut Window, cx: &mut App);
}

impl<P: Page> AnyPage for Entity<P> {
    fn view(&self) -> AnyView {
        self.clone().into()
    }

    fn open(&self, route: &Route, window: &mut Window, cx: &mut App) {
        self.update(cx, |page, cx| page.open(route, window, cx));
    }
}

pub struct Entry {
    pub section: Section,
    pub label: &'static str,
    pub icon: IconName,
    pub route: Route,
    /// Opens it from everywhere.
    pub keys: &'static str,
    /// What waits for Firda there. 0 shows nothing.
    pub count: fn(&App) -> usize,
    pub build: fn(&mut Window, &mut App) -> Box<dyn AnyPage>,
}

fn build<P: Page>(window: &mut Window, cx: &mut App) -> Box<dyn AnyPage> {
    Box::new(cx.new(|cx| P::new(window, cx)))
}

fn none(_: &App) -> usize {
    0
}

/// In the order of the navigation.
pub static PAGES: [Entry; 5] = [
    Entry {
        section: Section::NeedsYou,
        label: "Needs you",
        icon: IconName::Inbox,
        route: Route::NeedsYou,
        keys: "ctrl-1",
        count: needs_you::count,
        build: build::<needs_you::NeedsYou>,
    },
    Entry {
        section: Section::Note,
        label: "Daily note",
        icon: IconName::NotebookPen,
        route: Route::Note(None),
        keys: "ctrl-2",
        count: none,
        build: build::<notes::Notes>,
    },
    Entry {
        section: Section::Issues,
        label: "Issues",
        icon: IconName::SquareKanban,
        route: Route::Issues,
        keys: "ctrl-3",
        count: none,
        build: build::<issues::Issues>,
    },
    Entry {
        section: Section::Changes,
        label: "Changes",
        icon: IconName::GitCompareArrows,
        route: Route::Changes,
        keys: "ctrl-4",
        count: changes::unread,
        build: build::<changes::ChangesPage>,
    },
    Entry {
        section: Section::Wiki,
        label: "Wiki",
        icon: IconName::BookOpen,
        route: Route::Wiki,
        keys: "ctrl-5",
        count: none,
        build: build::<wiki::Wiki>,
    },
];

/// Below the others in the navigation.
pub static SETTINGS: Entry = Entry {
    section: Section::Settings,
    label: "Settings",
    icon: IconName::Settings,
    route: Route::Settings,
    keys: "ctrl-,",
    count: none,
    build: build::<settings::SettingsPage>,
};

/// All of them, the settings last.
pub fn pages() -> impl Iterator<Item = &'static Entry> {
    PAGES.iter().chain([&SETTINGS])
}
