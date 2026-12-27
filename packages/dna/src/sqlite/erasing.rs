//! What an erased fact said by what it connected (R1160).

use super::{packed, stored::stored, Sqlite};
use crate::{ask::Refusal, datum::Datum, forget::TOLD_BY_LINK};
use rusqlite::params;

impl Sqlite {
    /// Takes away the connections of a datum that are what it said.
    pub(super) fn unlink(&self, datum: &Datum) -> Result<(), Refusal> {
        if datum.one(TOLD_BY_LINK).is_none() {
            return Ok(());
        }
        let id = stored(datum.id);
        let mut left = datum.links.clone();
        left.retain(|link| link.role != TOLD_BY_LINK);
        self.file.execute(
            "update datum set links = ? where id = ?",
            params![packed::pack(&left), id],
        )?;
        let mut detach = self
            .file
            .prepare_cached("delete from attached where target = ? and role = ? and datum = ?")?;
        for to in datum.all(TOLD_BY_LINK) {
            detach.execute([stored(to), stored(TOLD_BY_LINK), id])?;
        }
        Ok(())
    }
}
