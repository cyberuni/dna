//! What each entry can bring into a view, kept so that a question finds it from the thing or from the view (D181).
//!
//! What it is about, and which views it is in, is for `ask::inside` to say. A row is written with the entry and never
//! changed after it. It says where to look, and not what holds.

use super::{number, packed, stored::stored, Sqlite};
use crate::{
    ask::{
        inside::{brought_by, brought_over, taking_the_place_of, views_of, Brings, Keys},
        Network, Refusal,
    },
    capture::Written,
    datum::{vocabulary as v, Content, Datum, Id},
};
use rusqlite::{params, OptionalExtension};
use std::collections::HashMap;

/// Since form 7. `source` is the entry that brings `datum` into `view`. With `history`, it does so only for a question that
/// asks for history. `brought_other` is the way back from a thing to the views. `taken_over` has the views that an entry is
/// in beside its own, because it replaced one that is in them. `view_name` has the text of each view, by the entry that makes it one.
pub(super) const TABLES: &str = "
create table brought (view integer, datum integer, source integer, history integer not null, primary key (view, datum, source)) without rowid;
create table brought_other (datum integer, view integer, primary key (datum, view)) without rowid;
create table taken_over (datum integer, view integer, primary key (datum, view)) without rowid;
create table view_name (entry integer primary key, view integer not null, text text not null);
create index view_called on view_name (text);
";

/// The recordings of an earlier form name no view, so nothing is worked out for them.
pub(super) const COLUMN: &str = "alter table recording add column view integer";

impl Sqlite {
    /// The entry makes something a view when it says so, and this gives that with its text.
    pub(super) fn view_made_by(&self, entry: &Datum) -> Result<Option<(Id, String)>, Refusal> {
        let Some(view) = entry.one(v::TYPED).filter(|_| entry.connects(Some(v::TYPE), v::VIEW)) else {
            return Ok(None);
        };
        Ok(match self.find(view)?.and_then(|datum| datum.content().cloned()) {
            Some(Content::Text(text)) => Some((view, text)),
            _ => None,
        })
    }

    /// Notes the name of what the entry makes a view, so that it is found by it. Its text never changes, and can be erased.
    pub(super) fn name_view(&self, entry: &Datum) -> Result<(), Refusal> {
        if let Some((view, text)) = self.view_made_by(entry)? {
            let mut keep = self.file.prepare_cached("insert into view_name values (?, ?, ?)")?;
            keep.execute(params![stored(entry.id), stored(view), text])?;
        }
        Ok(())
    }

    /// The same for the views of a store of an earlier form.
    pub(super) fn name_views(&self) -> Result<(), Refusal> {
        for (_, entry) in self.attached(v::VIEW, Some(v::TYPE))? {
            self.find(entry)?.map(|entry| self.name_view(&entry)).transpose()?;
        }
        Ok(())
    }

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

    /// Whether one of these entries brings a thing into a view, and whether they all do so only for history.
    fn brought_before(&self, view: Id, thing: Id, entries: &[Id]) -> Result<Option<bool>, Refusal> {
        let sql = "select history from brought where view = ? and datum = ? and source = ?";
        let mut find = self.file.prepare_cached(sql)?;
        let mut found = None;
        for entry in entries {
            let only: Option<bool> = find
                .query_row([stored(view), stored(thing), stored(*entry)], |row| row.get(0))
                .optional()?;
            found = [found, only].into_iter().flatten().reduce(|one, other| one && other);
        }
        Ok(found)
    }

    /// Notes what the entries of a capture bring in. All its datums have to be written, because one can name a later one.
    pub(super) fn bring(&self, written: &Written) -> Result<(), Refusal> {
        let own = written.recording.view;
        // The replacements that are in other views than the capture, and all entries that are in some view.
        let (mut others, mut entries) = (HashMap::new(), vec![]);
        for datum in written.datums.iter().filter(|datum| datum.id != written.recording.id) {
            let replaced: Vec<Id> = taking_the_place_of(&datum.links).collect();
            if !replaced.is_empty() {
                let all = views_of(own, &replaced, |one| self.views_with(one))?;
                let mut keep = self.file.prepare_cached("insert into taken_over values (?, ?)")?;
                let all: Vec<Id> = all.into_iter().filter(|view| Some(*view) != own).collect();
                for view in &all {
                    keep.execute([stored(datum.id), stored(*view)])?;
                }
                if own.is_some() || !all.is_empty() {
                    entries.push(datum.id);
                }
                if !all.is_empty() {
                    others.insert(datum.id, (Keys::of(datum), replaced, all));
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
        let mut keep = self.file.prepare_cached("insert into brought values (?, ?, ?, ?)")?;
        let mut way_back = self
            .file
            .prepare_cached("insert or ignore into brought_other values (?, ?)")?;
        let mut note = |view: Id, entry: Id, brings: &[Brings]| -> Result<(), Refusal> {
            for one in brings {
                keep.execute(row(view, entry, *one))?;
                way_back.execute([stored(one.thing), stored(view)])?;
            }
            Ok(())
        };
        for (entry, brings) in brought {
            if let Some(view) = own {
                note(view, entry, &brings)?;
            }
            let Some((keys, replaced, views)) = others.get(&entry) else {
                continue;
            };
            for view in views {
                let over = brought_over(keys, &brings, |thing| self.brought_before(*view, thing, replaced))?;
                note(*view, entry, &over)?;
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
