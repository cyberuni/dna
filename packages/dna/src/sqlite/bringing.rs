//! What each entry can bring into a view, kept so that a question finds it from the thing or from the view (D181).
//!
//! What it is about, and which views it is in, is for `ask::inside` to say. A row is written with the entry and never
//! changed after it. It says where to look, and not what holds.

use super::{number, packed, stored::stored, Sqlite};
use crate::{
    ask::{
        inside::{brought_by, taking_the_place_of, views_of, Brings, Keys},
        Network, Refusal,
    },
    capture::Written,
    datum::Id,
};
use rusqlite::OptionalExtension;
use std::collections::HashMap;

/// Since form 7. `source` is the entry that brings `datum` into `view`. With `history`, it does so only for a question that
/// asks for history. `brought_other` is the way back from a thing to the views. `taken_over` has the views that an entry is
/// in beside its own, because it replaced one that is in them.
pub(super) const TABLES: &str = "
create table brought (view integer, datum integer, source integer, history integer not null, primary key (view, datum, source)) without rowid;
create table brought_other (datum integer, view integer, primary key (datum, view)) without rowid;
create table taken_over (datum integer, view integer, primary key (datum, view)) without rowid;
";

/// The recordings of an earlier form name no view, so nothing is worked out for them.
pub(super) const COLUMN: &str = "alter table recording add column view integer";

impl Sqlite {
    /// What a datum names in key roles. Its content is not read.
    pub(super) fn keys(&self, id: Id) -> Result<Option<Keys>, Refusal> {
        if id.is_vocabulary() {
            return Ok(Some(Keys::None));
        }
        let mut find = self.file.prepare_cached("select links from datum where id = ?")?;
        let links: Option<Vec<u8>> = find.query_row([stored(id)], |row| row.get(0)).optional()?;
        match links {
            Some(links) if links.is_empty() => Ok(Some(Keys::None)),
            Some(links) => match packed::unpack(&links) {
                Some(links) => Ok(Some(Keys::of_links(&links))),
                None => Err(Refusal::Damaged(format!("datum {id} cannot be read"))),
            },
            // A recording is in a table of its own.
            None => Ok(self.find(id)?.map(|datum| Keys::of(&datum))),
        }
    }

    /// The views in which an entry is that the store holds.
    pub(super) fn views_with(&self, entry: Id) -> Result<Vec<Id>, Refusal> {
        // A recording is no entry.
        let recording = self.recording(entry)?.filter(|recording| recording.id != entry);
        let Some(recording) = recording else { return Ok(vec![]) };
        let mut views: Vec<Id> = recording.view.into_iter().collect();
        let mut find = self
            .file
            .prepare_cached("select view from taken_over where datum = ? order by view")?;
        for view in find.query_map([stored(entry)], |row| number(row, 0))? {
            views.push(view?);
        }
        Ok(views)
    }

    /// Notes what the entries of a capture bring in. All its datums have to be written, because one can name a later one.
    pub(super) fn bring(&self, written: &Written) -> Result<(), Refusal> {
        let own = written.recording.view;
        // Those that are in other views than the capture, and all that are in some view.
        let (mut views, mut entries) = (HashMap::new(), vec![]);
        for datum in written.datums.iter().filter(|datum| datum.id != written.recording.id) {
            let replaced: Vec<Id> = taking_the_place_of(datum).collect();
            if !replaced.is_empty() {
                let all = views_of(own, &replaced, |one| self.views_with(one))?;
                let mut keep = self.file.prepare_cached("insert into taken_over values (?, ?)")?;
                for view in all.iter().filter(|view| Some(**view) != own) {
                    keep.execute([stored(datum.id), stored(*view)])?;
                }
                if !all.is_empty() {
                    entries.push(datum.id);
                    views.insert(datum.id, all);
                }
            } else if own.is_some() {
                entries.push(datum.id);
            }
        }
        if entries.is_empty() {
            return Ok(());
        }
        // Facts of one capture are mostly about the same few things.
        let mut known: HashMap<Id, Option<Keys>> = HashMap::new();
        for datum in &written.datums {
            known.insert(datum.id, Some(Keys::of(datum)));
        }
        let brought = brought_by(&entries, &mut |id| {
            if let Some(keys) = known.get(&id) {
                return Ok(keys.clone());
            }
            let keys = self.keys(id)?;
            known.insert(id, keys.clone());
            Ok(keys)
        })?;
        let mut keep = self
            .file
            .prepare_cached("insert into brought values (?, ?, ?, ?)")?;
        let mut way_back = self
            .file
            .prepare_cached("insert or ignore into brought_other values (?, ?)")?;
        for (entry, brings) in brought {
            let own = own.as_slice();
            for view in views.get(&entry).map_or(own, Vec::as_slice) {
                for one in &brings {
                    keep.execute(row(*view, entry, *one))?;
                    way_back.execute([stored(one.thing), stored(*view)])?;
                }
            }
        }
        Ok(())
    }
}

/// A row of `brought`.
pub(super) fn row(view: Id, entry: Id, brings: Brings) -> [i64; 4] {
    [
        stored(view),
        stored(brings.thing),
        stored(entry),
        brings.only_for_history.into(),
    ]
}
