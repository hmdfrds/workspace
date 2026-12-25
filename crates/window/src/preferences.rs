//! How this window looks on this computer: colours, text size, the chat's width (L3), and the message that was not sent
//! yet (C4). It is not part of the workspace's data, because two computers may differ in it.
//!
//! Proof: the tests below.

use gpui_kit::{
    component::{Theme, ThemeConfig, ThemeMode},
    *,
};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, rc::Rc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Appearance {
    #[default]
    Dark,
    Light,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub appearance: Appearance,
    /// In pixels. Everything on the screen grows with it.
    pub text_size: f32,
    pub chat: bool,
    pub chat_width: f32,
    pub issues_as_list: bool,
    /// What stands in the chat's field.
    pub unsent: String,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            appearance: Appearance::Dark,
            text_size: 14.,
            chat: true,
            chat_width: 380.,
            issues_as_list: false,
            unsent: String::new(),
        }
    }
}

impl Global for Preferences {}

impl Preferences {
    pub const TEXT_SIZES: [f32; 5] = [12., 13., 14., 16., 18.];

    /// Reads them. A missing or damaged file means the usual look and never a window that does not open.
    #[expect(clippy::disallowed_methods, reason = "the window's own file: how it looks on this screen")]
    pub fn install(cx: &mut App) {
        let text = path().and_then(|path| std::fs::read_to_string(path).ok()).unwrap_or_default();
        cx.set_global(serde_json::from_str::<Self>(&text).unwrap_or_default());
        apply(cx);
    }

    pub fn of(cx: &App) -> &Self {
        cx.global::<Self>()
    }

    #[expect(clippy::disallowed_methods, reason = "the window's own file: how it looks on this screen")]
    pub fn change(cx: &mut App, change: impl FnOnce(&mut Self)) {
        let before = Self::of(cx).clone();
        change(cx.global_mut::<Self>());
        let now = Self::of(cx).clone();
        if now == before {
            return;
        }
        if (now.appearance, now.text_size) != (before.appearance, before.text_size) {
            apply(cx);
        }
        cx.refresh_windows();
        cx.background_spawn(async move {
            let (Some(path), Ok(text)) = (path(), serde_json::to_string_pretty(&now)) else { return };
            // Losing a colour choice is not worth a message.
            let _ = path.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(path, text);
        })
        .detach();
    }
}

fn path() -> Option<PathBuf> {
    // Set by the tests, so that they never touch the user's own file.
    if let Some(path) = std::env::var_os("WORKSPACE_WINDOW_PREFERENCES") {
        return Some(PathBuf::from(path));
    }
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(home).join(".workspace").join("window.json"))
}

/// "Look at this", in the light look. The toolkit's yellow is 1.5 to 1 on a marked row there.
const LIGHT_WARNING: u32 = 0x008f_5400;

fn apply(cx: &mut App) {
    let Preferences { appearance, text_size, .. } = Preferences::of(cx).clone();
    let mode = match appearance {
        Appearance::Dark => ThemeMode::Dark,
        Appearance::Light => ThemeMode::Light,
    };
    Theme::change(mode, None, cx);
    let graphite = serde_json::from_str::<ThemeConfig>(include_str!("graphite.json"));
    Theme::update(cx, |theme| {
        // At the bottom of the pages: in the corner above it would lie on the chat's buttons.
        theme.notification.placement = Anchor::BottomCenter;
        match (appearance, graphite) {
            (Appearance::Dark, Ok(graphite)) => theme.apply_config(&Rc::new(graphite)),
            (Appearance::Dark, Err(_)) => {}
            (Appearance::Light, _) => theme.warning = rgb(LIGHT_WARNING).into(),
        }
        theme.font_size = px(text_size);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::component::ThemeColor;
    // gpui brings a `test` of its own, for tests with a window.
    use std::prelude::v1::test;

    #[test]
    fn our_colours_are_a_theme_the_toolkit_understands() {
        let theme: ThemeConfig = serde_json::from_str(include_str!("graphite.json")).unwrap();
        assert_eq!(theme.colors.background.as_deref(), Some("#1b1d21"));
        assert!(theme.highlight.is_some());
    }

    /// WCAG 2.2 asks for 4.5 to 1 for text of this size (1.4.3).
    fn can_be_read(text: &str, behind: &str) -> bool {
        let light = |hex: &str| {
            let part = |from: usize| f64::from(u8::from_str_radix(&hex[from..from + 2], 16).unwrap()) / 255.;
            let linear = |it: f64| if it <= 0.04045 { it / 12.92 } else { ((it + 0.055) / 1.055).powf(2.4) };
            0.2126 * linear(part(1)) + 0.7152 * linear(part(3)) + 0.0722 * linear(part(5))
        };
        let (text, behind) = (light(text), light(behind));
        (text.max(behind) + 0.05) / (text.min(behind) + 0.05) >= 4.5
    }

    #[test]
    fn code_can_be_read_on_added_and_removed_lines() {
        let theme: serde_json::Value = serde_json::from_str(include_str!("graphite.json")).unwrap();
        let code = &theme["highlight"];
        for (name, style) in code["syntax"].as_object().unwrap() {
            for behind in ["editor.background", "created.background", "deleted.background"] {
                let (text, behind_it) = (style["color"].as_str().unwrap(), code[behind].as_str().unwrap());
                assert!(can_be_read(text, behind_it), "{name} on {behind}");
            }
        }
    }

    #[test]
    fn what_needs_firda_can_be_read_in_the_light_look() {
        // The marked row is the darkest place where it stands.
        let marked = ThemeColor::light().sidebar_accent.to_rgb();
        let marked = format!("#{:06x}", u32::from(marked) >> 8);
        assert!(can_be_read(&format!("#{LIGHT_WARNING:06x}"), &marked), "{marked}");
    }

    #[test]
    fn an_older_file_is_understood() {
        let read: Preferences = serde_json::from_str(r#"{"appearance":"light"}"#).unwrap();
        assert_eq!(read, Preferences { appearance: Appearance::Light, ..Preferences::default() });
    }
}
