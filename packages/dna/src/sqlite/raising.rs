//! Gives a store of an older DNA the views of today (D224). That DNA wrote no view into what it recorded, and took a view for
//! a list of authors. So whom each view included, from when to when, is worked out once, and kept beside the datums. Nothing
//! that was recorded is changed.

use super::{
    checking::{Keyed, Marked},
    number, number_if_any, packed,
    stored::stored,
    Sqlite,
};
use crate::{
    ask::{newest::can_list_apart, Before, Network, Refusal},
    datum::{vocabulary as v, Id, Recording},
};
use rusqlite::{params, OptionalExtension};
use std::collections::BTreeSet;

/// Since form 8. `before` has the last recording of the older DNA. `brought_before` says of the entries up to it what `brought`
/// says of later ones, by who recorded them. `included_before` has whom a view included, from the recording `since` on and no
/// more with the recording `until`. `without_effect` has what was said of a view and does nothing there (R1273). `apart` has
/// what a list of the newest can give though no entry brings it in by itself.
pub(super) const TABLES: &str = "
create table before (last integer not null);
create table brought_before (author integer, datum integer, source integer, history integer not null, primary key (author, datum, source)) without rowid;
create table brought_before_other (datum integer, author integer, primary key (datum, author)) without rowid;
create table included_before (view integer, author integer, since integer, until integer, primary key (view, author, since)) without rowid;
create table without_effect (view integer, datum integer, primary key (view, datum)) without rowid;
create table apart (datum integer primary key);
";

impl Sqlite {
    /// Works out all of it again, also what a store of form 7 had already, because a correction of an older entry can be there.
    pub(super) fn raise_views(&self) -> Result<(), Refusal> {
        let Some(last) = self.last()? else { return Ok(()) };
        self.file
            .execute("insert into before (last) values (?)", [stored(last.id)])?;
        self.last_before.set(None);
        self.file
            .execute_batch("delete from brought; delete from brought_other; delete from view_name;")?;
        self.name_views()?;
        for view in self.old_views()? {
            let before = Before::of(self, view, last.id)?;
            let mut keep = self
                .file
                .prepare_cached("insert or ignore into included_before values (?, ?, ?, ?)")?;
            for one in &before.included {
                let until = one.until.map(stored);
                keep.execute(params![stored(view), stored(one.datum), stored(one.since), until])?;
            }
            let mut keep = self.file.prepare_cached("insert into without_effect values (?, ?)")?;
            for id in &before.without_effect {
                keep.execute([stored(view), stored(*id)])?;
            }
        }
        let keyed = self.keyed()?;
        self.every_row(&keyed, &mut |of, thing, entry, only_for_history| {
            self.keep_row(of, thing, entry, only_for_history)
        })
    }

    /// Everything that somebody called a view up to the last recording of the older DNA.
    pub(super) fn old_views(&self) -> Result<BTreeSet<Id>, Refusal> {
        let Some(last) = self.last_before_views()? else {
            return Ok(BTreeSet::new());
        };
        let mut views = BTreeSet::new();
        for (_, typing) in self.attached(v::VIEW, Some(v::TYPE))? {
            if typing <= last {
                views.extend(self.find(typing)?.and_then(|datum| datum.one(v::TYPED)));
            }
        }
        views.retain(|view| !view.is_vocabulary());
        Ok(views)
    }

    /// Which datums say something of others, and of which something is said.
    fn keyed(&self) -> Result<Keyed, Refusal> {
        let last: Option<i64> = self
            .file
            .query_row("select max(id) from recording", [], |row| row.get(0))?;
        let room = || Marked::with_room(last.unwrap_or(0) as usize);
        let mut keyed = Keyed {
            sayings: room(),
            replacing: room(),
            named: room(),
        };
        let mut find = self.file.prepare("select id, links from datum where links <> x''")?;
        let mut rows = find.query([])?;
        while let Some(row) = rows.next()? {
            let id = number(row, 0)?;
            let links = packed::unpack(row.get_ref(1)?.as_blob().unwrap_or_default());
            let links = links.ok_or_else(|| Refusal::Damaged(format!("datum {id} cannot be read")))?;
            keyed.note(id, &links);
            if can_list_apart(&links) {
                self.keep_apart(id)?;
            }
        }
        Ok(keyed)
    }

    pub(super) fn find_last_before(&self) -> Result<Option<Id>, Refusal> {
        if let Some(known) = self.last_before.get() {
            return Ok(known);
        }
        let mut find = self.file.prepare_cached("select last from before")?;
        let last = find.query_row([], |row| number_if_any(row, 0)).optional()?.flatten();
        self.last_before.set(Some(last));
        Ok(last)
    }

    pub(super) fn find_included_before(&self, view: Id, at: Id) -> Result<Vec<Id>, Refusal> {
        if self.find_last_before()?.is_none() {
            return Ok(vec![]);
        }
        let mut find = self.file.prepare_cached(
            "select distinct author from included_before where view = ?1 and since <= ?2 and (until is null or until > ?2)",
        )?;
        let found = find.query_map([stored(view), stored(at)], |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    pub(super) fn find_without_effect(&self, view: Id) -> Result<Vec<Id>, Refusal> {
        if self.find_last_before()?.is_none() {
            return Ok(vec![]);
        }
        let mut find = self
            .file
            .prepare_cached("select datum from without_effect where view = ?")?;
        let found = find.query_map([stored(view)], |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    /// Whether an older DNA made this recording for an erasure. Its record is the only datum of it.
    pub(super) fn is_old_erasure(&self, recording: &Recording) -> Result<bool, Refusal> {
        let crate::datum::Kind::Minted(number) = recording.id.kind() else {
            return Ok(false);
        };
        let Some(record) = Id::minted(number - 1) else {
            return Ok(false);
        };
        Ok(self
            .links(record)?
            .is_some_and(|links| links.iter().any(|link| link.role == v::ERASED)))
    }
}
