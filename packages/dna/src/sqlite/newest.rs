//! The newest things and notes, found without going through the facts, aliases and memberships between them.

use super::{number, stored::stored, Sqlite, NO_FIELD};
use crate::{
    ask::{
        newest::{is_for_itself, MADE_FOR_OTHERS, SAYS_OF_OTHERS},
        Network, Refusal,
    },
    datum::Id,
};

/// `alone` holds the datums that connect nothing, and `noted` those that connect something and do not only say
/// something of it. Like `derivation`, they need no later form.
pub(super) fn indexes() -> String {
    let notes = notes();
    format!(
        "create index if not exists alone on datum (id) where links = x'';
         create index if not exists noted on attached (datum) where {notes}"
    )
}

/// Written the same in the index and in the question, because SQLite uses such an index only when it can tell that it
/// fits.
fn notes() -> String {
    format!("field = {NO_FIELD} and role not in ({})", listed(&SAYS_OF_OTHERS))
}

fn listed(roles: &[Id]) -> String {
    let roles: Vec<String> = roles.iter().map(|role| stored(*role).to_string()).collect();
    roles.join(", ")
}

impl Sqlite {
    pub(super) fn find_newest(&self, before: Option<Id>, most: usize) -> Result<Vec<Id>, Refusal> {
        let made_for_others = listed(&MADE_FOR_OTHERS);
        let is_own = |datum: &str| {
            format!(
                "not exists (select 1 from attached as other where other.target = {datum} and other.role in ({made_for_others}))"
            )
        };
        let mut things = self.file.prepare_cached(&format!(
            "select id from datum where links = x'' and id > 0 and id < ? and {} order by id desc limit ?",
            is_own("datum.id")
        ))?;
        let mut notes = self.file.prepare_cached(&format!(
            "select distinct datum from attached where {} and datum > 0 and datum < ? and {} order by datum desc limit ?",
            notes(),
            is_own("attached.datum")
        ))?;
        let limit = i64::try_from(most).unwrap_or(i64::MAX);
        let mut before = before.map_or(i64::MAX, stored);
        let mut found: Vec<Id> = things
            .query_map([before, limit], |row| number(row, 0))?
            .collect::<Result<_, _>>()?;
        // Beyond the last of the things there may be more of them, so no note is taken from there.
        let end = found.last().filter(|_| found.len() == most).copied();
        let mut given = 0;
        while given < most {
            let part = notes.query_map([before, limit], |row| number(row, 0))?;
            let part: Vec<Id> = part.collect::<Result<_, _>>()?;
            let Some(last) = part.last() else { break };
            before = stored(*last);
            for id in part {
                if self.find(id)?.is_some_and(|datum| is_for_itself(&datum)) {
                    found.push(id);
                    given += 1;
                }
            }
            if end.is_some_and(|end| before < stored(end)) {
                break;
            }
        }
        found.sort_unstable();
        found.reverse();
        found.truncate(most);
        Ok(found)
    }
}
