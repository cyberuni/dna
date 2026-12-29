//! Which datums can be fields, kept so that a list of them does not go through every fact (D275).

use super::{number, stored::stored, Sqlite};
use crate::{
    ask::{fields::fields_in, Network, Refusal},
    datum::{vocabulary as v, Datum, Id},
};
use std::collections::BTreeSet;

/// Since form 9. A row stays when its last fact or alias was erased, so it says where to look and not what is a field.
pub(super) const TABLE: &str = "create table named_field (datum integer primary key);";

impl Sqlite {
    pub(super) fn note_fields(&self, datum: &Datum) -> Result<(), Refusal> {
        let mut keep = self
            .file
            .prepare_cached("insert or ignore into named_field values (?)")?;
        for field in fields_in(datum, |id| self.find(id))? {
            keep.execute([stored(field)])?;
        }
        Ok(())
    }

    /// Works them out for a store of an earlier form.
    pub(super) fn list_fields(&self) -> Result<(), Refusal> {
        self.file.execute(
            "insert or ignore into named_field select distinct target from attached where role in (?, ?)",
            [stored(v::FIELD), stored(v::READS)],
        )?;
        for datum in self.connecting_names()? {
            self.note_fields(&datum)?;
        }
        Ok(())
    }

    /// What connects an alias that can name a field.
    fn connecting_names(&self) -> Result<Vec<Datum>, Refusal> {
        let mut find = self.file.prepare(
            "select attached.datum from handle cross join attached on attached.target = handle.datum
             where handle.text like 'field:%' and attached.role = ?",
        )?;
        let mut found = vec![];
        for id in find.query_map([stored(v::ALIAS)], |row| number(row, 0))? {
            found.extend(self.find(id?)?);
        }
        Ok(found)
    }

    /// Whether the table has each datum that is a field, and only datums that the store holds. One that was a field can be
    /// there still.
    pub(super) fn has_every_field(&self) -> Result<bool, Refusal> {
        let is_missing =
            "select 1 from attached where role in (?, ?) and target not in (select datum from named_field) limit 1";
        let mut missing = self.file.prepare(is_missing)?;
        if missing.exists([stored(v::FIELD), stored(v::READS)])? {
            return Ok(false);
        }
        let listed: BTreeSet<Id> = self.find_fields()?.into_iter().collect();
        for datum in self.connecting_names()? {
            if !fields_in(&datum, |id| self.find(id))?.is_subset(&listed) {
                return Ok(false);
            }
        }
        for id in listed {
            if self.find(id)?.is_none() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn find_fields(&self) -> Result<Vec<Id>, Refusal> {
        let mut find = self
            .file
            .prepare_cached("select datum from named_field order by datum")?;
        let found = find.query_map([], |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }
}
