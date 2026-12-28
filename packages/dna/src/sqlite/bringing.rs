//! What each entry can bring into a view, kept so that a question finds it from the thing or from the view (D181).
//!
//! What it is about, and which views it is in, is for `ask::inside` to say. A row is written with the entry and never
//! changed after it. It says where to look, and not what holds.

use super::{number, packed, stored::stored, Sqlite};
use crate::{
    ask::{
        inside::{brought_by, replaced_in, rests, EntriesOf, Keys, KeysOf, Said},
        name_of_view,
        newest::can_list_apart,
        view_made_by, Network, Refusal,
    },
    capture::Written,
    datum::{vocabulary as v, Datum, Id, Link},
};
use rusqlite::{params, OptionalExtension};
use std::collections::{BTreeSet, HashMap, HashSet};

/// Since form 7. `source` is the entry that brings `datum` into `view`. With `history`, it does so only for a question that
/// asks for history. `brought_other` is the way back from a thing to the views. An entry that
/// replaces one of another view has rows there too. No row says that a recording is in its own view, since the recording does. `view_name` has the text of each view, by the entry that makes it one.
pub(super) const TABLES: &str = "
create table brought (view integer, datum integer, source integer, history integer not null, primary key (view, datum, source)) without rowid;
create table brought_other (datum integer, view integer, primary key (datum, view)) without rowid;
create table view_name (entry integer primary key, view integer not null, text text not null);
create index view_called on view_name (text);
";

/// The recordings of an earlier form name no view, so nothing is worked out for them.
pub(super) const COLUMN: &str = "alter table recording add column view integer";

impl Sqlite {
    /// The view that an entry makes one, with its text.
    pub(super) fn named_by(&self, entry: &Datum) -> Result<Option<(Id, String)>, Refusal> {
        let Some(view) = view_made_by(self, entry)? else {
            return Ok(None);
        };
        Ok(name_of_view(self, view)?.map(|text| (view, text)))
    }

    /// Notes the name of what the entry makes a view, so that it is found by it. Its text never changes, and can be erased.
    pub(super) fn name_view(&self, entry: &Datum) -> Result<(), Refusal> {
        if let Some((view, text)) = self.named_by(entry)? {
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

    /// What a datum names. Its content is not read.
    pub(super) fn links(&self, id: Id) -> Result<Option<Vec<Link>>, Refusal> {
        if id.is_vocabulary() {
            return Ok(Some(vec![]));
        }
        let mut find = self.file.prepare_cached("select links from datum where id = ?")?;
        let links: Option<Vec<u8>> = find.query_row([stored(id)], |row| row.get(0)).optional()?;
        match links {
            Some(links) => match packed::unpack(&links) {
                Some(links) => Ok(Some(links)),
                None => Err(Refusal::Damaged(format!("datum {id} cannot be read"))),
            },
            // A recording is in a table of its own.
            None => Ok(self.find(id)?.map(|datum| datum.links)),
        }
    }

    pub(super) fn keys(&self, id: Id) -> Result<Option<Keys>, Refusal> {
        Ok(self.links(id)?.map(|links| Keys::among(&links)))
    }

    /// What an entry says in each view that it is in. `known` has that of others that replaced something, and gets it.
    pub(super) fn said<'k>(
        &self,
        entry: Id,
        known: &'k mut HashMap<Id, Said>,
        keys_of: &mut KeysOf<'_>,
    ) -> Result<Option<&'k Said>, Refusal> {
        let mut does_rest: HashMap<Id, bool> = HashMap::new();
        let (mut found, mut open) = (HashMap::new(), vec![entry]);
        while let Some(one) = open.pop() {
            if known.contains_key(&one) || found.contains_key(&one) {
                continue;
            }
            if let Some(links) = self.links(one)? {
                open.extend(replaced_in(&links));
                found.insert(one, links);
            }
        }
        // What replaces something is recorded after it, and has the greater identity.
        for one in found.keys().copied().collect::<BTreeSet<Id>>() {
            let own = match one.is_vocabulary() {
                true => None,
                false => self
                    .recording(one)?
                    .map(|recording| self.entries_of(&recording))
                    .transpose()?
                    .flatten(),
            };
            let links = &found[&one];
            let before: Vec<&Said> = replaced_in(links).filter_map(|old| known.get(&old)).collect();
            let said = Said::of(one, links, own, &before, &mut |id| {
                if let Some(does) = does_rest.get(&id) {
                    return Ok(*does);
                }
                let does = rests(id, keys_of)?;
                does_rest.insert(id, does);
                Ok(does)
            })?;
            known.insert(one, said);
        }
        // There are many that replaced nothing, and each is found again at once.
        for (one, links) in &found {
            if *one != entry && replaced_in(links).next().is_none() {
                known.remove(one);
            }
        }
        Ok(known.get(&entry))
    }

    /// Notes what the entries of a capture bring in. All its datums have to be written, because one can name a later one.
    pub(super) fn bring(&self, written: &Written) -> Result<(), Refusal> {
        for datum in written.datums.iter().filter(|datum| can_list_apart(&datum.links)) {
            self.keep_apart(datum.id)?;
        }
        // Facts of one capture are mostly about the same few things.
        let mut known: HashMap<Id, Option<Keys>> = HashMap::new();
        let mut keys_of = |id: Id| {
            if let Some(keys) = known.get(&id) {
                return Ok(keys.clone());
            }
            let keys = self.keys(id)?;
            known.insert(id, keys.clone());
            Ok(keys)
        };
        let own = self.entries_of(&written.recording)?;
        let (mut views, mut entries, mut said) = (vec![], vec![], HashMap::new());
        for datum in written.datums.iter().filter(|datum| datum.id != written.recording.id) {
            if replaced_in(&datum.links).next().is_some() {
                let said = self.said(datum.id, &mut said, &mut keys_of)?;
                for (view, says) in said.into_iter().flat_map(Said::keys) {
                    views.push(view);
                    entries.push((datum.id, says));
                }
            } else if let Some(view) = own {
                views.push(view);
                entries.push((datum.id, vec![Keys::of(datum)]));
            }
        }
        if entries.is_empty() {
            return Ok(());
        }
        let brought = brought_by(&entries, &mut keys_of)?;
        for ((view, (entry, _)), things) in views.iter().zip(&entries).zip(brought) {
            // A word is in every view.
            for (thing, only_for_history) in things.into_iter().filter(|(thing, _)| !thing.is_vocabulary()) {
                self.keep_row(*view, thing, *entry, only_for_history)?;
            }
        }
        Ok(())
    }

    pub(super) fn keep_row(&self, of: EntriesOf, thing: Id, entry: Id, only_for_history: bool) -> Result<(), Refusal> {
        let (keep, way_back) = match of {
            EntriesOf::View(_) => (
                "insert into brought values (?, ?, ?, ?)",
                "insert or ignore into brought_other values (?, ?)",
            ),
            EntriesOf::Author(_) => (
                "insert into brought_before values (?, ?, ?, ?)",
                "insert or ignore into brought_before_other values (?, ?)",
            ),
        };
        let row = row(of, thing, entry, only_for_history);
        self.file.prepare_cached(keep)?.execute(row)?;
        self.file.prepare_cached(way_back)?.execute([row[1], row[0]])?;
        Ok(())
    }

    pub(super) fn find_sources(
        &self,
        of: EntriesOf,
        thing: Id,
        for_history: bool,
        before: Id,
        most: usize,
    ) -> Result<Vec<Id>, Refusal> {
        let mut find = self.file.prepare_cached(match of {
            EntriesOf::View(_) => {
                "select source from brought where view = ? and datum = ? and source < ? and history <= ?
                 order by source desc limit ?"
            }
            EntriesOf::Author(_) => {
                "select source from brought_before where author = ? and datum = ? and source < ? and history <= ?
                 order by source desc limit ?"
            }
        })?;
        let asked = params![under(of), stored(thing), stored(before), for_history, limit(most)];
        let found = find.query_map(asked, |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    pub(super) fn find_brought_into(&self, thing: Id, most: usize) -> Result<Vec<EntriesOf>, Refusal> {
        let mut find = self
            .file
            .prepare_cached("select view from brought_other where datum = ? limit ?")?;
        let found = find.query_map([stored(thing), limit(most)], |row| number(row, 0).map(EntriesOf::View))?;
        let mut found: Vec<EntriesOf> = found.collect::<Result<_, _>>()?;
        if self.find_last_before()?.is_some() && found.len() < most {
            let mut find = self
                .file
                .prepare_cached("select author from brought_before_other where datum = ? limit ?")?;
            let asked = [stored(thing), limit(most - found.len())];
            let old = find.query_map(asked, |row| number(row, 0).map(EntriesOf::Author))?;
            found.extend(old.collect::<Result<Vec<_>, _>>()?);
        }
        Ok(found)
    }

    /// Goes from one thing to the next, so one that a hundred thousand entries bring in takes no longer than another.
    pub(super) fn find_newest_in(
        &self,
        of: EntriesOf,
        for_history: bool,
        before: Id,
        most: usize,
    ) -> Result<Vec<Id>, Refusal> {
        let mut find = self.file.prepare_cached(match of {
            EntriesOf::View(_) => {
                "with recursive thing (id) as (
                     select (select max(datum) from brought where view = ?1 and datum < ?2)
                     union all
                     select (select max(datum) from brought where view = ?1 and datum < thing.id) from thing where thing.id is not null
                 )
                 select id from thing where id is not null
                     and exists (select 1 from brought where view = ?1 and datum = thing.id and history <= ?3) limit ?4"
            }
            EntriesOf::Author(_) => {
                "with recursive thing (id) as (
                     select (select max(datum) from brought_before where author = ?1 and datum < ?2)
                     union all
                     select (select max(datum) from brought_before where author = ?1 and datum < thing.id) from thing where thing.id is not null
                 )
                 select id from thing where id is not null
                     and exists (select 1 from brought_before where author = ?1 and datum = thing.id and history <= ?3) limit ?4"
            }
        })?;
        let asked = params![under(of), stored(before), for_history, limit(most)];
        let found = find.query_map(asked, |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    /// One question for all of them takes a third of the time of one for each.
    pub(super) fn find_which_stand_alone(&self, ids: &BTreeSet<Id>) -> Result<HashSet<Id>, Refusal> {
        let ids: Vec<String> = ids.iter().map(|id| stored(*id).to_string()).collect();
        let mut find = self.file.prepare_cached(
            "select value from json_each(?1) where exists (select 1 from datum where id = value and links = x'')
                 and not exists (select 1 from attached where target = value and role = ?2)
                 and not exists (select 1 from attached where target = value and role = ?3)
                 and not exists (select 1 from attached where target = value and role = ?4)",
        )?;
        let roles = [v::REPLACES, v::DUPLICATE, v::OF].map(stored);
        let asked = params![format!("[{}]", ids.join(",")), roles[0], roles[1], roles[2]];
        let found = find.query_map(asked, |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    /// Reads the memberships of a list in one go, because it can be long.
    pub(super) fn find_ever_on(&self, list: Id) -> Result<Vec<(Id, Id)>, Refusal> {
        let mut find = self.file.prepare_cached(
            "select datum.id, links from attached join datum on datum.id = attached.datum
             where target = ? and role = ? order by datum.id",
        )?;
        let (mut found, mut rows) = (vec![], find.query([stored(list), stored(v::SET)])?);
        while let Some(row) = rows.next()? {
            let membership = number(row, 0)?;
            let links = packed::unpack(row.get_ref(1)?.as_blob().unwrap_or_default());
            let links = links.ok_or_else(|| Refusal::Damaged(format!("datum {membership} cannot be read")))?;
            let members = links.iter().filter(|link| link.role == v::MEMBER);
            found.extend(members.map(|link| (link.to, membership)));
        }
        found.dedup();
        Ok(found)
    }
}

fn limit(most: usize) -> i64 {
    i64::try_from(most).unwrap_or(i64::MAX)
}

fn under(of: EntriesOf) -> i64 {
    match of {
        EntriesOf::View(id) | EntriesOf::Author(id) => stored(id),
    }
}

/// A row of `brought`, or of `brought_before`.
pub(super) fn row(of: EntriesOf, thing: Id, entry: Id, only_for_history: bool) -> [i64; 4] {
    [under(of), stored(thing), stored(entry), only_for_history.into()]
}
