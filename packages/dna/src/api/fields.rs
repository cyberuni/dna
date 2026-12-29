//! Which fields there are, and what one is for (ask#R1331 to ask#R1333).

use super::{names::Names, shape, Answer, Failure};
use crate::{
    ask::{words::caseless, Reader, Reading, Used},
    datum::{described::described, vocabulary as v, Content, Id},
    store::Store,
};
use serde_json::{json, Value};
use std::num::NonZeroUsize;

const MOST: usize = 100;
/// No answer has more fields than this.
const AT_MOST: usize = 1000;
/// The newest facts that are given with one field.
const NEWEST: usize = 5;
/// After so many fields the facts that were looked at are forgotten. Each can have `MOST_FACTS`.
const AT_ONCE: usize = 10;

type Reads<'s> = Reader<'s, dyn Store + 's>;

/// What a question reads the fields with: as the view has them, and what each is called and is for, which is told whoever
/// said it, and wherever (reach#R1102).
struct Fields<'n, 's> {
    names: &'n Names<'s>,
    reader: &'n Reads<'s>,
    whole: Reads<'s>,
}

/// The fields of a view or of the store, a part of them, and apart from these the words of DNA that are used.
pub(super) fn all<'s>(
    names: &Names<'s>,
    reader: &Reads<'s>,
    after: Option<&str>,
    most: Option<NonZeroUsize>,
) -> Answer {
    let fields = Fields::of(names, reader)?;
    let (found, outside) = reader.fields(usize::MAX)?;
    let count = found.len();
    // In the order of the names, without regard to letter case, and those of one name in recorded order.
    let mut found = found
        .into_iter()
        .map(|id| {
            let name = fields.names(id)?.0;
            Ok((caseless(name.as_deref().unwrap_or_default()).into_owned(), id, name))
        })
        .collect::<Result<Vec<_>, Failure>>()?;
    found.sort_unstable();
    if let Some(after) = after {
        let id = names.id(after)?;
        // What was erased has no name any more, and so no place in the order.
        let Some(last) = found.iter().position(|one| one.1 == id) else {
            let why =
                "is not among these fields any more, so the list cannot go on after it. Begin again without `after`";
            return Err(Failure::new("not-named", format!("{} {why}", names.text(id))));
        };
        found.drain(..=last);
    }
    let most = most.map_or(MOST, NonZeroUsize::get).min(AT_MOST);
    let more = found.len() > most;
    found.truncate(most);
    let next = found.last().filter(|_| more).map(|(_, id, _)| names.text(*id));
    let ids: Vec<Id> = found.iter().map(|(_, id, _)| *id).collect();
    let mut shown = vec![];
    for ((_, id, name), (_, used)) in found.into_iter().zip(used(reader, &ids)?) {
        shown.push(fields.one(id, name, &used)?);
    }
    let mut words: Vec<Id> = v::ALL.iter().map(|(word, _)| *word).collect();
    words.sort_unstable_by_key(|word| v::named_as(*word));
    let mut built_in = vec![];
    for (word, used) in used(reader, &words)? {
        if word == v::BY || used.count > 0 {
            built_in.push(fields.one(word, Some(v::named_as(word).into()), &used)?);
        }
    }
    let mut told = json!({ "fields": shown, "count": count, "next": next, "built_in": built_in });
    if reader.view().is_some() {
        told["not_in_view"] = outside.into();
    }
    Ok(told)
}

/// Only how many there are, as far as a number. It looks at no more, so it is quick also where there are very many.
pub(super) fn counted(reader: &Reads<'_>, count_to: NonZeroUsize) -> Answer {
    let found = reader.fields(count_to.get())?.0;
    Ok(json!({ "count": found.len() }))
}

fn used(reader: &Reads<'_>, fields: &[Id]) -> Result<Vec<(Id, Used)>, Failure> {
    let mut all = vec![];
    for some in fields.chunks(AT_ONCE) {
        let apart = reader.anew()?;
        for &id in some {
            all.push((id, apart.used(id, 0)?));
        }
    }
    Ok(all)
}

/// One field, also when it is not in the view.
pub(super) fn one<'s>(names: &Names<'s>, reader: &Reads<'s>, id: Id) -> Answer {
    // Looked at before it is named, because what a question names is in the view for it.
    let mut in_view = false;
    for &one in reader.all_merged(id)?.iter() {
        in_view |= reader.is_shown(one)?;
    }
    reader.named(id)?;
    if !reader.is_field(id)? {
        return Err(Failure::new("not-named", format!("{} is no field", names.text(id))));
    }
    let fields = Fields::of(names, reader)?;
    let used = reader.used(id, NEWEST)?;
    let (name, called) = fields.names(id)?;
    let mut told = fields.one(id, name, &used)?;
    if let Some(called) = called {
        told["called"] = called.into();
    }
    told["in_view"] = in_view.into();
    told["built_in"] = id.is_vocabulary().into();
    let mut aliases: Vec<String> = fields
        .whole
        .aliased(None, Some(id), false)?
        .into_iter()
        .map(|one| one.alias)
        .collect();
    aliases.dedup();
    told["aliases"] = aliases.into();
    let recording = fields.whole.recording(id)?;
    told["recording"] = recording.map(|one| shape::recording(names, &one)).into();
    let (rule, unusable) = reader.schema().rule(id);
    told["rule"] = names.role_text(rule).into();
    told["rule_set"] = reader.schema().sets_rule(id).into();
    if unusable {
        told["rule_unusable"] = true.into();
    }
    let mut newest = vec![];
    for id in used.newest {
        let fact = reader.network().find(id)?.ok_or_else(|| Failure::not_held(id))?;
        let mut shown = shape::datum(names, &fact);
        let by = reader.recording(id)?;
        shown["recording"] = by.map(|by| shape::recording(names, &by)).into();
        newest.push(shown);
    }
    told["newest"] = newest.into();
    Ok(json!({ "field": told }))
}

impl<'n, 's> Fields<'n, 's> {
    fn of(names: &'n Names<'s>, reader: &'n Reads<'s>) -> Result<Self, Failure> {
        let whole = reader.of_everybody()?;
        Ok(Fields { names, reader, whole })
    }

    /// The name by which a command finds it, and what answers call it when that is another one (ask#R1332).
    fn names(&self, id: Id) -> Result<(Option<String>, Option<String>), Failure> {
        if id.is_vocabulary() {
            return Ok((Some(v::named_as(id).into()), None));
        }
        let called = self.names.called(&self.whole, id)?;
        let given = self.whole.names_given(id)?;
        let is_called_so = |name: &str| {
            called
                .as_deref()
                .is_some_and(|called| caseless(called) == caseless(name))
        };
        let leading = given.iter().max_by_key(|(name, by)| (is_called_so(name), *by));
        match leading {
            // As it is called, also when the alias has another letter case.
            Some((name, _)) if !is_called_so(name) => Ok((Some(name.clone()), called)),
            _ => Ok((called, None)),
        }
    }

    fn one(&self, id: Id, name: Option<String>, used: &Used) -> Result<Value, Failure> {
        let mut told = json!({
            "id": self.names.text(id),
            "name": name,
            "description": self.description(id)?,
            "used": used.count,
            "counted_all": used.counted_all,
        });
        // Each datum has one, so to count them says nothing of the field.
        if id == v::BY {
            told["used"] = Value::Null;
            told["counted_all"] = true.into();
        }
        Ok(told)
    }

    /// What holds for it in `dna:description`. When several do, all of them.
    fn description(&self, id: Id) -> Result<Option<String>, Failure> {
        if id.is_vocabulary() {
            return Ok(Some(described(id).into()));
        }
        // As the view has it, and as anybody said it for a field that the view says nothing of.
        let mut said = description_in(self.reader, id)?;
        if said.is_empty() {
            said = description_in(&self.whole, id)?;
        }
        Ok((!said.is_empty()).then(|| said.join(" / ")))
    }
}

fn description_in(reader: &Reads<'_>, id: Id) -> Result<Vec<String>, Failure> {
    let mut said = vec![];
    for state in &reader.field(id, v::DESCRIPTION)? {
        if let Reading::Facts(facts) = &state.reading {
            said.extend(facts.iter().filter_map(|one| match one.fact.content()? {
                Content::Text(text) => Some(text.clone()),
                Content::Whole(number) => Some(number.to_string()),
                Content::Fraction(number) => Some(number.to_string()),
                Content::Truth(truth) => Some(truth.to_string()),
            }));
        }
    }
    said.dedup();
    Ok(said)
}
