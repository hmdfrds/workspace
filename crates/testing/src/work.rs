//! A small project to work on, with a server to push to (D12).

use std::{
    path::{Path, PathBuf},
    process::Command,
};

/// A folder with one repository `ui` that has a server, a release branch, and a branch with a risky change.
pub struct Work {
    pub folder: tempfile::TempDir,
}

impl Default for Work {
    fn default() -> Self {
        Self::new()
    }
}

impl Work {
    pub fn new() -> Self {
        let work = Self { folder: tempfile::tempdir().unwrap() };
        std::fs::create_dir_all(work.root()).unwrap();
        work.git_in(work.folder.path(), &["init", "-q", "--bare", "-b", "main", "server.git"]);
        work.git_in(&work.root(), &["init", "-q", "-b", "main", "ui"]);
        work.write("menu.ts", "export const menu = ['home'];\n");
        work.commit("Start");
        let server = work.server().to_string_lossy().into_owned();
        work.git(&["remote", "add", "origin", &server]);
        work.git(&["push", "-q", "origin", "main", "main:release-1"]);
        work.git(&["checkout", "-q", "-b", "issue-1-login"]);
        work.write("src/auth/login.ts", "export const cookie = { secure: true, sameSite: 'strict' };\n");
        work.commit("Send the cookie only over https");
        work.git(&["checkout", "-q", "main"]);
        work
    }

    pub fn root(&self) -> PathBuf {
        self.folder.path().join("root")
    }

    pub fn repo(&self) -> PathBuf {
        self.root().join("ui")
    }

    pub fn server(&self) -> PathBuf {
        self.folder.path().join("server.git")
    }

    pub fn data(&self) -> PathBuf {
        self.folder.path().join("data").join("workspace.db")
    }

    pub fn write(&self, path: &str, content: &str) {
        let file = self.repo().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
    }

    pub fn commit(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", message]);
    }

    pub fn git(&self, args: &[&str]) -> String {
        self.git_in(&self.repo(), args)
    }

    fn git_in(&self, folder: &Path, args: &[&str]) -> String {
        let (ok, text) = self.try_git(folder, args, &[]);
        assert!(ok, "git {args:?}: {text}");
        text
    }

    /// Runs git apart from the settings of whoever runs the tests.
    pub fn try_git(&self, folder: &Path, args: &[&str], environment: &[(&str, &str)]) -> (bool, String) {
        let out = Command::new("git")
            .current_dir(folder)
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "-c", "core.autocrlf=false"])
            .args(args)
            .env("GIT_CONFIG_GLOBAL", self.folder.path().join("none"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .envs(environment.iter().copied())
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
        (out.status.success(), text.trim().to_owned())
    }

    /// The commit the server has for a branch.
    pub fn on_server(&self, branch: &str) -> Option<String> {
        let (ok, text) = self.try_git(&self.server(), &["rev-parse", "--verify", "--quiet", branch], &[]);
        ok.then_some(text)
    }
}
