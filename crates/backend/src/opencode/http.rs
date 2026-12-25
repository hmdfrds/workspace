//! Requests to opencode's server and its stream of events (D7).
//!
//! Proof: `tests/opencode.rs`.

use serde_json::Value;
use std::{
    io::{BufRead, BufReader},
    time::Duration,
};
use ureq::Agent;
use workspace_api::{Reason, Refusal};

pub struct Server {
    address: String,
    password: String,
    agent: Agent,
}

impl Server {
    pub fn new(address: &str, password: &str) -> Self {
        // It answers from memory or its own database. Longer than this means that it hangs.
        let agent = Agent::config_builder().timeout_global(Some(Duration::from_secs(30))).http_status_as_error(false);
        Self {
            address: address.trim_end_matches('/').to_owned(),
            password: password.to_owned(),
            agent: agent.build().into(),
        }
    }

    /// Whether it is opencode and takes the password.
    pub fn check(&self) -> Result<(), Refusal> {
        self.get("/api/session/active").map(|_| ())
    }

    pub fn get(&self, path: &str) -> Result<Value, Refusal> {
        let request = self.agent.get(format!("{}{path}", self.address)).header("authorization", self.login());
        read(path, request.call())
    }

    /// What opencode has for one folder.
    pub fn get_at(&self, path: &str, folder: &str) -> Result<Value, Refusal> {
        let request = self.agent.get(format!("{}{path}", self.address)).header("authorization", self.login());
        read(path, request.query("location[directory]", folder).call())
    }

    pub fn post(&self, path: &str, body: &Value) -> Result<Value, Refusal> {
        let request = self.agent.post(format!("{}{path}", self.address)).header("authorization", self.login());
        read(path, request.send_json(body))
    }

    pub fn put(&self, path: &str, body: &Value) -> Result<Value, Refusal> {
        let request = self.agent.put(format!("{}{path}", self.address)).header("authorization", self.login());
        read(path, request.send_json(body))
    }

    /// Every event from now on, until the connection ends. Those from before are not repeated.
    pub fn events(&self) -> Result<impl Iterator<Item = Value> + Send + use<>, Refusal> {
        // The stream stays open for days, so only its start has a time limit.
        let agent: Agent = Agent::config_builder().timeout_recv_response(Some(Duration::from_secs(30))).build().into();
        let request = agent.get(format!("{}/api/event", self.address)).header("authorization", self.login());
        let response = request.call().map_err(|error| unreachable(&error))?;
        let lines = BufReader::new(response.into_body().into_reader()).lines();
        // "data: {…}" is an event. A line that starts with a colon only shows that the connection is alive, and is
        // passed on as null, so that the reader can tell silence from a dead connection.
        let event = |line: String| match line.strip_prefix("data:") {
            Some(data) => serde_json::from_str(data).ok(),
            None => line.starts_with(':').then_some(Value::Null),
        };
        Ok(lines.map_while(Result::ok).filter_map(event))
    }

    /// The user is always `opencode` (`packages/server/src/auth.ts:22`, v2.6.4).
    fn login(&self) -> String {
        format!("Basic {}", base64(format!("opencode:{}", self.password).as_bytes()))
    }
}

fn unreachable(error: &ureq::Error) -> Refusal {
    Refusal::new(Reason::Unavailable, format!("opencode does not answer: {error}"))
}

fn read(path: &str, answer: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Result<Value, Refusal> {
    let mut response = answer.map_err(|error| unreachable(&error))?;
    let status = response.status();
    // A page of messages with large tool results is far beyond the 10 MB that are the default.
    let text =
        response.body_mut().with_config().limit(200_000_000).read_to_string().map_err(|error| unreachable(&error))?;
    if status.is_success() {
        // Some routes answer without a body.
        return Ok(serde_json::from_str(&text).unwrap_or(Value::Null));
    }
    let said = serde_json::from_str::<Value>(&text).ok().and_then(|body| body["message"].as_str().map(str::to_owned));
    let reason = if status.as_u16() == 404 { Reason::NotFound } else { Reason::Unavailable };
    let said = said.unwrap_or_else(|| text.chars().take(200).collect());
    Err(Refusal::new(reason, format!("opencode answered {status} to {path}: {said}")))
}

/// RFC 4648. Twelve lines instead of a package.
fn base64(bytes: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let bits = chunk.iter().fold(0, |bits, byte| bits << 8 | usize::from(*byte)) << (8 * (3 - chunk.len()));
        for place in 0..4 {
            let sign = SIGNS[bits >> (18 - 6 * place) & 63];
            text.push(if place <= chunk.len() { char::from(sign) } else { '=' });
        }
    }
    text
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_follows_the_standard() {
        // RFC 4648, section 10.
        let cases =
            [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("foobar", "Zm9vYmFy")];
        for (text, encoded) in cases {
            assert_eq!(super::base64(text.as_bytes()), encoded);
        }
    }
}
