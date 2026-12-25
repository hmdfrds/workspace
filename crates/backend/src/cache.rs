//! What can be read again from git or opencode, kept so that it does not have to be (D8). This file may be deleted at
//! any time and is never backed up.

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    path::Path,
    sync::{Mutex, MutexGuard, PoisonError},
};
use workspace_api::{Reason, Refusal, chat::Message};
use workspace_store::{
    Error,
    file::{self, Safety},
};

/// Any change here empties the cache, so there is nothing to convert.
const SCHEMA: i64 = 1;
const TABLES: &str = "
    DROP TABLE IF EXISTS fact;
    DROP TABLE IF EXISTS message;
    DROP TABLE IF EXISTS message_words;
    CREATE TABLE fact (key TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT, WITHOUT ROWID;
    CREATE TABLE message (
        number  INTEGER PRIMARY KEY,
        id      TEXT    NOT NULL UNIQUE,
        session TEXT    NOT NULL,
        time    INTEGER NOT NULL,
        open    INTEGER NOT NULL,
        content TEXT    NOT NULL
    ) STRICT;
    CREATE INDEX message_by_session ON message (session, id);
    CREATE VIRTUAL TABLE message_words USING fts5 (text, tokenize = 'unicode61 remove_diacritics 2');";

pub struct Cache {
    db: Mutex<Connection>,
}

type Result<T> = std::result::Result<T, Refusal>;

fn failed(error: rusqlite::Error) -> Refusal {
    Refusal::new(Reason::Unavailable, format!("The cache could not be used: {error}. It may be deleted."))
}

fn unreadable(error: serde_json::Error) -> Refusal {
    Refusal::new(Reason::Unavailable, format!("The cache holds something unreadable: {error}. It may be deleted."))
}

impl Cache {
    pub fn open(path: &Path) -> Result<Self> {
        let db = file::open(path, Safety::Most, |change| -> std::result::Result<(), Error> {
            let version: i64 = change.pragma_query_value(None, "user_version", |row| row.get(0))?;
            if version != SCHEMA {
                change.execute_batch(TABLES)?;
                change.pragma_update(None, "user_version", SCHEMA)?;
            }
            Ok(())
        })?;
        Ok(Self { db: Mutex::new(db) })
    }

    fn db(&self) -> MutexGuard<'_, Connection> {
        self.db.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        let value: Option<String> = self
            .db()
            .prepare_cached("SELECT value FROM fact WHERE key = ?1")
            .and_then(|mut query| query.query_row([key], |row| row.get(0)).optional())
            .map_err(failed)?;
        value.map(|value| serde_json::from_str(&value)).transpose().map_err(unreadable)
    }

    pub fn put<T: Serialize>(&self, key: &str, value: &T) -> Result<()> {
        let value = serde_json::to_string(value).map_err(unreadable)?;
        self.db()
            .prepare_cached("INSERT OR REPLACE INTO fact (key, value) VALUES (?1, ?2)")
            .and_then(|mut insert| insert.execute([key, &value]))
            .map_err(failed)?;
        Ok(())
    }

    /// The value under `key`, worked out only the first time. For facts that never change, such as what a commit did.
    pub fn remember<T: Serialize + DeserializeOwned>(&self, key: &str, work: impl FnOnce() -> Result<T>) -> Result<T> {
        if let Some(value) = self.get(key)? {
            return Ok(value);
        }
        let value = work()?;
        self.put(key, &value)?;
        Ok(value)
    }

    /// Keeps the newest form of a message, and its words once it is finished. A finished one is not opened again: opencode
    /// goes on calling an answer unfinished that was cut off when it ended. Says whether the message was kept.
    pub fn put_message(&self, session: &str, message: &Message, text: &str) -> Result<bool> {
        let content = serde_json::to_string(message).map_err(unreadable)?;
        let mut db = self.db();
        let mut write = || -> rusqlite::Result<bool> {
            let change = db.transaction()?;
            let number: Option<i64> = change
                .query_row(
                    "INSERT INTO message (id, session, time, open, content) VALUES (?1, ?2, ?3, ?4, ?5)
                     ON CONFLICT (id) DO UPDATE SET open = excluded.open, content = excluded.content
                     WHERE excluded.open <= message.open RETURNING number",
                    params![message.id, session, message.time, message.open, content],
                    |row| row.get(0),
                )
                .optional()?;
            let Some(number) = number else { return Ok(false) };
            change.execute("DELETE FROM message_words WHERE rowid = ?1", [number])?;
            if !message.open && !text.is_empty() {
                change.execute("INSERT INTO message_words (rowid, text) VALUES (?1, ?2)", params![number, text])?;
            }
            change.commit()?;
            Ok(true)
        };
        write().map_err(failed)
    }

    /// The last messages before `before`, the oldest first.
    pub fn messages(&self, session: &str, before: Option<&str>, limit: u32) -> Result<Vec<Message>> {
        // Ids sort by time, and `~` sorts after all of them.
        let sql = "SELECT content FROM message WHERE session = ?1 AND id < ?2 ORDER BY id DESC LIMIT ?3";
        let mut messages = self.read_messages(sql, params![session, before.unwrap_or("~"), limit])?;
        messages.reverse();
        Ok(messages)
    }

    /// Messages that were still being written when they were read last.
    pub fn open_messages(&self, session: &str) -> Result<Vec<Message>> {
        self.read_messages("SELECT content FROM message WHERE session = ?1 AND open = 1", [session])
    }

    fn read_messages(&self, sql: &str, values: impl rusqlite::Params) -> Result<Vec<Message>> {
        let db = self.db();
        let read = || -> rusqlite::Result<Vec<String>> {
            db.prepare_cached(sql)?.query_map(values, |row| row.get(0))?.collect()
        };
        let messages = read().map_err(failed)?;
        messages
            .iter()
            .map(|content| serde_json::from_str(content))
            .collect::<std::result::Result<_, _>>()
            .map_err(unreadable)
    }

    /// The newest message that is known in its final form. What came later has to be read from opencode.
    pub fn last_finished(&self, session: &str) -> Result<Option<String>> {
        self.db()
            .query_row(
                "SELECT max(id) FROM message WHERE session = ?1 AND open = 0
                 AND id < coalesce((SELECT min(id) FROM message WHERE session = ?1 AND open = 1), '~')",
                [session],
                |row| row.get(0),
            )
            .map_err(failed)
    }

    /// After messages were taken back in opencode, what is kept here is wrong.
    pub fn forget_messages(&self, session: &str) -> Result<()> {
        let mut db = self.db();
        let mut write = || -> rusqlite::Result<()> {
            let change = db.transaction()?;
            change.execute(
                "DELETE FROM message_words WHERE rowid IN (SELECT number FROM message WHERE session = ?1)",
                [session],
            )?;
            change.execute("DELETE FROM message WHERE session = ?1", [session])?;
            change.commit()
        };
        write().map_err(failed)
    }

    /// Messages that contain all words: id, passage around the match, time.
    pub fn search_messages(&self, query: &str, session: &str, limit: u32) -> Result<Vec<(String, String, i64)>> {
        let db = self.db();
        let read = || -> rusqlite::Result<_> {
            let mut statement = db.prepare_cached(
                "SELECT m.id, snippet(message_words, 0, char(2), char(3), ' … ', 18), m.time
                 FROM message_words JOIN message m ON m.number = message_words.rowid
                 WHERE message_words MATCH ?1 AND m.session = ?2 ORDER BY bm25(message_words) LIMIT ?3",
            )?;
            let rows = statement
                .query_map(params![query, session, limit], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
            rows.collect()
        };
        read().map_err(failed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use workspace_api::chat::{Part, Speaker};

    fn message(id: &str, text: &str, open: bool) -> Message {
        let parts = vec![Part::Text(text.to_owned())];
        Message { id: id.to_owned(), time: 5, from: Speaker::Ai, parts, open, error: None }
    }

    #[test]
    fn messages_are_replaced_paged_and_found_when_finished() {
        let folder = tempfile::tempdir().unwrap();
        let cache = Cache::open(&folder.path().join("cache.db")).unwrap();
        for (id, open) in [("msg_1", false), ("msg_2", false), ("msg_3", true), ("msg_4", false)] {
            cache.put_message("ses_a", &message(id, "a login cookie", open), "a login cookie").unwrap();
        }
        cache.put_message("ses_b", &message("msg_9", "login", false), "login").unwrap();
        let ids = |before, limit| {
            cache.messages("ses_a", before, limit).unwrap().into_iter().map(|m| m.id).collect::<Vec<_>>()
        };
        assert_eq!(ids(None, 2), ["msg_3", "msg_4"]);
        assert_eq!(ids(Some("msg_3"), 5), ["msg_1", "msg_2"]);
        assert_eq!(cache.last_finished("ses_a").unwrap().as_deref(), Some("msg_2"), "msg_3 may have changed since");
        assert_eq!(cache.search_messages("\"login\"", "ses_a", 9).unwrap().len(), 3);

        assert_eq!(cache.open_messages("ses_a").unwrap(), [message("msg_3", "a login cookie", true)]);
        assert!(cache.put_message("ses_a", &message("msg_3", "done", false), "done").unwrap());
        assert!(!cache.put_message("ses_a", &message("msg_3", "", true), "").unwrap(), "it stays finished");
        assert!(cache.open_messages("ses_a").unwrap().is_empty());
        assert_eq!(cache.last_finished("ses_a").unwrap().as_deref(), Some("msg_4"));
        assert_eq!(cache.search_messages("\"done\"", "ses_a", 9).unwrap()[0].1, "\u{2}done\u{3}");
        cache.forget_messages("ses_a").unwrap();
        assert_eq!((ids(None, 9).len(), cache.messages("ses_b", None, 9).unwrap().len()), (0, 1));
    }
}
