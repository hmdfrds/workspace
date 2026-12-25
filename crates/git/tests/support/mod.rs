//! A throwaway repository, built with the real git program (D12).

#![allow(dead_code, reason = "every test file uses its own part of this")]
#![allow(clippy::unwrap_used, clippy::panic, reason = "clippy only lets these pass inside a #[test] function")]

use std::{
    path::{Path, PathBuf},
    process::Command,
};
use workspace_api::repos::Change;

pub struct TestRepo {
    _folder: tempfile::TempDir,
    pub path: PathBuf,
    clock: std::cell::Cell<u32>,
}

impl TestRepo {
    #[allow(clippy::new_without_default, reason = "it creates files")]
    pub fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let repo = Self { path: folder.path().join("shop"), _folder: folder, clock: std::cell::Cell::new(0) };
        std::fs::create_dir(&repo.path).unwrap();
        repo.git(&["init", "-q", "-b", "main"]);
        repo
    }

    pub fn root(&self) -> &Path {
        self.path.parent().unwrap()
    }

    /// Runs git with fixed names and a clock that moves one minute per call, apart from the user's own settings.
    pub fn git(&self, args: &[&str]) -> String {
        self.clock.set(self.clock.get() + 60);
        let date = format!("{} +0000", 1_790_000_000 + self.clock.get());
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.path)
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "core.autocrlf=false",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .env("GIT_CONFIG_GLOBAL", self.root().join("no-global-config"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_DATE", &date)
            .env("GIT_COMMITTER_DATE", &date)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }

    pub fn write(&self, path: &str, content: &str) {
        let file = self.path.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
    }

    pub fn commit(&self, message: &str) -> String {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", message]);
        self.git(&["rev-parse", "HEAD"])
    }
}

pub fn titled<'a>(changes: &'a [Change], title: &str) -> &'a Change {
    changes.iter().find(|c| c.title == title).unwrap_or_else(|| panic!("no change {title:?} in {changes:#?}"))
}
