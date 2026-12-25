//! The real opencode, apart from the one its user has (D12).

use crate::{Model, Work};
use serde_json::json;
use std::{
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

const PASSWORD: &str = "only-for-tests";

/// A running opencode server with an empty home folder, so no login, chat or setting of the user is touched, and with
/// the stand-in as its only model.
pub struct OpenCode {
    program: PathBuf,
    home: PathBuf,
    root: PathBuf,
    port: u16,
    child: Child,
}

impl OpenCode {
    fn command(program: &Path, home: &Path) -> Command {
        let mut command = Command::new(program);
        // Hooks written by the set-up run git, and git must not read the settings of whoever runs the tests.
        command.env("GIT_CONFIG_GLOBAL", home.join("none")).env("GIT_CONFIG_NOSYSTEM", "1");
        for (name, folder) in [
            ("HOME", ""),
            ("USERPROFILE", ""),
            ("OPENCODE_TEST_HOME", ""),
            ("XDG_CONFIG_HOME", ".config"),
            ("XDG_DATA_HOME", "data"),
            ("XDG_CACHE_HOME", "cache"),
            ("XDG_STATE_HOME", "state"),
        ] {
            command.env(name, home.join(folder));
        }
        command.envs([
            ("OPENCODE_DISABLE_FREE_MODELS", "1"),
            ("OPENCODE_DISABLE_CLAUDE_CODE", "1"),
            ("OPENCODE_SERVER_PASSWORD", PASSWORD),
            ("OPENCODE_PASSWORD", PASSWORD),
            ("STANDIN_KEY", "none"),
        ]);
        command.stdin(Stdio::null());
        command
    }

    /// `None` when `WORKSPACE_TEST_OPENCODE` does not name the opencode program.
    pub fn start(work: &Work, model: &Model) -> Option<Self> {
        let program = PathBuf::from(std::env::var_os("WORKSPACE_TEST_OPENCODE")?);
        let home = work.folder.path().join("home");
        let config = home.join(".config").join("opencode");
        std::fs::create_dir_all(&config).unwrap();
        let settings = json!({
            "update": "disable",
            "model": "standin/stand-in",
            "providers": {"standin": {
                "name": "Stand-in",
                "env": ["STANDIN_KEY"],
                "package": "@opencode/ai/providers/openai-compatible",
                "settings": {"baseURL": format!("http://127.0.0.1:{}/v1", model.port)},
                "models": {"stand-in": {"name": "Stand-in", "capabilities": {"input": ["text", "image"]}}},
            }},
        });
        std::fs::write(config.join("opencode.json"), settings.to_string()).unwrap();
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let child = Self::serve(&program, &home, port);
        Some(Self { program, home, root: work.root(), port, child })
    }

    fn serve(program: &Path, home: &Path, port: u16) -> Child {
        let log = || std::fs::File::create(home.join("server.log")).unwrap();
        let mut command = Self::command(program, home);
        command.args(["serve", "--hostname", "127.0.0.1", "--port", &port.to_string()]);
        command.current_dir(home).stdout(log()).stderr(log()).spawn().unwrap()
    }

    fn address(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// What the backend has to be started with to use this server and no other.
    pub fn environment(&self) -> [(&'static str, String); 2] {
        [("WORKSPACE_OPENCODE_URL", self.address()), ("WORKSPACE_OPENCODE_PASSWORD", PASSWORD.to_owned())]
    }

    pub fn stop(&mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
    }

    pub fn start_again(&mut self) {
        self.child = Self::serve(&self.program, &self.home, self.port);
    }

    /// `opencode run` in the same chat, as from a terminal.
    pub fn say_in_terminal(&self, session: &str, text: &str) -> bool {
        let mut command = Self::command(&self.program, &self.home);
        let out = command.args(["run", "--server", &self.address(), "--session", session, text]);
        out.current_dir(&self.root).output().unwrap().status.success()
    }
}

impl Drop for OpenCode {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
