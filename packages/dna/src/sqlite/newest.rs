//! What somebody recorded for itself, found without going through the facts, aliases and memberships between.

use super::{linking::Entries, number, packed, stored::stored, Sqlite, NO_FIELD};
use crate::{
    ask::{
        newest::{is_for_itself, listed_apart},
        Network, Refusal, Toward,
    },
    datum::{vocabulary as v, Datum, Id, Link},
};
use rusqlite::{params, types::Value, CachedStatement, OptionalExtension};
use std::rc::Rc;

/// Among so many times `few` identities it looks before it tries another way. Nearly always that is enough.
const AT_FIRST: i64 = 100;

/// The pairs of roles with which nearly every datum begins that is not loose: a fact, a membership, an alias and a merge.
const PAIRS: [(Id, Id); 8] = [
    (v::SUBJECT, v::FIELD),
    (v::FIELD, v::SUBJECT),
    (v::MEMBER, v::SET),
    (v::SET, v::MEMBER),
    (v::ALIAS, v::OF),
    (v::OF, v::ALIAS),
    (v::DUPLICATE, v::OF),
    (v::OF, v::DUPLICATE),
];

/// `alone` holds the datums that connect nothing, and `loose` those that connect something and do not begin as a fact, a
/// membership, an alias or a merge does. `longer` holds the memberships, aliases and merges that connect more than the
/// two of their pair. `recorder` leads from a person to what they recorded. Like `derivation`, they need no later form.
pub(super) fn indexes() -> String {
    format!(
        "create index if not exists alone on datum (id) where links = x'';
         create index if not exists loose on datum (id, links) where {};
         create index if not exists longer on datum (id, links) where {};
         create index if not exists recorder on recording (by)",
        is_loose(),
        is_longer()
    )
}

/// Written the same in the index and in the question, because SQLite uses such an index only when it can tell that it
/// fits. Only words that take one byte are here, and the identity after the first one takes 1 to 10 bytes, of which
/// only the last is below 128 (`packed`).
fn is_loose() -> String {
    format!("links <> x'' and {} not in ({})", first_roles(), pairs(&PAIRS))
}

/// Both roles of the first two connections, as bytes.
fn first_roles() -> String {
    let second = after_a_number(2, 10, |at| format!("substr(links, {at}, 1)"));
    format!("cast(substr(links, 1, 1) || {second} as blob)")
}

/// The one byte that a role takes.
pub(super) fn byte(role: Id) -> u8 {
    packed::pack(&[Link { role, to: role }])[0]
}

fn pairs(pairs: &[(Id, Id)]) -> String {
    let pairs = pairs
        .iter()
        .map(|(one, other)| format!("x'{:02x}{:02x}'", byte(*one), byte(*other)));
    pairs.collect::<Vec<_>>().join(", ")
}

/// An expression about the place after the number that begins at this one, when that takes at most so many bytes.
pub(super) fn after_a_number(at: usize, longest: usize, then: impl Fn(usize) -> String) -> String {
    let ends = (at..at + longest).map(|end| format!("when substr(links, {end}, 1) < x'80' then {}", then(end + 1)));
    format!("case {} else x'' end", ends.collect::<Vec<_>>().join(" "))
}

/// Whether it begins with a pair that is no fact, and more follows. An identity of more than 5 bytes counts as more, which
/// only makes the index hold more than it has to.
fn is_longer() -> String {
    let ends = after_a_number(2, 5, |role| {
        after_a_number(role + 1, 5, |end| format!("{end} > length(links)"))
    });
    // Most datums are facts, and the first byte tells those apart at once.
    let is_fact = PAIRS[..2].iter().map(|(role, _)| format!("x'{:02x}'", byte(*role)));
    let is_fact = is_fact.collect::<Vec<_>>().join(", ");
    // Without an end, `x''` is no number and is not 1.
    format!(
        "links <> x'' and substr(links, 1, 1) not in ({is_fact}) and {} in ({}) and ({ends}) is not 1",
        first_roles(),
        pairs(&PAIRS[2..])
    )
}

impl Sqlite {
    /// Notes what a datum makes a list of the newest give, though no entry brings it into a view by itself.
    pub(super) fn keep_apart(&self, id: Id) -> Result<(), Refusal> {
        let mut keep = self.file.prepare_cached("insert or ignore into apart values (?)")?;
        for one in self.find(id)?.iter().flat_map(listed_apart) {
            keep.execute([stored(one)])?;
        }
        Ok(())
    }

    pub(super) fn find_newest_apart(&self, from: Id, way: Toward, most: usize) -> Result<Vec<Id>, Refusal> {
        let mut find = self.file.prepare_cached(match way {
            Toward::Start => "select datum from apart where datum < ? order by datum desc limit ?",
            Toward::End => "select datum from apart where datum > ? order by datum limit ?",
        })?;
        let most = i64::try_from(most).unwrap_or(i64::MAX);
        let found = find.query_map([stored(from), most], |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    /// The things and notes that one of these recorded, the newest first. It goes through their recordings, and not through what
    /// everybody recorded. The end of a run is one bound: with two, SQLite can seek by the other one, and then goes from the
    /// end of the store to each recording.
    pub(super) fn find_recorded_by(&self, by: &[Id], before: Id, most: usize) -> Result<Vec<Id>, Refusal> {
        let mut found = vec![];
        // Each index has only what is looked for, and not the many facts that the same recordings hold. A thing is always for
        // itself, and what connects something is looked at.
        let ways = [("alone", "links = x''".to_owned(), true), ("loose", is_loose(), false)];
        for (index, which, is_sure) in ways {
            let mut find = self.file.prepare_cached(&format!(
                "select datum.id from recording cross join datum indexed by {index}
                 on datum.id >= recording.first and datum.id < min(recording.id, ?)
                 where recording.by = ? and recording.first < ? and {which}
                 order by recording.id desc, datum.id desc"
            ))?;
            for one in by {
                let mut given = 0;
                let mut ids = find.query([stored(before), stored(*one), stored(before)])?;
                while let Some(row) = ids.next()? {
                    let id = number(row, 0)?;
                    if is_sure || self.find(id)?.is_some_and(|datum| is_for_itself(&datum)) {
                        found.push(id);
                        given += 1;
                        if given == most {
                            break;
                        }
                    }
                }
            }
        }
        found.sort_unstable();
        found.dedup();
        found.reverse();
        found.truncate(most);
        Ok(found)
    }

    pub(super) fn find_newest(&self, from: Option<Id>, way: Toward, most: usize) -> Result<Vec<Id>, Refusal> {
        let newest_first = way == Toward::Start;
        let from = match newest_first {
            true => from.map_or(i64::MAX, stored),
            // No word is among them.
            false => from.map_or(0, stored).max(0),
        };
        let mut things = self.file.prepare_cached(match newest_first {
            true => "select id from datum where links = x'' and id > 0 and id < ? order by id desc limit ?",
            false => "select id from datum where links = x'' and id > ? order by id limit ?",
        })?;
        let limit = i64::try_from(most).unwrap_or(i64::MAX);
        let mut found: Vec<Id> = things
            .query_map([from, limit], |row| number(row, 0))?
            .collect::<Result<_, _>>()?;
        // Beyond the last of the things there may be more of them, so no note is taken from there.
        let end = found.last().filter(|_| found.len() == most).copied();
        let mut notes = self.file.prepare_cached(&format!(
            "select id from datum where {} and id > ? and id < ? order by id{}",
            is_loose(),
            if newest_first { " desc" } else { "" }
        ))?;
        let between = match newest_first {
            true => [end.map_or(0, stored), from],
            false => [from, end.map_or(i64::MAX, stored)],
        };
        let mut given = 0;
        for id in notes.query_map(between, |row| number(row, 0))? {
            let id = id?;
            if self.find(id)?.is_some_and(|datum| is_for_itself(&datum)) {
                found.push(id);
                given += 1;
                if given == most {
                    break;
                }
            }
        }
        found.sort_unstable();
        if newest_first {
            found.reverse();
        }
        found.truncate(most);
        Ok(found)
    }

    /// The datums that connect this one in this role and are more than a fact or a pair: what is loose, and what is longer
    /// than its pair. So nothing is missing but facts, and the memberships, aliases and merges of two connections. With
    /// `entries` it gives only those of that part.
    ///
    /// What connects the datum, and what is loose or longer, can each be very many. It goes through both in turns, each
    /// time twice as far, and ends with the one that ends first. So the time follows the smaller of the two.
    pub(super) fn find_unusual(&self, link: Link, entries: Option<Entries>) -> Result<Vec<Datum>, Refusal> {
        let mut found = vec![];
        for (name, part) in [("loose", is_loose()), ("longer", is_longer())] {
            let mut last = self.file.prepare_cached(&format!(
                "select id from datum indexed by {name} where {part} order by id desc limit 1"
            ))?;
            let Some(last) = last.query_row([], |row| row.get(0)).optional()? else {
                continue;
            };
            let mut among = Among::new(self, (name, &part), link, last)?;
            let mut connecting = Connecting::new(self, (name, &part), link, entries)?;
            let mut far = i64::try_from(self.few).unwrap_or(1).saturating_mul(AT_FIRST).max(1);
            let mut ids = loop {
                if among.go_on(far)? {
                    break among.found;
                }
                // To look one up takes about as long as to read forty. This way gets a third of the time, because it is the
                // shorter one mostly for a datum with few connections, where it ends soon all the same.
                if connecting.go_on(far / 128)? {
                    break connecting.found;
                }
                far = far.saturating_mul(2);
            };
            ids.sort_unstable();
            for id in ids {
                // The bytes can be alike by chance. And of what names a field, only one of the two parts is asked for.
                let is_so = |datum: &Datum| {
                    let field = datum.one(v::FIELD).map_or(NO_FIELD, stored);
                    datum.links.contains(&link) && entries.is_none_or(|entries| entries.has(field))
                };
                found.extend(self.find(id)?.filter(is_so));
            }
        }
        Ok(found)
    }
}

/// Goes through what is loose, or what is longer, and keeps what connects a datum.
struct Among<'s> {
    find: CachedStatement<'s>,
    link: Vec<u8>,
    from: i64,
    last: i64,
    found: Vec<Id>,
}

impl<'s> Among<'s> {
    fn new(store: &'s Sqlite, (name, part): (&str, &str), link: Link, last: i64) -> Result<Self, Refusal> {
        let sql = format!(
            "select id from datum indexed by {name} where {part} and id >= ? and id <= ? and instr(links, ?) > 0"
        );
        Ok(Among {
            find: store.file.prepare_cached(&sql)?,
            link: packed::pack(&[link]),
            from: i64::MIN,
            last,
            found: vec![],
        })
    }

    /// Reads what lies among so many identities, and says whether that was the end.
    fn go_on(&mut self, far: i64) -> Result<bool, Refusal> {
        // The words come first, and are few.
        let until = self.from.max(0).saturating_add(far).min(self.last);
        let found = self
            .find
            .query_map(params![self.from, until, self.link], |row| number(row, 0))?;
        self.found.extend(found.collect::<Result<Vec<_>, _>>()?);
        self.from = until.saturating_add(1);
        Ok(until == self.last)
    }
}

/// Goes through what connects a datum, and keeps what is loose, or what is longer.
struct Connecting<'s> {
    next_field: CachedStatement<'s>,
    entries: Option<Entries>,
    first: CachedStatement<'s>,
    read: CachedStatement<'s>,
    are: CachedStatement<'s>,
    asked: [i64; 2],
    field: Option<i64>,
    from: i64,
    found: Vec<Id>,
}

impl<'s> Connecting<'s> {
    fn new(
        store: &'s Sqlite,
        (name, part): (&str, &str),
        link: Link,
        entries: Option<Entries>,
    ) -> Result<Self, Refusal> {
        let prepare = |sql: &str| store.file.prepare_cached(sql);
        let mut connecting = Connecting {
            next_field: prepare(
                "select field from attached where target = ? and role = ? and field >= ? order by field limit 1",
            )?,
            entries,
            first: prepare(&format!(
                "select id from datum indexed by {name} where {part} and id >= ? order by id limit 1"
            ))?,
            read: prepare(
                "select datum from attached where target = ? and role = ? and field = ? and datum >= ?
                 order by datum limit ?",
            )?,
            are: prepare(&format!(
                "select id from rarray(?) cross join datum indexed by {name} where id = value and {part}"
            ))?,
            asked: [stored(link.to), stored(link.role)],
            field: None,
            from: i64::MIN,
            found: vec![],
        };
        connecting.field = connecting.field_from(i64::MIN)?;
        Ok(connecting)
    }

    fn field_from(&mut self, mut from: i64) -> Result<Option<i64>, Refusal> {
        let [to, role] = self.asked;
        loop {
            let next = self.next_field.query_row([to, role, from], |row| row.get(0));
            let Some(field) = next.optional()? else {
                return Ok(None);
            };
            match self.entries {
                Some(entries) if !entries.has(field) => {
                    from = match entries {
                        Entries::WithField => field + 1,
                        Entries::WithoutField if field < NO_FIELD => NO_FIELD,
                        Entries::WithoutField => return Ok(None),
                    }
                }
                _ => return Ok(Some(field)),
            }
        }
    }

    /// Looks at so many of them, and says whether that was the end.
    fn go_on(&mut self, mut most: i64) -> Result<bool, Refusal> {
        let [to, role] = self.asked;
        while let Some(field) = self.field {
            if most <= 0 {
                return Ok(false);
            }
            most -= 1;
            // What lies before the next one that is loose or longer is none.
            let first = self.first.query_row([self.from], |row| row.get(0)).optional()?;
            let mut some: Vec<i64> = vec![];
            if let Some(first) = first {
                let read = self
                    .read
                    .query_map([to, role, field, first, most.clamp(1, 1000)], |row| row.get(0))?;
                some = read.collect::<Result<_, _>>()?;
            }
            let Some(last) = some.last() else {
                (self.field, self.from) = (self.field_from(field + 1)?, i64::MIN);
                continue;
            };
            (self.from, most) = (last + 1, most - some.len() as i64);
            let some = Rc::new(some.into_iter().map(Value::from).collect::<Vec<_>>());
            let found = self.are.query_map([some], |row| number(row, 0))?;
            self.found.extend(found.collect::<Result<Vec<_>, _>>()?);
        }
        Ok(true)
    }
}
