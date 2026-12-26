//! What somebody recorded for itself, found without going through the facts, aliases and memberships between.

use super::{number, packed, stored::stored, Sqlite};
use crate::{
    ask::{newest::is_for_itself, Network, Refusal},
    datum::{vocabulary as v, Id, Link},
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
/// membership, an alias or a merge does. Like `derivation`, they need no later form.
pub(super) fn indexes() -> String {
    format!(
        "create index if not exists alone on datum (id) where links = x'';
         create index if not exists loose on datum (id, links) where {}",
        is_loose()
    )
}

/// Written the same in the index and in the question, because SQLite uses such an index only when it can tell that it
/// fits. Only words that take one byte are here, and the identity after the first one takes 1 to 10 bytes, of which
/// only the last is below 128 (`packed`).
fn is_loose() -> String {
    let byte = |role: Id| packed::pack(&[Link { role, to: role }])[0];
    let second = (2..=11)
        .map(|at| format!("when substr(links, {at}, 1) < x'80' then substr(links, {}, 1)", at + 1))
        .collect::<Vec<_>>()
        .join(" ");
    let pairs = PAIRS
        .map(|(one, other)| format!("x'{:02x}{:02x}'", byte(one), byte(other)))
        .join(", ");
    format!("links <> x'' and cast(substr(links, 1, 1) || case {second} else x'' end as blob) not in ({pairs})")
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

    /// The loose datums that may connect this one in this role. Some of them do not, because the bytes are only alike.
    pub(super) fn find_loose(&self, link: Link) -> Result<Vec<Id>, Refusal> {
        let mut find = self.file.prepare_cached(&format!(
            "select id from datum where {} and instr(links, ?) > 0",
            is_loose()
        ))?;
        let mut found = vec![];
        for id in find.query_map([packed::pack(&[link])], |row| number(row, 0))? {
            let id = id?;
            if self.find(id)?.is_some_and(|datum| datum.links.contains(&link)) {
                found.push(id);
            }
        }
        Ok(found)
    }
}
