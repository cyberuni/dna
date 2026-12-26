//! What somebody recorded for itself, found without going through the facts, aliases and memberships between.

use super::{number, packed, stored::stored, Sqlite};
use crate::{
    ask::{newest::is_for_itself, Network, Refusal},
    datum::{vocabulary as v, Datum, Id, Link},
};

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
/// two of their pair. Like `derivation`, they need no later form.
pub(super) fn indexes() -> String {
    format!(
        "create index if not exists alone on datum (id) where links = x'';
         create index if not exists loose on datum (id, links) where {};
         create index if not exists longer on datum (id, links) where {}",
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
    pub(super) fn find_newest(&self, before: Option<Id>, most: usize) -> Result<Vec<Id>, Refusal> {
        let before = before.map_or(i64::MAX, stored);
        let mut things = self
            .file
            .prepare_cached("select id from datum where links = x'' and id > 0 and id < ? order by id desc limit ?")?;
        let limit = i64::try_from(most).unwrap_or(i64::MAX);
        let mut found: Vec<Id> = things
            .query_map([before, limit], |row| number(row, 0))?
            .collect::<Result<_, _>>()?;
        // Beyond the last of the things there may be more of them, so no note is taken from there.
        let end = found.last().filter(|_| found.len() == most).copied();
        let mut notes = self.file.prepare_cached(&format!(
            "select id from datum where {} and id > ? and id < ? order by id desc",
            is_loose()
        ))?;
        let mut given = 0;
        for id in notes.query_map([end.map_or(0, stored), before], |row| number(row, 0))? {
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
        found.reverse();
        found.truncate(most);
        Ok(found)
    }

    /// The datums that connect this one in this role and are more than a fact or a pair: what is loose, and what is longer
    /// than its pair. So nothing is missing but facts, and the memberships, aliases and merges of two connections.
    pub(super) fn find_unusual(&self, link: Link) -> Result<Vec<Datum>, Refusal> {
        let mut found = vec![];
        for part in [is_loose(), is_longer()] {
            let sql = format!("select id from datum where {part} and instr(links, ?) > 0");
            let mut find = self.file.prepare_cached(&sql)?;
            for id in find.query_map([packed::pack(&[link])], |row| number(row, 0))? {
                // The bytes can be alike by chance.
                found.extend(self.find(id?)?.filter(|datum| datum.links.contains(&link)));
            }
        }
        Ok(found)
    }
}
