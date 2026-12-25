//! Everything that is asked of the store (D3).
//!
//! Proof: `tests/store.rs`.

use crate::{Error, Result, Store};
use rusqlite::{Connection, OptionalExtension, Row, named_params, params};
use workspace_api::{
    Refusal, Role,
    documents::{Approval, DocId, Document, Fields, Hit, Kind, Opened, Place, Settings, Summary, Version},
};

/// The newest version of every document, without its text.
const SUMMARY: &str = "SELECT r.document, r.rev, r.title, r.fields, r.tags, r.archived, r.time, r.role
    FROM current c JOIN revision r ON r.seq = c.seq";

impl Store {
    pub fn list(&self, kind: Kind, archived: bool) -> Result<Vec<Summary>> {
        let order = if kind == Kind::Tag { "r.title COLLATE NOCASE" } else { "c.seq DESC" };
        let sql = format!("{SUMMARY} WHERE c.kind = ?1 AND r.archived <= ?2 ORDER BY {order}");
        summaries(&self.db(), &sql, params![kind.name(), archived])
    }

    pub fn get(&self, id: &DocId) -> Result<Document> {
        current(&self.db(), id)?.ok_or_else(|| missing(id))
    }

    pub fn open_document(&self, id: &DocId) -> Result<Opened> {
        let db = self.db();
        let document = current(&db, id)?.ok_or_else(|| missing(id))?;
        let connected = |column: &str, other: &str| {
            let sql = format!(
                "{SUMMARY} JOIN link l ON l.{other} = c.document WHERE l.{column} = ?1 AND r.archived = 0
                 ORDER BY c.seq DESC"
            );
            summaries(&db, &sql, params![id.as_str()])
        };
        Ok(Opened { links: connected("source", "target")?, backlinks: connected("target", "source")?, document })
    }

    pub fn history(&self, id: &DocId) -> Result<Vec<Version>> {
        let versions = versions(&self.db(), "WHERE document = ?1 ORDER BY seq DESC", params![id.as_str()])?;
        if versions.is_empty() { Err(missing(id)) } else { Ok(versions) }
    }

    pub fn activity(&self, limit: u32, by: Option<Role>) -> Result<Vec<Version>> {
        let role = by.map(role_name);
        versions(&self.db(), "WHERE ?1 IS NULL OR role = ?1 ORDER BY seq DESC LIMIT ?2", params![role, limit])
    }

    pub fn version(&self, id: &DocId, rev: u32) -> Result<Document> {
        version(&self.db(), id, rev)?.ok_or_else(|| Refusal::not_found(format!("version {rev} of {id}")).into())
    }

    /// The documents written after `seq`, and the number to ask with next time. This is how a program notices what
    /// another one wrote (D2); it reads one index entry when there is nothing new.
    pub fn written_since(&self, seq: i64) -> Result<(i64, Vec<DocId>)> {
        let db = self.db();
        let mut query = db.prepare_cached("SELECT seq, document FROM revision WHERE seq > ?1 ORDER BY seq")?;
        let rows = query.query_map([seq], |row| Ok((row.get(0)?, id_at(row, 1)?)))?;
        let (mut last, mut documents) = (seq, Vec::new());
        for row in rows {
            let (seq, document) = row?;
            last = seq;
            if !documents.contains(&document) {
                documents.push(document);
            }
        }
        Ok((last, documents))
    }

    /// The number of the newest write.
    pub fn last_write(&self) -> Result<i64> {
        Ok(self.db().query_row("SELECT coalesce(max(seq), 0) FROM revision", [], |row| row.get(0))?)
    }

    pub fn settings(&self) -> Result<Option<Settings>> {
        Ok(current(&self.db(), &DocId::settings())?.and_then(|document| match document.fields {
            Fields::Settings(settings) => Some(settings),
            _ => None,
        }))
    }

    /// The last answer to `target`, such as `plan-3@2` or `change:ui@<commit>`.
    pub fn approval_of(&self, target: &str) -> Result<Option<(DocId, Approval)>> {
        // An approval of a plan is linked to the plan, one of a commit to the target itself.
        let linked = target.split('@').next().filter(|id| id.parse::<DocId>().is_ok()).unwrap_or(target);
        let sql = format!(
            "{SUMMARY} JOIN link l ON l.source = c.document
             WHERE l.target = ?1 AND c.kind = 'approval' AND r.archived = 0 ORDER BY c.seq DESC"
        );
        let answers = summaries(&self.db(), &sql, params![linked])?;
        Ok(answers.into_iter().find_map(|answer| match answer.fields {
            Fields::Approval(approval) if approval.target == target => Some((answer.id, approval)),
            _ => None,
        }))
    }

    pub fn search(&self, text: &str, limit: u32) -> Result<Vec<Hit>> {
        let Some(query) = words(text) else { return Ok(Vec::new()) };
        let db = self.db();
        // A match in the title counts ten times. The markers are control characters, which no text contains.
        let mut statement = db.prepare_cached(
            "SELECT c.document, r.title, snippet(words, 2, char(2), char(3), ' … ', 18), r.time
             FROM words JOIN current c ON c.seq = words.rowid JOIN revision r ON r.seq = c.seq
             WHERE words MATCH :query AND r.archived = 0 ORDER BY bm25(words, 0.0, 10.0, 1.0) LIMIT :limit",
        )?;
        let hits = statement.query_map(named_params! { ":query": query, ":limit": limit }, |row| {
            Ok(Hit {
                place: Place::Document(id_at(row, 0)?),
                title: row.get(1)?,
                passage: row.get(2)?,
                time: row.get(3)?,
            })
        })?;
        Ok(hits.collect::<rusqlite::Result<_>>()?)
    }
}

/// Every word has to occur, in any order, and the last one may be unfinished. Quotes keep `-` and `:` from being read
/// as operators of the search language.
pub fn words(text: &str) -> Option<String> {
    let words: Vec<_> =
        text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(|w| format!("\"{w}\"")).collect();
    (!words.is_empty()).then(|| format!("{}*", words.join(" ")))
}

pub fn missing(id: &DocId) -> Error {
    Refusal::not_found(id).into()
}

pub fn current(db: &Connection, id: &DocId) -> Result<Option<Document>> {
    let sql = "SELECT r.*, c.created FROM current c JOIN revision r ON r.seq = c.seq WHERE c.document = ?1";
    Ok(db.prepare_cached(sql)?.query_row([id.as_str()], document).optional()?)
}

pub fn version(db: &Connection, id: &DocId, rev: u32) -> Result<Option<Document>> {
    let sql = "SELECT r.*, c.created FROM revision r JOIN current c ON c.document = r.document
               WHERE r.document = ?1 AND r.rev = ?2";
    Ok(db.prepare_cached(sql)?.query_row(params![id.as_str(), rev], document).optional()?)
}

/// The document that a request already wrote, when it is sent a second time.
pub fn written_by(db: &Connection, request: &str) -> Result<Option<Document>> {
    let sql = "SELECT r.*, c.created FROM revision r JOIN current c ON c.document = r.document WHERE r.request = ?1";
    Ok(db.prepare_cached(sql)?.query_row([request], document).optional()?)
}

pub fn role_name(role: Role) -> &'static str {
    match role {
        Role::Owner => "owner",
        Role::Ai => "ai",
    }
}

fn summaries(db: &Connection, sql: &str, args: impl rusqlite::Params) -> Result<Vec<Summary>> {
    let mut query = db.prepare_cached(sql)?;
    let rows = query.query_map(args, |row| {
        Ok(Summary {
            id: id_at(row, 0)?,
            rev: row.get(1)?,
            title: row.get(2)?,
            fields: json_at(row, 3)?,
            tags: json_at(row, 4)?,
            archived: row.get(5)?,
            updated: row.get(6)?,
            by: role_at(row, 7)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn versions(db: &Connection, condition: &str, args: impl rusqlite::Params) -> Result<Vec<Version>> {
    let sql = format!("SELECT document, rev, title, role, session, time, what FROM revision {condition}");
    let mut query = db.prepare_cached(&sql)?;
    let rows = query.query_map(args, |row| {
        Ok(Version {
            document: id_at(row, 0)?,
            rev: row.get(1)?,
            title: row.get(2)?,
            by: role_at(row, 3)?,
            session: row.get(4)?,
            time: row.get(5)?,
            what: row.get(6)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn document(row: &Row) -> rusqlite::Result<Document> {
    Ok(Document {
        id: id_at(row, "document")?,
        rev: row.get("rev")?,
        title: row.get("title")?,
        body: row.get("body")?,
        fields: json_at(row, "fields")?,
        tags: json_at(row, "tags")?,
        archived: row.get("archived")?,
        created: row.get("created")?,
        updated: row.get("time")?,
        by: role_at(row, "role")?,
    })
}

fn id_at(row: &Row, column: impl rusqlite::RowIndex) -> rusqlite::Result<DocId> {
    row.get::<_, String>(column)?.parse().map_err(|text: String| unreadable(text.into()))
}

fn json_at<T: serde::de::DeserializeOwned>(row: &Row, column: impl rusqlite::RowIndex) -> rusqlite::Result<T> {
    serde_json::from_str(&row.get::<_, String>(column)?).map_err(|error| unreadable(error.into()))
}

fn role_at(row: &Row, column: impl rusqlite::RowIndex) -> rusqlite::Result<Role> {
    // The table allows only these two.
    Ok(if row.get::<_, String>(column)? == "owner" { Role::Owner } else { Role::Ai })
}

fn unreadable(error: Box<dyn std::error::Error + Send + Sync>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, error)
}
