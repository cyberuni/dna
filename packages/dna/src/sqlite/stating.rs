//! The facts of a field that have a value, found by both, and what is told at once of very many datums.

use super::{
    linking::OWN,
    names::is_beyond,
    newest::{after_a_number, byte},
    number, packed,
    stored::stored,
    Sqlite, DROPPED, FRACTION, SEVERAL_FIELDS, TEXT, TRUTH, WHOLE,
};
use crate::{
    ask::{
        search::{as_whole, is_equal},
        words::caseless,
        Is, Linking, Network, Proposed, Refusal, Telling,
    },
    datum::{vocabulary as v, Content, Id, Link},
};
use rusqlite::{params_from_iter, types::Value, OptionalExtension};
use std::collections::HashMap;

/// So much of a text is in the index. A longer one is looked at itself.
const LONGEST: usize = 64;
/// So many bytes of a number are read in the index. One that takes more is kept under no field, and looked at itself.
const BYTES: usize = 5;

/// What connects nothing is a part of something when a datum connects it in one of these roles, or it may be one.
const MAKES_A_PART: [Id; 7] = [v::ALIAS, v::FIELD, v::STARTS_AT, v::ENDS_AT, v::READS, v::VIEW, v::WHY];

/// `stating` holds the facts by their field and their value, with small ASCII letters. SQLite knows no other letters, so
/// the texts with others are in `stating_beyond` too, and are compared one by one. `amounting` holds the numbers in any
/// field, for a number that is searched for as a word. Like `derivation`, they need no later form, and an older DNA keeps
/// them up without knowing them.
pub(super) fn indexes() -> String {
    let (field, value, is_stating) = (field(), value(), is_stating());
    format!(
        "create index if not exists stating on datum ({field}, kind, {value}) where {is_stating};
         create index if not exists stating_beyond on datum ({field}) where {is_stating} and {};
         create index if not exists amounting on datum (content) where {}",
        is_beyond_ascii(),
        is_number(),
    )
}

/// Whether it begins as a fact does and has a value of its own. Written the same in the index and in each question,
/// because SQLite uses such an index only when it can tell that it fits.
fn is_stating() -> String {
    format!(
        "kind in ({TEXT}, {WHOLE}, {FRACTION}, {TRUTH}) and substr(links, 1, 1) in (x'{:02x}', x'{:02x}')",
        byte(v::SUBJECT),
        byte(v::FIELD)
    )
}

/// Whether its content is a number, and not only a place in a set. A fact can name a set too, so what begins as a place
/// does is still taken when the role of a subject may be in it.
fn is_number() -> String {
    format!(
        "kind in ({WHOLE}, {FRACTION}) and \
         (substr(links, 1, 1) not in (x'{:02x}', x'{:02x}') or instr(links, x'{:02x}') > 0)",
        byte(v::MEMBER),
        byte(v::SET),
        byte(v::SUBJECT)
    )
}

fn is_beyond_ascii() -> String {
    format!("kind = {TEXT} and {}", is_beyond("content"))
}

fn value() -> String {
    format!("iif(kind = {TEXT}, lower(substr(content, 1, {LONGEST})), content)")
}

/// The number of the field as the links have it, when the field is the first or the second that is connected, and nothing
/// when it is neither or takes more bytes than are read.
fn field() -> String {
    let field = byte(v::FIELD);
    let number_at = |at: usize| after_a_number(at, BYTES, |end| format!("substr(links, {at}, {})", end - at));
    let second = after_a_number(2, BYTES, |role| {
        format!(
            "iif(substr(links, {role}, 1) = x'{field:02x}', {}, x'')",
            number_at(role + 1)
        )
    });
    format!("iif(substr(links, 1, 1) = x'{field:02x}', {}, {second})", number_at(2))
}

/// A number or a truth as the store keeps it, in each way that is equal to it, with the kind.
fn as_kept(content: &Content) -> Vec<(i64, Value)> {
    let fraction = |number: f64| (FRACTION, Value::Blob(number.to_be_bytes().to_vec()));
    let mut kept: Vec<(i64, Value)> = match content {
        Content::Text(_) => vec![],
        Content::Whole(whole) => {
            let same = *whole as f64;
            let is_same = as_whole(same) == Some(*whole);
            [(WHOLE, (*whole).into())]
                .into_iter()
                .chain(is_same.then(|| fraction(same)))
                .collect()
        }
        Content::Fraction(number) => [fraction(*number)]
            .into_iter()
            .chain(as_whole(*number).map(|whole| (WHOLE, whole.into())))
            .collect(),
        Content::Truth(truth) => vec![(TRUTH, i64::from(*truth).into())],
    };
    // Both zeros are one amount.
    if kept.contains(&(WHOLE, 0.into())) {
        kept.extend([fraction(0.0), fraction(-0.0)]);
    }
    kept
}

/// The number of a datum as the links have it.
fn number_of(id: Id) -> Vec<u8> {
    let mut link = packed::pack(&[Link { role: v::FIELD, to: id }]);
    link.remove(0);
    link
}

impl Sqlite {
    pub(super) fn find_stating(&self, field: Id, is: &Is, before: Id, most: usize) -> Result<Vec<Proposed>, Refusal> {
        let limit = i64::try_from(most).unwrap_or(i64::MAX);
        let mut found: Vec<(Id, bool)> = vec![];
        let fits = |id: Id| -> Result<bool, Refusal> {
            Ok(self.find(id)?.is_some_and(|datum| {
                datum.connects(Some(v::FIELD), field)
                    && match is {
                        Is::Content(content) => datum.content().is_some_and(|held| is_equal(held, content)),
                        Is::Datum(to) => datum.connects(Some(v::VALUE), *to),
                    }
            }))
        };
        // Those that name several fields are kept under no single one.
        let mut several = self.file.prepare_cached(
            "select datum from attached where target = ? and role = ? and field = ? and datum < ? order by datum desc",
        )?;
        let asked = [stored(field), stored(v::FIELD), SEVERAL_FIELDS, stored(before)];
        for id in several.query_map(asked, |row| number(row, 0))? {
            let id = id?;
            if fits(id)? {
                found.push((id, false));
            }
        }
        match is {
            Is::Datum(to) => {
                let mut linking = self.file.prepare_cached(
                    "select datum from attached where target = ? and role = ? and field = ? and datum < ?
                     order by datum desc limit ?",
                )?;
                let asked = [stored(*to), stored(v::VALUE), stored(field), stored(before), limit];
                for id in linking.query_map(asked, |row| number(row, 0))? {
                    found.push((id?, true));
                }
            }
            Is::Content(content) => {
                self.with_value(field, content, stored(before), limit, &mut found)?;
                // Those that do not begin as a fact does, or whose numbers are too long to be read in the index.
                let link = Link {
                    role: v::FIELD,
                    to: field,
                };
                for datum in self.find_unusual(link, None)? {
                    if datum.id < before && fits(datum.id)? {
                        found.push((datum.id, false));
                    }
                }
                let sql = format!(
                    "select id from datum where {} = x'' and {}",
                    self::field(),
                    is_stating()
                );
                let mut unread = self.file.prepare_cached(&sql)?;
                for id in unread.query_map([], |row| number(row, 0))? {
                    let id = id?;
                    if id < before && fits(id)? {
                        found.push((id, false));
                    }
                }
            }
        }
        // Of the same one twice, the certain one comes first.
        found.sort_unstable_by_key(|one| std::cmp::Reverse(*one));
        found.dedup_by_key(|(id, _)| *id);
        found.truncate(most);
        let proposed = found.into_iter().map(|(datum, certain)| Proposed {
            datum,
            by: None,
            certain,
        });
        Ok(proposed.collect())
    }

    pub(super) fn find_amounting(&self, content: &Content, before: Id, most: usize) -> Result<Vec<Id>, Refusal> {
        let sql = format!(
            "select id from datum where content = ? and {} and id < ? order by id desc limit ?",
            is_number()
        );
        let mut find = self.file.prepare_cached(&sql)?;
        let mut found = vec![];
        for (_, value) in as_kept(content) {
            let asked = [
                value,
                stored(before).into(),
                i64::try_from(most).unwrap_or(i64::MAX).into(),
            ];
            for id in find.query_map(params_from_iter(asked), |row| number(row, 0))? {
                found.push(id?);
            }
        }
        found.sort_unstable();
        found.dedup();
        found.reverse();
        found.truncate(most);
        Ok(found)
    }

    /// Adds the facts of a field that have a value, as far as the indexes know them.
    fn with_value(
        &self,
        field: Id,
        content: &Content,
        before: i64,
        limit: i64,
        found: &mut Vec<(Id, bool)>,
    ) -> Result<(), Refusal> {
        let (key, is_stating) = (self::field(), is_stating());
        let mut asked: Vec<(i64, Value)> = vec![];
        let mut certain = true;
        match content {
            Content::Text(text) => {
                let text = caseless(text);
                let short: String = text.chars().take(LONGEST).collect();
                certain = text.is_ascii() && short.len() < LONGEST;
                asked.push((TEXT, short.into()));
            }
            number => asked = as_kept(number),
        }
        let sql = format!(
            "select id from datum where {key} = ? and kind = ? and {} = ? and {is_stating} and id < ?
             order by id desc limit ?",
            value()
        );
        let mut find = self.file.prepare_cached(&sql)?;
        for (kind, value) in asked {
            let asked = [
                Value::Blob(number_of(field)),
                kind.into(),
                value,
                before.into(),
                // Of those that only may be it, any number can be passed over.
                if certain { limit } else { -1 }.into(),
            ];
            let mut left = limit;
            for id in find.query_map(params_from_iter(asked), |row| number(row, 0))? {
                let id = id?;
                let is_it = |id| -> Result<bool, Refusal> {
                    let datum = self.find(id)?;
                    Ok(datum.is_some_and(|one| one.content().is_some_and(|held| is_equal(held, content))))
                };
                if certain || is_it(id)? {
                    found.push((id, true));
                    left -= 1;
                    if left == 0 {
                        break;
                    }
                }
            }
        }
        if let Content::Text(text) = content {
            let text = caseless(text);
            let sql = format!(
                "select id, content from datum where {key} = ? and {is_stating} and {} and id < ? order by id desc",
                is_beyond_ascii()
            );
            let mut find = self.file.prepare_cached(&sql)?;
            let mut rows = find.query(params_from_iter([Value::Blob(number_of(field)), before.into()]))?;
            while let Some(row) = rows.next()? {
                if caseless(&row.get::<_, String>(1)?) == text {
                    found.push((number(row, 0)?, true));
                }
            }
        }
        Ok(())
    }

    /// Tells of each datum at once what `Telling` says, as far as a few questions for all of them show it.
    pub(super) fn tell_of(&self, datums: &[Proposed]) -> Result<Vec<Telling>, Refusal> {
        let mut told: Vec<Linking> = vec![];
        let mut plain: Vec<Option<(Id, bool)>> = vec![];
        // Of each that is a fact, its place, its thing and its field.
        let mut facts: Vec<(usize, i64, i64)> = vec![];
        let borne_on = self.borne_on(datums.len())?;
        let mut read = self.file.prepare_cached("select links, kind from datum where id = ?")?;
        let mut row_of = |id: i64| {
            read.query_row([id], |row| Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, i64>(1)?)))
                .optional()
        };
        let roles = MAKES_A_PART.map(|role| stored(role).to_string()).join(", ");
        let mut is_part = self.file.prepare_cached(&format!(
            "select 1 from attached where target = ? and role in ({roles})"
        ))?;
        // Whether a thing connects nothing, was not dropped, and nothing bears on it.
        let mut things: HashMap<i64, bool> = HashMap::new();
        for (at, one) in datums.iter().enumerate() {
            let id = stored(one.datum);
            told.push(Linking {
                datum: one.datum,
                by: one.by,
                is_plain: false,
            });
            plain.push(None);
            let Some((links, _)) = row_of(id)?.filter(|(_, kind)| *kind != DROPPED) else {
                continue;
            };
            if links.is_empty() {
                let is_alone = id > 0 && !borne_on.has(id)? && !is_part.exists([id])?;
                plain[at] = is_alone.then_some((one.datum, true));
                continue;
            }
            let Some((thing, field)) = plain_fact(&links) else {
                continue;
            };
            let is_there = match things.get(&stored(thing)) {
                Some(is_there) => *is_there,
                None => {
                    let is_there = row_of(stored(thing))?
                        .is_some_and(|(links, kind)| links.is_empty() && kind != DROPPED)
                        && !borne_on.has(stored(thing))?;
                    things.insert(stored(thing), is_there);
                    is_there
                }
            };
            if is_there && !borne_on.has(id)? {
                facts.push((at, stored(thing), stored(field)));
                plain[at] = Some((thing, field == v::NAME));
            }
        }
        for at in self.beside_others(&facts)? {
            plain[at] = None;
        }
        if told.iter().any(|one| one.by.is_none()) {
            self.tell_authors(&mut told)?;
        }
        let told = told.into_iter().zip(plain);
        Ok(told.map(|(one, plain)| Telling { by: one.by, plain }).collect())
    }
}

/// The thing and the field of a fact that names one of each, and says nothing of when and where it holds.
fn plain_fact(links: &[u8]) -> Option<(Id, Id)> {
    let mut fact = [None; 2];
    for link in &packed::unpack(links)? {
        if OWN.contains(&link.role) {
            return None;
        }
        if let Some(at) = [v::SUBJECT, v::FIELD].iter().position(|role| *role == link.role) {
            if fact[at].replace(link.to).is_some() {
                return None;
            }
        }
    }
    fact[0].zip(fact[1])
}
