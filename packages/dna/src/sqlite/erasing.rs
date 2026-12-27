//! What an erased datum said by what it connected (R1160).

use super::{packed, stored::stored, Sqlite};
use crate::{
    ask::Refusal,
    datum::{vocabulary as v, Datum},
    forget::TOLD_BY_LINKS,
};
use rusqlite::params;

impl Sqlite {
    /// Takes away the connections of a datum that are part of what it said.
    pub(super) fn unlink(&self, datum: &Datum) -> Result<(), Refusal> {
        let gone = || datum.links.iter().filter(|link| TOLD_BY_LINKS.contains(&link.role));
        if gone().next().is_none() {
            return Ok(());
        }
        let id = stored(datum.id);
        let mut left = datum.links.clone();
        left.retain(|link| !TOLD_BY_LINKS.contains(&link.role));
        self.file.execute(
            "update datum set links = ? where id = ?",
            params![packed::pack(&left), id],
        )?;
        let mut detach = self
            .file
            .prepare_cached("delete from attached where target = ? and role = ? and datum = ?")?;
        for link in gone() {
            detach.execute([stored(link.to), stored(link.role), id])?;
            // A text that nothing else connects as an alias is none any more.
            if link.role == v::ALIAS {
                self.file.execute(
                    "delete from handle where datum = ?1 and not exists
                         (select 1 from attached where target = ?1 and role = ?2)
                     and text = (select content from datum where id = ?1)",
                    [stored(link.to), stored(v::ALIAS)],
                )?;
            }
        }
        Ok(())
    }
}
