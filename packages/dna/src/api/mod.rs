//! One set of requests that every way into DNA carries, so the same request gives the same outcome everywhere.

mod failure;
mod names;
mod request;
mod shape;

pub use failure::Failure;
pub use request::Request;

use crate::{
    ask::{moment, Reader, Settings, Voices, Way, WorldTime},
    capture::{instances, Capture, Edit, Meaning, NewDatum, NewInstance, Ref, Start, Who, Written},
    datum::{vocabulary as v, Id, Link},
    follow::BEGINNING,
    forget::{self, Erasure},
    store::Store,
};
use names::Names;
use request::{Asked, OneOrMany};
use serde_json::{json, Map, Value};

type Answer = Result<Value, Failure>;

/// The most datums or changes given at once when the request does not say.
const MOST: usize = 1000;

/// Does what a request asks, and gives the answer.
pub fn run(store: &mut dyn Store, request: &Request, now: i64) -> Answer {
    let done = change(store, request, now);
    done.map_err(|failure| named(store, failure))
}

/// Answers a request that changes nothing.
pub fn read(store: &dyn Store, request: &Request, now: i64) -> Answer {
    answer(store, request, now).map_err(|failure| named(store, failure))
}

/// Says what is wrong with the datums as an actor knows them.
pub fn named(store: &dyn Store, failure: Failure) -> Failure {
    match Names::of(store) {
        Ok(names) => failure.named(&names),
        Err(_) => failure,
    }
}

fn change(store: &mut dyn Store, request: &Request, now: i64) -> Answer {
    match request {
        Request::Capture(asked) => {
            let capture = to_capture(store, asked)?;
            let written = store.capture(&capture, now)?;
            captured(store, asked, &written)
        }
        Request::Edit(asked) => {
            let (edit, settings) = {
                let names = Names::of(store)?;
                let mut edit = Edit::of(names.id(&asked.fact)?, Id(0));
                edit.by = asked.by.as_deref().map(|by| names.id(by).map(Ref::Held)).transpose()?;
                edit.from = asked
                    .from
                    .as_deref()
                    .map(|from| names.id(from).map(Ref::Held))
                    .transpose()?;
                edit.why = asked
                    .why
                    .as_deref()
                    .map(|why| names.id(why).map(Ref::Held))
                    .transpose()?;
                edit.content = asked.content.as_ref().map(shape::to_content).transpose()?.flatten();
                edit.value = asked.value.as_deref().map(|value| names.id(value)).transpose()?;
                edit.meaning = asked.meaning.as_deref().map(to_meaning).transpose()?;
                edit.start = asked
                    .starts
                    .as_deref()
                    .map(|starts| match moment::parse(starts) {
                        Some(_) => Ok(Start::Date(starts.into())),
                        None => names.id(starts).map(Start::Point),
                    })
                    .transpose()?;
                let instance = names.instance(asked.instance.as_deref())?;
                (
                    edit,
                    Settings {
                        instance,
                        ..Settings::of(Id(0), now)
                    },
                )
            };
            let capture = edit.capture(store, &settings)?;
            let written = store.capture(&capture, now)?;
            let names = Names::of(store)?;
            Ok(json!({ "fact": names.text(written.ids()[0]), "point": names.text(written.recording.id) }))
        }
        Request::SetUp(asked) => {
            let capture = {
                let names = Names::of(store)?;
                // A person is named by identity, or by a name that makes a new datum.
                let who = |text: &String| names.id(text).map_or_else(|_| Who::Named(text.clone()), Who::Held);
                let mut new = NewInstance {
                    name: asked.name.clone(),
                    by: asked.by.as_ref().map(who),
                    ..Default::default()
                };
                new.voices = asked.voices.iter().map(who).collect();
                new.may_erase = asked.may_erase.iter().map(who).collect();
                for (field, rule) in &asked.reads {
                    new.reads.push((names.id(field)?, names.id(rule)?));
                }
                for (field, meaning) in &asked.edits {
                    new.edits.push((names.id(field)?, to_meaning(meaning)?));
                }
                new.may_drop = asked
                    .may_drop
                    .iter()
                    .map(|field| names.id(field))
                    .collect::<Result<_, _>>()?;
                new.capture(store)?
            };
            let written = store.capture(&capture, now)?;
            let names = Names::of(store)?;
            let (instance, by) = (names.text(written.ids()[0]), names.text(written.recording.by));
            Ok(json!({ "instance": instance, "by": by, "point": names.text(written.recording.id) }))
        }
        Request::Erase(asked) => {
            let request = {
                let names = Names::of(store)?;
                forget::Request {
                    datums: asked.datums.iter().map(|id| names.id(id)).collect::<Result<_, _>>()?,
                    by: names.id(asked.by.as_deref().ok_or_else(Failure::no_author)?)?,
                    why: asked.why.as_deref().map(|why| names.id(why)).transpose()?,
                    instance: match &asked.instance {
                        Some(instance) => names.instance(Some(instance))?,
                        None => None,
                    },
                }
            };
            let erased = store.erase(&request, now)?;
            let names = Names::of(store)?;
            Ok(json!({
                "erased": names.texts(&erased.erased),
                "already_erased": names.texts(&erased.already_erased),
                "already_dropped": names.texts(&erased.already_dropped),
                "record": erased.record.map(|id| names.text(id)),
                "pending": erased.pending,
            }))
        }
        Request::Drop(asked) => {
            let (instance, by) = {
                let names = Names::of(store)?;
                let by = names.id(asked.by.as_deref().ok_or_else(Failure::no_author)?)?;
                (names.instance(asked.instance.as_deref())?, by)
            };
            let dropped = store.drop_replaced(instance, by, now)?;
            let names = Names::of(store)?;
            Ok(json!({ "dropped": names.texts(&dropped.dropped), "record": dropped.record.map(|id| names.text(id)) }))
        }
        _ => answer(store, request, now),
    }
}

fn answer(store: &dyn Store, request: &Request, now: i64) -> Answer {
    let names = Names::of(store)?;
    let told = match request {
        Request::About => json!({
            "store": names.mark(),
            "last": store.last()?.map(|recording| shape::recording(&names, &recording)),
            "runner": crate::capture::runner(store)?.map(|id| names.text(id)),
        }),
        Request::Instances => {
            let mut found = vec![];
            for id in instances(store)? {
                found.push(json!({ "id": names.text(id), "name": names.said(id)? }));
            }
            json!({ "instances": found })
        }
        Request::Get { ids } => {
            let mut found = vec![];
            for id in ids {
                let id = names.id(id)?;
                let datum = store.find(id)?.ok_or_else(|| Failure::not_held(id))?;
                let mut shown = shape::datum(&names, &datum);
                shown["recording"] = store.recording(id)?.map(|by| shape::recording(&names, &by)).into();
                shown["erasure"] = match store.erasure(id)? {
                    Some(Erasure::Pending) => "pending".into(),
                    Some(Erasure::Finished) => "finished".into(),
                    None => Value::Null,
                };
                found.push(shown);
            }
            json!({ "datums": found })
        }
        Request::Changes { after, most } => {
            let after = match after.as_deref() {
                None | Some("beginning") => BEGINNING,
                Some("now") => store.last()?.map_or(BEGINNING, |last| last.id),
                Some(point) => names.id(point)?,
            };
            let changes = store.changes(after, most.unwrap_or(MOST))?;
            let point = changes.last().map_or(after, |change| change.point());
            let point = if point == BEGINNING {
                "beginning".into()
            } else {
                names.text(point)
            };
            let changes: Vec<_> = changes.iter().map(|change| shape::change(&names, change)).collect();
            json!({ "changes": changes, "point": point })
        }
        Request::State { thing, field, asked } => {
            let reader = Reader::new(store, &to_settings(&names, asked, now)?)?;
            let thing = names.id(thing)?;
            let states = match field {
                Some(field) => reader.field(thing, names.id(field)?)?,
                None => reader.state(thing)?,
            };
            json!({ "state": states.iter().map(|state| shape::field(&names, state)).collect::<Vec<_>>() })
        }
        Request::Members { set, fields, asked } => {
            let reader = Reader::new(store, &to_settings(&names, asked, now)?)?;
            let fields = fields
                .iter()
                .map(|field| names.id(field))
                .collect::<Result<Vec<_>, _>>()?;
            let mut sets = vec![];
            for found in reader.members(names.id(set)?)? {
                let mut members = vec![];
                for member in &found.members {
                    let held = store
                        .find(member.datum)?
                        .ok_or_else(|| Failure::not_held(member.datum))?;
                    let mut shown = shape::datum(&names, &held);
                    shown["membership"] = names.text(member.membership).into();
                    if !fields.is_empty() {
                        let mut states = vec![];
                        for field in &fields {
                            let of_scope = reader.field(member.datum, *field)?;
                            states.extend(
                                of_scope
                                    .iter()
                                    .filter(|state| state.scope == found.scope)
                                    .map(|s| shape::field(&names, s)),
                            );
                        }
                        shown["state"] = states.into();
                    }
                    members.push(shown);
                }
                sets.push(json!({ "scope": found.scope.map(|id| names.text(id)), "members": members }));
            }
            json!({ "sets": sets })
        }
        Request::Handle { handle, asked } => {
            let reader = Reader::new(store, &to_settings(&names, asked, now)?)?;
            json!({ "datums": names.texts(&reader.by_handle(handle)?) })
        }
        Request::Connecting {
            connects,
            corrected_too,
            asked,
        } => {
            let reader = Reader::new(store, &to_settings(&names, asked, now)?)?;
            let mut named = vec![];
            for one in connects {
                named.push((
                    one.role.as_deref().map(|role| names.id(role)).transpose()?,
                    names.id(&one.to)?,
                ));
            }
            let mut answers = vec![];
            for found in reader.connecting(&named, *corrected_too)? {
                let mut matches = vec![];
                for one in &found.matches {
                    let datum = store.find(one.datum)?.ok_or_else(|| Failure::not_held(one.datum))?;
                    let mut shown = shape::datum(&names, &datum);
                    shown["roles"] = names.texts(&one.roles).into();
                    shown["corrected"] = one.corrected.into();
                    matches.push(shown);
                }
                let scope = found.scope.map(|id| names.text(id));
                answers.push(json!({ "scope": scope, "datums": matches, "history_dropped": found.history_dropped }));
            }
            json!({ "answers": answers })
        }
        Request::Steps {
            from,
            ways,
            steps,
            most,
            asked,
        } => {
            let reader = Reader::new(store, &to_settings(&names, asked, now)?)?;
            let ways = ways
                .iter()
                .map(|way| to_way(&names, way))
                .collect::<Result<Vec<_>, _>>()?;
            let mut answers = vec![];
            for found in reader.follow(names.id(from)?, &ways, *steps, most.unwrap_or(MOST))? {
                let reached =
                    |one: &crate::ask::Reached| json!({ "datum": names.text(one.datum), "way": names.texts(&one.way) });
                answers.push(json!({
                    "scope": found.scope.map(|id| names.text(id)),
                    "reached": found.reached.iter().map(reached).collect::<Vec<_>>(),
                    "more": found.more,
                    "history_dropped": found.history_dropped,
                }));
            }
            json!({ "answers": answers })
        }
        _ => return Err(Failure::new("needs-writing", "this request changes the store")),
    };
    names.with_names(told)
}

/// The capture a request describes. A datum may be named by the key another one of the capture has.
pub fn to_capture(store: &dyn Store, asked: &request::NewCapture) -> Result<Capture, Failure> {
    let names = Names::of(store)?;
    let mut keys: Map<String, Value> = Map::new();
    for (at, datum) in asked.datums.iter().enumerate() {
        if let Some(key) = &datum.key {
            if keys.insert(key.clone(), at.into()).is_some() {
                return Err(Failure::new("key-used-twice", format!("two datums have the key {key}")));
            }
        }
    }
    let to_ref = |text: &str| -> Result<Ref, Failure> {
        match text.strip_prefix('#') {
            Some("recording") => Ok(Ref::Recording),
            Some(key) => match keys.get(key).and_then(Value::as_u64) {
                Some(at) => Ok(Ref::New(at as usize)),
                None => Err(Failure::new(
                    "no-such-key",
                    format!("no datum of this capture has the key {key}"),
                )),
            },
            None => names.id(text).map(Ref::Held),
        }
    };
    let mut datums = vec![];
    for datum in &asked.datums {
        let mut new = NewDatum {
            content: shape::to_content(&datum.content)?,
            links: vec![],
        };
        for (role, to) in &datum.connects {
            let role = to_ref(role)?;
            let all = match to {
                OneOrMany::One(to) => std::slice::from_ref(to),
                OneOrMany::Many(all) => all,
            };
            for to in all {
                new.links.push(Link { role, to: to_ref(to)? });
            }
        }
        datums.push(new);
    }
    let named = |text: &Option<String>| text.as_deref().map(to_ref).transpose();
    Ok(Capture {
        datums,
        by: named(&asked.by)?,
        from: named(&asked.from)?,
        why: named(&asked.why)?,
    })
}

/// What an actor is told once a capture is held.
pub fn captured(store: &dyn Store, asked: &request::NewCapture, written: &Written) -> Answer {
    let names = Names::of(store)?;
    let ids = written.ids();
    let mut keys = Map::new();
    for (datum, id) in asked.datums.iter().zip(&ids) {
        if let Some(key) = &datum.key {
            keys.insert(key.clone(), names.text(*id).into());
        }
    }
    let point = names.text(written.recording.id);
    Ok(json!({ "ids": names.texts(&ids), "keys": keys, "point": point, "at": moment::format(written.recording.at) }))
}

fn to_settings(names: &Names<'_>, asked: &Asked, now: i64) -> Result<Settings, Failure> {
    let scopes = match &asked.scopes {
        None => vec![None],
        Some(scopes) => {
            let scope = |scope: &Option<String>| scope.as_deref().map(|scope| names.id(scope)).transpose();
            scopes.iter().map(scope).collect::<Result<_, _>>()?
        }
    };
    let voices = match &asked.voices {
        None => Voices::Schema,
        Some(OneOrMany::One(every)) if every == "every" => Voices::Every,
        Some(OneOrMany::One(voice)) => Voices::Only(vec![names.id(voice)?]),
        Some(OneOrMany::Many(voices)) => Voices::Only(voices.iter().map(|id| names.id(id)).collect::<Result<_, _>>()?),
    };
    let recorded_by = match asked.recorded_by.as_deref() {
        None => None,
        Some(text) => Some(match moment::parse(text) {
            Some(at) => crate::ask::RecordedBy::Time(at),
            None => crate::ask::RecordedBy::Datum(names.id(text)?),
        }),
    };
    let world_time = match asked.at.as_deref() {
        None => None,
        Some(text) => Some(match moment::parse(text) {
            Some(at) => WorldTime::Time(at),
            None => WorldTime::Point(names.id(text)?),
        }),
    };
    Ok(Settings {
        instance: names.instance(asked.instance.as_deref())?,
        recorded_by,
        world_time,
        scopes,
        voices,
        now,
    })
}

fn to_way(names: &Names<'_>, way: &request::AskedWay) -> Result<Way, Failure> {
    Ok(match way {
        request::AskedWay::Role(role) => Way::Role(names.id(role)?),
        request::AskedWay::Field(field) => Way::Field(names.id(field)?),
        request::AskedWay::Pair(one, other) => Way::Pair(names.id(one)?, names.id(other)?),
    })
}

fn to_meaning(text: &str) -> Result<Meaning, Failure> {
    match v::named(&text.replace('-', " ")) {
        Some(v::HAPPENED) => Ok(Meaning::Happened),
        Some(v::RECORDED_WRONGLY) => Ok(Meaning::RecordedWrongly),
        _ => Err(Failure::new(
            "which-meaning",
            format!("{text:?} is neither \"happened\" nor \"recorded wrongly\""),
        )),
    }
}
