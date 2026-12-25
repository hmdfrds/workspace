//! Connects opencode with the workspace, by one plugin folder in the root folder: `.opencode/plugins/workspace`.
//!
//! It adds the tools, the lead and the push check, so no setting that Firda wrote is touched, here or in the home
//! folder, and removing the folder removes everything. It applies wherever opencode is started below the root, so the
//! chat in a terminal has the same tools as the one in the window (R8).

use super::Chat;
use crate::app::{App, unavailable};
use serde_json::json;
use std::{
    hash::{BuildHasher, RandomState},
    path::{Path, PathBuf},
};
use workspace_api::{
    Caller, Refusal,
    chat::{SetUpFile, message_id},
    documents::Settings,
};

/// The name of our tool server in opencode, set in `plugin.js`. Every tool starts with it.
pub const TOOLS: &str = "workspace";

const PLUGIN: &str = include_str!("plugin.js");
const LEAD: &str = include_str!("lead.md");

/// Hooks that git knows on the side of a working copy (githooks). While ours are used, git does not look at those of
/// the repository, so each of them is passed on.
const HOOKS: [&str; 14] = [
    "applypatch-msg",
    "pre-applypatch",
    "post-applypatch",
    "pre-commit",
    "pre-merge-commit",
    "prepare-commit-msg",
    "commit-msg",
    "post-commit",
    "pre-rebase",
    "post-checkout",
    "post-merge",
    "pre-push",
    "post-rewrite",
    "pre-auto-gc",
];

fn plugin_folder(settings: &Settings) -> PathBuf {
    Path::new(&settings.root).join(".opencode").join("plugins").join("workspace")
}

fn hooks_folder(app: &App) -> PathBuf {
    app.folder().join("hooks")
}

/// Whether Firda agreed to it before. Files from an older version of the workspace are brought up to date.
pub fn is_done(app: &App, settings: &Settings) -> bool {
    let folder = plugin_folder(settings);
    !settings.root.is_empty() && folder.exists() && write(&files(app, settings)).is_ok()
}

pub fn run(app: &App, caller: &Caller, preview: bool) -> Result<Vec<SetUpFile>, Refusal> {
    let settings = app.store.settings()?.unwrap_or_default();
    if settings.root.is_empty() || !Path::new(&settings.root).is_dir() {
        return Err(Refusal::invalid("Choose the folder with your repositories first."));
    }
    let files = files(app, &settings);
    if !preview {
        if settings.chat.is_none() {
            let unique = RandomState::new().hash_one(std::process::id());
            let id = message_id(jiff::Timestamp::now().as_millisecond(), unique).replacen("msg_", "ses_", 1);
            app.store.change_settings(caller, |settings| settings.chat = Some(id))?;
        }
        write(&files)?;
        Chat::wake(&app.chat);
    }
    Ok(files)
}

fn files(app: &App, settings: &Settings) -> Vec<SetUpFile> {
    let data = app.store.path().to_string_lossy();
    let values = json!({
        "tools": [app.program.to_string_lossy(), "--data", data, "mcp"],
        "hooks": forward(&hooks_folder(app)),
        "lead": LEAD,
    });
    let mut files =
        vec![(plugin_folder(settings).join("index.js"), PLUGIN.replace("\"SETTINGS\"", &format!("{values:#}")))];
    files.extend(HOOKS.iter().map(|name| (hooks_folder(app).join(name), hook(app, name))));
    let file = |(path, content): (PathBuf, String)| {
        let replaces = std::fs::read_to_string(&path).is_ok_and(|now| now != content);
        SetUpFile { path: path.to_string_lossy().into_owned(), content, replaces }
    };
    files.into_iter().map(file).collect()
}

/// A hook for git's own shell, which is there on Windows too.
fn hook(app: &App, name: &str) -> String {
    let mut text = String::from("#!/bin/sh\n# Written by the workspace. Used by git only when an AI runs it.\n");
    if name == "pre-push" {
        // The list of commits comes on standard input and is needed twice: for the check and for the repository's hook.
        text.push_str(&format!(
            "commits=$(cat)\nprintf '%s\\n' \"$commits\" | {} --data {} guard \"$1\" \"$2\" || exit 1\n",
            quoted(&forward(&app.program)),
            quoted(&forward(app.store.path())),
        ));
    }
    let input = if name == "pre-push" { "printf '%s\\n' \"$commits\" | " } else { "exec " };
    text.push_str(&format!(
        "# The repository's own hook, wherever it keeps them.\n\
         own=$(git config --local core.hooksPath) || own=\"$(git rev-parse --git-common-dir)/hooks\"\n\
         [ -x \"$own/{name}\" ] || exit 0\n\
         {input}\"$own/{name}\" \"$@\"\n"
    ));
    text
}

/// With `/` on every system, which git and its shell understand on Windows as well.
fn forward(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// For a shell: `'` around it, and every `'` inside replaced.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

fn write(files: &[SetUpFile]) -> Result<(), Refusal> {
    for file in files {
        let path = Path::new(&file.path);
        if std::fs::read_to_string(path).is_ok_and(|now| now == file.content) {
            continue;
        }
        let doing = format!("{} could not be written", file.path);
        let failed = unavailable(&doing);
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(&failed)?;
        }
        std::fs::write(path, &file.content).map_err(&failed)?;
        make_runnable(path).map_err(&failed)?;
    }
    Ok(())
}

#[cfg(unix)]
fn make_runnable(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
}

/// On Windows git runs every hook with its own shell.
#[cfg(not(unix))]
fn make_runnable(_: &Path) -> std::io::Result<()> {
    Ok(())
}
