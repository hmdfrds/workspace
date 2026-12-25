//! What the store promises, each on a real file (D2 to D5).

#![allow(clippy::unwrap_used, clippy::panic, reason = "clippy only lets these pass inside a #[test] function")]

use serde_json::{Map, Value, json};
use std::sync::Arc;
use workspace_api::{
    Access, Caller, Reason, Refusal, Role,
    documents::{Approval, Create, Decision, DocId, Fields, Issue, Kind, Merge, Page, Patch, Place, Plan, Status, Tag},
    pictures::LARGEST,
};
use workspace_store::{Backup, Error, Store};

struct Test {
    folder: tempfile::TempDir,
    store: Store,
}

fn test() -> Test {
    let folder = tempfile::tempdir().unwrap();
    Test { store: Store::open(&folder.path().join("workspace.db")).unwrap(), folder }
}

fn new(title: &str, body: &str, fields: Fields) -> Create {
    Create { title: title.to_owned(), body: body.to_owned(), fields, tags: Vec::new(), id: None }
}

fn page(title: &str, body: &str) -> Create {
    new(title, body, Fields::Page(Page::default()))
}

fn issue(title: &str) -> Create {
    new(title, "", Fields::Issue(Issue::default()))
}

fn body(text: &str) -> Patch {
    Patch { body: Some(text.to_owned()), ..Patch::default() }
}

fn owner() -> Caller {
    Caller::owner()
}

fn ai() -> Caller {
    Caller::ai(Some("ses_helper".to_owned()))
}

fn reason<T: std::fmt::Debug>(result: Result<T, Error>) -> Reason {
    match result {
        Err(Error::Refused(Refusal { reason, .. })) => reason,
        other => panic!("not refused: {other:?}"),
    }
}

fn id(text: &str) -> DocId {
    text.parse().unwrap()
}

#[test]
fn documents_get_a_number_of_their_kind_and_keep_every_version() {
    let Test { store, .. } = test();
    let first = store.create(&owner(), issue("  Login \n times out ")).unwrap();
    assert_eq!((first.id.as_str(), first.rev, first.title.as_str()), ("issue-1", 1, "Login times out"));
    assert_eq!(store.create(&owner(), page("Deploying", "")).unwrap().id, id("page-1"));
    assert_eq!(store.create(&ai(), issue("Second")).unwrap().id, id("issue-2"));

    let fields: Map<String, Value> = json!({"status": "doing"}).as_object().unwrap().clone();
    let saved = store.update(&ai(), &first.id, 1, Patch { fields, ..Patch::default() }).unwrap();
    assert_eq!(saved.document.fields, Fields::Issue(Issue { status: Status::Doing, ..Issue::default() }));

    let history = store.history(&first.id).unwrap();
    let seen: Vec<_> = history.iter().map(|v| (v.rev, v.by, v.session.as_deref(), v.what.as_str())).collect();
    assert_eq!(seen, [(2, Role::Ai, Some("ses_helper"), "updated"), (1, Role::Owner, None, "created")]);

    let back = store.restore(&owner(), &first.id, 1).unwrap();
    assert_eq!((back.rev, &back.fields), (3, &first.fields));
    assert_eq!(store.version(&first.id, 2).unwrap().fields, saved.document.fields, "undo loses nothing");
}

#[test]
fn saving_the_same_again_is_not_a_change() {
    let Test { store, .. } = test();
    let page = store.create(&owner(), page("Deploying", "one")).unwrap();
    assert_eq!(store.update(&owner(), &page.id, 1, body("one")).unwrap().document.rev, 1);
    assert_eq!(store.history(&page.id).unwrap().len(), 1);
}

#[test]
fn what_belongs_to_firda_is_refused_to_the_ai_on_every_way() {
    let Test { store, folder } = test();
    let day = Create { id: Some(id("day-2026-12-24")), ..new("", "call the bank", Fields::Day) };
    assert_eq!(reason(store.create(&ai(), day.clone())), Reason::NotAllowed);
    let day = store.create(&owner(), day).unwrap();
    assert_eq!(reason(store.update(&ai(), &day.id, 1, body("x"))), Reason::NotAllowed);
    assert_eq!(reason(store.replace(&ai(), &day.id, "", "x")), Reason::NotAllowed);
    store.update(&owner(), &day.id, 1, body("call the bank, done")).unwrap();
    assert_eq!(reason(store.restore(&ai(), &day.id, 1)), Reason::NotAllowed);
    let approval = Fields::Approval(Approval { target: "plan-1@1".to_owned(), decision: Decision::Approved });
    assert_eq!(reason(store.create(&ai(), new("Yes", "", approval))), Reason::NotAllowed);
    assert_eq!(reason(store.change_settings(&ai(), |s| s.root = "/".to_owned())), Reason::NotAllowed);
    assert_eq!(store.get(&day.id).unwrap().body, "call the bank, done");

    // Every program that writes to the file meets the same rule, not only this one.
    let raw = rusqlite::Connection::open(folder.path().join("workspace.db")).unwrap();
    for kind in Kind::ALL {
        let written = raw.execute(
            "INSERT INTO revision (document, rev, kind, time, role, what, archived, tags, fields, title, body)
             VALUES (?1, 1, ?2, 0, 'ai', 'x', 0, '[]', '{}', '', '')",
            [format!("{}-99", kind.name()), kind.name().to_owned()],
        );
        assert_eq!(written.is_ok(), kind.writers() == Access::Everyone, "{kind:?}: the file and the code disagree");
    }
    let disguised = raw.execute(
        "INSERT INTO revision (document, rev, kind, time, role, what, archived, tags, fields, title, body)
         VALUES (?1, 3, 'page', 0, 'ai', 'x', 0, '[]', '{}', '', 'written as a page')",
        [day.id.as_str()],
    );
    assert!(disguised.is_err(), "the next version of a note cannot be called a page");
    assert!(
        raw.execute("DELETE FROM revision", []).is_err() && raw.execute("UPDATE revision SET title = ''", []).is_err()
    );
}

/// REPLACE removes the old row without asking a delete trigger (sqlite.org/lang_conflict.html). Found by the council.
#[test]
fn a_version_cannot_be_replaced() {
    let Test { folder, store } = test();
    let mut firda = owner();
    firda.request = Some("window-1".to_owned());
    store.create(&firda, page("Mine", "as Firda wrote it")).unwrap();
    let raw = rusqlite::Connection::open(folder.path().join("workspace.db")).unwrap();
    for (seq, document, rev, request) in
        [("1", "page-9", "1", "x"), ("9", "page-1", "1", "x"), ("9", "page-9", "1", "window-1")]
    {
        let written = raw.execute(
            "INSERT OR REPLACE INTO revision
             (seq, document, rev, kind, time, role, request, what, archived, tags, fields, title, body)
             VALUES (?1, ?2, ?3, 'page', 0, 'ai', ?4, 'x', 0, '[]', '{}', '', 'rewritten')",
            [seq, document, rev, request],
        );
        assert!(written.is_err(), "seq {seq}, {document}@{rev}, request {request}");
    }
    assert_eq!(store.get(&id("page-1")).unwrap().body, "as Firda wrote it");
}

#[test]
fn firdas_text_is_merged_and_the_ai_has_to_read_again() {
    let Test { store, .. } = test();
    let text = "one\ntwo\nthree\nfour\nfive\nsix\n";
    let page = store.create(&owner(), page("Steps", text)).unwrap();
    store.update(&ai(), &page.id, 1, body(&text.replace("six", "six, by the AI"))).unwrap();
    assert_eq!(reason(store.update(&ai(), &page.id, 1, body("old"))), Reason::Stale);

    let saved = store.update(&owner(), &page.id, 1, body(&text.replace("one", "one, by Firda"))).unwrap();
    assert_eq!(saved.merge, Merge::Both);
    assert_eq!(saved.document.body, "one, by Firda\ntwo\nthree\nfour\nfive\nsix, by the AI\n");

    let saved = store.update(&owner(), &page.id, 1, body(&text.replace("six", "six, by Firda"))).unwrap();
    assert_eq!(saved.merge, Merge::Overlap);
    assert!(saved.document.body.ends_with("five\nsix, by Firda\n"), "{}", saved.document.body);
    assert!(store.version(&page.id, 2).unwrap().body.contains("six, by the AI"), "the other text is in the history");
}

#[test]
fn a_passage_is_replaced_only_when_it_is_clear_which_one() {
    let Test { store, .. } = test();
    let page = store.create(&owner(), page("Steps", "build\ntest\nbuild again")).unwrap();
    assert_eq!(reason(store.replace(&ai(), &page.id, "deploy", "x")), Reason::Stale);
    assert_eq!(reason(store.replace(&ai(), &page.id, "build", "x")), Reason::Invalid);
    store.replace(&ai(), &page.id, "test", "check").unwrap();
    let saved = store.replace(&ai(), &page.id, "", "The end.").unwrap();
    assert_eq!(saved.document.body, "build\ncheck\nbuild again\n\nThe end.");
}

#[test]
fn a_request_that_is_sent_again_is_done_once() {
    let Test { store, .. } = test();
    let caller = Caller { request: Some("window-1".to_owned()), ..owner() };
    let first = store.create(&caller, issue("Once")).unwrap();
    assert_eq!(store.create(&caller, issue("Once")).unwrap(), first);
    assert_eq!(store.list(Kind::Issue, true).unwrap().len(), 1);
}

#[test]
fn links_work_in_both_directions_and_survive_a_new_title() {
    let Test { store, .. } = test();
    let deploy = store.create(&owner(), page("Deploying", "")).unwrap();
    let release =
        store.create(&owner(), page("Release", "First [[deploying]], then [[Announce]]. [[ui:src/a.ts]]")).unwrap();
    assert!(release.body.starts_with("First [[page-1]], then [[Announce]]"), "{}", release.body);
    store.update(&owner(), &deploy.id, 1, Patch { title: Some("Shipping".to_owned()), ..Patch::default() }).unwrap();
    let opened = store.open_document(&release.id).unwrap();
    assert_eq!(opened.links.iter().map(|d| d.title.as_str()).collect::<Vec<_>>(), ["Shipping"]);
    let opened = store.open_document(&deploy.id).unwrap();
    assert_eq!(opened.backlinks.iter().map(|d| d.title.as_str()).collect::<Vec<_>>(), ["Release"]);
}

#[test]
fn pages_form_a_tree_without_a_loop() {
    let Test { store, .. } = test();
    let under = |parent: &str| json!({"parent": parent}).as_object().unwrap().clone();
    store.create(&owner(), page("Top", "")).unwrap();
    store.create(&owner(), new("Below", "", Fields::Page(Page { parent: Some(id("page-1")) }))).unwrap();
    for wrong in ["page-2", "page-1", "page-9", "issue-1"] {
        let patch = Patch { fields: under(wrong), ..Patch::default() };
        assert!(store.update(&owner(), &id("page-1"), 1, patch).is_err(), "{wrong}");
    }
}

#[test]
fn tags_are_central() {
    let Test { store, .. } = test();
    let tagged = |name: &str| Create { tags: vec![name.to_owned()], ..issue("Login") };
    assert_eq!(reason(store.create(&ai(), tagged("security"))), Reason::NotFound);
    let tag = store.create(&owner(), new("Security", "", Fields::Tag(Tag::default()))).unwrap();
    assert_eq!(reason(store.create(&ai(), new("security ", "", Fields::Tag(Tag::default())))), Reason::Invalid);
    let login = store.create(&ai(), tagged("security")).unwrap();
    assert_eq!(login.tags, std::slice::from_ref(&tag.id));
    store.update(&owner(), &tag.id, 1, Patch { title: Some("Safety".to_owned()), ..Patch::default() }).unwrap();
    assert_eq!(store.get(&login.id).unwrap().rev, 1, "a new name touches only the tag");
    assert_eq!(store.open_document(&tag.id).unwrap().backlinks[0].id, login.id, "a tag knows where it is used");
}

#[test]
fn an_approval_counts_for_one_version() {
    let Test { store, .. } = test();
    store.create(&owner(), issue("Login")).unwrap();
    let plan = Fields::Plan(Plan { issue: Some(id("issue-1")) });
    store.create(&ai(), new("Shorter cookies", "1. …", plan)).unwrap();
    let yes = Fields::Approval(Approval { target: "plan-1@1".to_owned(), decision: Decision::Approved });
    store.create(&owner(), new("Shorter cookies", "It logs people out sooner.", yes)).unwrap();
    assert_eq!(store.approval_of("plan-1@1").unwrap().unwrap().1.decision, Decision::Approved);
    store.replace(&ai(), &id("plan-1"), "", "2. …").unwrap();
    assert_eq!(store.approval_of("plan-1@2").unwrap(), None);
}

#[test]
fn search_finds_words_in_any_order_and_the_start_of_the_last_one() {
    let Test { store, .. } = test();
    store.create(&owner(), page("Login cookie", "Sent only over https.")).unwrap();
    store.create(&owner(), page("Release notes", "The login page has a new cookie banner, café-style.")).unwrap();
    let titles = |text: &str| store.search(text, 10).unwrap().into_iter().map(|hit| hit.title).collect::<Vec<_>>();
    assert_eq!(titles("cookie login"), ["Login cookie", "Release notes"], "the title counts more");
    assert_eq!(titles("cafe-st"), ["Release notes"]);
    assert_eq!(titles("\"; DROP TABLE"), Vec::<String>::new());
    assert_eq!(titles("  "), Vec::<String>::new());
    let hit = &store.search("https", 1).unwrap()[0];
    assert_eq!((&hit.place, hit.passage.as_str()), (&Place::Document(id("page-1")), "Sent only over \u{2}https\u{3}."));

    store.update(&owner(), &id("page-1"), 1, body("Nothing here.")).unwrap();
    assert_eq!(titles("https"), Vec::<String>::new(), "old text is not found");
    store.update(&owner(), &id("page-1"), 2, Patch { archived: Some(true), ..Patch::default() }).unwrap();
    assert_eq!(titles("cookie login"), ["Release notes"]);
}

/// Several programs write at once: the window's backend and a tool server for every folder an AI works in.
#[test]
fn four_writers_lose_nothing_and_a_reader_sees_everything_in_order() {
    let Test { folder, store } = test();
    let store = Arc::new(store);
    let path = folder.path().join("workspace.db");
    let page = store.create(&owner(), page("Shared", "start")).unwrap();
    let writers: Vec<_> = (0..4)
        .map(|writer| {
            let (path, id) = (path.clone(), page.id.clone());
            std::thread::spawn(move || {
                let store = Store::open(&path).unwrap();
                for line in 0..25 {
                    store.replace(&ai(), &id, "", &format!("writer {writer} line {line}.")).unwrap();
                }
            })
        })
        .collect();
    for writer in writers {
        writer.join().unwrap();
    }
    let document = store.get(&page.id).unwrap();
    assert_eq!(document.rev, 101);
    for (writer, line) in (0..4).flat_map(|w| (0..25).map(move |l| (w, l))) {
        assert_eq!(document.body.matches(&format!("writer {writer} line {line}.")).count(), 1);
    }
    let (last, written) = store.written_since(1).unwrap();
    assert_eq!((last, written), (101, vec![page.id]));
    assert_eq!(store.written_since(last).unwrap(), (last, Vec::new()));
}

/// The breaking test of the design: an AI's tool server is still running while an update changes the file.
#[test]
fn an_older_program_stops_at_a_newer_file() {
    let Test { folder, store } = test();
    store.create(&owner(), issue("Before")).unwrap();
    let raw = rusqlite::Connection::open(folder.path().join("workspace.db")).unwrap();
    raw.pragma_update(None, "user_version", 999).unwrap();
    assert!(matches!(store.create(&ai(), issue("After")), Err(Error::Outdated)));
    assert!(matches!(Store::open(&folder.path().join("workspace.db")), Err(Error::Outdated)));
    assert_eq!(store.list(Kind::Issue, true).unwrap().len(), 1, "nothing was half written");
}

#[test]
fn a_backup_is_made_once_a_day_and_can_be_opened() {
    let Test { folder, store } = test();
    store.create(&owner(), issue("Keep me")).unwrap();
    let backups = folder.path().join("backups");
    for day in 1..=16 {
        let made = store.back_up(&backups, &format!("2026-12-{day:02}")).unwrap();
        assert!(matches!(made, Backup::Done(_)));
    }
    std::fs::write(backups.join("notes.txt"), "mine").unwrap();
    assert_eq!(store.back_up(&backups, "2026-12-16").unwrap(), Backup::NotDue);
    let mut names: Vec<_> =
        std::fs::read_dir(&backups).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    assert_eq!((names.len(), names[0].as_str(), names[1].as_str()), (8, "notes.txt", "workspace-2026-12-10.db"));
    let copy = Store::open(&backups.join("workspace-2026-12-16.db")).unwrap();
    assert_eq!(copy.list(Kind::Issue, false).unwrap()[0].title, "Keep me");
}

/// The window and several AIs may start at the same moment on a new computer. Found by the design council: without the
/// lock 175 of 2,400 opens failed.
#[test]
fn many_programs_can_open_a_new_file_at_once() {
    for _ in 0..20 {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("workspace.db");
        let start = Arc::new(std::sync::Barrier::new(8));
        let openers: Vec<_> = (0..8)
            .map(|_| {
                let (path, start) = (path.clone(), start.clone());
                std::thread::spawn(move || {
                    start.wait();
                    Store::open(&path).map(|_| ()).map_err(|error| error.to_string())
                })
            })
            .collect();
        for opener in openers {
            assert_eq!(opener.join().unwrap(), Ok(()));
        }
    }
}

#[test]
fn a_picture_is_kept_once_and_never_changed() {
    let Test { store, folder } = test();
    let (first, second) = (b"\x89PNG\r\n\x1a\nfirst", b"\x89PNG\r\n\x1a\nother");
    assert_eq!(store.add_picture(first).unwrap(), 1);
    assert_eq!(store.add_picture(second).unwrap(), 2);
    assert_eq!(store.add_picture(first).unwrap(), 1, "sent again after a crash");
    assert_eq!(store.picture(2).unwrap(), second);
    assert_eq!(reason(store.picture(3)), Reason::NotFound);
    assert_eq!(reason(store.add_picture(b"<svg onload='x'>")), Reason::Invalid);
    let large = [&first[..], &vec![0; LARGEST]].concat();
    assert_eq!(reason(store.add_picture(&large)), Reason::Invalid);
    let db = rusqlite::Connection::open(folder.path().join("workspace.db")).unwrap();
    assert!(db.execute("UPDATE picture SET data = x'00'", []).is_err());
    assert!(db.execute("DELETE FROM picture", []).is_err());
    assert!(db.execute("INSERT OR REPLACE INTO picture (id, time, data) VALUES (1, 0, x'00')", []).is_err());
    assert_eq!(store.picture(1).unwrap(), first);
}
