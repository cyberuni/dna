//! What each entry can bring into a view, and what is on each list, kept so that a question finds it from the thing or from
//! the view (D181, D190).
//!
//! What it is about, and which views it is in, is for `ask::inside` to say. A row is written with the entry and never
//! changed after it. It says where to look, and not what holds.

use super::{number, packed, stored::stored, Sqlite};
use crate::{
    ask::{
        inside::{brought_by, brought_over, taking_the_place_of, views_of, Brings, Keys, KeysOf},
        Holder, Network, Refusal,
    },
    capture::Written,
    datum::{vocabulary as v, Datum, Id, Link},
};
use rusqlite::{params_from_iter, OptionalExtension};
use std::collections::{BTreeSet, HashMap};

/// Since form 7. `source` is the entry that brings `datum` into `view`. With `history`, it does so only for a question that
/// asks for history. `brought_other` is the way back from a thing to the views. `taken_over` has the views that an entry is
/// in beside its own, because it replaced one that is in them.
pub(super) const TABLES: &str = "
create table brought (view integer, datum integer, source integer, history integer not null, primary key (view, datum, source)) without rowid;
create table brought_other (datum integer, view integer, primary key (datum, view)) without rowid;
create table taken_over (datum integer, view integer, primary key (datum, view)) without rowid;
";

/// Each member of a list, with the membership that puts it there. The entries of a list lie by their memberships in `attached`,
/// so without this the newest members of a long list would be found only by reading all of it. With `saying`, the member is
/// itself about something, which a view that includes the list then has. No row is for a word.
const LISTED: &str = "
create table listed (list integer, member integer, membership integer, saying integer not null, primary key (list, member, membership)) without rowid;
create index saying_listed on listed (list, membership) where saying;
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
        // Facts of one capture are mostly about the same few things.
        let mut known: HashMap<Id, Option<Keys>> = HashMap::new();
        for datum in &written.datums {
            known.insert(datum.id, Some(Keys::of(datum)));
        }
        let mut keys_of = |id: Id| {
            if let Some(keys) = known.get(&id) {
                return Ok(keys.clone());
            }
            let keys = self.keys(id)?;
            known.insert(id, keys.clone());
            Ok(keys)
        };
        for datum in &written.datums {
            self.list(datum, &mut keys_of)?;
        }
        if entries.is_empty() {
            return Ok(());
        }
        let brought = brought_by(&entries, &mut keys_of)?;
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

    /// Notes what a membership puts on its lists.
    fn list(&self, membership: &Datum, keys_of: &mut KeysOf<'_>) -> Result<(), Refusal> {
        let mut rows = vec![];
        listed(membership.id, &membership.links, keys_of, |row| rows.push(row))?;
        if !rows.is_empty() {
            let mut keep = self
                .file
                .prepare_cached("insert or ignore into listed values (?, ?, ?, ?)")?;
            for row in rows {
                keep.execute(row)?;
            }
        }
        Ok(())
    }

    /// A store that was made without the table of the lists gets it, with all that is on them.
    pub(super) fn set_up_lists(&self) -> Result<(), Refusal> {
        let is_there = "select exists (select 1 from sqlite_schema where type = 'table' and name = 'listed')";
        if self.file.query_row(is_there, [], |row| row.get(0))? {
            return Ok(());
        }
        self.file.execute_batch(LISTED)?;
        let mut find = self.file.prepare("select distinct datum from place")?;
        for membership in find.query_map([], |row| number(row, 0))? {
            if let Some(membership) = self.find(membership?)? {
                self.list(&membership, &mut |id| self.keys(id))?;
            }
        }
        Ok(())
    }

    pub(super) fn find_sources(
        &self,
        holder: Holder,
        datum: Id,
        for_history: bool,
        before: Id,
        most: usize,
    ) -> Result<Vec<Id>, Refusal> {
        let (of, sql) = match holder {
            Holder::View(view) => (
                view,
                "select source from brought where view = ?1 and datum = ?2 and source < ?3 and history <= ?5
                 order by source desc limit ?4",
            ),
            Holder::List(list) => (
                list,
                "select membership from listed where list = ?1 and member = ?2 and membership < ?3
                 order by membership desc limit ?4",
            ),
        };
        let mut asked = vec![stored(of), stored(datum), stored(before), limit(most)];
        if let Holder::View(_) = holder {
            asked.push(for_history.into());
        }
        let mut find = self.file.prepare_cached(sql)?;
        let found = find.query_map(params_from_iter(asked), |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    pub(super) fn find_views_of(&self, thing: Id, most: usize) -> Result<Vec<Id>, Refusal> {
        let mut find = self
            .file
            .prepare_cached("select view from brought_other where datum = ? limit ?")?;
        let found = find.query_map([stored(thing), limit(most)], |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    /// Goes from one thing to the next, so one that a hundred thousand entries bring in takes no longer than another.
    pub(super) fn find_newest_in(
        &self,
        holder: Holder,
        for_history: bool,
        before: Id,
        most: usize,
    ) -> Result<Vec<Id>, Refusal> {
        let (of, sql) = match holder {
            Holder::View(view) => (
                view,
                "with recursive thing (id) as (
                     select (select max(datum) from brought where view = ?1 and datum < ?2)
                     union all
                     select (select max(datum) from brought where view = ?1 and datum < thing.id) from thing where thing.id is not null
                 )
                 select id from thing where id is not null
                     and exists (select 1 from brought where view = ?1 and datum = thing.id and history <= ?4) limit ?3",
            ),
            Holder::List(list) => (
                list,
                "with recursive thing (id) as (
                     select (select max(member) from listed where list = ?1 and member < ?2)
                     union all
                     select (select max(member) from listed where list = ?1 and member < thing.id) from thing where thing.id is not null
                 )
                 select id from thing where id is not null
                     and exists (select 1 from listed where list = ?1 and member = thing.id and not saying) limit ?3",
            ),
        };
        let mut find = self.file.prepare_cached(sql)?;
        let mut asked = vec![stored(of), stored(before), limit(most)];
        if let Holder::View(_) = holder {
            asked.push(for_history.into());
        }
        let found = find.query_map(params_from_iter(asked), |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    pub(super) fn find_sayings_on(&self, list: Id) -> Result<Vec<Id>, Refusal> {
        let mut find = self.file.prepare_cached(
            "select distinct membership from listed indexed by saying_listed where list = ? and saying order by membership",
        )?;
        let found = find.query_map([stored(list)], |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }
}

fn limit(most: usize) -> i64 {
    i64::try_from(most).unwrap_or(i64::MAX)
}

/// The rows of `listed` that a datum gives, each once.
pub(super) fn listed(
    id: Id,
    links: &[Link],
    keys_of: &mut KeysOf<'_>,
    mut add: impl FnMut([i64; 4]),
) -> Result<(), Refusal> {
    let named = |role: Id| -> Vec<Id> {
        let named: BTreeSet<Id> = links
            .iter()
            .filter(|link| link.role == role)
            .map(|link| link.to)
            .collect();
        named.into_iter().collect()
    };
    // Most are no membership.
    if !links.iter().any(|link| link.role == v::SET) {
        return Ok(());
    }
    let lists = named(v::SET);
    for member in named(v::MEMBER).into_iter().filter(|member| !member.is_vocabulary()) {
        let is_saying = keys_of(member)?.is_some_and(|keys| keys.is_saying());
        for list in &lists {
            add([stored(*list), stored(member), stored(id), is_saying.into()]);
        }
    }
    Ok(())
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
