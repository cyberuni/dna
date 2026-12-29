//! The request `log`: what was done, step by step (follow#R1375).

use super::{
    names::Names,
    part::{After, Part},
    request::{AskedLog, AskedPart},
    shape, Answer, Failure,
};
use crate::{
    ask::{moment, Place, Reader, Refusal, Settings, Toward},
    datum::Id,
    follow::{
        steps::{self, About, At, From, Question, Said, Step},
        BEGINNING,
    },
    store::Store,
};
use serde_json::{json, Value};

/// A point that this store gave.
fn point(store: &dyn Store, names: &Names<'_>, text: &str) -> Result<Id, Failure> {
    let id = names.id(text)?;
    let is_one = store.recording(id)?.is_some_and(|recording| recording.id == id);
    is_one.then_some(id).ok_or_else(|| Failure::not_held(id))
}

/// The point after which everything was recorded from a date on, or after another point.
fn since(store: &dyn Store, names: &Names<'_>, text: &str, now: i64) -> Result<Id, Failure> {
    if text == "beginning" {
        return Ok(BEGINNING);
    }
    // Two recordings in one moment are given two times, so the last can be a little after now.
    let now = store.last()?.map_or(now, |last| last.at.max(now));
    match moment::parse(text) {
        Some(at) if at > now => Err(Refusal::LaterThanNow.into()),
        Some(at) => Ok(store
            .last_until(at.saturating_sub(1))?
            .map_or(BEGINNING, |last| last.id)),
        None => point(store, names, text),
    }
}

pub fn asked(
    store: &dyn Store,
    names: &Names<'_>,
    reader: &Reader<'_, dyn Store + '_>,
    settings: &Settings,
    asked: &AskedLog,
) -> Answer {
    let about = match asked.about.as_deref() {
        None => None,
        Some(text) => {
            let id = names.id(text)?;
            match store.recording(id)? {
                Some(recording) if recording.id == id => Some(About::Change(id)),
                _ => {
                    reader.named(id)?;
                    Some(About::Datum(id))
                }
            }
        }
    };
    let since = asked
        .since
        .as_deref()
        .map(|text| since(store, names, text, settings.now))
        .transpose()?;
    let given = asked.part.clone().unwrap_or_default();
    // A point stands in the place of a continuation.
    let beyond = match given.from.as_deref() {
        Some(text) if names.id(text).is_ok() => Some(point(store, names, text)?),
        _ => None,
    };
    let from = given.from.filter(|_| beyond.is_none());
    let mut part = Part::of(names, settings, ("log", &about, since), &AskedPart { from, ..given })?;
    if asked.oldest_first {
        if part.after.is_some() && part.toward == Toward::End {
            let why = "the part does not go on from this question";
            return Err(Failure::new("another-question", why));
        }
        part.toward = Toward::Start;
    }
    let from = match (&part.after, beyond) {
        (_, Some(point)) => From::Change(point),
        (Some(after), _) => From::Step(place_of(after)),
        _ => From::TheEnd,
    };
    let found = steps::log(
        reader,
        settings,
        &|after, before, way, most| store.changes_between(after, before, way, most),
        &Question {
            about,
            only: settings.only.as_deref(),
            since: since.unwrap_or(BEGINNING),
            // The newest comes first, so the other end is the oldest.
            way: match part.toward {
                Toward::End => Toward::Start,
                Toward::Start => Toward::End,
            },
            from,
            most: part.most,
        },
    )?;
    let mut told = json!({
        "steps": found.steps.iter().map(|one| step(names, one)).collect::<Vec<_>>(),
        "more": found.next.is_some(),
        "next": found.next.map(|at| part.next(&after(at))),
        "not_in_view": found.not_in_view,
    });
    if let Some(since) = since {
        told["since"] = match since {
            BEGINNING => "beginning".into(),
            since => names.text(since).into(),
        };
    }
    if found.is_stopped {
        told["looked_at"] = steps::LOOKED_AT.into();
    }
    Ok(told)
}

/// A step in the form of a place in a list, so that a continuation of `log` reads as every other one does.
fn after(At { datum, nth }: At) -> After {
    #[allow(clippy::cast_precision_loss)]
    let position = (nth > 0).then_some(nth as f64);
    After {
        scope: None,
        place: Place {
            position,
            membership: datum,
        },
        datum,
    }
}

fn place_of(after: &After) -> At {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let nth = after.place.position.map_or(0, |nth| nth as u64);
    At {
        datum: after.datum,
        nth,
    }
}

fn step(names: &Names<'_>, step: &Step) -> Value {
    let said = |said: &Option<Said>| match said {
        None => Value::Null,
        Some(Said::Datum(id)) => json!({ "id": names.text(*id) }),
        Some(Said::Content(content)) => json!({ "content": shape::content(Some(content)) }),
    };
    json!({
        "recorded_at": moment::format(step.recording.at),
        "by": names.text(step.recording.by),
        "did": step.did.word(),
        "about": step.about.map(|id| names.text(id)),
        "field": step.field.map(|id| names.text(id)),
        "value": said(&step.value),
        "was": said(&step.was),
        "datum": names.text(step.at.datum),
        "ends_change": step.ends_change,
        "point": names.text(step.recording.id),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datum::vocabulary as v;

    #[test]
    fn a_step_is_a_place_and_back() {
        for nth in [0, 1, 1 << 20, (100_000 << 20) + 7] {
            let at = At { datum: v::NAME, nth };
            assert_eq!(place_of(&after(at)), at);
        }
    }
}
