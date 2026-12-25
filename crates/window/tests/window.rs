//! The real window with the real backend, used as Firda uses it: keys, clicks and text go in, and another door of the
//! same workspace says what was kept (R1 to R3, R7, R12).
//!
//! Needs the feature `driver` and a screen: `cargo test --workspace --features workspace-window/driver`.

#![allow(clippy::unwrap_used, clippy::panic, reason = "clippy only lets these pass inside a #[test] function")]
#![allow(clippy::disallowed_methods, reason = "the test starts the window itself")]

use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    time::{Duration, Instant},
};
use workspace_api::{
    documents::{Approval, Create, Decision, DocId, Document, Fields, Get, Kind, List, Page},
    pictures::{AddPicture, Bytes},
    repos::change_target,
};
use workspace_testing::{Door, Model, OpenCode, Work, issue, program, settings};

const PATIENCE: Duration = Duration::from_secs(30);

/// A running window. It obeys the driver of the toolkit.
struct Screen {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Screen {
    fn open(work: &Work, environment: &[(&str, String)]) -> Self {
        let mut command = Command::new(program("workspace"));
        command.arg(program("workspace-backend")).arg("--data").arg(work.data()).arg("serve");
        command.envs(environment.iter().map(|(name, value)| (name, value)));
        command.env("WORKSPACE_WINDOW_PREFERENCES", work.folder.path().join("window.json"));
        command.envs([("GPUI_KIT_DRIVER", "stdin"), ("GPUI_KIT_DRIVER_SIZE", "1500x940")]);
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let (input, output) = (child.stdin.take().unwrap(), BufReader::new(child.stdout.take().unwrap()));
        Self { child, input, output }
    }

    fn ask(&mut self, command: &str) -> Value {
        writeln!(self.input, "{command}").unwrap();
        let mut line = String::new();
        self.output.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap_or_else(|_| panic!("{command}: {line:?}"))
    }

    fn run(&mut self, commands: &[&str]) {
        for command in commands {
            let answer = self.ask(command);
            assert_eq!(answer["ok"], true, "{command}: {answer}");
        }
    }

    /// Waits until something fits the selector. A page loads after the key that opens it was handled.
    fn see(&mut self, selector: &str) -> Value {
        wait(selector, || {
            let found = self.ask(&format!("find {selector}"));
            found["elements"].as_array().and_then(|all| all.first()).cloned()
        })
    }

    fn click(&mut self, selector: &str) {
        self.see(selector);
        self.run(&[&format!("click {selector}")]);
    }

    /// Closes it as the button in its corner does.
    fn close(mut self) {
        let window = format!("(Get-Process -Id {}).CloseMainWindow()", self.child.id());
        powershell(&window);
        wait("the window closes", || self.child.try_wait().unwrap());
    }

    fn kill_backend(&self) {
        let children = format!(
            "Get-CimInstance Win32_Process -Filter 'ParentProcessId = {} AND Name = \"workspace-backend.exe\"'",
            self.child.id()
        );
        powershell(&format!("{children} | ForEach-Object {{ Stop-Process -Force -Id $_.ProcessId }}"));
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn powershell(script: &str) {
    let out = Command::new("powershell").args(["-NoProfile", "-Command", script]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

fn wait<T>(what: &str, mut look: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = look() {
            return found;
        }
        assert!(start.elapsed() < PATIENCE, "this did not happen: {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Another door of the same workspace: what it reads is what was kept.
fn reader(work: &Work) -> Door {
    Door::open(&work.data(), "mcp", &[])
}

fn get(door: &mut Door, id: &DocId) -> Option<Document> {
    let text = door.tool("get", &json!({ "id": id })).ok()?;
    Some(
        serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|it| serde_json::from_value(it["document"].clone()).ok())
            .unwrap_or_else(|| panic!("{text}")),
    )
}

fn wait_for_body(door: &mut Door, id: &DocId, body: &str) {
    let mut last = String::new();
    let start = Instant::now();
    while start.elapsed() < PATIENCE {
        last = get(door, id).map(|document| document.body).unwrap_or_default();
        if last == body {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(last, body, "{id}");
}

/// A workspace that knows its repositories, as after the first start.
fn prepare(work: &Work, more: impl IntoIterator<Item = Create>) {
    let mut door = Door::open(&work.data(), "serve", &[]);
    door.call(settings(&work.root())).unwrap();
    for create in more {
        door.call(create).unwrap();
    }
}

fn page(title: &str, body: &str) -> Create {
    Create { body: body.to_owned(), fields: Fields::Page(Page::default()), ..issue(title) }
}

#[test]
fn what_is_typed_is_kept() {
    let work = Work::new();
    prepare(&work, []);
    let mut screen = Screen::open(&work, &[]);
    screen.see("label:\"Needs you\"");
    let mut kept = reader(&work);

    screen.run(&["key ctrl-n", "type Login times out", "key enter"]);
    screen.click("label:Edit");
    screen.run(&["type \"It happens after an hour.\\nSee [[Login]].\""]);
    let first: DocId = "issue-1".parse().unwrap();
    wait_for_body(&mut kept, &first, "It happens after an hour.\nSee [[Login]].");
    assert_eq!(get(&mut kept, &first).unwrap().title, "Login times out");

    screen.run(&["key ctrl-shift-n", "type Login", "key enter"]);
    screen.see("label:\"New page below this one\"");
    screen.click("label:Edit");
    screen.run(&["type A cookie."]);
    wait_for_body(&mut kept, &"page-1".parse().unwrap(), "A cookie.");

    // The daily note opens as an editor. Closing the window at once leaves no time for the pause that saves.
    screen.run(&["key ctrl-t"]);
    screen.click("label:Text");
    screen.run(&["type Read the plan"]);
    screen.close();
    let days = Door::open(&work.data(), "serve", &[]).call(List { kind: Kind::Day, archived: false }).unwrap();
    assert_eq!(days.len(), 1);
    wait_for_body(&mut kept, &days[0].id, "Read the plan");
}

#[test]
fn a_backend_that_dies_loses_nothing() {
    let work = Work::new();
    prepare(&work, [page("Login", "")]);
    let mut screen = Screen::open(&work, &[]);
    screen.run(&["key ctrl-5"]);
    screen.click("label:Edit");
    screen.run(&["type \"before \""]);
    screen.kill_backend();
    screen.run(&["type and after"]);
    wait_for_body(&mut reader(&work), &"page-1".parse().unwrap(), "before and after");
}

#[test]
fn the_ai_may_change_a_page_while_firda_types_in_it() {
    let work = Work::new();
    prepare(&work, [page("Login", "A cookie.\n\nLast line")]);
    let id: DocId = "page-1".parse().unwrap();
    let mut screen = Screen::open(&work, &[]);
    screen.run(&["key ctrl-5"]);
    screen.click("label:Edit");
    screen.run(&["key ctrl-end", "type , mine"]);
    let mut ai = reader(&work);
    wait_for_body(&mut ai, &id, "A cookie.\n\nLast line, mine");
    let rev = get(&mut ai, &id).unwrap().rev;
    let body = "A cookie that lives for an hour.\n\nLast line, mine";
    ai.tool("update", &json!({"id": id, "base": rev, "body": body})).unwrap();
    // The new text has to be on the screen before the next letter, or this would only test the merge in the store.
    wait("the editor shows it", || {
        let editor = screen.see("label:Text");
        editor["value"].as_str().is_some_and(|text| text.contains("for an hour")).then_some(())
    });
    screen.run(&["type , still mine"]);
    wait_for_body(&mut ai, &id, &format!("{body}, still mine"));
}

#[test]
fn a_risky_change_is_read_and_approved() {
    let work = Work::new();
    prepare(&work, []);
    let mut screen = Screen::open(&work, &[]);
    screen.run(&["key ctrl-4"]);
    screen.click("label:\"Send the cookie only over https\"");
    screen.click("label:Approve…");
    screen.run(&["type Nobody can read it on the way."]);
    screen.click("role:button label:Approve");
    let mut kept = Door::open(&work.data(), "serve", &[]);
    let answer = wait("the approval is kept", || {
        kept.call(List { kind: Kind::Approval, archived: false }).unwrap().first().map(|answer| answer.id.clone())
    });
    let answer = kept.call(Get { id: answer }).unwrap().document;
    assert_eq!(answer.title, "Nobody can read it on the way.");
    let target = change_target("ui", &work.git(&["rev-parse", "issue-1-login"]));
    assert_eq!(answer.fields, Fields::Approval(Approval { target, decision: Decision::Approved }));
    // The note leads back to the change.
    screen.run(&["key ctrl-1", "key ctrl-k", "type Nobody can read"]);
    screen.click("label:\"Nobody can read it on the way.\"");
    screen.see("label:\"Ask for changes…\"");
}

#[test]
fn a_picture_is_shown_and_the_web_is_not_asked_for_one() {
    const PINK: image::Rgb<u8> = image::Rgb([255, 0, 200]);
    let mut picture = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(80, 60, PINK).write_to(&mut picture, image::ImageFormat::Png).unwrap();
    let web = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    web.set_nonblocking(true).unwrap();
    let address = web.local_addr().unwrap();
    let work = Work::new();
    prepare(&work, [page("Login", &format!("![Form](picture:1)\n\n![Spy](http://{address}/a.png?secret)"))]);
    let mut door = Door::open(&work.data(), "serve", &[]);
    assert_eq!(door.call(AddPicture { data: Bytes(picture.into_inner()) }).unwrap(), 1);

    let mut screen = Screen::open(&work, &[]);
    screen.run(&["key ctrl-5"]);
    screen.see("label:Edit");
    let file = work.folder.path().join("screen.png");
    let take = format!("screenshot \"{}\"", file.to_string_lossy().replace('\\', "/"));
    wait("the picture is drawn", || {
        screen.run(&["wait 200", &take]);
        let shown = image::open(&file).unwrap().to_rgb8();
        (shown.pixels().filter(|pixel| **pixel == PINK).count() >= 80 * 60).then_some(())
    });
    assert!(web.accept().is_err(), "nothing may be asked from the web");
}

#[test]
fn the_chat_is_beside_every_page() {
    let (work, model) = (Work::new(), Model::start());
    let Some(opencode) = OpenCode::start(&work, &model) else {
        eprintln!("not run: WORKSPACE_TEST_OPENCODE does not name the opencode program");
        return;
    };
    prepare(&work, []);
    let mut screen = Screen::open(&work, &opencode.environment());
    screen.click("label:\"Connect opencode…\"");
    screen.click("role:button label:\"Write files\"");
    screen.click("label:Message");
    screen.run(&[r#"type CALL workspace_create {"title": "From the chat", "fields": {"kind": "issue"}}"#, "key enter"]);
    screen.run(&["key ctrl-3"]);
    screen.see("role:button label:\"From the chat\"");

    // A note becomes a question that Firda can change and then sends (R4).
    screen.run(&["key ctrl-t"]);
    screen.click("label:Text");
    screen.run(&["type Login is slow"]);
    screen.click("label:\"Make issues from this\"");
    screen.run(&["type Only the first.", "key enter"]);
    wait("the AI is asked", || {
        model.has_seen("and make issues for what has to be done. Only the first.").then_some(())
    });
    screen.run(&["key ctrl-3"]);

    // An issue is given to the AI, and a page about it only asks (R9).
    screen.click("role:button label:\"From the chat\"");
    screen.click("role:button label:\"Give to the AI\"");
    screen.run(&["type Keep it small.", "key enter"]);
    wait("the AI gets the issue", || model.has_seen("Work on [[issue-1]]. Keep it small.").then_some(()));
    screen.run(&["key ctrl-3"]);

    // The main AI hands work to a helper. Its chat can be opened, and the way back leads to the main one.
    let task = json!({"agent": "general", "description": "Read the login code", "prompt": "Say **what** it does"});
    screen.click("label:Message");
    screen.run(&[&format!("type CALL subagent {task}"), "key enter"]);
    screen.click("role:button label:\"1 finished helper\"");
    screen.click("role:button label:\"Read the login code\"");
    screen.see("role:button label:\"Back to the chat\"");
    if let Some(folder) = std::env::var_os("WORKSPACE_TEST_PICTURES") {
        let picture = |name: &str| {
            let file = Path::new(&folder).join(name).to_string_lossy().replace('\\', "/");
            format!("screenshot \"{file}\"")
        };
        screen.run(&["wait 1000", &picture("helper.png")]);
    }

    // What was written and not sent is there again when the window comes back (C4).
    screen.click("role:button label:\"Back to the chat\"");
    screen.click("label:Message");
    screen.run(&["type not sent yet"]);
    screen.close();
    let mut screen = Screen::open(&work, &opencode.environment());
    let field = screen.see("label:Message");
    assert_eq!(field["value"], "not sent yet", "{field}");
}
