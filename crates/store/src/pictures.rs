//! Pictures that texts show (R1). A picture is never changed, so a text of last year still shows what it showed.
//!
//! Proof: `tests/store.rs`, `a_picture_is_kept_once_and_never_changed`.

use crate::{Result, Store};
use rusqlite::{OptionalExtension as _, params};
use workspace_api::{
    Refusal,
    pictures::{Format, LARGEST},
};

impl Store {
    /// Keeps a picture and returns its number. One that is there already is not kept twice, so a request that is sent
    /// again after a crash does no harm.
    pub fn add_picture(&self, data: &[u8]) -> Result<u32> {
        if Format::of(data).is_none() {
            return Err(Refusal::invalid("Only PNG, JPEG, GIF and WebP pictures can be shown.").into());
        }
        if data.len() > LARGEST {
            let most = LARGEST / 1024 / 1024;
            return Err(Refusal::invalid(format!("The picture is larger than {most} MB.")).into());
        }
        let db = self.db();
        // One statement, so that two windows cannot both find it missing. SQLite compares the lengths first.
        db.execute(
            "INSERT INTO picture (time, data) SELECT ?1, ?2 WHERE NOT EXISTS (SELECT 1 FROM picture WHERE data = ?2)",
            params![jiff::Timestamp::now().as_millisecond(), data],
        )?;
        Ok(db.query_row("SELECT id FROM picture WHERE data = ?1", [data], |row| row.get(0))?)
    }

    pub fn picture(&self, id: u32) -> Result<Vec<u8>> {
        let data = self.db().query_row("SELECT data FROM picture WHERE id = ?1", [id], |row| row.get(0)).optional()?;
        data.ok_or_else(|| Refusal::not_found(format!("picture {id}")).into())
    }
}
