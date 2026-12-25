//! The window (D1). It draws, and it asks: everything it knows comes from the backend, which it starts itself.
//!
//! `workspace [command…]` uses the backend that the command starts, for example
//! `workspace wsl.exe -d Ubuntu --exec /home/me/bin/workspace-backend serve`.
//! Without one it is the `workspace-backend` beside this program.
//!
//! | Module | Job |
//! |---|---|
//! | [`backend`], [`query`], [`data`] | asking, and answers that stay current |
//! | [`route`], [`shell`] | where the window is, and what is around the pages |
//! | [`features`] | the pages and the chat, one module each |
//! | [`approval`] | Firda's answer to a plan or a change |
//! | [`document`] | the one view for everything that is written |
//! | [`preferences`], [`format`], [`markdown`], [`pictures`], [`parts`], [`change`] | how things look |

// A console window behind the real one helps nobody. A build for the tests keeps it, for the messages of a crash.
#![cfg_attr(not(feature = "driver"), windows_subsystem = "windows")]

mod approval;
mod backend;
mod change;
mod data;
mod document;
mod features;
mod format;
mod markdown;
mod parts;
mod pictures;
mod preferences;
mod query;
mod route;
mod shell;

use gpui_kit::{component::TitleBar, *};
use std::ffi::OsString;

fn main() {
    let command = backend_command(std::env::args_os().skip(1).collect());
    gpui_kit::application().with_assets(gpui_kit::assets::AllAssets).run(move |cx| {
        gpui_kit::init(cx);
        preferences::Preferences::install(cx);
        shell::bind_keys(cx);
        backend::Backend::install(command, cx);
        data::Data::install(cx);
        features::chat::install(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(1500.), px(940.)), cx)),
            window_min_size: Some(size(px(1100.), px(640.))),
            ..TitleBar::window_options()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            window.set_window_title("Workspace");
            cx.new(|cx| shell::Shell::new(window, cx))
        })
        .detach_and_log_err(cx);
    });
}

fn backend_command(given: Vec<OsString>) -> Vec<OsString> {
    if !given.is_empty() {
        return given;
    }
    let name = format!("workspace-backend{}", std::env::consts::EXE_SUFFIX);
    let beside = std::env::current_exe().ok().map(|program| program.with_file_name(&name));
    vec![beside.map_or_else(|| name.into(), Into::into), "serve".into()]
}
