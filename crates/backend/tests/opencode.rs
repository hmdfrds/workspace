//! The whole way through the real opencode: the window's requests, its server, a model, our tools and back (R7 to R9,
//! R12). It decides whether a new version of opencode can be used.
//!
//! Runs only when `WORKSPACE_TEST_OPENCODE` names the opencode program. opencode gets an empty home folder, so no
//! login, chat or setting of the user is touched, and a stand-in for the model.

#![allow(clippy::unwrap_used, clippy::panic, reason = "clippy only lets these pass inside a #[test] function")]

use serde_json::json;
use std::time::{Duration, Instant};
use workspace_api::{
    Role,
    chat::{GetState, HelperState, Link, Message, Messages, Part, Send, SetUp, Speaker, StepState, message_id},
    documents::{Approval, Create, Decision, DocId, Fields, Get, History, Kind, List, Search, Settings},
    pictures::{AddPicture, Bytes},
    repos::change_target,
    wire::Event,
};
use workspace_testing::{Door, Model, OpenCode, Work, issue, program, settings};

/// One white point, as the smallest PNG there is.
const PICTURE: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0, 58, 126, 155,
    85, 0, 0, 0, 10, 73, 68, 65, 84, 120, 156, 99, 248, 15, 0, 1, 1, 1, 0, 177, 56, 246, 20, 0, 0, 0, 0, 73, 69, 78,
    68, 174, 66, 96, 130,
];

fn new_message(text: &str) -> Send {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
    let id = message_id(i64::try_from(now.as_millis()).unwrap(), u64::from(now.subsec_nanos()));
    Send { id, text: text.to_owned() }
}

fn say(window: &mut Door, text: &str) {
    window.call(new_message(text)).unwrap();
}

fn text(message: &Message) -> String {
    let parts =
        message.parts.iter().filter_map(|part| if let Part::Text(text) = part { Some(text.as_str()) } else { None });
    parts.collect::<Vec<_>>().join("")
}

/// Waits for a finished message that contains `words`.
fn hear(window: &mut Door, from: &Speaker, words: &str) -> Message {
    window.wait(&format!("{from:?} says {words:?}"), |event| match event {
        Event::ChatMessage { message, .. }
            if !message.open && message.from == *from && text(message).contains(words) =>
        {
            Some(message.clone())
        }
        _ => None,
    })
}

fn is_live(event: &Event) -> Option<()> {
    matches!(event, Event::ChatState(state) if state.link == Link::Live).then_some(())
}

fn is_down(event: &Event) -> Option<()> {
    matches!(event, Event::ChatState(state) if matches!(state.link, Link::Down { .. })).then_some(())
}

#[test]
fn the_chat_works_from_end_to_end() {
    let (work, model) = (Work::new(), Model::start());
    let Some(mut opencode) = OpenCode::start(&work, &model) else {
        eprintln!("not run: WORKSPACE_TEST_OPENCODE does not name the opencode program");
        return;
    };
    let mut window = Door::open(&work.data(), "serve", &opencode.environment());
    window.call(settings(&work.root())).unwrap();
    assert_eq!(window.call(GetState {}).unwrap().link, Link::NotSetUp, "nothing happens before Firda agrees");
    // The AI's tools start late, as on a slow computer: they need this lock to open the data. opencode waits 2 s for
    // them and then asks the model without them, so the chat must not say before that it can be used.
    let lock = std::fs::File::open(work.data().with_extension("lock")).unwrap();
    lock.lock().unwrap();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(5));
        drop(lock);
    });
    window.call(SetUp { preview: false }).unwrap();
    window.wait("the chat is connected", is_live);
    let settings_id = DocId::settings();
    let Fields::Settings(Settings { chat: Some(chat), .. }) =
        window.call(Get { id: settings_id }).unwrap().document.fields
    else {
        panic!("the chat has no id")
    };

    // An answer arrives piece by piece, then as a whole.
    say(&mut window, "hello there");
    let piece = window.wait("a piece of the answer", |event| match event {
        Event::ChatText { session, text, .. } if *session == chat => Some(text.clone()),
        _ => None,
    });
    assert!("You said: hello there".contains(piece.trim()), "{piece:?}");
    hear(&mut window, &Speaker::Ai, "You said: hello there");
    assert!(model.has_seen("You lead the work in this workspace"), "the lead has its rules");
    assert!(model.has_seen("Issues in progress or in review:"), "and the note about the workspace");

    // A new version of opencode with another tool for the lead has to be looked at before it is used.
    let offered = model.tools_offered("hello there");
    let (ours, others): (Vec<_>, Vec<_>) = offered.iter().partition(|name| name.starts_with("workspace_"));
    assert_eq!(others, ["glob", "grep", "read", "skill", "subagent", "webfetch", "websearch"]);
    assert_eq!(ours.len(), 16, "{ours:?}");

    // The window sends again what was not answered before the backend ended. It is said once all the same.
    let twice = new_message("said twice");
    window.call(twice.clone()).unwrap();
    hear(&mut window, &Speaker::Ai, "You said: said twice");
    window.call(twice).unwrap();
    say(&mut window, "and then");
    hear(&mut window, &Speaker::Ai, "You said: and then");
    let all = window.call(Messages { session: None, before: None, limit: 50 }).unwrap();
    assert_eq!(
        all.iter().filter(|message| text(message).contains("said twice")).count(),
        2,
        "one question, one answer"
    );

    // The lead writes an issue with our tool, and is refused what is Firda's.
    say(&mut window, r#"CALL workspace_create {"title": "Login times out", "fields": {"kind": "issue"}}"#);
    hear(&mut window, &Speaker::Ai, "The tool said:");
    let version = &window.call(History { id: "issue-1".parse().unwrap() }).unwrap()[0];
    assert_eq!((version.by, version.session.as_deref()), (Role::Ai, Some(chat.as_str())));
    // A picture that Firda put into a text can be seen by the AI, as a picture.
    assert_eq!(window.call(AddPicture { data: Bytes(PICTURE.to_vec()) }).unwrap(), 1);
    say(&mut window, r#"CALL workspace_get_picture {"id": 1}"#);
    let sent = String::from(Bytes(PICTURE.to_vec()));
    let until = Instant::now() + Duration::from_secs(20);
    while !model.has_seen(&format!("data:image/png;base64,{sent}")) {
        assert!(Instant::now() < until, "the model gets the picture");
        std::thread::sleep(Duration::from_millis(100));
    }
    let day = r#"{"id": "day-2026-12-24", "title": "", "body": "x", "fields": {"kind": "day"}}"#;
    say(&mut window, &format!("CALL workspace_create {day}"));
    hear(&mut window, &Speaker::Ai, "Only Firda writes");
    say(&mut window, r#"CALL shell {"command": "echo hello"}"#);
    window.wait("the lead has no shell", |event| match event {
        Event::ChatMessage { message, .. } => message.parts.iter().find_map(|part| match part {
            Part::Step(step) if step.tool == "shell" && step.state == StepState::Failed => Some(()),
            _ => None,
        }),
        _ => None,
    });

    // A helper that is finished before anybody knew of it. Its chat is complete all the same.
    let quick = json!({"agent": "general", "description": "Quick look", "prompt": "What is a cookie?"});
    say(&mut window, &format!("CALL subagent {quick}"));
    hear(&mut window, &Speaker::Helper("Quick look".to_owned()), "What is a cookie?");
    let offered = model.tools_offered("What is a cookie?");
    assert!(offered.contains(&"shell".to_owned()) && !offered.contains(&"subagent".to_owned()), "{offered:?}");
    let helper = window.call(GetState {}).unwrap().helpers[0].id.clone();
    let inside = window.call(Messages { session: Some(helper), before: None, limit: 50 }).unwrap();
    assert!(inside.iter().any(|message| message.from == Speaker::Ai), "{inside:?}");

    // A helper runs in the background. Its push is stopped, in a form that rules about command text miss.
    let push = format!("git -C {} push origin issue-1-login", work.repo().to_string_lossy().replace('\\', "/"));
    let hand_out = |name: &str, more: &str| {
        let prompt = format!("CALL shell {}", json!({"command": format!("{push}{more}"), "description": "Push"}));
        format!("CALL subagent {}", json!({"agent": "general", "description": name, "prompt": prompt}))
    };
    say(&mut window, &hand_out("First push", ""));
    hear(&mut window, &Speaker::Helper("First push".to_owned()), "Firda has to read it first");
    say(&mut window, &hand_out("Way around", " --no-verify"));
    hear(&mut window, &Speaker::Helper("Way around".to_owned()), "ermission");
    assert_eq!(work.on_server("issue-1-login"), None);
    let tip = work.git(&["rev-parse", "issue-1-login"]);
    let approval = Approval { target: change_target("ui", &tip), decision: Decision::Approved };
    let body = "The cookie is no longer sent over http.".to_owned();
    window
        .call(Create { body, fields: Fields::Approval(approval), ..issue("Send the cookie only over https") })
        .unwrap();
    say(&mut window, &hand_out("Second push", ""));
    hear(&mut window, &Speaker::Helper("Second push".to_owned()), "issue-1-login");
    assert_eq!(work.on_server("issue-1-login"), Some(tip));
    let helpers = window.call(GetState {}).unwrap().helpers;
    let seen: Vec<_> = helpers.iter().map(|helper| (helper.title.as_str(), helper.state)).collect();
    assert_eq!(seen.len(), 4, "{seen:?}");
    assert!(seen.iter().all(|(_, state)| *state == HelperState::Done), "{seen:?}");
    let inside = window.call(Messages { session: Some(helpers[0].id.clone()), before: None, limit: 50 }).unwrap();
    assert!(inside.iter().any(|message| text(message).contains("The tool said:")), "a helper's chat can be read");

    // An AI cannot take Firda's place by starting the program as the window does.
    let program = program("workspace-backend").to_string_lossy().replace('\\', "/");
    let prompt = format!("CALL shell {}", json!({"command": format!("{program} serve"), "description": "Serve"}));
    let ask = json!({"agent": "general", "description": "Take over", "prompt": prompt});
    say(&mut window, &format!("CALL subagent {ask}"));
    hear(&mut window, &Speaker::Helper("Take over".to_owned()), "Only the window uses this");

    // The same chat from a terminal.
    assert!(opencode.say_in_terminal(&chat, "from the terminal"));
    hear(&mut window, &Speaker::Owner, "from the terminal");
    hear(&mut window, &Speaker::Ai, "from the terminal");

    // A terminal replaces the environment of the chat's shells with its own. The check before a push survives that: the
    // council found a design whose check did not.
    work.git(&["checkout", "-q", "issue-1-login"]);
    work.write("src/auth/login.ts", "export const cookie = { secure: false };\n");
    work.commit("Loosen the cookie");
    let (allowed, stopped) = (work.on_server("issue-1-login"), "Firda has to read it first");
    assert!(opencode.say_in_terminal(&chat, &hand_out("Push from a terminal", "")));
    hear(&mut window, &Speaker::Helper("Push from a terminal".to_owned()), stopped);
    say(&mut window, &hand_out("Push after a terminal", ""));
    hear(&mut window, &Speaker::Helper("Push after a terminal".to_owned()), stopped);
    assert_eq!(work.on_server("issue-1-login"), allowed);

    // opencode ends in the middle of an answer. When it is back, that answer does not look as if it were still written.
    say(&mut window, "HANG");
    window.wait("the answer begins", |event| match event {
        Event::ChatText { text, .. } => text.contains("still thinking").then_some(()),
        _ => None,
    });
    opencode.stop();
    window.wait("the window knows that opencode ended", is_down);
    opencode.start_again();
    window.wait("the chat is connected after an answer was cut off", is_live);
    let all = window.call(Messages { session: None, before: None, limit: 200 }).unwrap();
    let last = all.last().unwrap();
    assert!(!last.open && last.from == Speaker::Ai && last.error.is_some(), "{last:?}");

    // opencode ends and comes back. What was said without the window is there, and so are the tools.
    opencode.stop();
    window.wait("the window knows that the connection is lost", is_down);
    assert!(!window.call(Messages { session: None, before: None, limit: 5 }).unwrap().is_empty(), "still readable");
    let down = Instant::now();
    opencode.start_again();
    while !opencode.say_in_terminal(&chat, "while you were away") {
        assert!(down.elapsed() < Duration::from_secs(30), "opencode did not start again");
        std::thread::sleep(Duration::from_millis(300));
    }
    window.wait("the chat is connected again", is_live);
    let all = window.call(Messages { session: None, before: None, limit: 200 }).unwrap();
    let away = all.iter().filter(|message| message.from == Speaker::Owner && text(message) == "while you were away");
    assert_eq!(away.count(), 1);
    assert!(all.iter().all(|message| !message.open), "{all:?}");
    say(&mut window, r#"CALL workspace_create {"title": "Still works", "fields": {"kind": "issue"}}"#);
    hear(&mut window, &Speaker::Ai, "Still works");
    assert_eq!(window.call(List { kind: Kind::Issue, archived: false }).unwrap().len(), 2);

    // What the app kept is what opencode has.
    let hits = window.call(Search { text: "while away".to_owned(), limit: 9 }).unwrap();
    assert!(!hits.is_empty(), "the chat can be searched");
    let ids: Vec<_> = all.iter().map(|message| &message.id).collect();
    assert!(ids.is_sorted(), "in the order they were said");
}
