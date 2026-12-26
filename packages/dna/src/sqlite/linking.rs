//! Which of the datums that connect one are plain, told of a hundred thousand of them at once.

use super::{number, packed, stored::stored, Sqlite, DROPPED, HELD_EMPTY, NO_FIELD, SEVERAL_FIELDS};
use crate::{
    ask::{Linking, Made, Network, Refusal, Which},
    datum::{vocabulary as v, Id, Link},
};
use rusqlite::types::{Value, ValueRef};
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

/// What a datum connects in one of these roles bears on whether the datum holds.
const OWN: [Id; 4] = [v::REPLACES, v::STARTS_AT, v::ENDS_AT, v::CLAIMED_IN];
/// What is connected in one of these roles may not hold because of it. The last one is of a merge.
const BEARING: [Id; 5] = [v::WITHDRAWS, v::REPLACES, v::REMOVES, v::FOLLOWS, v::DUPLICATE];

/// Holds only the datums that something bears on, and those that a datum of several fields connects. Like `derivation`,
/// it needs no later form.
pub(super) fn index() -> String {
    format!(
        "create index if not exists bearing on attached (role, target) where {}",
        bears()
    )
}

/// Written the same in the index and in each question, because SQLite uses such an index only when it can tell that it
/// fits.
fn bears() -> String {
    format!("(role in ({}) or field = {SEVERAL_FIELDS})", roles())
}

fn roles() -> String {
    BEARING.map(|role| stored(role).to_string()).join(", ")
}

/// So many datums are read one by one without a look at whether there is a quicker way.
const FEW: usize = 1000;

/// Whether what connects a datum in this role is, but for a few, of the kind that the question leaves out, such as the
/// recordings of a person and the memberships of a set. Those few are looked for among what is loose.
fn leaves_out_most(role: Id, which: Which) -> bool {
    match which {
        Which::Not(Made::Fact) => role != v::SUBJECT,
        // Nearly all of these are facts.
        Which::Not(Made::Held) => ![v::FIELD, v::STARTS_AT, v::ENDS_AT].contains(&role),
        Which::Not(_) => true,
        Which::Only(_) => false,
    }
}

impl Sqlite {
    /// The datums that connect one in a role and are of these kinds, when most are of another. `None` when the question is
    /// no such one.
    pub(super) fn find_the_few(&self, to: Id, role: Id, which: Which) -> Result<Option<Vec<Id>>, Refusal> {
        if !leaves_out_most(role, which) {
            return Ok(None);
        }
        let mut find = self
            .file
            .prepare_cached("select datum from attached where target = ? and role = ? limit ?")?;
        let limit = i64::try_from(FEW + 1).unwrap_or(i64::MAX);
        let mut found: Vec<Id> = find
            .query_map([stored(to), stored(role), limit], |row| number(row, 0))?
            .collect::<Result<_, _>>()?;
        if found.len() > FEW {
            found = self.find_loose(Link { role, to })?;
            // A fact is never loose, and names a field, so it is found by that.
            if which.takes(Made::Fact) {
                let mut facts = self.file.prepare_cached(
                    "select datum from attached where target = ?1 and role = ?2 and field < 0
                     union all select datum from attached where target = ?1 and role = ?2 and field > 0",
                )?;
                for fact in facts.query_map([stored(to), stored(role)], |row| number(row, 0))? {
                    found.push(fact?);
                }
            }
        }
        let mut kept = vec![];
        for id in found {
            if self.find(id)?.is_some_and(|datum| which.takes(Made::of_datum(&datum))) {
                kept.push(id);
            }
        }
        Ok(Some(kept))
    }

    pub(super) fn find_linking(
        &self,
        to: Id,
        role: Id,
        most: usize,
        which: Option<Which>,
    ) -> Result<(Vec<Linking>, bool), Refusal> {
        if let Some(few) = which
            .map(|which| self.find_the_few(to, role, which))
            .transpose()?
            .flatten()
        {
            let not_plain = |datum| Linking {
                datum,
                by: None,
                is_plain: false,
            };
            return Ok((few.into_iter().map(not_plain).collect(), true));
        }
        // `left join` keeps the order: what connects the datum first, each then read by its identity. A recording connects
        // who made it, and why, and is in a table of its own.
        let in_run = match which {
            Some(Which::Not(Made::Fact)) => format!("and attached.field = {NO_FIELD}"),
            _ => String::new(),
        };
        let mut find = self.file.prepare_cached(&format!(
            "select attached.datum, datum.links, datum.kind
             from attached left join datum on datum.id = attached.datum
             where attached.target = ? and attached.role = ? {in_run} limit ?"
        ))?;
        let limit = i64::try_from(most.saturating_add(1)).unwrap_or(i64::MAX);
        let mut rows = find.query([stored(to), stored(role), limit])?;
        let mut found: Vec<Linking> = vec![];
        let mut looked_at = 0;
        // The thing and the field of each that is a fact.
        let mut facts: Vec<(usize, i64, i64)> = vec![];
        while let Some(row) = rows.next()? {
            looked_at += 1;
            if looked_at > most {
                break;
            }
            let datum = number(row, 0)?;
            if row.get_ref(1)? == ValueRef::Null {
                if which.is_none_or(|which| which.takes(Made::Held)) {
                    found.push(Linking {
                        datum,
                        by: None,
                        is_plain: false,
                    });
                }
                continue;
            }
            let links = row.get_ref(1)?.as_blob().ok().and_then(packed::unpack);
            let links = links.ok_or_else(|| Refusal::Damaged(format!("datum {datum} cannot be read")))?;
            let kind: i64 = row.get(2)?;
            if which.is_some_and(|which| !which.takes(Made::of(&links, kind == HELD_EMPTY))) {
                continue;
            }
            let mut is_plain = kind != DROPPED;
            let mut fact = [None; 2];
            for link in &links {
                is_plain &= !OWN.contains(&link.role);
                if let Some(at) = [v::SUBJECT, v::FIELD].iter().position(|role| *role == link.role) {
                    is_plain &= fact[at].is_none();
                    fact[at] = Some(stored(link.to));
                }
            }
            if let ([Some(thing), Some(field)], true) = (fact, is_plain) {
                facts.push((found.len(), thing, field));
            }
            found.push(Linking {
                datum,
                by: None,
                is_plain,
            });
        }
        let borne_on = self.borne_on(found.len())?;
        for one in &mut found {
            one.is_plain = one.is_plain && !borne_on.has(stored(one.datum))?;
        }
        let mut things: HashMap<i64, Vec<Value>> = HashMap::new();
        for (at, thing, field) in &facts {
            found[*at].is_plain = found[*at].is_plain && !borne_on.has(*thing)?;
            things.entry(*field).or_default().push((*thing).into());
        }
        drop(borne_on);
        // Whether something else says the same field of a thing.
        let mut others = self.file.prepare_cached(&format!(
            "select value from rarray(?) where exists (
                 select 1 from attached where target = value and role = {} and field = ? limit 1 offset 1)",
            stored(v::SUBJECT)
        ))?;
        let mut crowded = HashSet::new();
        for (field, things) in things {
            for thing in others.query_map((Rc::new(things), field), |row| row.get::<_, i64>(0))? {
                crowded.insert((thing?, field));
            }
        }
        for (at, thing, field) in facts {
            found[at].is_plain &= crowded.is_empty() || !crowded.contains(&(thing, field));
        }
        self.tell_authors(&mut found)?;
        Ok((found, looked_at <= most))
    }

    /// What something bears on, for a question about so many datums.
    fn borne_on(&self, asked: usize) -> Result<BorneOn<'_>, Refusal> {
        let most = asked.max(1000);
        let sql = format!("select target from attached where {} limit ?", bears());
        let mut find = self.file.prepare_cached(&sql)?;
        let all = find.query_map([i64::try_from(most).unwrap_or(i64::MAX)], |row| row.get(0))?;
        let all: Vec<i64> = all.collect::<Result<_, _>>()?;
        let sql = format!(
            "select datum from attached where {} and role = {}",
            bears(),
            stored(v::DUPLICATE)
        );
        let mut find = self.file.prepare_cached(&sql)?;
        let mut merged = HashSet::new();
        for merge in find.query_map([], |row| number(row, 0))? {
            let merge = self.find(merge?)?;
            merged.extend(merge.iter().flat_map(|merge| merge.all(v::OF)).map(stored));
        }
        Ok(BorneOn {
            store: self,
            all: (all.len() < most).then(|| all.into_iter().collect()),
            merged,
        })
    }

    fn tell_authors(&self, found: &mut [Linking]) -> Result<(), Refusal> {
        let ids = || found.iter().map(|one| one.datum);
        let (Some(first), Some(last)) = (ids().min(), ids().max()) else {
            return Ok(());
        };
        // Often one author recorded them all. To see that is quicker than to look each up, unless they lie far apart.
        let far = i64::try_from(found.len()).unwrap_or(i64::MAX).saturating_mul(20);
        if stored(last) - stored(first) <= far {
            let mut find = self.file.prepare_cached(
                "select min(by), max(by) from recording
                 where id >= ?1 and id <= (select id from recording where id >= ?2 order by id limit 1)",
            )?;
            let run = [stored(first), stored(last)];
            let (one, other) = find.query_row(run, |row| Ok((number(row, 0)?, number(row, 1)?)))?;
            if one == other {
                found.iter_mut().for_each(|found| found.by = Some(one));
                return Ok(());
            }
        }
        let mut find = self
            .file
            .prepare_cached("select by from recording where id >= ? order by id limit 1")?;
        for one in found {
            one.by = Some(find.query_row([stored(one.datum)], |row| number(row, 0))?);
        }
        Ok(())
    }
}

/// What something bears on. When it is little, it is read at once, and otherwise asked for one by one.
struct BorneOn<'s> {
    store: &'s Sqlite,
    all: Option<HashSet<i64>>,
    /// What something else was merged into.
    merged: HashSet<i64>,
}

impl BorneOn<'_> {
    fn has(&self, datum: i64) -> Result<bool, Refusal> {
        let is_in = |all: &HashSet<i64>| !all.is_empty() && all.contains(&datum);
        if is_in(&self.merged) {
            return Ok(true);
        }
        if let Some(all) = &self.all {
            return Ok(is_in(all));
        }
        let (roles, subject) = (roles(), stored(v::SUBJECT));
        let mut find = self.store.file.prepare_cached(&format!(
            "select 1 from attached where target = ?1 and role in ({roles})
             union all select 1 from attached where target = ?1 and role = {subject} and field = {SEVERAL_FIELDS}"
        ))?;
        Ok(find.exists([datum])?)
    }
}
