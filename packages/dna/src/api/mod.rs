//! One set of requests that every way into DNA carries, so the same request gives the same outcome everywhere.

mod failure;
mod fields;
mod lists;
mod log;
mod names;
mod part;
mod people;
mod reading;
pub mod renamed;
mod request;
mod shape;
mod taking_back;

pub use crate::ask::fields::MOST_USED;
pub use crate::capture::{field_named_by, why_no_field_name, A_FIELD_NAME};
pub use failure::{do_not_exist, reserved, why_no_fact, Failure};
pub use reading::for_a_reader;
pub use request::Request;

use crate::{
    ask::{
        moment, newest, person, Aliased, Condition, FoundIn, Is, Listing, Made, Match, Member, Network, Old, Only,
        Others, Place, Reader, Reading, Refusal, Said, Search, Settings, Toward, Way, Which, Words, WorldTime,
        MOST_SCOPES, TAKEN_OVER,
    },
    capture::{
        is_removed_view, views, views_there, Capture, Edit, Edited, Meaning, NewDatum, Question, Ref, RemoveRefusal,
        Removing, Start, Unless, Who, Written,
    },
    copy::{self, elsewhere},
    datum::{vocabulary as v, Content, Id, Link, Recording},
    derive::{self, Gone, Judge, State, Wanted},
    follow::BEGINNING,
    forget::{self, Erasure, How, What},
    store::Store,
};
use names::Names;
use part::{After, Part};
use request::{
    Asked, AskedCopy, AskedDrop, AskedErase, AskedFact, AskedKind, AskedPart, AskedState, AskedUnless, AskedWhat,
    AskedWithout, Connects, OneOrMany,
};
use serde_json::{json, Map, Value};
use std::{cell::RefCell, num::NonZeroUsize, rc::Rc};

type Answer = Result<Value, Failure>;

/// The most datums or changes given at once when the request does not say.
const MOST: usize = 1000;
const MOST_RECENT: usize = 100;
const MOST_FOUND: usize = 30;

/// In a new store, no other view can be named instead.
pub const NO_VIEW_YET: &str =
    "the store has no view yet. `dna init --by <you>` makes the first one, and says who you are";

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
        Ok(names) => {
            let needs_a_view = matches!(failure.cause, "no-view" | "not-a-view");
            let failure = failure.called(store, &names).named(&names);
            match needs_a_view && views_there(store).is_ok_and(|all| all.is_empty()) {
                true => Failure::new(failure.cause, NO_VIEW_YET),
                false => failure,
            }
        }
        Err(_) => failure,
    }
}

fn change(store: &mut dyn Store, request: &Request, now: i64) -> Answer {
    match request {
        Request::Capture(asked) => {
            let capture = to_capture(store, asked, now)?;
            let written = store.capture(&capture, now)?;
            captured(store, asked, &written)
        }
        Request::Post(asked) => {
            let capture = to_post(store, asked, now)?;
            let written = store.capture(&capture, now)?;
            let names = Names::of(store)?;
            Ok(json!({
                "message": names.text(written.ids()[0]),
                "by": names.text(written.recording.by),
                "point": names.text(written.recording.id),
                "at": moment::format(written.recording.at),
            }))
        }
        Request::Edit(asked) => {
            let (edits, settings) = {
                let names = Names::of(store)?;
                let mut edit = Edit::of(names.id(&asked.fact)?, Id::BEFORE_MINTED);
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
                let sources = asked.derived_from.as_ref();
                let sources = sources.map(|all| all.iter().map(|id| names.id(id)).collect());
                edit.derived_from = sources.transpose()?;
                edit.meaning = asked.meaning.as_deref().map(to_meaning).transpose()?;
                edit.start = asked
                    .starts
                    .as_deref()
                    .map(|starts| match moment::parse(starts) {
                        Some(_) => Ok(Start::Date(starts.into())),
                        None => names.id(starts).map(Start::Point),
                    })
                    .transpose()?;
                let view = names.view(asked.view.as_deref())?;
                let mut edits = vec![edit.clone()];
                for one in &asked.also {
                    let mut also = edit.clone();
                    also.fact = names.id(&one.fact)?;
                    also.content = one.content.as_ref().map(shape::to_content).transpose()?.flatten();
                    also.value = one.value.as_deref().map(|value| names.id(value)).transpose()?;
                    edits.push(also);
                }
                for edit in &edits {
                    let Some(Content::Text(text)) = &edit.content else {
                        continue;
                    };
                    if store.find(edit.fact)?.is_some_and(|fact| {
                        fact.links
                            .iter()
                            .any(|link| link.role == v::FIELD && link.to == v::NAME)
                    }) {
                        Failure::unless_free(text)?;
                    }
                }
                (
                    edits,
                    Settings {
                        view,
                        ..Settings::of(Id::BEFORE_MINTED, now)
                    },
                )
            };
            // While it is worked out what an edit takes the place of, everybody who captures waits.
            let beside = request::NewCapture {
                datums: asked.datums.clone(),
                unless: asked.unless.clone(),
                ..request::NewCapture::default()
            };
            let mut beside = to_capture(store, &beside, now)?;
            let unless = std::mem::take(&mut beside.unless);
            let mut edited = None;
            store.at_one_state(&mut || {
                edited = Some(Edited::with(&*store, &settings, &edits, beside.clone()));
            })?;
            let mut edited = edited.ok_or_else(|| Refusal::Trouble("the edit was not looked at".into()))??;
            edited.capture.unless = unless;
            let written = store.capture(&edited.capture, now)?;
            let names = Names::of(store)?;
            let ids = written.ids();
            let mut told = json!({ "fact": names.text(ids[0]), "point": names.text(written.recording.id) });
            if edited.at.len() > 1 {
                told["also"] = edited.at[1..]
                    .iter()
                    .map(|at| names.text(ids[*at]))
                    .collect::<Vec<_>>()
                    .into();
            }
            let now = |one: &Ref| match one {
                Ref::New(at) => Some(names.text(ids[*at])),
                Ref::Held(id) => Some(names.text(*id)),
                Ref::Recording => None,
            };
            if !edited.moved.is_empty() {
                let one = |(from, to): &(Id, Vec<Ref>)| json!({ "datum": names.text(*from), "now": to.iter().filter_map(now).collect::<Vec<_>>() });
                told["sources_moved"] = edited.moved.iter().map(one).collect();
            }
            if !edited.left_out.is_empty() {
                let one = |(id, why): &(Id, Gone)| json!({ "datum": names.text(*id), "why": shape::gone(*why) });
                told["sources_left_out"] = edited.left_out.iter().map(one).collect();
            }
            Ok(told)
        }
        Request::Remove(asked) if !asked.only_tell => match to_take_away(asked)? {
            TakeAway::Datum(id) => remove(store, asked, id, now),
            TakeAway::RecordedBy(person) => taking_back::take_back(store, asked, person, now),
        },
        Request::NewView(asked) if !asked.only_tell => {
            let captures = people::to_new_view(store, asked, now)?;
            // Nothing comes between these, so what the first one is written as is known, and the others name it.
            let mut done = store.capture_all(&captures, now).into_iter();
            let written = done.next().ok_or_else(Failure::no_author)??;
            for more in done {
                more?;
            }
            let capture = &captures[0];
            let names = Names::of(store)?;
            let (view, by) = (names.text(written.ids()[0]), names.text(written.recording.by));
            let mut told = json!({ "view": view, "by": by, "point": names.text(written.recording.id) });
            let made = people::new_ones(&written, capture);
            if !made.is_empty() {
                told["new"] = names.texts(&made).into();
            }
            Ok(told)
        }
        Request::ChangeView(asked) if !asked.only_tell => people::change_view(store, asked, now),
        Request::ChangeList(asked) if !asked.only_tell => lists::change(store, asked, now),
        Request::Erase(asked) if !asked.only_tell => {
            let request = to_erasure(&Names::of(store)?, asked)?;
            let erased = store.erase(&request, now)?;
            told_of_erasure(store, asked, &erased)
        }
        Request::Drop(asked) if !asked.only_tell => {
            let (view, by) = to_drop(&Names::of(store)?, asked)?;
            let dropped = store.drop_replaced(view, by, now)?;
            Ok(told_of_drop(&Names::of(store)?, asked, &dropped))
        }
        _ => answer(store, request, now),
    }
}

fn to_drop(names: &Names<'_>, asked: &AskedDrop) -> Result<(Option<Id>, Id), Failure> {
    let by = names.id(asked.by.as_deref().ok_or_else(Failure::no_author)?)?;
    Ok((names.view(asked.view.as_deref())?, by))
}

/// What was dropped, or would be.
fn told_of_drop(names: &Names<'_>, asked: &AskedDrop, dropped: &forget::Dropped) -> Value {
    json!({
        "dropped": names.texts(&dropped.dropped),
        "record": dropped.record.map(|id| names.text(id)),
        "only_told": asked.only_tell,
    })
}

/// How many facts are looked at that link to what is removed.
const MOST_LINKS: usize = 100_000;

fn removed_by_capture(capture: &Capture) -> Vec<Id> {
    let links = capture.datums.iter().flat_map(|datum| &datum.links);
    let removes = links.filter(|link| link.role == Ref::Held(v::REMOVES));
    removes.filter_map(|link| link.to.held()).collect()
}

/// Of what a removal took away or brought back, those recorded last, and how many there are (capture#R1342).
fn named_at_most(names: &Names<'_>, mut all: Vec<Id>) -> (Vec<String>, usize) {
    let count = all.len();
    if count > taking_back::MOST_NAMED {
        all.sort_unstable();
        all.drain(..count - taking_back::MOST_NAMED);
    }
    (names.texts(&all), count)
}

/// What a request to remove names.
enum TakeAway<'a> {
    Datum(&'a str),
    RecordedBy(&'a str),
}

fn to_take_away(asked: &request::AskedRemove) -> Result<TakeAway<'_>, Failure> {
    match (&asked.datum, &asked.recorded_by) {
        (Some(id), None) => Ok(TakeAway::Datum(id)),
        (None, Some(person)) => Ok(TakeAway::RecordedBy(person)),
        _ => Err(Failure::new(
            "not-understood",
            "a request to remove has either `datum` or `recorded_by`",
        )),
    }
}

/// What a removal is going to capture, or why it is refused. The store has to be in one state meanwhile.
fn to_remove(
    store: &dyn Store,
    asked: &request::AskedRemove,
    datum: &str,
    now: i64,
) -> Result<(Removing, Settings), Failure> {
    let (id, by, why, settings, fixed) = {
        let names = Names::of(store)?;
        let by = person(names.id(asked.by.as_deref().ok_or_else(Failure::no_author)?)?)?;
        let why = asked.why.as_deref().map(|why| names.id(why)).transpose()?;
        let view = names.view(asked.view.as_deref())?;
        (
            names.id(datum)?,
            by,
            why,
            Settings {
                view,
                ..Settings::of(Id::BEFORE_MINTED, now)
            },
            names.view(asked.fixed_view.as_deref())?,
        )
    };
    let removing = match Removing::of(store, &settings, fixed, id, by, why) {
        Err(RemoveRefusal::Already(id, by)) => {
            let names = Names::of(store)?;
            let mut each = vec![];
            for removal in &by {
                let Some(recorded) = store.recording(*removal)? else {
                    continue;
                };
                let who = names.said(recorded.by)?.unwrap_or_else(|| names.text(recorded.by));
                each.push(format!(
                    "{who} at {} ({})",
                    moment::format(recorded.at),
                    names.text(*removal)
                ));
            }
            let message = format!("{} is removed already, by {}", names.text(id), each.join(" and by "));
            return Err(Failure::found("already-removed", message, names.texts(&by)));
        }
        removing => removing?,
    };
    Ok((removing, settings))
}

/// Takes a datum away or brings it back, and tells what is there afterwards (R1138).
fn remove(store: &mut dyn Store, asked: &request::AskedRemove, datum: &str, now: i64) -> Answer {
    let mut planned = None;
    store.at_one_state(&mut || planned = Some(to_remove(&*store, asked, datum, now)))?;
    let planned = planned.ok_or_else(|| Refusal::Trouble("the datum was not looked at".into()))?;
    let (removing, settings) = planned?;
    let written = store.capture(&removing.capture, now)?;
    let names = Names::of(store)?;
    let settings = Settings {
        is_whole: settings.view.is_none(),
        ..settings
    };
    let reader = Reader::new(&*store, &settings)?;
    let removal = written.ids()[0];
    let (mut gone, mut back, mut still, mut leads) = (vec![], vec![], vec![], vec![]);
    let all = views(&*store)?;
    // The last recorded first, because those are named when there are many.
    for one in removing.about.iter().rev() {
        // A view says itself whether it is there, also one whose author the view in use does not include.
        let is_gone = match all.contains(one) {
            true => is_removed_view(&*store, *one)?,
            false => reader.is_taken_away(*one)?,
        };
        if is_gone {
            gone.push(*one);
            let mut by = reader.removals(*one)?;
            by.retain(|by| *by != removal);
            if !by.is_empty() {
                still.push((*one, by));
            }
            continue;
        }
        back.push(*one);
        if back.len() > taking_back::MOST_NAMED {
            continue;
        }
        for alias in reader.aliased(None, Some(*one), false)? {
            for other in reader.by_alias_as(&alias.alias, true)? {
                if !reader.all_merged(*one)?.contains(&other) {
                    leads.push(json!({
                        "alias": alias.alias, "of": names.text(alias.of), "also": names.text(other),
                    }));
                }
            }
        }
    }
    leads.reverse();
    leads.dedup();
    let still_count = still.len();
    still.truncate(taking_back::MOST_NAMED);
    let still = still
        .iter()
        .rev()
        .map(|(one, by)| (names.text(*one), json!(names.texts(by))));
    let still: Map<String, Value> = still.collect();
    let (mut links, mut is_all) = (0, true);
    for one in &removing.about {
        let (count, all) = reader.count(v::VALUE, *one, None, MOST_LINKS)?;
        links += count;
        is_all &= all;
    }
    gone.reverse();
    back.reverse();
    if !removing.is_undo {
        back.clear();
    }
    let (removes, removes_count) = named_at_most(&names, removed_by_capture(&removing.capture));
    let (gone, gone_count) = named_at_most(&names, gone);
    let (back, back_count) = named_at_most(&names, back);
    let told = json!({
        "removal": names.text(removal),
        "removes": removes,
        "removes_count": removes_count,
        "taken_away": gone,
        "taken_away_count": gone_count,
        "brought_back": back,
        "brought_back_count": back_count,
        "still_removed_by": still,
        "still_removed_by_count": still_count,
        "also_leads_to": leads,
        "linked_by_count": links,
        "linked_by_counted_all": is_all,
        "point": names.text(written.recording.id),
        "at": moment::format(written.recording.at),
    });
    names.with_names(told, Some(&reader), false)
}

/// A request for a copy, once it is known who asks. The place is not looked at yet.
pub fn to_copy(store: &dyn Store, asked: &AskedCopy) -> Result<copy::Request, Failure> {
    let names = Names::of(store)?;
    let held = |text: &String| {
        let id = names.id(text)?;
        let datum = store.find(id)?.filter(|datum| !datum.is_dropped());
        datum.map(|_| id).ok_or_else(|| Failure::not_held(id))
    };
    Ok(copy::Request {
        by: person(held(asked.by.as_ref().ok_or_else(Failure::no_author)?)?)?,
        why: asked.why.as_ref().map(held).transpose()?,
        place: asked.place.clone().into(),
    })
}

/// What an erasure is asked to take.
fn to_erasure(names: &Names<'_>, asked: &AskedErase) -> Result<forget::Request, Failure> {
    let named = names.view(asked.view.as_deref())?;
    // The fixed one decides nothing here, so it need not be a view (capture#R1253).
    let fixed = names.view(asked.fixed_view.as_deref()).ok().flatten();
    Ok(forget::Request {
        datums: asked.datums.iter().map(|id| names.id(id)).collect::<Result<_, _>>()?,
        fields: asked.fields.iter().map(|id| names.id(id)).collect::<Result<_, _>>()?,
        by: names.id(asked.by.as_deref().ok_or_else(Failure::no_author)?)?,
        why: asked.why.as_deref().map(|why| names.id(why)).transpose()?,
        view: named.or(fixed),
        what: match asked.what {
            None => What::Content,
            Some(AskedWhat::OnlyFields) => What::OnlyFields,
            Some(AskedWhat::Whole) => What::Whole,
        },
    })
}

/// What was erased, or would be, and what is left.
fn told_of_erasure(store: &dyn Store, asked: &AskedErase, erased: &forget::Erased) -> Answer {
    let names = Names::of(store)?;
    let marks = store.marks()?;
    let own = marks.last().filter(|_| marks.len() > 1).map(|(first, _)| *first);
    let elsewhere = elsewhere(store, &erased.named().collect::<Vec<_>>(), own)?;
    let mut copies = vec![];
    for copy in elsewhere.copies {
        let at = store.recording(copy)?.map(|recording| moment::format(recording.at));
        copies.push(json!({ "record": names.text(copy), "place": names.said(copy)?, "at": at }));
    }
    let mut left = vec![];
    for one in &erased.left {
        // What connects an alias has no words of its own.
        let alias = match one.how {
            How::Alias => store.find(one.id)?.and_then(|alias| alias.one(v::ALIAS)),
            _ => None,
        };
        let alias = alias.map(|text| names.said(text)).transpose()?.flatten();
        left.push(json!({
            "id": names.text(one.id),
            "what": what_it_is(one.how),
            "alias": alias,
            "role": match one.role.is_vocabulary() {
                true => Some(names.role_text(one.role)),
                false => names.said(one.role)?,
            },
            "field": one.field.map(|field| names.said(field)).transpose()?.flatten(),
            "by": store.recording(one.id)?.map(|recording| names.text(recording.by)),
            "also_about": names.texts(&one.also_about),
        }));
    }
    Ok(json!({
        "erased": names.texts(&erased.erased),
        "already_erased": names.texts(&erased.already_erased),
        "already_dropped": names.texts(&erased.already_dropped),
        "record": erased.record.map(|id| names.text(id)),
        "pending": erased.pending,
        "linked": names.texts(&erased.linked),
        "about": names.texts(&erased.about),
        "left": left,
        "more_left": erased.more_left,
        "copies": copies,
        "copied_from_another": elsewhere.copied_from,
        "parts": {
            "names": erased.parts.names,
            "aliases": erased.parts.aliases,
            "facts": erased.parts.facts,
            "old_facts": erased.parts.old_facts,
        },
        "only_told": asked.only_tell,
    }))
}

/// What something that stays is to what was erased, for programs.
fn what_it_is(how: How) -> &'static str {
    match how {
        How::Fact => "fact",
        How::Value => "value",
        How::Alias => "alias",
        How::AliasText => "alias-text",
        How::Merged => "merged",
        How::Reason => "reason",
        How::Links => "links",
    }
}

/// What is told of a copy that is at its place.
pub fn copied(store: &dyn Store, record: Id, recording: &Recording) -> Answer {
    let names = Names::of(store)?;
    Ok(json!({
        "copy": names.said(record)?,
        "record": names.text(record),
        "point": names.text(recording.id),
        "at": moment::format(recording.at),
    }))
}

/// The roles in which a question wants to know what is taken over.
fn to_taken(names: &Names<'_>, roles: &[String]) -> Result<Vec<Id>, Failure> {
    let known = |role: &String| {
        let id = names.role(role)?;
        TAKEN_OVER.contains(&id).then_some(id).ok_or_else(|| {
            let known = names.role_texts(&TAKEN_OVER).join(", ");
            Failure::new(
                "not-understood",
                format!("`takes_over` takes some of these roles: {known}"),
            )
        })
    };
    roles.iter().map(known).collect()
}

fn answer(store: &dyn Store, request: &Request, now: i64) -> Answer {
    let names = Names::of(store)?;
    // With a view, the names are read as facts too.
    let mut used = None;
    let told = match request {
        Request::About {} => json!({
            "store": names.mark(),
            "last": store.last()?.map(|recording| shape::recording(&names, &recording)),
        }),
        Request::Check {} => {
            let checked = store.check()?;
            let mut problems = vec![];
            for problem in &checked.problems {
                let name = |what: String, id: &Id| what.replacen("{}", &names.text(*id), 1);
                problems.push(problem.about.iter().fold(problem.what.clone(), name));
            }
            json!({
                "whole": checked.is_whole(),
                "datums": checked.datums,
                "problems": problems,
                "more": checked.more,
                "cannot_find": "content that was changed into other content that can be read",
            })
        }
        Request::Views(asked) => people::all_views(store, &names, asked, now)?,
        // It names them as the view does.
        Request::View {
            view,
            only_identity: true,
        } => {
            let id = names.view(Some(view))?.ok_or(Refusal::NoView)?;
            return Ok(json!({ "view": names.text(id) }));
        }
        Request::View { view, .. } => return people::one_view(store, &names, view, now),
        Request::Get {
            ids,
            only_names,
            view,
            only,
            takes_over,
            views_too,
        } => {
            used = match only {
                None => names_in(store, &names, view.as_deref(), now)?,
                Some(_) => Some(Reader::new(
                    store,
                    &Settings {
                        view: names.view(view.as_deref())?,
                        ..Settings::of_all(now)
                    },
                )?),
            };
            let taken = to_taken(&names, takes_over)?;
            if !taken.is_empty() && used.is_none() {
                return Err(Failure::new(
                    "not-understood",
                    "`takes_over` goes with `view` or `only`",
                ));
            }
            if *only_names {
                for id in ids {
                    let id = names.id(id)?;
                    store.find(id)?.ok_or_else(|| Failure::not_held(id))?;
                }
                return names.with_names(json!({ "ids": ids }), used.as_ref(), false);
            }
            let mut found = vec![];
            let mut views = views_too.then(|| people::AboutViews::of(store, now)).transpose()?;
            for id in ids {
                let id = names.id(id)?;
                let datum = store.find(id)?.ok_or_else(|| Failure::not_held(id))?;
                let mut shown = shape::datum(&names, &datum);
                if let Some(views) = &mut views {
                    shown["included_in"] = names.texts(&views.including(id)?).into();
                    shown["kind"] = views.kind(id)?.into();
                    if let Some(reader) = &used {
                        people::put_taken_out(store, &names, reader, id, now, &mut shown)?;
                    }
                }
                shown["recording"] = store.recording(id)?.map(|by| shape::recording(&names, &by)).into();
                shown["connected_as"] = names.role_texts(&store.roles(id)?).into();
                shown["erasure"] = match store.erasure(id)? {
                    Some(Erasure::Pending) => "pending".into(),
                    Some(Erasure::Finished) => "finished".into(),
                    None => Value::Null,
                };
                if let Some(reader) = &used {
                    match reader.named(id) {
                        // What was dropped is still there with who recorded it.
                        Ok(_) | Err(Refusal::Dropped(_)) => {}
                        Err(refusal) => return Err(refusal.into()),
                    }
                    let corrected_by = reader.corrected_by(id)?;
                    if !corrected_by.is_empty() {
                        shown["corrected_by"] = names.texts(&corrected_by).into();
                    }
                    let (removed_by, followed_by) = reader.what_ended(id)?;
                    if !removed_by.is_empty() {
                        shown["removed_by"] = names.texts(&removed_by).into();
                    }
                    if !followed_by.is_empty() {
                        shown["followed_by"] = names.texts(&followed_by).into();
                    }
                    let mut merged = reader.all_merged(id)?.to_vec();
                    merged.retain(|one| *one != id);
                    if !merged.is_empty() {
                        merged.sort_unstable();
                        let mut roles = vec![];
                        for one in &merged {
                            roles.extend(store.roles(*one)?);
                        }
                        roles.sort_unstable();
                        roles.dedup();
                        shown["merged_with"] = names.texts(&merged).into();
                        shown["merged_into"] = names.text(reader.merged_into(id)?).into();
                        shown["merged_connected_as"] = names.role_texts(&roles).into();
                    }
                    shape::put_takes_over(&names, reader, id, &taken, &mut shown)?;
                }
                found.push(shown);
            }
            json!({ "datums": found })
        }
        Request::Newest {
            before,
            oldest_first,
            most,
            fields,
            asked,
        } => {
            let settings = to_settings(&names, asked, now)?;
            let before = before.as_deref().map(|before| names.id(before)).transpose()?;
            let most = most.map_or(MOST_RECENT, NonZeroUsize::get);
            let fields = fields.iter().map(|field| names.id(field));
            let fields = fields.collect::<Result<Vec<_>, _>>()?;
            if settings.view.is_some() {
                used = Some(Reader::new(store, &settings)?);
            }
            let way = if *oldest_first { Toward::End } else { Toward::Start };
            // One more than was asked for shows whether there is more.
            let mut found = match &used {
                Some(reader) => reader.newest(before, way, most.saturating_add(1))?,
                None => {
                    // What was recorded by a point is the same in every view, and in none.
                    let whole = Settings {
                        is_whole: true,
                        ..settings.clone()
                    };
                    let until = match settings.recorded_by {
                        Some(_) => Reader::new(store, &whole)?.moment_cut(),
                        None => Id::AFTER_ALL,
                    };
                    newest::newest(store, before, way, most.saturating_add(1), until)?
                }
            };
            let more = found.len() > most;
            found.truncate(most);
            let mut shown = vec![];
            for id in &found {
                let datum = store.find(*id)?.ok_or_else(|| Failure::not_held(*id))?;
                let mut one = shape::datum(&names, &datum);
                one["recording"] = store.recording(*id)?.map(|by| shape::recording(&names, &by)).into();
                if let Some(reader) = &used {
                    let mut states = vec![];
                    for field in &fields {
                        let of = reader.field(*id, *field)?;
                        for state in &of {
                            states.push(shape::field(&names, reader, state)?);
                        }
                    }
                    one["state"] = states.into();
                }
                shown.push(one);
            }
            let next = found.last().filter(|_| more).map(|id| names.text(*id));
            json!({ "datums": shown, "more": more, "next": next })
        }
        Request::Recent {
            before,
            most,
            within,
            view,
        } => {
            used = names_in(store, &names, view.as_deref(), now)?;
            let before = match before.as_deref() {
                None => None,
                Some("beginning") => Some(BEGINNING),
                Some(point) => Some(names.id(point)?),
            };
            let most = most.map_or(MOST_RECENT, NonZeroUsize::get);
            // One more than was asked for shows whether there is more.
            let mut changes = store.changes_before(before, most.saturating_add(1))?;
            let more = changes.len() > most;
            changes.truncate(most);
            let point = changes.last().map(|change| names.text(change.point()));
            let changes: Vec<_> = changes
                .iter()
                .map(|change| shape::change(&names, change, *within))
                .collect();
            json!({ "changes": changes, "point": point, "more": more })
        }
        Request::Changes {
            after,
            most,
            within,
            view,
        } => {
            used = names_in(store, &names, view.as_deref(), now)?;
            let after = match after.as_deref() {
                None | Some("beginning") => BEGINNING,
                Some("now") => store.last()?.map_or(BEGINNING, |last| last.id),
                Some(point) => names.id(point)?,
            };
            let changes = store.changes(after, most.map_or(MOST, NonZeroUsize::get))?;
            let point = changes.last().map_or(after, |change| change.point());
            let point = if point == BEGINNING {
                "beginning".into()
            } else {
                names.text(point)
            };
            let changes: Vec<_> = changes
                .iter()
                .map(|change| shape::change(&names, change, *within))
                .collect();
            json!({ "changes": changes, "point": point })
        }
        Request::State {
            thing,
            field,
            others_too,
            planned_too,
            only,
            most,
            count_to,
            takes_over,
            scopes_too,
            asked,
        } => {
            let taken = to_taken(&names, takes_over)?;
            if *others_too && (*planned_too || most.is_some()) {
                let why = "a question takes `others_too` without `planned_too` and `most`";
                return Err(Failure::new("not-understood", why));
            }
            if count_to.is_some() && most.is_none() {
                return Err(Failure::new("not-understood", "`count_to` goes with `most`"));
            }
            let reader = Reader::new(store, &to_settings(&names, asked, now)?)?;
            let thing = names.id(thing)?;
            let of = field.as_deref().map(|field| names.id(field)).transpose()?;
            let only = only
                .as_ref()
                .map(|only| only.iter().map(|one| names.id(one)).collect::<Result<Vec<_>, _>>());
            let only = only.transpose()?;
            if only.is_some() && !others_too {
                return Err(Failure::new("not-understood", "`only` goes with `others_too`"));
            }
            // Before anything is read, so that what holds is told of the same view as the others (store#R1202).
            if *others_too {
                reader.for_history();
            }
            let count_to = count_to.map_or(usize::MAX, NonZeroUsize::get);
            let mut left = most.map_or(usize::MAX, NonZeroUsize::get);
            let (mut count, mut planned, mut counted_all, mut history_dropped) = (0, 0, true, false);
            let (mut told, mut scopes) = (vec![], vec![]);
            for (scope, one) in reader.fields_in_scopes(thing, of)? {
                if count + planned >= count_to {
                    counted_all = false;
                    break;
                }
                let mut state = match of {
                    Some(_) => reader.named_field_in(thing, one, scope)?,
                    None => reader.field_in(thing, one, scope)?,
                };
                let others = match (others_too, planned_too) {
                    (true, _) => match &only {
                        Some(only) => reader.others_of(thing, &state, only)?,
                        None => reader.others(thing, &state)?,
                    },
                    (false, true) => reader.planned(thing, &state)?,
                    (false, false) => Others::default(),
                };
                // A field that was not asked for by name is left out when there is nothing to say of it.
                if of.is_none() && others == Others::default() && !state.says_something() {
                    continue;
                }
                let held = match &state.reading {
                    Reading::Facts(facts) => facts.len(),
                    Reading::Total(_) => 1,
                    Reading::NoTotal(_) => 0,
                };
                count += held;
                planned += others.facts.len();
                history_dropped |= state.history_dropped;
                if held + others.facts.len() > 0 && scopes.last() != Some(&scope) {
                    scopes.push(scope);
                }
                if left == 0 {
                    continue;
                }
                let disagree = shape::disagree(&reader, &state);
                if let (Some(only), Reading::Facts(facts)) = (&only, &mut state.reading) {
                    facts.retain(|one| only.contains(&one.fact.id));
                }
                let mut shown = shape::field_with(&names, &reader, &state, left, &taken)?;
                if disagree {
                    shown["disagree"] = true.into();
                }
                left = left.saturating_sub(held);
                if *others_too || *planned_too {
                    let first = others.facts.iter().take(left);
                    shown["others"] = first
                        .map(|one| shape::other(&names, &reader, one, &taken))
                        .collect::<Result<_, _>>()?;
                    shown["others_dropped"] = others.history_dropped.into();
                    left = left.saturating_sub(others.facts.len());
                }
                told.push(shown);
            }
            let mut told = json!({ "state": told });
            if most.is_some() {
                told["scopes"] = scopes.iter().map(|scope| scope.map(|id| names.text(id))).collect();
                told["count"] = count.into();
                told["planned_count"] = planned.into();
                told["counted_all"] = counted_all.into();
                told["history_dropped"] = history_dropped.into();
            }
            if *scopes_too {
                told["also_holds_in"] = names.texts(&reader.other_scopes(thing, of)?).into();
            }
            used = Some(reader);
            told
        }
        Request::Members {
            set,
            fields,
            without,
            after,
            part,
            count,
            asked,
        } => {
            let settings = to_settings(&names, asked, now)?;
            let only = to_only(&names, without, after.as_deref(), part.as_ref())?;
            let reader = Reader::new(store, &settings)?.only(only.clone())?;
            let set = names.id(set)?;
            reader.named(set)?;
            let fields = fields.iter().map(|field| names.id(field));
            let fields = fields.collect::<Result<Vec<_>, _>>()?;
            // Also when the set has no member whose fields are read.
            for field in &fields {
                reader.named(*field)?;
            }
            let mut sets = vec![];
            let mut show = |scope: Option<Id>, members: Vec<Member>| -> Result<(), Failure> {
                let mut shown = vec![];
                for member in &members {
                    shown.push(shape::member(&names, &reader, member, scope, &fields)?);
                }
                let (hides, in_all) = reader.members_in_all(set, scope, *count)?;
                let mut told = json!({
                    "scope": scope.map(|id| names.text(id)),
                    "members": shown,
                    // Whether the view leaves some out only because it does not have them, or what says that they are members.
                    "members_outside": hides,
                });
                if *count {
                    told["count"] = in_all.into();
                }
                sets.push(told);
                Ok(())
            };
            if let Some(part) = part {
                let part = Part::of(&names, &settings, ("members", set, &only), part)?;
                let mut nexts = vec![];
                for scope in settings.scopes.iter().filter(|scope| part.is_of(**scope)) {
                    let after = part.after.map(|after| (after.place, after.datum));
                    let found = reader.members_part(set, *scope, after, part.toward, part.most)?;
                    let last = found.members.last().filter(|_| found.more);
                    nexts.push(last.map(|(place, member)| {
                        part.next(&After {
                            scope: *scope,
                            place: *place,
                            datum: member.datum,
                        })
                    }));
                    show(*scope, found.members.into_iter().map(|(_, member)| member).collect())?;
                }
                for (set, next) in sets.iter_mut().zip(nexts) {
                    set["more"] = next.is_some().into();
                    set["next"] = next.into();
                }
            } else {
                for found in reader.members(set)? {
                    show(found.scope, found.members)?;
                }
            }
            let mut told = json!({ "sets": sets, "is_list": reader.is_list(set)? });
            // Read apart, so that it counts what `without` leaves out too, and nothing of it counts as named.
            let merged = lists::merged(&names, &Reader::new(store, &settings)?, set)?;
            if !merged.is_empty() {
                told["merged"] = merged.into();
            }
            used = Some(reader);
            told
        }
        Request::Timeline { scope, asked } => {
            let reader = Reader::new(store, &to_settings(&names, asked, now)?)?;
            let points = reader.points(names.id(scope)?)?;
            let told = json!({ "points": points.map(|points| names.texts(&points)) });
            used = Some(reader);
            told
        }
        Request::Threads { most, asked } => {
            let settings = to_settings(&names, asked, now)?;
            let reader = Reader::new(store, &settings)?;
            let mut answers = vec![];
            for scope in &settings.scopes {
                let (threads, more) = reader.threads(*scope, most.map_or(MOST_RECENT, NonZeroUsize::get))?;
                let mut sets = vec![];
                for one in threads {
                    let by = store.recording(one.membership)?;
                    sets.push(json!({
                        "id": names.text(one.set),
                        "membership": names.text(one.membership),
                        "recording": by.map(|by| shape::recording(&names, &by)),
                    }));
                }
                answers.push(json!({ "scope": scope.map(|id| names.text(id)), "threads": sets, "more": more }));
            }
            used = Some(reader);
            json!({ "answers": answers })
        }
        Request::Fields {
            field,
            after,
            most,
            count_to,
            asked,
        } => {
            let reader = Reader::new(store, &to_settings(&names, asked, now)?)?;
            if let Some(count_to) = count_to {
                if field.is_some() || after.is_some() || most.is_some() {
                    let why = "`count_to` goes without `field`, `after`, and `most`";
                    return Err(Failure::new("not-understood", why));
                }
                return fields::counted(&reader, *count_to);
            }
            let told = match field {
                Some(_) if after.is_some() || most.is_some() => {
                    return Err(Failure::new(
                        "not-understood",
                        "`field` goes without `after` and `most`",
                    ));
                }
                Some(field) => fields::one(&names, &reader, names.id(field)?)?,
                None => fields::all(&names, &reader, after.as_deref(), *most)?,
            };
            used = Some(reader);
            told
        }
        Request::Alias { alias, any_case, asked } => {
            let reader = Reader::new(store, &to_settings(&names, asked, now)?)?;
            let told = json!({ "datums": names.texts(&reader.by_alias_as(alias, *any_case)?) });
            used = Some(reader);
            told
        }
        Request::Aliases {
            alias,
            of,
            any_case,
            without_fields,
            part,
            asked,
        } => {
            let settings = to_settings(&names, asked, now)?;
            let reader = Reader::new(store, &settings)?;
            let of = of.as_ref().map(|of| names.id(of)).transpose()?;
            let mut rows = reader.aliased(alias.as_deref(), of, *any_case)?;
            // Each alias of a datum is counted once, however many datums connect the two.
            let mut pairs: Vec<&Aliased> = rows.iter().collect();
            pairs.dedup_by(|a, b| (&a.alias, a.of) == (&b.alias, b.of));
            let for_fields = match without_fields {
                true => pairs.iter().filter(|one| is_for_a_field(&one.alias)).count(),
                false => 0,
            };
            let count = pairs.len() - for_fields;
            drop(pairs);
            if *without_fields {
                rows.retain(|one| !is_for_a_field(&one.alias));
            }
            let mut next = None;
            if let Some(asked) = part {
                rows.dedup_by(|a, b| (&a.alias, a.of) == (&b.alias, b.of));
                // A question that does not regard case is another question.
                let kind = if *any_case { "aliases in any case" } else { "aliases" };
                let part = Part::of(&names, &settings, (kind, alias, of, without_fields), asked)?;
                let toward_end = part.toward == Toward::End;
                if let Some(after) = part.after {
                    // Where the part before ended: the text of its alias, and its datum.
                    let text = store.find(after.place.membership)?;
                    let Some(Content::Text(said)) = text.as_ref().and_then(|text| text.content()) else {
                        return Err(Failure::not_held(after.place.membership));
                    };
                    let place = (said.as_str(), after.datum);
                    rows.retain(|one| match toward_end {
                        true => (one.alias.as_str(), one.of) > place,
                        false => (one.alias.as_str(), one.of) < place,
                    });
                }
                if rows.len() > part.most {
                    if toward_end {
                        rows.truncate(part.most);
                    } else {
                        rows.drain(..rows.len() - part.most);
                    }
                    let edge = if toward_end { rows.last() } else { rows.first() };
                    next = edge.map(|one| {
                        let place = Place {
                            position: None,
                            membership: one.text,
                        };
                        part.next(&After {
                            scope: None,
                            place,
                            datum: one.of,
                        })
                    });
                }
            }
            let all: Vec<_> = rows
                .into_iter()
                .map(|one| {
                    json!({ "alias": one.alias, "of": names.text(one.of), "connection": names.text(one.connection) })
                })
                .collect();
            let used_as_field = of.map(|of| reader.used_as_field(of)).transpose()?;
            used = Some(reader);
            let mut told = json!({ "aliases": all, "count": count });
            if used_as_field == Some(true) {
                told["used_as_field"] = true.into();
            }
            if for_fields > 0 {
                told["for_fields"] = for_fields.into();
            }
            if let Some(next) = next {
                told["next"] = next.into();
            }
            told
        }
        Request::Named {
            name,
            any_case,
            or_content,
            asked,
        } => {
            let reader = Reader::new(store, &to_settings(&names, asked, now)?)?;
            let mut found = reader.by_name_as(name, *any_case)?;
            if *or_content {
                let whole = Reader::new(store, &Settings::of_all(now))?;
                found.extend(people::things_saying(store, &reader, &whole, name, *any_case)?);
                found.sort_unstable();
                found.dedup();
            }
            let told = json!({ "datums": names.texts(&found) });
            used = Some(reader);
            told
        }
        Request::Words {
            words,
            corrected_too,
            listed_only,
            part,
            asked,
        } => {
            let settings = to_settings(&names, asked, now)?;
            let words = Words::of(words)
                .ok_or_else(|| Failure::new("not-understood", "there is no word to ask for in the text"))?;
            let reader = Reader::new(store, &settings)?;
            let part = part.clone().unwrap_or_default();
            let part = Part::of(&names, &settings, ("words", &words, corrected_too), &part)?;
            let mut answers = vec![];
            for scope in settings.scopes.iter().filter(|scope| part.is_of(**scope)) {
                let after = part.after.map(|after| after.datum);
                let mut listing = Listing::default();
                let lists = |one: Said| {
                    // A match that was corrected or removed stands for itself.
                    if !*listed_only || one.corrected || one.removed {
                        return Ok(true);
                    }
                    let leads = reader.leads(&words, one.datum, *scope, &mut listing)?;
                    Ok(leads.is_none_or(|leads| leads.iter().any(|lead| lead.listed)))
                };
                let (from, most) = (part.toward, part.most);
                let found = reader.holding_part_of(&words, *corrected_too, *scope, after, from, most, lists)?;
                let mut shown = vec![];
                for one in &found.matches {
                    let datum = store.find(one.datum)?.ok_or_else(|| Failure::not_held(one.datum))?;
                    let connections = reader.connections_of(one.datum, *corrected_too)?;
                    let mut datum = match one.only_as_alias {
                        true => shape::only_as_alias(&names, &datum),
                        false => shape::datum(&names, &datum),
                    };
                    if one.only_as_alias {
                        datum["connections"] = names.texts(&connections).into();
                    } else {
                        datum["corrected"] = one.corrected.into();
                        datum["corrected_by"] = names.texts(&reader.corrected_by(one.datum)?).into();
                        let by = store.recording(one.datum)?;
                        datum["recording"] = by.map(|by| shape::recording(&names, &by)).into();
                    }
                    if one.removed {
                        datum["removed_by"] = names.texts(&reader.what_removed(one.datum, *scope)?).into();
                    }
                    if !one.corrected && !one.removed || !connections.is_empty() {
                        if let Some(leads) = reader.leads(&words, one.datum, *scope, &mut listing)? {
                            datum["leads_to"] = leads
                                .iter()
                                .map(|lead| {
                                    let datum = names.text(lead.datum);
                                    json!({ "datum": datum, "aliases": lead.aliases, "listed": lead.listed })
                                })
                                .collect();
                        }
                    }
                    shown.push(datum);
                }
                let next = found.next.map(|datum| {
                    let place = Place {
                        position: None,
                        membership: datum,
                    };
                    part.next(&After {
                        scope: *scope,
                        place,
                        datum,
                    })
                });
                answers.push(json!({
                    "scope": scope.map(|id| names.text(id)), "datums": shown, "more": next.is_some(), "next": next,
                    "history_dropped": found.history_dropped,
                }));
            }
            used = Some(reader);
            json!({ "answers": answers })
        }
        Request::Connecting {
            connects,
            corrected_too,
            without,
            kind,
            not_kind,
            merged_too,
            ended_too,
            after,
            part,
            count_to,
            asked,
        } => {
            let settings = to_settings(&names, asked, now)?;
            let mut only = to_only(&names, without, after.as_deref(), part.as_ref())?;
            only.which = match (kind, not_kind) {
                (None, None) => None,
                (Some(kind), None) => Some(Which::Only(to_made(*kind))),
                (None, Some(kind)) => Some(Which::Not(to_made(*kind))),
                _ => {
                    let why = "a question takes `kind` or `not_kind`, and not both";
                    return Err(Failure::new("not-understood", why));
                }
            };
            only.merged_too = *merged_too;
            only.ended_too = *ended_too;
            if *merged_too && (part.is_none() || connects.len() != 1) {
                let why = "`merged_too` is for a part of what connects one datum";
                return Err(Failure::new("not-understood", why));
            }
            let reader = Reader::new(store, &settings)?.only(only.clone())?;
            let named = to_named(&names, connects)?;
            reader.all_named(&named)?;
            let counted = match (count_to, named.as_slice()) {
                (None, _) => None,
                (Some(most), [(Some(role), to)]) if !corrected_too => Some((*role, *to, most.get())),
                _ => {
                    let why = "`count_to` counts what connects one datum in one role, without what was corrected";
                    return Err(Failure::new("cannot-count", why));
                }
            };
            let (mut answers, mut given) = (vec![], vec![]);
            let show = |scope: Option<Id>, matches: &[Match], history_dropped: bool| -> Answer {
                let mut shown = vec![];
                for one in matches {
                    let datum = store.find(one.datum)?.ok_or_else(|| Failure::not_held(one.datum))?;
                    let mut datum = shape::datum(&names, &datum);
                    // One role of each, for programs that were written for DNA 0.1.0 (D142).
                    datum["roles"] = one
                        .roles
                        .iter()
                        .map(|roles| names.role_text(roles[0]))
                        .collect::<Value>();
                    datum["all_roles"] = one.roles.iter().map(|roles| names.role_texts(roles)).collect::<Value>();
                    datum["corrected"] = one.corrected.into();
                    datum["corrected_by"] = names.texts(&reader.corrected_by(one.datum)?).into();
                    if !one.removed_by.is_empty() {
                        datum["removed_by"] = names.texts(&one.removed_by).into();
                    }
                    let by = store.recording(one.datum)?;
                    datum["recording"] = by.map(|by| shape::recording(&names, &by)).into();
                    shown.push(datum);
                }
                let scope = scope.map(|id| names.text(id));
                Ok(json!({ "scope": scope, "datums": shown, "history_dropped": history_dropped }))
            };
            if let Some(part) = part {
                // The order of the names makes no other question (R260), so a part can go on in another order.
                let mut in_order = named.clone();
                in_order.sort_unstable();
                let part_of = |named| Part::of(&names, &settings, ("connecting", named, corrected_too, &only), part);
                // An older service gave its continuations for the names as they were asked.
                let part = part_of(&in_order).or_else(|_| part_of(&named))?;
                for scope in settings.scopes.iter().filter(|scope| part.is_of(**scope)) {
                    let after = part.after.map(|after| after.datum);
                    let found =
                        reader.connecting_part(&named, *corrected_too, *scope, after, part.toward, part.most)?;
                    let next = found.matches.last().filter(|_| found.more).map(|last| {
                        let place = Place {
                            position: None,
                            membership: last.datum,
                        };
                        part.next(&After {
                            scope: *scope,
                            place,
                            datum: last.datum,
                        })
                    });
                    let mut answer = show(*scope, &found.matches, found.history_dropped)?;
                    answer["more"] = next.is_some().into();
                    answer["next"] = next.into();
                    answers.push(answer);
                    given.push(*scope);
                }
            } else {
                for found in reader.connecting(&named, *corrected_too)? {
                    answers.push(show(found.scope, &found.matches, found.history_dropped)?);
                    given.push(found.scope);
                }
            }
            if let Some((role, to, most)) = counted {
                for (answer, scope) in answers.iter_mut().zip(given) {
                    let (count, is_all) = reader.count(role, to, scope, most)?;
                    answer["count"] = count.into();
                    answer["counted_all"] = is_all.into();
                }
            }
            used = Some(reader);
            json!({ "answers": answers })
        }
        Request::Steps {
            from,
            ways,
            steps,
            most,
            asked,
        } => {
            let settings = to_settings(&names, asked, now)?;
            if settings.only.is_some() {
                let why = "a question that follows connections takes no names in `only`";
                return Err(Failure::new("not-understood", why));
            }
            let reader = Reader::new(store, &settings)?;
            let ways = ways
                .iter()
                .map(|way| to_way(&names, way))
                .collect::<Result<Vec<_>, _>>()?;
            let mut answers = vec![];
            for found in reader.follow(
                names.id(from)?,
                &ways,
                steps.map(NonZeroUsize::get),
                most.map_or(MOST, NonZeroUsize::get),
            )? {
                let reached =
                    |one: &crate::ask::Reached| json!({ "datum": names.text(one.datum), "way": names.texts(&one.way) });
                answers.push(json!({
                    "scope": found.scope.map(|id| names.text(id)),
                    "reached": found.reached.iter().map(reached).collect::<Vec<_>>(),
                    "more": found.more,
                    "history_dropped": found.history_dropped,
                }));
            }
            let told = json!({ "answers": answers });
            used = Some(reader);
            told
        }
        Request::Search {
            words,
            facts,
            derived_from,
            stale,
            history_too,
            most,
            asked,
        } => {
            let state = stale.then_some(State::Stale);
            let is_of_kept = state.is_some() || !derived_from.is_empty();
            let settings = match is_of_kept {
                true => to_untimed(&names, asked, now)?,
                false => to_settings(&names, asked, now)?,
            };
            let reader = Reader::new(store, &settings)?;
            let mut search = Search {
                history_too: *history_too,
                most: most.map_or(MOST_FOUND, NonZeroUsize::get).min(MOST),
                ..Default::default()
            };
            if let Some(text) = words {
                let words = Words::of(text)
                    .ok_or_else(|| Failure::new("not-understood", "there is no word to ask for in the text"))?;
                search.words = Some((text.clone(), words));
            }
            for fact in facts {
                search.facts.push(to_asked_fact(&names, &reader, fact)?);
            }
            let mut sources = vec![];
            let judge = match asked.at {
                None => Some(Rc::new(RefCell::new(Judge::new(&reader)?))),
                Some(_) => None,
            };
            if let (true, Some(judge)) = (is_of_kept, &judge) {
                let from = derived_from.iter().map(|id| names.id(id));
                let from = from.collect::<Result<Vec<_>, _>>()?;
                let most = search.limits.proposed;
                search.kept = Some(RefCell::new(derive::kept(judge, &from, state, most)?));
                sources = from;
            }
            if search.words.is_none() && search.facts.is_empty() && search.kept.is_none() {
                return Err(Failure::new(
                    "not-understood",
                    "a search needs words, a fact, what something was derived from, or `stale`",
                ));
            }
            let all = reader.search(&search)?;
            // One who looks for what needs another look wants to know too of what DNA cannot tell (R1088).
            // Each kept answer is looked up and judged once for both searches.
            let mut unsure = match (&judge, search.kept.take()) {
                (Some(judge), Some(kept)) if *stale => {
                    let kept = derive::kept_in(judge, &sources, State::Unknown, kept.into_inner());
                    search.kept = Some(RefCell::new(kept));
                    reader.search(&search)?.into_iter()
                }
                _ => vec![].into_iter(),
            };
            drop(search);
            let old = if *history_too { Old::All } else { Old::Not };
            let listed = |all: &FoundIn| -> Result<Value, Failure> {
                let of = |one| shape::found(&names, &reader, one, all.scope, old, judge.as_deref());
                let datums = all.found.iter().map(of).collect::<Result<Vec<_>, _>>()?;
                Ok(json!({ "count": all.count, "counted_all": all.counted_all, "datums": datums }))
            };
            let mut answers = vec![];
            for mut found in all {
                let mut answer = listed(&found)?;
                if let Some(unsure) = unsure.next() {
                    answer["unsure"] = listed(&unsure)?;
                    found.history_dropped |= unsure.history_dropped;
                    for scope in unsure.also_in {
                        if !found.also_in.contains(&scope) && found.also_in.len() < MOST_SCOPES {
                            found.also_in.push(scope);
                        }
                    }
                }
                answer["scope"] = found.scope.map(|id| names.text(id)).into();
                answer["also_in"] = names.texts(&found.also_in).into();
                answer["history_dropped"] = found.history_dropped.into();
                answers.push(answer);
            }
            drop(judge);
            used = Some(reader);
            json!({ "answers": answers })
        }
        Request::Removed { before, most, asked } => {
            let reader = Reader::new(store, &to_settings(&names, asked, now)?)?;
            let before = before.as_deref().map(|before| names.id(before)).transpose()?;
            let most = most.map_or(MOST_RECENT, NonZeroUsize::get);
            // One more than was asked for shows whether there is more.
            let mut found = reader.removed(before, most.saturating_add(1))?;
            let more = found.len() > most;
            found.truncate(most);
            let mut shown = vec![];
            for one in &found {
                let (removes, count) = named_at_most(&names, one.removes.clone());
                shown.push(json!({
                    "removal": names.text(one.removal),
                    "removes": removes,
                    "removes_count": count,
                    "recording": store.recording(one.removal)?.map(|by| shape::recording(&names, &by)),
                }));
            }
            let next = found.last().filter(|_| more).map(|one| names.text(one.removal));
            used = Some(reader);
            json!({ "removals": shown, "more": more, "next": next })
        }
        Request::Holding { datums, asked } => {
            let reader = Reader::new(store, &to_untimed(&names, asked, now)?)?;
            let mut shown = vec![];
            for datum in datums {
                let id = names.id(datum)?;
                reader.named(id)?;
                let place = derive::in_its_place(&reader, id)?;
                let mut one = json!({ "datum": names.text(id), "now": names.texts(&place.now) });
                if let Some(gone) = place.gone {
                    one["why"] = shape::gone(gone).into();
                }
                shown.push(one);
            }
            used = Some(reader);
            json!({ "holding": shown })
        }
        Request::Fresh { answers, asked } => {
            let reader = Reader::new(store, &to_untimed(&names, asked, now)?)?;
            let mut judge = Judge::new(&reader)?;
            let mut shown = vec![];
            for answer in answers {
                let report = judge.report(names.id(answer)?)?;
                shown.push(shape::report(&names, &reader, &report)?);
            }
            used = Some(reader);
            json!({ "answers": shown })
        }
        Request::Derived {
            from,
            states,
            after,
            most,
            asked,
        } => {
            let reader = Reader::new(store, &to_untimed(&names, asked, now)?)?;
            let from = from.as_ref().map(|from| from.iter().map(|id| names.id(id)).collect());
            let state = |state: &AskedState| match state {
                AskedState::Fresh => State::Fresh,
                AskedState::Stale => State::Stale,
                AskedState::Unknown => State::Unknown,
            };
            let derived = Judge::new(&reader)?.derived(&Wanted {
                from: from.transpose()?,
                states: states.iter().map(state).collect(),
                after: after.as_deref().map(|after| names.id(after)).transpose()?,
                most: most.map_or(MOST_RECENT, NonZeroUsize::get),
            })?;
            let mut shown = vec![];
            for report in &derived.reports {
                shown.push(shape::report(&names, &reader, report)?);
            }
            used = Some(reader);
            let next = derived.next.map(|id| names.text(id));
            json!({
                "answers": shown, "more": next.is_some(), "next": next, "history_dropped": derived.history_dropped,
            })
        }
        Request::NewView(asked) if asked.only_tell => {
            people::to_new_view(store, asked, now)?;
            json!({ "only_told": true })
        }
        Request::ChangeView(asked) if asked.only_tell => {
            let (view, exclude, changing) = people::to_change(store, asked, now)?;
            json!({
                "only_told": true, "view": names.text(view),
                "included": names.texts(&changing.included), "excluded": names.texts(&exclude),
            })
        }
        Request::ChangeList(asked) if asked.only_tell => lists::only_told(store, &names, asked, now)?,
        Request::Lists { part, asked } => {
            let settings = to_settings(&names, asked, now)?;
            let reader = Reader::new(store, &settings)?;
            let told = lists::all(store, &names, &reader, &settings, part.as_ref())?;
            used = Some(reader);
            told
        }
        Request::Log(asked) => {
            let settings = to_settings(&names, &asked.asked, now)?;
            let reader = Reader::new(store, &settings)?;
            let told = log::asked(store, &names, &reader, &settings, asked)?;
            used = Some(reader);
            told
        }
        Request::Remove(asked) if asked.only_tell => match to_take_away(asked)? {
            TakeAway::Datum(id) => {
                let (removing, _) = to_remove(store, asked, id, now)?;
                let (removes, count) = named_at_most(&names, removed_by_capture(&removing.capture));
                json!({ "only_told": true, "removes": removes, "removes_count": count })
            }
            TakeAway::RecordedBy(person) => return taking_back::tell(store, asked, person, now),
        },
        Request::Erase(asked) if asked.only_tell => {
            let (mut told, _) = forget::plan_erasure(store, Id::BEFORE_MINTED, now, &to_erasure(&names, asked)?)?;
            told.record = None;
            return told_of_erasure(store, asked, &told);
        }
        Request::Drop(asked) if asked.only_tell => {
            let (view, by) = to_drop(&names, asked)?;
            let (mut told, _) = forget::plan_drop(store, Id::BEFORE_MINTED, now, view, by)?;
            told.record = None;
            return Ok(told_of_drop(&names, asked, &told));
        }
        _ => return Err(Failure::new("needs-writing", "this request changes the store")),
    };
    let mut told = told;
    if let Some(reader) = &used {
        let outside = reader.named_from_outside()?;
        if !outside.is_empty() {
            // Some answers tell there how many they left out.
            let part = match told["not_in_view"].is_number() {
                true => "named_not_in_view",
                false => "not_in_view",
            };
            told[part] = names.texts(&outside).into();
        }
    }
    let holds_only = matches!(request, Request::State { .. } | Request::Members { .. });
    names.with_names(told, used.as_ref(), holds_only)
}

/// A field, and what it is asked to hold.
fn to_asked_fact<N: Network + ?Sized>(
    names: &Names<'_>,
    reader: &Reader<'_, N>,
    fact: &AskedFact,
) -> Result<(Id, Is), Failure> {
    // What was dropped can be asked for. It is told that something is missing.
    let known = |text: &str| {
        let id = names.id(text)?;
        match reader.named(id) {
            Ok(_) | Err(Refusal::Dropped(_)) => Ok(id),
            Err(refusal) => Err(Failure::from(refusal)),
        }
    };
    let is = match (shape::to_content(&fact.content)?, &fact.value) {
        (Some(content), None) => Is::Content(content),
        (None, Some(value)) => Is::Datum(known(value)?),
        _ => {
            let why = "a fact that is searched for has either `content` or `value`";
            return Err(Failure::new("not-understood", why));
        }
    };
    Ok((known(&fact.field)?, is))
}

fn to_made(kind: AskedKind) -> Made {
    match kind {
        AskedKind::Fact => Made::Fact,
        AskedKind::Membership => Made::Membership,
        AskedKind::Held => Made::Held,
        AskedKind::Other => Made::Other,
    }
}

/// A person as a request names one: by identity, or, as `None`, by a name that makes a new datum. What looks like an
/// identity is never taken for a name.
fn held_or_named(names: &Names<'_>, text: &str) -> Result<Option<Id>, Failure> {
    if text.trim().is_empty() {
        return Err(Failure::new("not-a-name", "an empty text names nothing"));
    }
    match names.id(text) {
        Ok(id) => Ok(Some(id)),
        // It has the form of an identity, which is never a name.
        Err(failure) if failure.cause == "another-store" => Err(failure),
        Err(_) => Ok(None),
    }
}

/// A message, its text, and its place after every message the thread holds now.
fn to_post(store: &dyn Store, asked: &request::NewPost, now: i64) -> Result<Capture, Failure> {
    let names = Names::of(store)?;
    let thread = names.id(&asked.thread)?;
    if asked.text.trim().is_empty() {
        return Err(Failure::new("no-text", "a message needs a text"));
    }
    let scope = asked.claimed_in.as_deref().map(|scope| names.id(scope)).transpose()?;
    let mut message = NewDatum::new();
    if let Some(answers) = &asked.answers {
        message = message.link(v::ANSWERS, names.id(answers)?);
    }
    let last = store.placed(thread, None, Toward::Start, 1)?;
    let place = last
        .first()
        .map_or(Some(0.0), |last| last.position)
        .map(|last| last.floor() + 1.0);
    let membership = match place {
        // Those without a place come last, in recorded order. So does this one, after them.
        None => NewDatum::new(),
        Some(place) if place.abs() < 9e15 => NewDatum::saying(place as i64),
        Some(_) => NewDatum::new(),
    };
    let mut datums = vec![
        message,
        NewDatum::fact(Ref::New(0), v::TEXT).with(asked.text.as_str()),
        membership.link(v::MEMBER, Ref::New(0)).link(v::SET, thread),
    ];
    if asked.direction {
        datums.push(NewDatum::new().link(v::TYPED, Ref::New(0)).link(v::TYPE, v::DIRECTION));
    }
    for awaited in &asked.awaits {
        let awaited = person(names.id(awaited)?)?;
        datums.push(NewDatum::fact(Ref::New(0), v::AWAITS).link(v::VALUE, awaited));
    }
    if let Some(scope) = scope {
        datums = datums
            .into_iter()
            .map(|datum| datum.link(v::CLAIMED_IN, scope))
            .collect();
    }
    let by = match asked.by.as_deref() {
        None => return Err(Failure::no_author()),
        Some(by) => match people::author(store, by, now)? {
            Who::Held(id) => Ref::Held(id),
            Who::Named(name) => {
                datums.push(NewDatum::saying(name.as_str()));
                Ref::New(datums.len() - 1)
            }
        },
    };
    let held = |text: &Option<String>| text.as_deref().map(|id| names.id(id).map(Ref::Held)).transpose();
    Ok(Capture {
        datums,
        by: Some(by),
        from: held(&asked.from)?,
        why: held(&asked.why)?,
        view: names.view_to_record_in(asked.view.as_deref())?,
        fixed_view: None,
        changes: None,
        unless: to_unless(&names, &asked.unless, now)?,
    })
}

/// The capture a request describes. A datum may be named by the key another one of the capture has.
pub fn to_capture(store: &dyn Store, asked: &request::NewCapture, now: i64) -> Result<Capture, Failure> {
    let names = Names::of(store)?;
    let mut keys: Map<String, Value> = Map::new();
    for (at, datum) in asked.datums.iter().enumerate() {
        if let Some(key) = &datum.key {
            if key == "recording" {
                let why = "no datum can have the key recording, because #recording names the recording of the capture";
                return Err(Failure::new("not-a-name", why));
            }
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
            let role = match role.starts_with('#') {
                true => to_ref(role)?,
                false => names.role(role).map(Ref::Held)?,
            };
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
        view: names.view_to_record_in(asked.view.as_deref())?,
        fixed_view: names.view_to_record_in(asked.fixed_view.as_deref())?,
        changes: None,
        unless: to_unless(&names, &asked.unless, now)?,
    })
}

fn to_named(names: &Names<'_>, connects: &[request::Connects]) -> Result<Vec<(Option<Id>, Id)>, Failure> {
    let one = |one: &request::Connects| {
        let role = one.role.as_deref().map(|role| names.role(role)).transpose()?;
        Ok((role, names.id(&one.to)?))
    };
    connects.iter().map(one).collect()
}

fn to_only(
    names: &Names<'_>,
    without: &[AskedWithout],
    after: Option<&str>,
    part: Option<&AskedPart>,
) -> Result<Only, Failure> {
    if after.is_some() && part.and_then(|part| part.from.as_deref()) == Some("last") {
        let why = "a question that begins after a datum goes forward, and cannot go back from the last";
        return Err(Failure::new("after-and-last", why));
    }
    let condition = |one: &AskedWithout| {
        let content = one.content.as_ref().map(shape::to_content).transpose()?.flatten();
        let names_a_field = |to: &Connects| to.role.as_deref() == Some("field");
        if content.is_some() && !one.connects.iter().any(names_a_field) {
            let why = "a condition names a `content` only beside a datum in the role `field`";
            return Err(Failure::new("not-understood", why));
        }
        Ok(Condition {
            role: names.role(&one.role)?,
            others: to_named(names, &one.connects)?,
            step: one.step.as_deref().map(|step| names.role(step)).transpose()?,
            author: one.author.as_deref().map(|author| names.role(author)).transpose()?,
            content,
        })
    };
    Ok(Only {
        without: without.iter().map(condition).collect::<Result<_, Failure>>()?,
        which: None,
        merged_too: false,
        ended_too: false,
        after: after.map(|after| names.id(after)).transpose()?,
    })
}

fn to_unless(names: &Names<'_>, asked: &[AskedUnless], now: i64) -> Result<Vec<Unless>, Failure> {
    let one = |one: &AskedUnless| {
        let (question, asked) = match one {
            AskedUnless::Alias {
                alias,
                any_case,
                but,
                asked,
            } => {
                let but = but
                    .as_ref()
                    .map(|but| Ok::<_, Failure>((but.alias.clone(), names.id(&but.of)?)));
                let but = but.transpose()?;
                let question = Question::Alias {
                    alias: alias.clone(),
                    any_case: *any_case,
                    but,
                };
                (question, asked)
            }
            AskedUnless::Connecting {
                connects,
                without,
                after,
                asked,
            } => {
                let only = to_only(names, without, after.as_deref(), None)?;
                (Question::Connecting(to_named(names, connects)?, only), asked)
            }
            AskedUnless::State { thing, field, asked } => {
                let field = field.as_deref().map(|field| names.id(field)).transpose()?;
                let thing = names.id(thing)?;
                (Question::State { thing, field }, asked)
            }
        };
        let settings = to_settings(names, asked, now)?;
        Ok(Unless { question, settings })
    };
    asked.iter().map(one).collect()
}

/// Whether this is an alias that DNA makes for a field.
fn is_for_a_field(alias: &str) -> bool {
    field_named_by(alias).is_some()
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
    let one_of_them = |text: &String| Ok::<_, Failure>(person(names.id(text)?)?);
    let only = match &asked.only {
        None => None,
        Some(OneOrMany::One(every)) if every == "every" => None,
        Some(OneOrMany::One(one)) => Some(vec![one_of_them(one)?]),
        Some(OneOrMany::Many(only)) => Some(only.iter().map(one_of_them).collect::<Result<_, _>>()?),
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
        view: names.view(asked.view.as_deref())?,
        recorded_by,
        world_time,
        scopes,
        is_whole: asked.all || matches!(&asked.only, Some(OneOrMany::One(every)) if every == "every"),
        only,
        now,
    })
}

/// The settings of a question about kept answers. Each source is read as of its own point in the world (R826).
fn to_untimed(names: &Names<'_>, asked: &Asked, now: i64) -> Result<Settings, Failure> {
    if asked.at.is_some() {
        let why = "kept answers are judged each for its own time, so `at` cannot be given";
        return Err(Failure::new("no-world-time", why));
    }
    to_settings(names, asked, now)
}

/// Reads the names of datums as a view does, for answers that give datums as they were captured.
fn names_in<'s>(
    store: &'s dyn Store,
    names: &Names<'_>,
    view: Option<&str>,
    now: i64,
) -> Result<Option<Reader<'s, dyn Store + 's>>, Failure> {
    let Some(view) = names.view(view)? else {
        return Ok(None);
    };
    Ok(Some(Reader::new(store, &Settings::of(view, now))?))
}

fn to_way(names: &Names<'_>, way: &request::AskedWay) -> Result<Way, Failure> {
    Ok(match way {
        request::AskedWay::Role(role) => Way::Role(names.role(role)?),
        request::AskedWay::Field(field) => Way::Field(names.id(field)?),
        request::AskedWay::Pair(one, other) => Way::Pair(names.role(one)?, names.role(other)?),
    })
}

fn to_meaning(text: &str) -> Result<Meaning, Failure> {
    match names::meaning(text) {
        Some(v::HAPPENED) => Ok(Meaning::Happened),
        Some(v::RECORDED_WRONGLY) => Ok(Meaning::RecordedWrongly),
        _ => Err(Failure::new(
            "which-meaning",
            format!("{text:?} is neither \"happened\" nor \"recorded_wrongly\""),
        )),
    }
}
