//! The window's door: requests in, answers and events out, one JSON message per line (D1).
//!
//! | Thread | Job |
//! |---|---|
//! | main | reads requests and hands them out. Its end is the end of the program. Says itself that it is alive |
//! | workers | answer, so that a slow git does not hold up a quick save |
//! | writer | the only one that writes, so that lines never mix |
//! | watcher | notices what other programs wrote, new commits, and that a backup is due |
//! | chat | follows opencode, see [`crate::opencode`] |
//!
//! Proof: `tests/doors.rs`.

use crate::{
    app::App,
    features::{self, documents::today, repos},
    opencode,
    registry::Registry,
};
use serde_json::{Value, json};
use std::{
    io::{BufRead, Write},
    path::Path,
    process::ExitCode,
    sync::{
        Arc, Mutex, PoisonError,
        mpsc::{Receiver, Sender, channel},
    },
    time::{Duration, Instant},
};
use workspace_api::{
    Call, Caller, Refusal,
    wire::{EVENT, Event, Hello, Outcome, Request, Response, RpcError, Version, code},
};

const WORKERS: usize = 4;
/// Fast enough to feel immediate. One look costs a few microseconds.
const LOOK_FOR_WRITES: Duration = Duration::from_millis(200);
/// One short git command per repository.
const LOOK_FOR_COMMITS: Duration = Duration::from_secs(20);
const LOOK_FOR_BACKUP: Duration = Duration::from_secs(600);

pub fn run(app: &Arc<App>) -> Result<ExitCode, String> {
    let (lines, to_write) = channel::<String>();
    std::thread::spawn(move || write_lines(&to_write));
    if let Some(events) = app.take_events() {
        let lines = lines.clone();
        std::thread::spawn(move || pass_on(&events, &lines));
    }
    let (requests, waiting) = channel::<Request>();
    let waiting = Arc::new(Mutex::new(waiting));
    let registry = Arc::new(features::all());
    for _ in 0..WORKERS {
        let (app, registry, waiting, lines) = (app.clone(), registry.clone(), waiting.clone(), lines.clone());
        std::thread::spawn(move || work(&app, &registry, &waiting, &lines));
    }
    let watching = app.clone();
    std::thread::spawn(move || watch(&watching));
    opencode::start(app.clone());

    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|error| format!("The connection to the window broke: {error}"))?;
        match serde_json::from_str::<Request>(&line) {
            // Not by a worker: all of them may be waiting for git, and the window would take that for the end.
            Ok(request) if request.method == Hello::NAME => answer(app, &registry, request, &lines),
            Ok(request) => {
                let _ = requests.send(request);
            }
            Err(error) => {
                let error = RpcError { code: code::PARSE, message: error.to_string(), data: None };
                send(&lines, &Response { jsonrpc: Version::V2, id: Value::Null, outcome: Outcome::Error(error) });
            }
        }
    }
    // The window is gone, and it waited for its answers. Every save is on the disk, so this may fail.
    let _ = app.store.gather();
    Ok(ExitCode::SUCCESS)
}

fn write_lines(lines: &Receiver<String>) {
    let mut out = std::io::stdout().lock();
    for line in lines {
        if writeln!(out, "{line}").and_then(|()| out.flush()).is_err() {
            return;
        }
    }
}

fn send(lines: &Sender<String>, message: &impl serde::Serialize) {
    if let Ok(line) = serde_json::to_string(message) {
        let _ = lines.send(line);
    }
}

fn pass_on(events: &Receiver<Event>, lines: &Sender<String>) {
    for event in events {
        send(lines, &json!({ "jsonrpc": "2.0", "method": EVENT, "params": event }));
    }
}

fn work(app: &App, registry: &Registry, waiting: &Mutex<Receiver<Request>>, lines: &Sender<String>) {
    loop {
        let next = waiting.lock().unwrap_or_else(PoisonError::into_inner).recv();
        let Ok(request) = next else { return };
        answer(app, registry, request, lines);
    }
}

fn answer(app: &App, registry: &Registry, request: Request, lines: &Sender<String>) {
    let Some(id) = request.id else { return };
    let caller = Caller { request: id.as_str().map(str::to_owned), ..Caller::owner() };
    let outcome = match registry.run(app, &caller, &request.method, request.params) {
        Some(Ok(value)) => Outcome::Result(value),
        Some(Err(refusal)) => Outcome::Error(refused(refusal)),
        None => {
            let message = format!("There is no request {}", request.method);
            Outcome::Error(RpcError { code: code::NO_METHOD, message, data: None })
        }
    };
    send(lines, &Response { jsonrpc: Version::V2, id, outcome });
}

fn refused(refusal: Refusal) -> RpcError {
    RpcError { code: code::REFUSED, message: refusal.text.clone(), data: Some(refusal) }
}

fn watch(app: &App) {
    let mut last = app.store.last_write().unwrap_or(0);
    let (mut commits, mut backup) = (Instant::now(), None::<Instant>);
    let mut fingerprint = None;
    loop {
        std::thread::sleep(LOOK_FOR_WRITES);
        // An error here is a busy disk or a file that is being replaced. The next look finds what this one missed.
        if let Ok((now, documents)) = app.store.written_since(last)
            && now != last
        {
            last = now;
            app.emit(Event::Documents(documents));
        }
        if commits.elapsed() >= LOOK_FOR_COMMITS {
            commits = Instant::now();
            if let Ok(now) = repos::fingerprint(app) {
                if fingerprint.as_ref().is_some_and(|before| *before != now) {
                    app.emit(Event::Repos);
                }
                fingerprint = Some(now);
            }
        }
        if backup.is_none_or(|last| last.elapsed() >= LOOK_FOR_BACKUP) {
            backup = Some(Instant::now());
            if let Err(refusal) = back_up(app) {
                eprintln!("The backup failed: {refusal}");
            }
        }
    }
}

/// One copy a day beside the data, and one in the folder from the settings. With the data inside WSL, that second one
/// is on the Windows disk and survives the loss of the distribution.
fn back_up(app: &App) -> Result<(), Refusal> {
    let day = today()?;
    app.store.back_up(&app.folder().join("backups"), day.short())?;
    if let Some(folder) = app.store.settings()?.and_then(|settings| settings.backup_folder) {
        app.store.back_up(Path::new(&folder), day.short())?;
    }
    Ok(())
}
