//! Runs the backend and talks to it as the window and opencode do (D12).

use crate::program;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{Receiver, channel},
    time::{Duration, Instant},
};
use workspace_api::{Call, Refusal, wire::Event};

const PATIENCE: Duration = Duration::from_secs(30);

/// One running door that speaks JSON lines.
pub struct Door {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<Value>,
    /// Events that came while an answer was expected.
    pub events: Vec<Event>,
    next: u32,
}

impl Door {
    pub fn open(data: &Path, door: &str, environment: &[(&str, String)]) -> Self {
        let mut command = Command::new(program("workspace-backend"));
        command.arg("--data").arg(data).arg(door).envs(environment.iter().map(|(name, value)| (name, value)));
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let (send, lines) = channel();
        let output = BufReader::new(child.stdout.take().unwrap());
        std::thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                let _ = send.send(serde_json::from_str(&line).unwrap());
            }
        });
        Self { input: child.stdin.take(), child, lines, events: Vec::new(), next: 0 }
    }

    pub fn write(&mut self, message: &Value) {
        writeln!(self.input.as_mut().unwrap(), "{message}").unwrap();
    }

    fn next_line(&self, until: Instant) -> Option<Value> {
        self.lines.recv_timeout(until.saturating_duration_since(Instant::now())).ok()
    }

    /// Sends a request and returns the whole answer.
    pub fn ask(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        let id = format!("test-{}-{}", self.child.id(), self.next);
        self.ask_as(&id, method, params)
    }

    pub fn ask_as(&mut self, id: &str, method: &str, params: Value) -> Value {
        self.write(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        let until = Instant::now() + PATIENCE;
        while let Some(line) = self.next_line(until) {
            if line["id"] == id {
                return line;
            }
            self.keep(line);
        }
        panic!("no answer to {method}");
    }

    fn keep(&mut self, line: Value) {
        if line["method"] == "event" {
            self.events.push(serde_json::from_value(line["params"].clone()).unwrap());
        }
    }

    pub fn call<C: Call>(&mut self, call: C) -> Result<C::Reply, Refusal> {
        let answer = self.ask(C::NAME, serde_json::to_value(call).unwrap());
        match answer.get("error") {
            Some(error) => Err(serde_json::from_value(error["data"].clone()).unwrap_or_else(|_| panic!("{error}"))),
            None => Ok(serde_json::from_value(answer["result"].clone()).unwrap()),
        }
    }

    /// The first event that `find` wants, from those that came already or come soon.
    pub fn wait<T>(&mut self, what: &str, mut find: impl FnMut(&Event) -> Option<T>) -> T {
        let until = Instant::now() + PATIENCE;
        loop {
            while !self.events.is_empty() {
                let event = self.events.remove(0);
                if let Some(found) = find(&event) {
                    return found;
                }
            }
            match self.next_line(until) {
                Some(line) => self.keep(line),
                None => panic!("this did not happen: {what}"),
            }
        }
    }

    /// Calls a tool as opencode does. The text of the answer, or of the refusal.
    pub fn tool(&mut self, name: &str, arguments: &Value) -> Result<String, String> {
        let meta = json!({"ai.opencode/sessionID": "ses_helper"});
        let answer = self.ask("tools/call", json!({"name": name, "arguments": arguments, "_meta": meta}));
        let text = answer["result"]["content"][0]["text"].as_str().unwrap_or_else(|| panic!("{answer}")).to_owned();
        if answer["result"]["isError"] == true { Err(text) } else { Ok(text) }
    }

    pub fn close(mut self) -> std::process::ExitStatus {
        self.input = None;
        self.child.wait().unwrap()
    }

    pub fn kill(&mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
