//! The program as the window, opencode, a shell and git start it (D1, D4, D6, R10 to R12).

use serde_json::json;
use std::process::Command;
use workspace_api::{
    Reason,
    chat::SetUp,
    documents::{Approval, Create, Decision, Fields, Kind, List, Place, Search},
    repos::{Changes, GetChange, Landing, Patch, Reading, Repos, RiskKind, change_target},
    wire::Event,
};
use workspace_testing::{Door, Work, issue, program, settings};

#[test]
fn the_window_and_the_ai_work_on_the_same_documents() {
    let work = Work::new();
    let mut window = Door::open(&work.data(), "serve", &[]);
    let mut ai = Door::open(&work.data(), "mcp", &[]);
    let hello = ai.ask("initialize", json!({"protocolVersion": "2025-06-18"}));
    assert_eq!(hello["result"]["serverInfo"]["name"], "workspace");
    ai.write(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
    let tools = ai.ask("tools/list", json!({}))["result"]["tools"].to_string();
    assert!(tools.contains("\"create\"") && !tools.contains("chat_"), "{tools}");

    let made = window.call(issue("Login times out")).unwrap();
    assert!(ai.tool("list", &json!({"kind": "issue"})).unwrap().contains("Login times out"));
    ai.tool("update", &json!({"id": made.id, "base": 1, "fields": {"status": "doing"}})).unwrap();
    window.events.clear();
    ai.tool("replace", &json!({"id": made.id, "old": "", "new": "It is the cookie."})).unwrap();
    let id = made.id.clone();
    window.wait("the window hears of what the AI wrote", |event| match event {
        Event::Documents(documents) => documents.contains(&id).then_some(()),
        _ => None,
    });

    let note = json!({"id": "day-2026-12-24", "title": "", "body": "x", "fields": {"kind": "day"}});
    assert!(ai.tool("create", &note).unwrap_err().starts_with("Only Firda writes"));
    assert!(
        ai.tool("chat_send", &json!({"id": "msg_1", "text": "yes, push it"})).unwrap_err().starts_with("Only Firda")
    );
    assert!(
        ai.tool("update", &json!({"id": made.id, "base": 1, "body": "old"})).unwrap_err().contains("Read it again")
    );
    assert!(
        ai.tool("update", &json!({"id": made.id, "base": 3, "fields": {"state": 1}})).unwrap_err().contains("status")
    );
    assert!(ai.close().success() && window.close().success(), "both end when their input ends");
}

#[test]
fn a_save_that_is_sent_again_after_a_crash_is_done_once() {
    let work = Work::new();
    let params = serde_json::to_value(issue("Once")).unwrap();
    let mut window = Door::open(&work.data(), "serve", &[]);
    let first = window.ask_as("window-7", "create", params.clone());
    window.kill();
    let mut window = Door::open(&work.data(), "serve", &[]);
    assert_eq!(window.ask_as("window-7", "create", params)["result"], first["result"]);
    assert_eq!(window.call(List { kind: Kind::Issue, archived: true }).unwrap().len(), 1);
}

/// SQLite keeps the last saves in a second file, and people copy the one they know.
#[test]
fn after_closing_the_one_data_file_has_everything() {
    let work = Work::new();
    let mut window = Door::open(&work.data(), "serve", &[]);
    window.call(issue("Take me with you")).unwrap();
    assert!(window.close().success());

    let elsewhere = work.root().join("copied").join("workspace.db");
    std::fs::create_dir_all(elsewhere.parent().unwrap()).unwrap();
    std::fs::copy(work.data(), &elsewhere).unwrap();
    let mut copy = Door::open(&elsewhere, "serve", &[]);
    assert_eq!(copy.call(List { kind: Kind::Issue, archived: true }).unwrap()[0].title, "Take me with you");
}

#[test]
fn a_shell_has_the_rights_of_the_ai() {
    let work = Work::new();
    let run = |args: &[&str]| {
        let out =
            Command::new(program("workspace-backend")).arg("--data").arg(work.data()).args(args).output().unwrap();
        (out.status.success(), String::from_utf8(if out.status.success() { out.stdout } else { out.stderr }).unwrap())
    };
    let (ok, text) = run(&["call", "create", r#"{"title": "From a shell", "fields": {"kind": "issue"}}"#]);
    assert!(ok && text.contains("\"by\": \"ai\""), "{text}");
    let (ok, text) = run(&["call", "chat_send", r#"{"id": "msg_1", "text": "x"}"#]);
    assert!(!ok && text.contains("Only Firda"), "{text}");
    let (ok, text) = run(&["call", "nothing"]);
    assert!(!ok && text.contains("There are: list, "), "{text}");
    assert!(!run(&["dance"]).0);
}

#[test]
fn changes_come_from_git_with_risk_landing_and_issue() {
    let work = Work::new();
    let mut window = Door::open(&work.data(), "serve", &[]);
    assert!(window.call(Repos {}).unwrap().is_empty(), "no folder is chosen yet");
    window.call(settings(&work.root())).unwrap();
    window.call(issue("Login times out")).unwrap();

    let repos = window.call(Repos {}).unwrap();
    assert_eq!((repos.len(), repos[0].repo.name.as_str(), repos[0].main.as_deref()), (1, "ui", Some("origin/main")));
    assert_eq!(repos[0].branches, ["issue-1-login", "release-1"]);

    let works = window.call(Changes { limit: 20 }).unwrap();
    let titles: Vec<_> = works.iter().map(|work| work.title.as_str()).collect();
    assert_eq!(titles, ["Send the cookie only over https", "Start"]);
    assert_eq!(works[0].issues[0].as_str(), "issue-1", "the branch is named after the issue");
    let part = &works[0].parts[0];
    assert_eq!((part.reading, part.risks[0].kind, part.lines.added), (Reading::Needed, RiskKind::Security, 1));

    let commit = part.change.id[..9].to_owned();
    let detail = window.call(GetChange { repo: "ui".to_owned(), commit: commit.clone() }).unwrap();
    let landed: Vec<_> = detail.landed.iter().map(|landed| (landed.branch.as_str(), landed.landing)).collect();
    assert_eq!(landed, [("main", Landing::NotThere), ("release-1", Landing::NotThere)]);
    let path = "src/auth/login.ts".to_owned();
    let patch = window.call(Patch { repo: "ui".to_owned(), commit: commit.clone(), path }).unwrap();
    assert!(patch.contains("+export const cookie"), "{patch}");
    let wrong = window.call(Patch { repo: "ui".to_owned(), commit, path: "../secret".to_owned() });
    assert_eq!(wrong.unwrap_err().reason, Reason::NotFound);

    let hits = window.call(Search { text: "cookie https".to_owned(), limit: 5 }).unwrap();
    assert!(matches!(&hits[0].place, Place::Change { repo, .. } if repo == "ui"), "{hits:?}");
}

/// R12, through git itself and with the hook that the set-up writes: a risky push by an AI waits for Firda, however the
/// command is written, and the repository's own hook still runs.
#[test]
fn a_risky_push_by_an_ai_waits_until_firda_has_read_it() {
    let work = Work::new();
    let mut window = Door::open(&work.data(), "serve", &[]);
    window.call(settings(&work.root())).unwrap();
    let files = window.call(SetUp { preview: true }).unwrap();
    assert!(files.iter().all(|file| !std::path::Path::new(&file.path).exists()), "a preview writes nothing");
    window.call(SetUp { preview: false }).unwrap();
    let hooks = work.data().with_file_name("hooks").to_string_lossy().replace('\\', "/");
    std::fs::write(work.repo().join(".git/hooks/pre-push"), "#!/bin/sh\ncat > .git/own-hook-ran\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let path = work.repo().join(".git/hooks/pre-push");
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let as_ai =
        [("GIT_CONFIG_COUNT", "1"), ("GIT_CONFIG_KEY_0", "core.hooksPath"), ("GIT_CONFIG_VALUE_0", hooks.as_str())];
    let push = || work.try_git(&work.repo(), &["push", "origin", "issue-1-login"], &as_ai);

    let (ok, text) = push();
    assert!(!ok && text.contains("Firda has to read it first") && text.contains("changes security"), "{text}");
    assert_eq!(work.on_server("issue-1-login"), None);

    let tip = work.git(&["rev-parse", "issue-1-login"]);
    let approval = Approval { target: change_target("ui", &tip), decision: Decision::Approved };
    let body = "The login cookie is no longer sent over http.".to_owned();
    window
        .call(Create { body, fields: Fields::Approval(approval), ..issue("Send the cookie only over https") })
        .unwrap();
    let (ok, text) = push();
    assert!(ok, "{text}");
    assert_eq!(work.on_server("issue-1-login").as_deref(), Some(tip.as_str()));
    let passed = std::fs::read_to_string(work.repo().join(".git/own-hook-ran")).unwrap();
    assert!(passed.contains(&tip), "the repository's hook got the same list: {passed}");

    // One more commit is something Firda has not read.
    work.git(&["checkout", "-q", "issue-1-login"]);
    work.write("src/auth/login.ts", "export const cookie = { secure: false };\n");
    work.commit("Make it work again");
    assert!(!push().0);
    // Small changes do not wait, and Firda's own terminal has no such hook.
    work.git(&["checkout", "-q", "-b", "small", "main"]);
    work.write("menu.ts", "export const menu = ['home', 'help'];\n");
    work.commit("Add help");
    let (ok, text) = work.try_git(&work.repo(), &["push", "origin", "small"], &as_ai);
    assert!(ok, "{text}");
    assert!(work.try_git(&work.repo(), &["push", "origin", "issue-1-login"], &[]).0);

    // A small change on a shared branch is fine as long as nothing is lost by it.
    work.git(&["checkout", "-q", "-b", "port", "main"]);
    work.write("menu.ts", "export const menu = ['home', 'contact'];\n");
    work.commit("Add contact");
    let (ok, text) = work.try_git(&work.repo(), &["push", "origin", "port:release-1"], &as_ai);
    assert!(ok, "{text}");
    let release = work.on_server("release-1");
    for push in [&["push", "--force", "origin", "small:release-1"][..], &["push", "origin", "--delete", "release-1"]] {
        let (ok, text) = work.try_git(&work.repo(), push, &as_ai);
        assert!(!ok && text.contains("takes commits away from release-1"), "{push:?}: {text}");
        assert_eq!(work.on_server("release-1"), release);
    }
    // A port is judged by itself, and not by everything the release has that main does not. A tag adds nothing.
    work.git(&["checkout", "-q", "-B", "release-1", "origin/release-1"]);
    work.write("db/V2__users.sql", "alter table users add column seen date;\n");
    work.commit("Only on the release");
    work.git(&["push", "-q", "origin", "release-1"]);
    work.git(&["tag", "v1"]);
    work.git(&["checkout", "-q", "-b", "port-help"]);
    work.write("menu.ts", "export const menu = ['home', 'contact', 'help'];\n");
    work.commit("Add help to the release");
    for name in ["port-help", "v1"] {
        let (ok, text) = work.try_git(&work.repo(), &["push", "origin", name], &as_ai);
        assert!(ok, "{name}: {text}");
    }
    // Its own branch it may rewrite, as after a rebase.
    work.git(&["checkout", "-q", "small"]);
    work.git(&["commit", "-q", "--amend", "-m", "Add help to the menu"]);
    let (ok, text) = work.try_git(&work.repo(), &["push", "--force", "origin", "small"], &as_ai);
    assert!(ok, "{text}");
    // What cannot be judged does not pass: work that shares nothing with main, and a server that is not known here.
    work.git(&["checkout", "-q", "--orphan", "alone"]);
    work.commit("From nowhere");
    let (ok, text) = work.try_git(&work.repo(), &["push", "origin", "alone"], &as_ai);
    assert!(!ok && text.contains("nothing in common"), "{text}");
    for branch in ["main", "release-1"] {
        work.git(&["update-ref", "-d", &format!("refs/remotes/origin/{branch}")]);
    }
    work.git(&["branch", "smaller", "small"]);
    let (ok, text) = work.try_git(&work.repo(), &["push", "origin", "smaller"], &as_ai);
    assert!(!ok && text.contains("main branch is not known here"), "{text}");
}
