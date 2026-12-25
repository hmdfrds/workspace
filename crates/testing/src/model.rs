//! A stand-in for the AI model (D12): speaks the OpenAI chat format on localhost, so the tests need no account and send
//! nothing out. `CALL <tool> <json>` in a message makes it use that tool, `HANG` makes it stop in the middle of the
//! answer; anything else it repeats.

#![allow(clippy::unwrap_used, clippy::panic, reason = "clippy only lets these pass inside a #[test] function")]

use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
};

pub struct Model {
    pub port: u16,
    /// Every request it got.
    pub asked: Arc<Mutex<Vec<Value>>>,
}

impl Model {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let asked = Arc::new(Mutex::new(Vec::new()));
        let log = asked.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = log.clone();
                std::thread::spawn(move || answer(stream, &log));
            }
        });
        Self { port, asked }
    }

    /// The tools an AI was offered when it was told this. opencode puts a line of its own before what a helper is told.
    pub fn tools_offered(&self, text: &str) -> Vec<String> {
        let asked = self.asked.lock().unwrap();
        let request = asked.iter().find(|request| last_text(request).trim().ends_with(text)).unwrap();
        let tools = request["tools"].as_array().into_iter().flatten();
        let mut names: Vec<_> = tools.filter_map(|tool| tool["function"]["name"].as_str().map(str::to_owned)).collect();
        names.sort();
        names
    }

    /// Whether any request contained this text, as the AI would see it.
    pub fn has_seen(&self, text: &str) -> bool {
        let text = json!(text).to_string();
        self.asked.lock().unwrap().iter().any(|request| request.to_string().contains(text.trim_matches('"')))
    }
}

fn answer(mut stream: TcpStream, log: &Mutex<Vec<Value>>) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut length = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    let request: Value = serde_json::from_slice(&body).unwrap_or_default();
    log.lock().unwrap().push(request.clone());

    let (role, text) = (last(&request)["role"].clone(), last_text(&request));
    let call = (role == "user").then(|| tool_call(&text)).flatten();
    let mut out = String::from("HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n");
    let mut send = |choice: Value| {
        let chunk = json!({"id": "x", "object": "chat.completion.chunk", "created": 1, "model": "stand-in",
            "choices": [choice], "usage": {"prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15}});
        out.push_str(&format!("data: {chunk}\n\n"));
    };
    if let Some((tool, arguments)) = call {
        let id = format!("call_{}", log.lock().unwrap().len());
        let function = json!({"name": tool, "arguments": arguments.to_string()});
        let calls = json!([{"index": 0, "id": id, "type": "function", "function": function}]);
        send(json!({"index": 0, "delta": {"role": "assistant", "tool_calls": calls}}));
        send(json!({"index": 0, "delta": {}, "finish_reason": "tool_calls"}));
    } else if text.starts_with("HANG") {
        send(json!({"index": 0, "delta": {"content": "I am still thinking"}}));
        let _ = stream.write_all(out.as_bytes());
        // Until the other side is gone.
        let _ = reader.read_to_end(&mut Vec::new());
        return;
    } else {
        let start = if role == "tool" { "The tool said:" } else { "You said:" };
        for word in format!("{start} {text}").split_inclusive(' ') {
            send(json!({"index": 0, "delta": {"content": word}}));
        }
        send(json!({"index": 0, "delta": {}, "finish_reason": "stop"}));
    }
    out.push_str("data: [DONE]\n\n");
    let _ = stream.write_all(out.as_bytes());
}

fn last(request: &Value) -> &Value {
    request["messages"].as_array().and_then(|all| all.last()).unwrap_or(&Value::Null)
}

fn last_text(request: &Value) -> String {
    match &last(request)["content"] {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts.iter().filter_map(|part| part["text"].as_str()).collect::<Vec<_>>().join(" "),
        _ => String::new(),
    }
}

/// The first `CALL <tool> <json>` in a text.
fn tool_call(text: &str) -> Option<(String, Value)> {
    let (_, rest) = text.split_once("CALL ")?;
    let (tool, rest) = rest.split_once(' ')?;
    let arguments = serde_json::Deserializer::from_str(rest).into_iter().next()?.ok()?;
    Some((tool.to_owned(), arguments))
}
