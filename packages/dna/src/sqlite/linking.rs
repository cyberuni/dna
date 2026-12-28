//! Which of the datums that connect one are plain, told of a hundred thousand of them at once.

use super::{number, packed, stored::stored, Sqlite, DROPPED, HELD_EMPTY, NO_FIELD, SEVERAL_FIELDS};
use crate::{
    ask::{Linking, Made, Network, Refusal, Which},
    datum::{vocabulary as v, Id, Link},
};
use rusqlite::{
    types::{Value, ValueRef},
    Row,
};
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::Arc,
};

/// What a datum connects in one of these roles bears on whether the datum holds.
pub(super) const OWN: [Id; 4] = [v::REPLACES, v::STARTS_AT, v::ENDS_AT, v::CLAIMED_IN];
/// What is connected in one of these roles may not hold because of it. The last one is of a merge.
const BEARING: [Id; 5] = [v::WITHDRAWS, v::REPLACES, v::REMOVES, v::FOLLOWS, v::DUPLICATE];

/// What a fact, a membership or an alias tells of.
const TELLS_OF: [Id; 5] = [v::SUBJECT, v::MEMBER, v::SET, v::OF, v::TYPED];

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

/// The entries that connect a datum in a role lie in two parts: those of the datums that name a field, and the others.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Entries {
    WithField,
    WithoutField,
}

impl Entries {
    /// SQLite finds one side of `NO_FIELD` at once, and both in one condition only by going through what is between.
    fn runs(self) -> &'static [&'static str] {
        match self {
            Entries::WithField => &["field < 0", "field > 0"],
            Entries::WithoutField => &["field = 0"],
        }
    }

    pub(super) fn has(self, field: i64) -> bool {
        (field == NO_FIELD) == (self == Entries::WithoutField)
    }
}

/// A part of the entries that need not be read, because nearly all in it are of a kind that the question leaves out.
pub(super) struct PassedOver {
    pub entries: Entries,
    /// The datums of that part that the question takes in.
    pub but: Vec<Id>,
}

/// The part in which nearly all are of the kind that the question leaves out, if there is one. A fact names a field. A
/// membership and what DNA holds itself, such as the recordings of a person, seldom do.
fn mostly_left_out(role: Id, which: Which) -> Option<Entries> {
    let is_of_a_set = [v::MEMBER, v::SET].contains(&role);
    match which {
        Which::Not(Made::Fact) => Some(Entries::WithField),
        Which::Only(Made::Fact) => Some(Entries::WithoutField),
        Which::Not(Made::Membership) if is_of_a_set => Some(Entries::WithoutField),
        // The other datums that have only the two links of a pair are held, and these are memberships.
        Which::Not(Made::Held) if !is_of_a_set => Some(Entries::WithoutField),
        _ => None,
    }
}

impl Sqlite {
    /// The part of the entries that a question about some kinds passes over. `None` when it has to read them all, or when
    /// there are so few that this is quicker.
    pub(super) fn passed_over(&self, to: Id, role: Id, which: Which) -> Result<Option<PassedOver>, Refusal> {
        let Some(entries) = mostly_left_out(role, which) else {
            return Ok(None);
        };
        // A fact names a field, and what connects something as a subject and names a field is a fact.
        if which == Which::Only(Made::Fact) || (which, role) == (Which::Not(Made::Fact), v::SUBJECT) {
            return Ok(Some(PassedOver { entries, but: vec![] }));
        }
        let few = i64::try_from(self.few).unwrap_or(i64::MAX);
        let mut is_long = false;
        for run in entries.runs() {
            let mut find = self.file.prepare_cached(&format!(
                "select 1 from attached where target = ? and role = ? and {run} limit 1 offset ?"
            ))?;
            is_long |= find.exists([stored(to), stored(role), few])?;
        }
        if !is_long {
            return Ok(None);
        }
        let mut but = vec![];
        for datum in self.find_unusual(Link { role, to }, Some(entries))? {
            if which.takes(Made::of_datum(&datum)) {
                but.push(datum.id);
            }
        }
        Ok(Some(PassedOver { entries, but }))
    }

    pub(super) fn find_linking(
        &self,
        to: Id,
        role: Id,
        most: usize,
        which: Option<Which>,
    ) -> Result<(Vec<Linking>, bool), Refusal> {
        let passed_over = which
            .map(|which| self.passed_over(to, role, which))
            .transpose()?
            .flatten();
        // `left join` keeps the order: what connects the datum first, each then read by its identity. A recording connects
        // who made it, and why, and is in a table of its own.
        let select = "select attached.datum, datum.links, datum.kind
                      from attached left join datum on datum.id = attached.datum
                      where attached.target = ?1 and attached.role = ?2";
        let (runs, but) = match passed_over {
            None => (vec![format!("{select} limit ?3")], vec![]),
            Some(PassedOver { entries, but }) => {
                let read = match entries {
                    Entries::WithField => Entries::WithoutField,
                    Entries::WithoutField => Entries::WithField,
                };
                let runs = read.runs().iter();
                let runs = runs.map(|run| format!("{select} and attached.{run} limit ?3"));
                (runs.collect(), but)
            }
        };
        let mut found: Vec<Linking> = vec![];
        let mut looked_at = 0;
        // The thing and the field of each that is a fact.
        let mut facts: Vec<(usize, i64, i64)> = vec![];
        // What else each tells of. When that is removed, so is what tells of it (R1141).
        let mut telling: Vec<(usize, i64)> = vec![];
        let mut look = |row: &Row<'_>| -> Result<(), Refusal> {
            let datum = number(row, 0)?;
            if row.get_ref(1)? == ValueRef::Null {
                if which.is_none_or(|which| which.takes(Made::Held)) {
                    found.push(Linking {
                        datum,
                        by: None,
                        is_plain: false,
                    });
                }
                return Ok(());
            }
            let links = row.get_ref(1)?.as_blob().ok().and_then(packed::unpack);
            let links = links.ok_or_else(|| Refusal::Damaged(format!("datum {datum} cannot be read")))?;
            let kind: i64 = row.get(2)?;
            if which.is_some_and(|which| !which.takes(Made::of(&links, kind == HELD_EMPTY))) {
                return Ok(());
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
            if is_plain {
                let others = links
                    .iter()
                    .filter(|link| TELLS_OF.contains(&link.role) && link.to != to);
                telling.extend(others.map(|link| (found.len(), stored(link.to))));
            }
            found.push(Linking {
                datum,
                by: None,
                is_plain,
            });
            Ok(())
        };
        // One more than is asked for shows whether there are more.
        for run in runs {
            let mut find = self.file.prepare_cached(&run)?;
            let limit = i64::try_from((most + 1).saturating_sub(looked_at)).unwrap_or(i64::MAX);
            let mut rows = find.query([stored(to), stored(role), limit])?;
            while let Some(row) = rows.next()? {
                looked_at += 1;
                if looked_at <= most {
                    look(row)?;
                }
            }
        }
        let mut read = self
            .file
            .prepare_cached("select id, links, kind from datum where id = ?")?;
        for id in but {
            looked_at += 1;
            if looked_at <= most {
                read.query_row([stored(id)], |row| Ok(look(row)))??;
            }
        }
        let borne_on = self.borne_on(found.len())?;
        for one in &mut found {
            one.is_plain = one.is_plain && !borne_on.has(stored(one.datum))?;
        }
        for (at, thing, _) in &facts {
            found[*at].is_plain = found[*at].is_plain && !borne_on.has(*thing)?;
        }
        if self.has_removals()? {
            for (at, thing) in &telling {
                found[*at].is_plain = found[*at].is_plain && !borne_on.has(*thing)?;
            }
            for at in self.remarks(&telling)? {
                found[at].is_plain = false;
            }
        }
        drop(borne_on);
        for at in self.could_be_ended(&facts)? {
            found[at].is_plain = false;
        }
        self.tell_authors(&mut found)?;
        Ok((found, looked_at <= most))
    }

    fn has_removals(&self) -> Result<bool, Refusal> {
        let mut find = self.file.prepare_cached(&format!(
            "select 1 from attached indexed by bearing where {} and role = {}",
            bears(),
            stored(v::REMOVES)
        ))?;
        Ok(find.exists([])?)
    }

    /// The places of those that tell of a datum which connects something itself, such as a remark on a fact.
    fn remarks(&self, telling: &[(usize, i64)]) -> Result<Vec<usize>, Refusal> {
        let told: HashSet<i64> = telling.iter().map(|(_, thing)| *thing).collect();
        let told: Vec<Value> = told.into_iter().map(Value::from).collect();
        let mut find = self
            .file
            .prepare_cached("select id from rarray(?) cross join datum where id = value and links <> x''")?;
        let connecting = find.query_map([Rc::new(told)], |row| row.get::<_, i64>(0))?;
        let connecting = connecting.collect::<Result<HashSet<_>, _>>()?;
        Ok(telling
            .iter()
            .filter(|(_, thing)| connecting.contains(thing))
            .map(|(at, _)| *at)
            .collect())
    }

    /// Of facts, each with its place, its thing and its field, the places of those that another fact of the thing and
    /// field could end. A thing that links to one that very many link to mostly has other links too, said together.
    fn could_be_ended(&self, facts: &[(usize, i64, i64)]) -> Result<Vec<usize>, Refusal> {
        let beside: HashSet<usize> = self.beside_others(facts)?.into_iter().collect();
        let mut known: HashMap<(i64, i64), bool> = HashMap::new();
        let mut found = vec![];
        for (at, thing, field) in facts.iter().filter(|(at, ..)| beside.contains(at)) {
            let together = match known.get(&(*thing, *field)) {
                Some(together) => *together,
                None => {
                    let together = self.said_together(*thing, *field)?;
                    known.insert((*thing, *field), together);
                    together
                }
            };
            if !together {
                found.push(*at);
            }
        }
        Ok(found)
    }

    /// Whether all facts of a thing and field were recorded in one capture, and none says a start or replaces one, which
    /// can have a start. Then they start together, and one capture gives no order to those, so none ends another. A no
    /// here says nothing: then each is looked at.
    fn said_together(&self, thing: i64, field: i64) -> Result<bool, Refusal> {
        let subject = stored(v::SUBJECT);
        let mut find = self.file.prepare_cached(&format!(
            "select min(datum), max(datum), count(*) from attached where target = ? and role = {subject} and field = ?"
        ))?;
        let (first, last, count): (i64, i64, i64) =
            find.query_row([thing, field], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        // All between the two are read, so facts that lie far apart are left to be looked at.
        if last - first > count.saturating_mul(4) {
            return Ok(false);
        }
        let mut find = self
            .file
            .prepare_cached("select id from recording where id >= ? order by id limit 1")?;
        let mut capture = |datum: i64| find.query_row([datum], |row| row.get::<_, i64>(0));
        if capture(first)? != capture(last)? {
            return Ok(false);
        }
        let mut find = self
            .file
            .prepare_cached("select id, links from datum where id between ? and ?")?;
        let mut rows = find.query([first, last])?;
        while let Some(row) = rows.next()? {
            let links = row.get_ref(1)?.as_blob().ok().and_then(packed::unpack);
            let Some(links) = links else { return Ok(false) };
            if links
                .iter()
                .any(|link| [v::STARTS_AT, v::REPLACES].contains(&link.role))
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Of facts, each with its place, its thing and its field, the places of those beside which something else says the
    /// same field of the thing.
    pub(super) fn beside_others(&self, facts: &[(usize, i64, i64)]) -> Result<Vec<usize>, Refusal> {
        let mut things: HashMap<i64, Vec<Value>> = HashMap::new();
        for (_, thing, field) in facts {
            things.entry(*field).or_default().push((*thing).into());
        }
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
        let is_crowded = |(_, thing, field): &&(usize, i64, i64)| crowded.contains(&(*thing, *field));
        Ok(facts.iter().filter(is_crowded).map(|(at, ..)| *at).collect())
    }

    /// The index `bearing` holds them by what they remove, so SQLite sorts them. It keeps only as many as are asked for.
    pub(super) fn find_removals(&self, before: Option<Id>, most: usize) -> Result<Vec<Id>, Refusal> {
        let mut find = self.file.prepare_cached(&format!(
            "select distinct datum from attached indexed by bearing where {} and role = {} and datum < ?
             order by datum desc limit ?",
            bears(),
            stored(v::REMOVES)
        ))?;
        let asked = [before.map_or(i64::MAX, stored), i64::try_from(most).unwrap_or(i64::MAX)];
        let found = find.query_map(asked, |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    /// What something bears on, for a question about so many datums.
    pub(super) fn borne_on(&self, asked: usize) -> Result<BorneOn<'_>, Refusal> {
        // One question can ask for each of thousands that were merged, so what was read is kept while the store is the same.
        let mut version = self.file.prepare_cached("pragma data_version")?;
        let version = (version.query_row([], |row| row.get(0))?, self.file.total_changes());
        let known = self.bearing.borrow().clone();
        if let Some(known) = known.filter(|known| known.version == version && known.is_enough_for(asked)) {
            return Ok(BorneOn { store: self, known });
        }
        let most = asked.max(self.few);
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
        let known = Arc::new(Bearing {
            version,
            looked_at: most,
            all: (all.len() < most).then(|| all.into_iter().collect()),
            merged,
        });
        *self.bearing.borrow_mut() = Some(known.clone());
        Ok(BorneOn { store: self, known })
    }

    pub(super) fn tell_authors(&self, found: &mut [Linking]) -> Result<(), Refusal> {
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
pub(super) struct BorneOn<'s> {
    store: &'s Sqlite,
    known: Arc<Bearing>,
}

/// What was read of that in one version of the store.
pub(super) struct Bearing {
    version: (i64, u64),
    /// How many were looked for. When there are more, `all` is `None`.
    looked_at: usize,
    all: Option<HashSet<i64>>,
    /// What something else was merged into.
    merged: HashSet<i64>,
}

impl Bearing {
    /// Reading more of them at once pays only for a question about more datums.
    fn is_enough_for(&self, asked: usize) -> bool {
        self.all.is_some() || asked <= self.looked_at
    }
}

impl BorneOn<'_> {
    pub(super) fn has(&self, datum: i64) -> Result<bool, Refusal> {
        let is_in = |all: &HashSet<i64>| !all.is_empty() && all.contains(&datum);
        if is_in(&self.known.merged) {
            return Ok(true);
        }
        if let Some(all) = &self.known.all {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        capture::{Capture, NewDatum, NewView, Ref, Who},
        store::Store,
    };

    /// Whether each fact that links to `to` is plain, in the order they were captured.
    fn plain(store: &Sqlite, to: Id) -> Vec<bool> {
        let (mut found, _) = store.find_linking(to, v::VALUE, 100, None).unwrap();
        found.sort_by_key(|one| one.datum);
        found.into_iter().map(|one| one.is_plain).collect()
    }

    fn capture(store: &mut Sqlite, datums: Vec<NewDatum>) -> Vec<Id> {
        let last = store.last().unwrap().unwrap();
        let capture = Capture {
            datums,
            by: Some(last.by.into()),
            view: last.view,
            ..Default::default()
        };
        store.capture(&capture, 1).unwrap().ids()
    }

    /// Two facts of one field of one thing, the second of them as `last` makes it.
    fn two(to: Id, last: impl Fn(NewDatum) -> NewDatum) -> Vec<NewDatum> {
        let fact = || NewDatum::fact(Ref::New(0), v::TEXT).link(v::VALUE, to);
        vec![NewDatum::saying("a thing"), fact(), last(fact())]
    }

    /// Nothing can end a fact that was said together with all the others of its field, so a hundred thousand of those
    /// that link to one datum are counted without reading each field as a whole.
    #[test]
    fn facts_of_a_field_that_were_said_together_are_plain() {
        let mut store = Sqlite::open(std::path::Path::new("")).unwrap();
        let me = || Who::Named("me".into());
        let view = NewView {
            name: "work".into(),
            by: Some(me()),
            include: vec![me()],
            ..Default::default()
        };
        store.capture(&view.capture(&store).unwrap(), 1).unwrap();
        let [to, point] = capture(&mut store, vec![NewDatum::saying("a"), NewDatum::saying("2020")])[..] else {
            panic!()
        };
        capture(&mut store, two(to, |last| last));
        assert_eq!(plain(&store, to), [true, true]);

        // One that starts at a point ends the one beside it.
        let [to] = capture(&mut store, vec![NewDatum::saying("b")])[..] else {
            panic!()
        };
        capture(&mut store, two(to, |last| last.link(v::STARTS_AT, point)));
        assert_eq!(plain(&store, to), [false, false]);

        // So can one that was said later.
        let [to] = capture(&mut store, vec![NewDatum::saying("c")])[..] else {
            panic!()
        };
        let thing = capture(&mut store, two(to, |last| last))[0];
        capture(&mut store, vec![NewDatum::fact(thing, v::TEXT).with("later")]);
        assert_eq!(plain(&store, to), [false, false]);
    }
}
