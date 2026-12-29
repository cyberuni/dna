//! The names and aliases of a store, found by their text.

use super::{number, packed, stored::stored, Sqlite, TEXT};
use crate::{
    ask::{words::caseless, Proposed, Refusal},
    datum::{vocabulary as v, Id, Link},
};
use rusqlite::{types::Value, Params};
use std::{collections::HashSet, rc::Rc};

/// `named` holds the texts of the facts of the field `name`, with small ASCII letters. SQLite knows no other letters, so
/// the texts with others are in `named_beyond` too, and are compared one by one. The same for the aliases. Like
/// `derivation`, they need no later form, and an older DNA keeps them up without knowing them.
pub(super) fn indexes() -> String {
    let (name, beyond) = (is_name(), is_beyond("content"));
    format!(
        "create index if not exists named on datum (lower(content)) where {name};
         create index if not exists named_beyond on datum (id) where {name} and {beyond};
         create index if not exists called on handle (lower(text));
         create index if not exists called_beyond on handle (datum) where {}",
        is_beyond("text")
    )
}

/// Written the same in the index and in the question, because SQLite uses such an index only when it can tell that it
/// fits. The bytes can be alike by chance, so what is found is looked at.
fn is_name() -> String {
    let link = Link {
        role: v::FIELD,
        to: v::NAME,
    };
    let bytes: String = packed::pack(&[link]).iter().map(|byte| format!("{byte:02x}")).collect();
    format!("kind = {TEXT} and instr(links, x'{bytes}') > 0")
}

/// Whether a text has a character beyond ASCII. Each of those takes more than one byte.
pub(super) fn is_beyond(column: &str) -> String {
    format!("length(cast({column} as blob)) <> length({column})")
}

impl Sqlite {
    /// The facts of the field `name` with this text, or with one that differs from it only by letter case.
    pub(super) fn find_named(&self, text: &str, any_case: bool) -> Result<Vec<Id>, Refusal> {
        let name = is_name();
        let mut found = match any_case {
            false => self.ids(
                &format!("select id from datum where {name} and lower(content) = lower(?1) and content = ?1"),
                [text],
            )?,
            true => self.ids(
                &format!("select id from datum where {name} and lower(content) = ?"),
                [caseless(text)],
            )?,
        };
        if any_case {
            let beyond = format!(
                "select id, content from datum where {name} and {}",
                is_beyond("content")
            );
            self.like(&beyond, text, &mut found)?;
        }
        let mut named = vec![];
        for id in found {
            let datum = crate::ask::Network::find(self, id)?;
            if datum.is_some_and(|datum| datum.connects(Some(v::FIELD), v::NAME)) {
                named.push(id);
            }
        }
        Ok(named)
    }

    /// The datums that are used as an alias, with a text that differs from this one at most by letter case.
    pub(super) fn find_called(&self, text: &str) -> Result<Vec<Id>, Refusal> {
        let mut found = self.ids("select datum from handle where lower(text) = ?", [caseless(text)])?;
        let beyond = format!("select datum, text from handle where {}", is_beyond("text"));
        self.like(&beyond, text, &mut found)?;
        Ok(found)
    }

    /// Those of these datums that are used as an alias.
    pub(super) fn find_aliases_among(&self, datums: &[Proposed]) -> Result<HashSet<Id>, Refusal> {
        let asked: Vec<Value> = datums.iter().map(|one| stored(one.datum).into()).collect();
        let mut find = self.file.prepare_cached(&format!(
            "select value from rarray(?) where exists (
                 select 1 from attached where target = value and role = {})",
            stored(v::ALIAS)
        ))?;
        let found = find.query_map([Rc::new(asked)], |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    fn ids(&self, sql: &str, asked: impl Params) -> Result<Vec<Id>, Refusal> {
        let mut find = self.file.prepare_cached(sql)?;
        let found = find.query_map(asked, |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    /// Adds those of the texts beyond ASCII that are this one without regard to letter case.
    fn like(&self, sql: &str, text: &str, found: &mut Vec<Id>) -> Result<(), Refusal> {
        let asked = caseless(text);
        let mut find = self.file.prepare_cached(sql)?;
        let mut rows = find.query([])?;
        while let Some(row) = rows.next()? {
            let id = number(row, 0)?;
            if caseless(&row.get::<_, String>(1)?) == asked && !found.contains(&id) {
                found.push(id);
            }
        }
        found.sort_unstable_by_key(|id| stored(*id));
        Ok(())
    }
}
