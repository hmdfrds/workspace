//! opencode's shapes in our words (D7) (`packages/schema/src/session-message.ts`, v2.6.4). Read field by field, because
//! a new version adds fields often: what is unknown is left out instead of breaking the chat.
//!
//! Proof: the tests below.

use serde_json::Value;
use workspace_api::chat::{Helper, HelperState, Message, Part, Question, Speaker, Step, StepState};

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

/// `None` for entries that are only bookkeeping, such as a switch of the model.
pub fn message(value: &Value) -> Option<Message> {
    let mut message = Message {
        id: value["id"].as_str()?.to_owned(),
        time: value["time"]["created"].as_i64().unwrap_or(0),
        from: Speaker::System,
        parts: Vec::new(),
        open: false,
        error: None,
    };
    match value["type"].as_str()? {
        "user" => {
            message.from = Speaker::Owner;
            message.parts.push(Part::Text(text(&value["text"])));
        }
        "assistant" => {
            message.from = Speaker::Ai;
            message.parts = value["content"].as_array()?.iter().filter_map(part).collect();
            message.error = value["error"]["message"].as_str().map(str::to_owned);
            message.open = value["time"]["completed"].is_null() && message.error.is_none();
        }
        // The report of a helper comes into the chat as a note that opencode wrote itself.
        "synthetic" if value["metadata"]["source"] == "subagent" => {
            message.from = Speaker::Helper(text(&value["description"]));
            message.parts.push(Part::Text(report(&text(&value["text"]))));
            if value["metadata"]["state"] == "error" {
                message.error = Some("The helper failed.".to_owned());
            }
        }
        "compaction" if value["status"] == "completed" => {
            message.parts.push(Part::Text("The older part of the chat was summarised for the AI.".to_owned()));
        }
        // The end of a turn. Only a bad end is worth a line.
        "idle" => match value["outcome"].as_str()? {
            "failed" => {
                let why = value["error"]["message"].as_str().unwrap_or("The AI stopped with an error.");
                message.error = Some(why.to_owned());
            }
            "interrupted" => message.parts.push(Part::Text("Stopped.".to_owned())),
            _ => return None,
        },
        _ => return None,
    }
    Some(message)
}

/// How an answer looks that will never be finished.
pub fn cut_off(mut message: Message) -> Message {
    message.open = false;
    message.error = Some("opencode ended before this was finished.".to_owned());
    for part in &mut message.parts {
        if let Part::Step(step) = part
            && step.state == StepState::Running
        {
            step.state = StepState::Failed;
        }
    }
    message
}

fn part(value: &Value) -> Option<Part> {
    match value["type"].as_str()? {
        "text" => Some(Part::Text(text(&value["text"]))),
        "reasoning" => Some(Part::Thinking(text(&value["text"]))),
        "tool" => {
            let state = match value["state"]["status"].as_str()? {
                "completed" => StepState::Done,
                "error" => StepState::Failed,
                _ => StepState::Running,
            };
            Some(Part::Step(Step {
                id: text(&value["id"]),
                tool: text(&value["name"]),
                about: about(&value["state"]),
                state,
            }))
        }
        _ => None,
    }
}

/// What a step was about, from the parameters that say it best, in this order.
fn about(state: &Value) -> String {
    const LIMIT: usize = 160;
    if let Some(error) = state["error"]["message"].as_str() {
        return error.chars().take(LIMIT).collect();
    }
    let names = [
        "title",
        "description",
        "command",
        "path",
        "filePath",
        "file",
        "pattern",
        "query",
        "text",
        "id",
        "url",
        "kind",
    ];
    let found = names.iter().find_map(|name| state["input"][name].as_str().filter(|text| !text.is_empty()));
    let line = found.unwrap_or_default().lines().next().unwrap_or_default();
    line.chars().take(LIMIT).collect()
}

/// The report itself, without the tag that opencode puts around it for the model.
fn report(text: &str) -> String {
    let inner =
        text.trim().strip_prefix("<background-result").and_then(|rest| rest.split_once('>')).map(|(_, rest)| rest);
    let inner = inner.map(|rest| rest.trim_end().strip_suffix("</background-result>").unwrap_or(rest));
    inner.unwrap_or(text).trim().to_owned()
}

/// The words of a message, for the search.
pub fn words(message: &Message) -> String {
    let texts = message.parts.iter().filter_map(|part| match part {
        Part::Text(text) => Some(text.as_str()),
        Part::Thinking(_) | Part::Step(_) => None,
    });
    texts.collect::<Vec<_>>().join("\n")
}

/// A session with a parent is a helper. `active` and `asking` say what it is doing at the moment.
pub fn helper(value: &Value, active: bool, asking: bool) -> Option<Helper> {
    let state = match value["outcome"].as_str() {
        _ if asking => HelperState::Waiting,
        _ if active => HelperState::Working,
        Some("succeeded") => HelperState::Done,
        Some("failed") => HelperState::Failed,
        // Neither running nor finished: the server ended in the middle of it.
        _ => HelperState::Stopped,
    };
    Some(Helper {
        id: value["id"].as_str()?.to_owned(),
        title: text(&value["title"]),
        agent: text(&value["agent"]),
        state,
        started: value["time"]["created"].as_i64().unwrap_or(0),
        updated: value["time"]["updated"].as_i64().unwrap_or(0),
    })
}

/// Something an AI may only do with a yes.
pub fn question(value: &Value) -> Option<Question> {
    let about = value["resources"].as_array().map(|all| all.iter().map(text).collect()).unwrap_or_default();
    Some(Question {
        id: value["id"].as_str()?.to_owned(),
        session: value["sessionID"].as_str()?.to_owned(),
        action: text(&value["action"]),
        about,
        why: value["message"].as_str().map(str::to_owned),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_answer_with_a_step_is_open_until_it_is_complete() {
        // Shortened from a real answer of opencode 2.6.4.
        let mut value = json!({"id": "msg_1", "type": "assistant", "time": {"created": 5}, "agent": "lead", "content": [
            {"type": "text", "text": "Looking."},
            {"type": "tool", "id": "c1", "name": "workspace_create", "state": {"status": "running", "input": {"title": "Login"}}},
            {"type": "something new"}]});
        let read = message(&value).unwrap();
        assert!(read.open);
        let step = Step {
            id: "c1".to_owned(),
            tool: "workspace_create".to_owned(),
            about: "Login".to_owned(),
            state: StepState::Running,
        };
        assert_eq!(read.parts, [Part::Text("Looking.".to_owned()), Part::Step(step)]);
        let cut = cut_off(read);
        assert!(!cut.open && cut.error.is_some());
        assert!(cut.parts.iter().all(|part| !matches!(part, Part::Step(step) if step.state == StepState::Running)));
        value["time"]["completed"] = json!(9);
        assert!(!message(&value).unwrap().open);
    }

    #[test]
    fn a_helpers_report_loses_its_wrapping() {
        let value = json!({"id": "msg_2", "type": "synthetic", "time": {"created": 5}, "description": "Look around",
            "metadata": {"source": "subagent", "state": "completed"},
            "text": "<background-result kind=\"subagent\" state=\"completed\">\nAll fine.\n</background-result>"});
        let read = message(&value).unwrap();
        assert_eq!(read.from, Speaker::Helper("Look around".to_owned()));
        assert_eq!(read.parts, [Part::Text("All fine.".to_owned())]);
    }

    #[test]
    fn bookkeeping_is_left_out() {
        for kind in ["agent-switched", "model-switched", "system", "a type of next year"] {
            assert_eq!(message(&json!({"id": "msg_3", "type": kind, "time": {"created": 5}})), None);
        }
        assert_eq!(message(&json!({"id": "msg_3", "type": "idle", "outcome": "succeeded"})), None);
        assert!(message(&json!({"id": "msg_3", "type": "idle", "outcome": "failed"})).unwrap().error.is_some());
    }
}
