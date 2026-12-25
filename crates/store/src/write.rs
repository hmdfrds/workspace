//! Every way to write (D3, D4, D5). All of them end in [`save`], so rights, history, links and search cannot be
//! forgotten by one.
//!
//! Proof: `tests/store.rs`.

use crate::{
    Error, Result, SCHEMA, Store, links,
    read::{self, missing, role_name},
};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde_json::Value;
use workspace_api::{
    Caller, Reason, Refusal, Role,
    documents::{Create, DocId, Document, Fields, Kind, Merge, Patch, Saved, Settings},
};

/// A title is one line in a list. Longer text belongs in the body.
const TITLE_LIMIT: usize = 200;
/// Twenty times the longest page of the DSpace documentation. Beyond it something is pasted that is not a text.
const BODY_LIMIT: usize = 2_000_000;

impl Store {
    pub fn create(&self, caller: &Caller, new: Create) -> Result<Document> {
        self.write(caller, |tx| {
            let kind = new.fields.kind();
            let id = match (kind, new.id) {
                (Kind::Day, Some(id)) if id.kind() == Kind::Day => id,
                (Kind::Day, _) => return Err(Refusal::invalid("A daily note needs its date as id.").into()),
                (Kind::Settings, _) => DocId::settings(),
                (_, None) => DocId::numbered(kind, next_number(tx, kind)?),
                (_, Some(_)) => return Err(Refusal::invalid("The id is chosen by the workspace.").into()),
            };
            if read::current(tx, &id)?.is_some() {
                return Err(Refusal::new(Reason::Stale, format!("{id} exists already.")).into());
            }
            if kind == Kind::Tag && tag_by_name(tx, &new.title)?.is_some() {
                return Err(Refusal::invalid(format!("There is already a tag named {:?}.", new.title.trim())).into());
            }
            let tags = tag_ids(tx, &new.tags)?;
            let (title, body, fields) = (new.title, new.body, new.fields);
            let now = now();
            let by = caller.role;
            let document =
                Document { id, rev: 1, title, body, fields, tags, archived: false, created: now, updated: now, by };
            save(tx, caller, document, "created")
        })
    }

    /// Applies a change that was made on version `base`. When the document moved on in the meantime, Firda's text is
    /// merged with the newer one, and the AI is asked to read again: it can, and a person's typing must not be lost.
    pub fn update(&self, caller: &Caller, id: &DocId, base: u32, patch: Patch) -> Result<Saved> {
        let mut merge = Merge::NotNeeded;
        let document = self.write(caller, |tx| {
            let now = read::current(tx, id)?.ok_or_else(|| missing(id))?;
            let mut next = now.clone();
            if base != now.rev && (caller.role != Role::Owner || base > now.rev) {
                let text = format!(
                    "{id} is at version {}, and this change was made on version {base}. Read it again.",
                    now.rev
                );
                return Err(Refusal::new(Reason::Stale, text).into());
            }
            if let Some(body) = patch.body {
                next.body = body;
                if base != now.rev {
                    let before = read::version(tx, id, base)?.ok_or_else(|| missing(id))?;
                    (next.body, merge) = merge_text(&before.body, &next.body, &now.body);
                }
            }
            if let Some(title) = patch.title {
                next.title = title;
            }
            if let Some(tags) = patch.tags {
                next.tags = tag_ids(tx, &tags)?;
            }
            next.archived = patch.archived.unwrap_or(next.archived);
            next.fields = with_fields(&next.fields, patch.fields)?;
            let what = match (now.archived, next.archived) {
                (false, true) => "archived",
                (true, false) => "taken out of the archive",
                _ => "updated",
            };
            save(tx, caller, next, what)
        })?;
        Ok(Saved { document, merge })
    }

    /// Replaces one passage of the newest version. It needs no base: when the passage is still there, once, the change
    /// still means what it meant.
    pub fn replace(&self, caller: &Caller, id: &DocId, old: &str, new: &str) -> Result<Saved> {
        let document = self.write(caller, |tx| {
            let mut next = read::current(tx, id)?.ok_or_else(|| missing(id))?;
            if old.is_empty() {
                let gap = if next.body.is_empty() || next.body.ends_with("\n\n") { "" } else { "\n\n" };
                next.body = format!("{}{gap}{new}", next.body);
            } else {
                match next.body.matches(old).count() {
                    1 => next.body = next.body.replacen(old, new, 1),
                    0 => {
                        return Err(Refusal::new(
                            Reason::Stale,
                            format!("This passage is not in {id}. Read it again."),
                        )
                        .into());
                    }
                    many => {
                        let text = format!("This passage is {many} times in {id}. Give more of the text around it.");
                        return Err(Refusal::invalid(text).into());
                    }
                }
            }
            save(tx, caller, next, "updated")
        })?;
        Ok(Saved { document, merge: Merge::NotNeeded })
    }

    pub fn restore(&self, caller: &Caller, id: &DocId, rev: u32) -> Result<Document> {
        self.write(caller, |tx| {
            let now = read::current(tx, id)?.ok_or_else(|| missing(id))?;
            let old =
                read::version(tx, id, rev)?.ok_or_else(|| Refusal::not_found(format!("version {rev} of {id}")))?;
            save(tx, caller, Document { rev: now.rev, ..old }, &format!("restored version {rev}"))
        })
    }

    /// Changes the settings, and writes them for the first time when there are none.
    pub fn change_settings(&self, caller: &Caller, change: impl FnOnce(&mut Settings)) -> Result<Document> {
        self.write(caller, |tx| {
            let now = now();
            let mut document = read::current(tx, &DocId::settings())?.unwrap_or(Document {
                id: DocId::settings(),
                rev: 0,
                title: "Settings".to_owned(),
                body: String::new(),
                fields: Fields::Settings(Settings::default()),
                tags: Vec::new(),
                archived: false,
                created: now,
                updated: now,
                by: caller.role,
            });
            if let Fields::Settings(settings) = &mut document.fields {
                change(settings);
            }
            save(tx, caller, document, "updated")
        })
    }

    fn write(&self, caller: &Caller, work: impl FnOnce(&Transaction) -> Result<Document>) -> Result<Document> {
        let mut db = self.db();
        // Immediate: what is read here must still be true when it is written.
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if crate::version(&tx)? != SCHEMA {
            return Err(Error::Outdated);
        }
        if let Some(request) = &caller.request
            && let Some(document) = read::written_by(&tx, request)?
        {
            return Ok(document);
        }
        let document = work(&tx)?;
        tx.commit()?;
        Ok(document)
    }
}

/// Adds the next version of a document and brings everything derived from it up to date.
fn save(tx: &Transaction, caller: &Caller, mut next: Document, what: &str) -> Result<Document> {
    let kind = next.id.kind();
    if !caller.may(kind.writers()) {
        let text = format!("Only Firda writes a document of the kind {}. You can read it.", kind.name());
        return Err(Refusal::new(Reason::NotAllowed, text).into());
    }
    if kind != next.fields.kind() {
        return Err(Refusal::invalid(format!(
            "{} is not a document of the kind {}.",
            next.id,
            next.fields.kind().name()
        ))
        .into());
    }
    next.title = next.title.split_whitespace().collect::<Vec<_>>().join(" ");
    if next.title.is_empty() && kind != Kind::Day {
        return Err(Refusal::invalid("It needs a title.").into());
    }
    if next.title.chars().count() > TITLE_LIMIT || next.body.len() > BODY_LIMIT {
        return Err(Refusal::invalid(format!("The title may have {TITLE_LIMIT} characters and the text 2 MB.")).into());
    }
    check_references(tx, &next)?;
    next.body = workspace_api::links::resolve(&next.body.replace("\r\n", "\n"), |title| {
        by_title(tx, title, &next.id).ok().flatten()
    });

    let last = read::current(tx, &next.id)?;
    if last.as_ref().is_some_and(|last| same(last, &next)) {
        return Ok(next);
    }
    next.rev = last.map_or(1, |last| last.rev + 1);
    next.updated = now();
    next.by = caller.role;
    tx.prepare_cached(
        "INSERT INTO revision (document, rev, kind, time, role, session, request, what, archived, tags, fields, title, body)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
    )?
    .execute(params![
        next.id.as_str(),
        next.rev,
        kind.name(),
        next.updated,
        role_name(caller.role),
        caller.session,
        caller.request,
        what,
        next.archived,
        serde_json::to_string(&next.tags)?,
        serde_json::to_string(&next.fields)?,
        next.title,
        next.body,
    ])?;
    derive(tx, tx.last_insert_rowid(), &next)?;
    Ok(next)
}

fn same(a: &Document, b: &Document) -> bool {
    (&a.title, &a.body, &a.fields, &a.tags, a.archived) == (&b.title, &b.body, &b.fields, &b.tags, b.archived)
}

/// Brings the tables that follow from a version up to date with it.
fn derive(tx: &Connection, seq: i64, document: &Document) -> Result<()> {
    let id = document.id.as_str();
    let last: Option<i64> = tx
        .prepare_cached("SELECT seq FROM current WHERE document = ?1")?
        .query_row([id], |row| row.get(0))
        .optional()?;
    if let Some(last) = last {
        tx.prepare_cached("DELETE FROM words WHERE rowid = ?1")?.execute([last])?;
    }
    tx.prepare_cached(
        "INSERT INTO current (document, kind, seq, created) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (document) DO UPDATE SET seq = excluded.seq",
    )?
    .execute(params![id, document.id.kind().name(), seq, document.created])?;
    if document.id.kind().is_searchable() {
        tx.prepare_cached("INSERT INTO words (rowid, document, title, body) VALUES (?1, ?2, ?3, ?4)")?
            .execute(params![seq, id, document.title, document.body])?;
    }
    tx.prepare_cached("DELETE FROM link WHERE source = ?1")?.execute([id])?;
    let mut insert = tx.prepare_cached("INSERT INTO link (source, target) VALUES (?1, ?2)")?;
    for target in links::targets(document) {
        insert.execute([id, &target])?;
    }
    Ok(())
}

/// A field that names another document must name one that exists and fits.
fn check_references(tx: &Connection, document: &Document) -> Result<()> {
    let expect = |id: &DocId, kind: Kind| -> Result<()> {
        if id.kind() != kind || read::current(tx, id)?.is_none() {
            return Err(Refusal::not_found(format!("{} {id}", kind.name())).into());
        }
        Ok(())
    };
    match &document.fields {
        Fields::Plan(plan) => plan.issue.iter().try_for_each(|id| expect(id, Kind::Issue)),
        Fields::Approval(approval) if approval.target.is_empty() => {
            Err(Refusal::invalid("An approval needs a target.").into())
        }
        Fields::Page(page) => {
            // Upwards until the top. Meeting the page itself would hide the whole branch from the tree.
            let mut above = page.parent.clone();
            while let Some(id) = above {
                expect(&id, Kind::Page)?;
                if id == document.id {
                    return Err(Refusal::invalid("A page cannot be listed under itself.").into());
                }
                above = match read::current(tx, &id)?.map(|page| page.fields) {
                    Some(Fields::Page(page)) => page.parent,
                    _ => None,
                };
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Changes single fields and leaves the others, including those another program set in the meantime.
fn with_fields(fields: &Fields, changes: serde_json::Map<String, Value>) -> Result<Fields> {
    if changes.is_empty() {
        return Ok(fields.clone());
    }
    let mut all = serde_json::to_value(fields)?;
    if let Value::Object(all) = &mut all {
        for (name, value) in changes {
            if !all.contains_key(&name) {
                let known: Vec<_> = all.keys().filter(|name| *name != "kind").map(String::as_str).collect();
                let text = format!("There is no field {name:?}. This kind has: {}.", known.join(", "));
                return Err(Refusal::invalid(text).into());
            }
            all.insert(name, value);
        }
    }
    serde_json::from_value(all).map_err(|error| Refusal::invalid(format!("A field has a wrong value: {error}.")).into())
}

/// Combines two changes of the same text. Where both changed the same lines, `ours` stays.
fn merge_text(before: &str, ours: &str, theirs: &str) -> (String, Merge) {
    // Long enough that no text contains such a line by itself.
    const LENGTH: usize = 61;
    let marked = match diffy::MergeOptions::new().set_conflict_marker_length(LENGTH).merge(before, ours, theirs) {
        Ok(merged) => return (merged, Merge::Both),
        Err(marked) => marked,
    };
    let starts = |line: &str, sign: &str| line.starts_with(&sign.repeat(LENGTH));
    let mut merged = String::with_capacity(marked.len());
    let (mut skipping, mut inside) = (false, false);
    for line in marked.split_inclusive('\n') {
        if starts(line, "<") {
            inside = true;
        } else if inside && (starts(line, "|") || starts(line, "=")) {
            skipping = true;
        } else if inside && starts(line, ">") {
            (skipping, inside) = (false, false);
        } else if !skipping {
            merged.push_str(line);
        }
    }
    (merged, Merge::Overlap)
}

fn next_number(tx: &Connection, kind: Kind) -> Result<u32> {
    // Nothing is ever deleted, so the highest number is the last one given out.
    let sql =
        "SELECT 1 + coalesce(max(CAST(substr(document, length(?1) + 2) AS INTEGER)), 0) FROM current WHERE kind = ?1";
    Ok(tx.query_row(sql, [kind.name()], |row| row.get(0))?)
}

fn by_title(tx: &Connection, title: &str, except: &DocId) -> Result<Option<DocId>> {
    let sql = "SELECT c.document FROM current c JOIN revision r ON r.seq = c.seq
               WHERE c.kind IN ('page', 'issue') AND r.archived = 0 AND r.title = ?1 COLLATE NOCASE AND c.document <> ?2
               LIMIT 2";
    let mut query = tx.prepare_cached(sql)?;
    let found: Vec<String> =
        query.query_map([title.trim(), except.as_str()], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?;
    // Two documents with this title: a guess could be the wrong one.
    Ok(if let [only] = &found[..] { only.parse().ok() } else { None })
}

fn tag_by_name(tx: &Connection, name: &str) -> Result<Option<DocId>> {
    let sql = "SELECT c.document FROM current c JOIN revision r ON r.seq = c.seq
               WHERE c.kind = 'tag' AND r.archived = 0 AND r.title = ?1 COLLATE NOCASE";
    let id: Option<String> = tx.prepare_cached(sql)?.query_row([name.trim()], |row| row.get(0)).optional()?;
    Ok(id.and_then(|id| id.parse().ok()))
}

/// Tags are kept in one place (R5), so a name that is not there yet is refused instead of becoming a near-duplicate.
fn tag_ids(tx: &Connection, names: &[String]) -> Result<Vec<DocId>> {
    let mut ids = Vec::new();
    for name in names {
        let by_id = name.parse::<DocId>().ok().filter(|id| id.kind() == Kind::Tag);
        let id = match by_id {
            Some(id) => read::current(tx, &id)?.map(|tag| tag.id),
            None => tag_by_name(tx, name)?,
        };
        let id = id.ok_or_else(|| Refusal::not_found(format!("tag {name:?}. List the tags, or create it first")))?;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    Ok(ids)
}

fn now() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}
