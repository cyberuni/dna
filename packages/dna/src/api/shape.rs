//! Datums, recordings and answers, as they are written in JSON.

use super::{names::Names, Failure};
use crate::{
    ask::{fields::by_recording, moment, FieldState, Found, Member, Network, Old, Other, Reader, Reading},
    datum::{vocabulary as v, Body, Content, Datum, Id, Recording},
    derive::{self, Cause, Gone, Judge, Reason, Report, State, Why},
    follow::{Change, Kind},
};
use serde_json::{json, Map, Value};
use std::cell::RefCell;

pub fn to_content(value: &Value) -> Result<Option<Content>, Failure> {
    Ok(match value {
        Value::Null => None,
        Value::Bool(truth) => Some(Content::Truth(*truth)),
        Value::String(text) => Some(Content::Text(text.clone())),
        Value::Number(number) => match (number.as_i64(), number.as_f64()) {
            (Some(whole), _) => Some(Content::Whole(whole)),
            // A whole number too large to keep exactly is refused, never rounded.
            (None, Some(fraction)) if !number.is_u64() => Some(Content::Fraction(fraction)),
            _ => return Err(Failure::new("not-content", format!("{number} is too large"))),
        },
        _ => {
            return Err(Failure::new(
                "not-content",
                "content is a text, a number, true, false or null",
            ))
        }
    })
}

pub fn content(content: Option<&Content>) -> Value {
    match content {
        None => Value::Null,
        Some(Content::Text(text)) => text.as_str().into(),
        Some(Content::Whole(number)) => (*number).into(),
        Some(Content::Fraction(number)) => (*number).into(),
        Some(Content::Truth(truth)) => (*truth).into(),
    }
}

pub fn datum(names: &Names<'_>, datum: &Datum) -> Value {
    let mut connects: Map<String, Value> = Map::new();
    for link in &datum.links {
        let all = connects.entry(names.role_text(link.role)).or_insert_with(|| json!([]));
        if let Value::Array(all) = all {
            all.push(names.text(link.to).into());
        }
    }
    let mut shown = json!({ "id": names.text(datum.id), "content": content(datum.content()), "connects": connects });
    match datum.body {
        Body::Erased => shown["gone"] = "erased".into(),
        Body::Dropped => shown["gone"] = "dropped".into(),
        Body::Held(_) => {}
    }
    shown
}

/// A text that is told only as an alias, because it does not stand as itself (ask#R1390).
pub fn only_as_alias(names: &Names<'_>, text: &Datum) -> Value {
    json!({
        "id": names.text(text.id), "content": content(text.content()), "connects": {}, "recording": null,
        "only_as_alias": true,
    })
}

/// Adds what a datum has in some roles from what it replaced, so that nobody has to follow a long chain for it
/// (ask#R1110).
pub fn put_takes_over<N: Network + ?Sized>(
    names: &Names<'_>,
    reader: &Reader<'_, N>,
    id: Id,
    roles: &[Id],
    shown: &mut Value,
) -> Result<(), Failure> {
    if roles.is_empty() {
        return Ok(());
    }
    if let Some(all) = reader.takes_over(id, roles)? {
        let all = all
            .into_iter()
            .map(|(role, to)| (names.role_text(role), names.texts(&to).into()));
        shown["takes_over"] = Value::Object(all.collect());
    }
    Ok(())
}

/// A member as it was captured, with the state of some of its fields.
pub fn member<N: Network + ?Sized>(
    names: &Names<'_>,
    reader: &Reader<'_, N>,
    member: &Member,
    scope: Option<Id>,
    fields: &[Id],
) -> Result<Value, Failure> {
    let network = reader.network();
    let held = network
        .find(member.datum)?
        .ok_or_else(|| Failure::not_held(member.datum))?;
    let mut shown = datum(names, &held);
    shown["membership"] = names.text(member.membership).into();
    let by = network.recording(member.datum)?;
    shown["recording"] = by.map(|by| recording(names, &by)).into();
    shown["types"] = names.texts(&reader.types(member.datum, scope)?).into();
    if !fields.is_empty() {
        let mut states = vec![];
        for asked in fields {
            let found = reader.field(member.datum, *asked)?;
            for state in found.iter().filter(|state| state.scope == scope) {
                states.push(field(names, reader, state)?);
            }
        }
        shown["state"] = states.into();
    }
    Ok(shown)
}

pub fn recording(names: &Names<'_>, recording: &Recording) -> Value {
    json!({
        "id": names.text(recording.id),
        "at": moment::format(recording.at),
        "by": names.text(recording.by),
        "from": recording.from.map(|id| names.text(id)),
        "why": recording.why.map(|id| names.text(id)),
        "view": recording.view.map(|id| names.text(id)),
    })
}

pub fn field<N: Network + ?Sized>(
    names: &Names<'_>,
    reader: &Reader<'_, N>,
    state: &FieldState,
) -> Result<Value, Failure> {
    field_with(names, reader, state, usize::MAX, &[])
}

/// A field read as "every" has several facts, and they do not contradict each other.
pub fn disagree<N: Network + ?Sized>(reader: &Reader<'_, N>, state: &FieldState) -> bool {
    // Who recorded each of those that were merged is no dispute.
    let is_current = state.field != v::BY && reader.schema().rule(state.field).0 == v::CURRENT;
    is_current && matches!(&state.reading, Reading::Facts(facts) if facts.len() > 1)
}

/// The same with no more than so many of its facts, each with what it takes over in some roles.
pub fn field_with<N: Network + ?Sized>(
    names: &Names<'_>,
    reader: &Reader<'_, N>,
    state: &FieldState,
    most: usize,
    taken: &[Id],
) -> Result<Value, Failure> {
    let rule = reader.schema().rule(state.field).0;
    let mut shown = json!({
        "field": names.text(state.field), "scope": state.scope.map(|id| names.text(id)), "rule": names.role_text(rule),
    });
    match &state.reading {
        Reading::Facts(facts) => {
            shown["disagree"] = disagree(reader, state).into();
            // Whether an application says that the field holds one value, or DNA only reads it so.
            shown["rule_set"] = reader.schema().sets_rule(state.field).into();
            shown["facts"] = facts
                .iter()
                .take(most)
                .map(|one| {
                    fact(
                        names,
                        reader,
                        &one.fact,
                        &one.recording,
                        one.source,
                        one.in_doubt,
                        taken,
                    )
                })
                .collect::<Result<_, _>>()?;
        }
        Reading::Total(total) => {
            shown["total"] = content(Some(total));
            shown["total_in_doubt_because_of"] = names.texts(&state.total_in_doubt).into();
        }
        Reading::NoTotal(facts) => shown["no_total_because_of"] = names.texts(facts).into(),
    }
    shown["rule_unusable"] = state.rule_unusable.into();
    shown["unplaced"] = names.texts(&state.unplaced).into();
    shown["history_dropped"] = state.history_dropped.into();
    Ok(shown)
}

fn fact<N: Network + ?Sized>(
    names: &Names<'_>,
    reader: &Reader<'_, N>,
    fact: &Datum,
    by: &Recording,
    source: Id,
    in_doubt: bool,
    taken: &[Id],
) -> Result<Value, Failure> {
    let mut shown = datum(names, fact);
    shown["recording"] = recording(names, by);
    shown["source"] = names.text(source).into();
    shown["in_doubt"] = in_doubt.into();
    put_takes_over(names, reader, fact.id, taken, &mut shown)?;
    Ok(shown)
}

/// A fact that its field does not give, with what became of it.
pub fn other<N: Network + ?Sized>(
    names: &Names<'_>,
    reader: &Reader<'_, N>,
    other: &Other,
    taken: &[Id],
) -> Result<Value, Failure> {
    let mut shown = fact(
        names,
        reader,
        &other.fact,
        &other.recording,
        other.source,
        other.in_doubt,
        taken,
    )?;
    shown["corrected_by"] = names.texts(&other.corrected_by).into();
    shown["removed_by"] = names.texts(&other.removed_by).into();
    shown["ended_by"] = names.texts(&other.ended_by).into();
    shown["starts_later"] = other.starts_later.into();
    Ok(shown)
}

/// A kept answer as it was captured, with whether it still stands.
pub fn report<N: Network + ?Sized>(
    names: &Names<'_>,
    reader: &Reader<'_, N>,
    report: &Report,
) -> Result<Value, Failure> {
    let network = reader.network();
    let held = network
        .find(report.answer)?
        .ok_or_else(|| Failure::not_held(report.answer))?;
    let mut shown = datum(names, &held);
    let by = network.recording(report.answer)?;
    shown["recording"] = by.map(|by| recording(names, &by)).into();
    (shown["state"], shown["because"]) = judged(names, report);
    Ok(shown)
}

/// A thing or a note that was found, and why.
pub fn found<N: Network + ?Sized>(
    names: &Names<'_>,
    reader: &Reader<'_, N>,
    found: &Found,
    scope: Option<Id>,
    old: Old,
    judge: Option<&RefCell<Judge<'_, N>>>,
) -> Result<Value, Failure> {
    let captured = |id: Id| -> Result<Value, Failure> {
        let held = reader.network().find(id)?.ok_or_else(|| Failure::not_held(id))?;
        let mut shown = datum(names, &held);
        let by = reader.network().recording(id)?;
        shown["recording"] = by.map(|by| recording(names, &by)).into();
        Ok(shown)
    };
    let became = |shown: &mut Value, id: Id, scope: Option<Id>| -> Result<(), Failure> {
        let became = reader.became(id, scope)?;
        let parts = [
            ("corrected_by", became.corrected_by),
            ("removed_by", became.removed_by),
            ("ended_by", became.ended_by),
        ];
        for (name, by) in parts.into_iter().filter(|(_, by)| !by.is_empty()) {
            shown[name] = names.texts(&by).into();
        }
        if became.starts_later {
            shown["starts_later"] = true.into();
        }
        Ok(())
    };
    let mut thing = captured(found.datum)?;
    thing["by_name"] = found.by_name.into();
    if !found.datum.is_vocabulary() {
        became(&mut thing, found.datum, None)?;
    }
    let mut fits = vec![];
    for fit in &found.fits {
        let told = reader.told(fit.datum, old, scope, || Ok(false))?;
        let stands = fit.alias.is_none() || told.is_some();
        let mut shown = match stands {
            true => captured(fit.datum)?,
            false => {
                let text = reader.network().find(fit.datum)?;
                only_as_alias(names, &text.ok_or_else(|| Failure::not_held(fit.datum))?)
            }
        };
        if let (Some(thing), Some(recording)) = (fit.recorded, reader.network().recording(fit.datum)?) {
            let held = by_recording(thing, fit.datum, recording.by);
            shown = datum(names, &held);
            shown["recording"] = self::recording(names, &recording);
        }
        shown["holds"] = fit.holds.into();
        if let Some(connection) = fit.alias {
            shown["alias"] = names.text(connection).into();
            let by = reader.network().recording(connection)?;
            shown["alias_recording"] = by.map(|by| recording(names, &by)).into();
        }
        if !fit.holds {
            became(&mut shown, fit.alias.unwrap_or(fit.datum), scope)?;
        } else if let Some(judge) = judge.filter(|_| stands) {
            if derive::is_kept(reader, fit.datum)? {
                let report = judge.borrow_mut().report_on_found(fit.datum)?;
                (shown["state"], shown["because"]) = judged(names, &report);
            }
        }
        fits.push(shown);
    }
    thing["fits"] = fits.into();
    thing["more_fits"] = found.more_fits.into();
    Ok(thing)
}

/// Whether a kept answer still stands, and why not.
fn judged(names: &Names<'_>, report: &Report) -> (Value, Value) {
    let state = match report.state {
        State::Fresh => "fresh",
        State::Stale => "stale",
        State::Unknown => "unknown",
    };
    (
        state.into(),
        report.because.iter().map(|one| reason(names, one)).collect(),
    )
}

fn reason(names: &Names<'_>, reason: &Reason) -> Value {
    let (cause, why) = match reason.cause {
        Cause::Corrected => ("corrected", None),
        Cause::Changed => ("changed", None),
        Cause::Erased => ("erased", None),
        Cause::InDoubt => ("in-doubt", None),
        Cause::Derived(_) => ("derived", None),
        Cause::CannotTell(why) => (
            "cannot-tell",
            Some(match why {
                Why::NothingKnown => "nothing-known",
                Why::UnusedPart => "unused-part",
                Why::AnotherStore => "another-store",
                Why::EndedBefore => "ended-before",
                Why::UnclearMoment => "unclear-moment",
                Why::HistoryDropped => "history-dropped",
            }),
        ),
    };
    let totals = reason.totals.iter().map(|one| {
        json!({
            "thing": names.text(one.thing),
            "scope": one.scope.map(|id| names.text(id)),
            "field": names.text(one.field),
            "was": content(one.was.as_ref()),
            "now": content(one.now.as_ref()),
        })
    });
    json!({
        "source": names.text(reason.source),
        "cause": cause,
        "why": why,
        "was": names.texts(&reason.was),
        "now": names.texts(&reason.now),
        "totals": totals.collect::<Vec<_>>(),
    })
}

pub fn change(names: &Names<'_>, change: &Change, within: Option<usize>) -> Value {
    let shown = change.datums.iter().take(within.unwrap_or(usize::MAX));
    let kind = match change.kind {
        Kind::Captured => "captured",
        Kind::Erased => "erased",
        Kind::Dropped => "dropped",
    };
    json!({
        "kind": kind,
        "point": names.text(change.point()),
        "recording": recording(names, &change.recording),
        "gone": names.texts(&change.gone()),
        "count": change.datums.len(),
        "datums": shown.map(|one| datum(names, one)).collect::<Vec<_>>(),
    })
}

/// Why nothing holds in the place of a source (R1086).
pub fn gone(why: Gone) -> &'static str {
    match why {
        Gone::Erased => "erased",
        Gone::Removed => "removed",
        Gone::Ended => "ended",
    }
}
