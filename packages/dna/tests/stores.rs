//! The SQLite store, which finds datums through indexes, must agree with the one in memory, which scans them all.

use dna::{
    ask::{words::caseless, *},
    capture::*,
    datum::{vocabulary as v, *},
    derive::{Judge, Report, State, Wanted},
    follow::{Kind, BEGINNING},
    forget::*,
    memory::Memory,
    sqlite::{OpenRefusal, Sqlite},
    store::Store,
};
use proptest::prelude::*;
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    fs,
    path::Path,
    time::{Duration, Instant},
};

const NOW: i64 = 1_800_000_000_000_000;

/// A step of a random history. Numbers pick from what exists when the step is taken.
#[derive(Clone, Debug)]
enum Step {
    Fact {
        by: usize,
        thing: usize,
        field: usize,
        value: Option<i64>,
        start: Option<usize>,
        scope: bool,
        because: usize,
    },
    Edit {
        by: usize,
        fact: usize,
        happened: bool,
    },
    Follow {
        by: usize,
        fact: usize,
    },
    Correct {
        by: usize,
        what: usize,
        replace: bool,
        scope: bool,
    },
    Confirm {
        by: usize,
        fact: usize,
    },
    Join {
        by: usize,
        thing: usize,
        set: usize,
        at: Option<i64>,
    },
    Merge {
        by: usize,
        one: usize,
        other: usize,
    },
    Include {
        by: usize,
        who: usize,
    },
    /// A datum that names two fields and two things. Nothing forbids it.
    Several {
        by: usize,
        things: (usize, usize),
        fields: (usize, usize),
    },
    Erase {
        by: usize,
        what: usize,
    },
    /// Stands for what holds for a thing, or for a part of it.
    Read {
        by: usize,
        thing: usize,
        part: Option<usize>,
        start: Option<usize>,
        scope: bool,
        seen: Option<usize>,
    },
    /// Something noted of the place of somebody in a set, or a reading of that place.
    About {
        by: usize,
        what: usize,
        field: usize,
        reading: bool,
    },
    /// Something worked out from others. It can be a fact itself.
    Derive {
        by: usize,
        from: Vec<usize>,
        about: Option<(usize, usize)>,
        scope: bool,
        seen: Option<usize>,
    },
    /// One more value beside the others, which can be a change of one of them.
    Beside {
        by: usize,
        thing: usize,
        field: usize,
        start: Option<usize>,
        follows: Option<usize>,
    },
    /// From a day on, or from its own recording. It can name a removal.
    Remove {
        by: usize,
        what: usize,
        start: Option<usize>,
    },
    /// A text that connects anything in any roles, also in those that DNA uses itself.
    Note {
        by: usize,
        links: Vec<(usize, usize)>,
        text: bool,
    },
    /// A datum, and beside it a fact that uses it as a field or a start, and perhaps its name or its place in a set.
    Used {
        by: usize,
        role: usize,
        beside: usize,
        why: bool,
    },
    Drop,
}

/// Every role that a capture can connect in.
const ROLES: [Id; 28] = [
    v::SUBJECT,
    v::FIELD,
    v::VALUE,
    v::BECAUSE,
    v::BY,
    v::FROM,
    v::WHY,
    v::STARTS_AT,
    v::ENDS_AT,
    v::FOLLOWS,
    v::TIMELINE,
    v::REPLACES,
    v::WITHDRAWS,
    v::CONFIRMS,
    v::REMOVES,
    v::MEMBER,
    v::SET,
    v::CLAIMED_IN,
    v::ALIAS,
    v::DUPLICATE,
    v::OF,
    v::READS,
    v::VIEW,
    v::OBSERVED,
    v::DERIVED_FROM,
    v::ANSWERS,
    v::TYPED,
    v::TYPE,
];

fn any_one() -> std::ops::Range<usize> {
    0..1000
}

fn step() -> impl Strategy<Value = Step> {
    let n = 0..1000usize;
    prop_oneof![
        5 => (0..3usize, 0..4usize, 0..4usize, prop::option::of(0..9i64), prop::option::of(0..4usize), any::<bool>(), 0..40usize)
            .prop_map(|(by, thing, field, value, start, scope, because)| Step::Fact { by, thing, field, value, start, scope, because }),
        5 => (0..3usize, n.clone(), any::<bool>()).prop_map(|(by, fact, happened)| Step::Edit { by, fact, happened }),
        2 => (0..3usize, n.clone()).prop_map(|(by, fact)| Step::Follow { by, fact }),
        5 => (0..3usize, n.clone(), any::<bool>(), any::<bool>())
            .prop_map(|(by, what, replace, scope)| Step::Correct { by, what, replace, scope }),
        1 => (0..3usize, n.clone()).prop_map(|(by, fact)| Step::Confirm { by, fact }),
        2 => (0..3usize, 0..4usize, 0..4usize, prop::option::of(0..5i64)).prop_map(|(by, thing, set, at)| Step::Join { by, thing, set, at }),
        1 => (0..3usize, 0..4usize, 0..4usize).prop_map(|(by, one, other)| Step::Merge { by, one, other }),
        1 => (0..3usize, 0..3usize).prop_map(|(by, who)| Step::Include { by, who }),
        1 => (0..3usize, (0..4usize, 0..4usize), (0..4usize, 0..4usize))
            .prop_map(|(by, things, fields)| Step::Several { by, things, fields }),
        1 => (0..3usize, n).prop_map(|(by, what)| Step::Erase { by, what }),
        3 => (0..3usize, 0..4usize, prop::option::of(0..9usize), prop::option::of(0..8usize), any::<bool>(), prop::option::of(any_one()))
            .prop_map(|(by, thing, part, start, scope, seen)| Step::Read { by, thing, part, start, scope, seen }),
        3 => (0..3usize, any_one(), 0..4usize, any::<bool>())
            .prop_map(|(by, what, field, reading)| Step::About { by, what, field, reading }),
        8 => (0..3usize, prop::collection::vec(any_one(), 1..4), prop::option::of((0..4usize, 0..4usize)), any::<bool>(), prop::option::of(any_one()))
            .prop_map(|(by, from, about, scope, seen)| Step::Derive { by, from, about, scope, seen }),
        3 => (0..3usize, 0..4usize, 0..4usize, prop::option::of(0..4usize), prop::option::of(any_one()))
            .prop_map(|(by, thing, field, start, follows)| Step::Beside { by, thing, field, start, follows }),
        4 => (0..3usize, any_one(), prop::option::of(0..4usize)).prop_map(|(by, what, start)| Step::Remove { by, what, start }),
        6 => (0..3usize, prop::collection::vec((0..ROLES.len(), 0..4usize), 1..4), any::<bool>())
            .prop_map(|(by, links, text)| Step::Note { by, links, text }),
        3 => (0..3usize, 0..6usize, 0..4usize, any::<bool>())
            .prop_map(|(by, role, beside, why)| Step::Used { by, role, beside, why }),
        4 => Just(Step::Drop),
    ]
}

struct Cast {
    view: Id,
    people: Vec<Id>,
    things: Vec<Id>,
    fields: Vec<Id>,
    days: Vec<Id>,
    story: Id,
}

fn new_view(store: &mut dyn Store) -> Cast {
    let me = || Who::Named("me".into());
    let first = NewView {
        name: "one".into(),
        by: Some(me()),
        include: vec![me()],
        ..Default::default()
    };
    let written = store.capture(&first.capture(&*store).unwrap(), NOW).unwrap();
    let me = written.recording.by;
    let mut named = |names: &[&str]| {
        let datums = names.iter().map(|name| NewDatum::saying(*name)).collect();
        store
            .capture(
                &Capture {
                    datums,
                    by: Some(me.into()),
                    view: written.recording.view,
                    ..Default::default()
                },
                NOW,
            )
            .unwrap()
            .ids()
    };
    let others = named(&["ann", "bob"]);
    let things = named(&["t0", "t1", "t2", "t3"]);
    let mut fields = named(&["current", "every", "sum", "edited"]);
    // So that some of the sets are threads (K30).
    fields[3] = v::TEXT;
    let days = named(&["2020-01-01", "2021-01-01", "2022-01-01", "not a day"]);
    let story = named(&["story"])[0];
    let second = NewView {
        name: "two".into(),
        by: Some(Who::Held(me)),
        include: vec![Who::Held(written.ids()[0]), Who::Held(others[0])],
        reads: vec![(fields[1], v::EVERY), (fields[2], v::SUM)],
        may_drop: vec![fields[0], fields[3]],
        ..Default::default()
    };
    let view = store.capture(&second.capture(&*store).unwrap(), NOW).unwrap().ids()[0];
    Cast {
        view,
        people: vec![me, others[0], others[1]],
        things,
        fields,
        days,
        story,
    }
}

/// What a step does, worked out from one store and then done to both.
enum Act {
    Capture(Capture),
    Erase(Request),
    Drop,
    Nothing,
}

fn act(step: &Step, cast: &Cast, store: &Memory, facts: &[Id], all: &[Id]) -> Act {
    let pick = |from: &[Id], at: usize| (!from.is_empty()).then(|| from[at % from.len()]);
    let capture = |by: usize, datum: NewDatum| {
        Act::Capture(Capture {
            datums: vec![datum],
            by: Some(cast.people[by].into()),
            view: Some(cast.view),
            ..Default::default()
        })
    };
    match step {
        Step::Note { by, links, text } => {
            let mut note = NewDatum::new();
            note.content = text.then(|| Content::Text("a note".into()));
            for (role, to) in links {
                note = note.link(ROLES[*role], cast.things[*to]);
            }
            capture(*by, note)
        }
        Step::Used { by, role, beside, why } => {
            let used = Ref::New(0);
            let role = [v::FIELD, v::STARTS_AT, v::ENDS_AT, v::ALIAS, v::READS, v::VALUE][*role];
            let mut datums = vec![NewDatum::saying("used"), NewDatum::new().link(role, used)];
            datums[1] = datums[1].clone().link(v::SUBJECT, cast.things[0]);
            match beside {
                0 => datums.push(NewDatum::fact(used, v::NAME).with("Used")),
                1 => datums.push(NewDatum::new().link(v::MEMBER, used).link(v::SET, cast.things[1])),
                _ => {}
            }
            Act::Capture(Capture {
                datums,
                by: Some(cast.people[*by].into()),
                why: why.then_some(if *beside == 3 { cast.things[1].into() } else { used }),
                view: Some(cast.view),
                ..Default::default()
            })
        }
        Step::Fact {
            by,
            thing,
            field,
            value,
            start,
            scope,
            because,
        } => {
            let mut fact = NewDatum::fact(cast.things[*thing], cast.fields[*field]);
            fact.content = value.map(Content::Whole);
            if let Some(start) = start {
                fact = fact.link(v::STARTS_AT, cast.days[*start]);
            }
            if *scope {
                fact = fact.link(v::CLAIMED_IN, cast.story);
            }
            if let (true, Some(cause)) = (*because < 20, pick(facts, *because)) {
                fact = fact.link(v::BECAUSE, cause);
            }
            capture(*by, fact)
        }
        Step::Edit { by, fact, happened } => {
            let Some(fact) = pick(facts, *fact) else {
                return Act::Nothing;
            };
            let meaning = if *happened {
                Meaning::Happened
            } else {
                Meaning::RecordedWrongly
            };
            let edit = Edit::of(fact, cast.people[*by]).to(7).meaning(meaning);
            edit.capture(store, &Settings::of(cast.view, NOW))
                .map_or(Act::Nothing, Act::Capture)
        }
        Step::Follow { by, fact } => pick(facts, *fact).map_or(Act::Nothing, |id| {
            let fact = store.find(id).unwrap().unwrap();
            let next = NewDatum::fact(fact.one(v::SUBJECT).unwrap(), fact.one(v::FIELD).unwrap());
            capture(*by, next.with(8).link(v::FOLLOWS, id))
        }),
        Step::Correct {
            by,
            what,
            replace,
            scope,
        } => pick(all, *what).map_or(Act::Nothing, |id| {
            let datum = store.find(id).unwrap().unwrap();
            let correction = match (replace, datum.one(v::SUBJECT), datum.one(v::FIELD)) {
                (true, Some(thing), Some(field)) => NewDatum::fact(thing, field).with(9).link(v::REPLACES, id),
                _ => NewDatum::new().link(v::WITHDRAWS, id),
            };
            capture(
                *by,
                if *scope {
                    correction.link(v::CLAIMED_IN, cast.story)
                } else {
                    correction
                },
            )
        }),
        Step::Confirm { by, fact } => pick(facts, *fact).map_or(Act::Nothing, |fact| {
            capture(*by, NewDatum::new().link(v::CONFIRMS, fact))
        }),
        Step::Join { by, thing, set, at } => {
            let mut place = NewDatum::new()
                .link(v::MEMBER, cast.things[*thing])
                .link(v::SET, cast.things[*set]);
            place.content = at.map(Content::Whole);
            capture(*by, place)
        }
        Step::Merge { by, one, other } => capture(
            *by,
            NewDatum::new()
                .link(v::DUPLICATE, cast.things[*one])
                .link(v::OF, cast.things[*other]),
        ),
        Step::Several { by, things, fields } => capture(
            *by,
            NewDatum::fact(cast.things[things.0], cast.fields[fields.0])
                .link(v::FIELD, cast.fields[fields.1])
                .link(v::SUBJECT, cast.things[things.1])
                .link(v::VALUE, cast.things[things.0]),
        ),
        Step::Include { by, who } => capture(
            *by,
            NewDatum::new()
                .link(v::VIEW, cast.view)
                .link(v::INCLUDES, cast.people[*who]),
        ),
        Step::Erase { by, what } => pick(all, *what).map_or(Act::Nothing, |id| {
            Act::Erase(Request {
                datums: vec![id],
                fields: vec![],
                by: cast.people[*by],
                why: None,
                what: Default::default(),
                view: None,
            })
        }),
        Step::Read {
            by,
            thing,
            part,
            start,
            scope,
            seen,
        } => {
            let parts = [&cast.fields[..], &[v::BECAUSE, v::SET, v::SUBJECT, v::VALUE, v::MEMBER]].concat();
            let mut reading = NewDatum::new().link(v::OF, cast.things[*thing]);
            if let Some(part) = part {
                reading = reading.link(v::PART, parts[*part]);
            }
            if let Some(start) = start.filter(|start| *start < cast.days.len()) {
                reading = reading.link(v::STARTS_AT, cast.days[start]);
            }
            capture(*by, placed(reading, *scope, *seen, cast, store))
        }
        Step::About {
            by,
            what,
            field,
            reading,
        } => {
            let is_place = |id: &Id| {
                let datum = store.find(*id).unwrap().unwrap();
                datum.one(v::MEMBER).is_some() && datum.one(v::SET).is_some()
            };
            let places: Vec<Id> = all.iter().copied().filter(is_place).collect();
            pick(&places, *what).map_or(Act::Nothing, |place| {
                let datum = match reading {
                    true => NewDatum::new().link(v::OF, place),
                    false => NewDatum::fact(place, cast.fields[*field]).with(4),
                };
                capture(*by, datum)
            })
        }
        Step::Derive {
            by,
            from,
            about,
            scope,
            seen,
        } => {
            let mut answer = match about {
                Some((thing, field)) => NewDatum::fact(cast.things[*thing], cast.fields[*field]),
                None => NewDatum::new(),
            };
            answer.content = Some(Content::Whole(5));
            let sources = [&cast.things[..], all].concat();
            for from in from {
                answer = answer.link(v::DERIVED_FROM, sources[from % sources.len()]);
            }
            capture(*by, placed(answer, *scope, *seen, cast, store))
        }
        Step::Beside {
            by,
            thing,
            field,
            start,
            follows,
        } => {
            let followed = follows.and_then(|at| pick(facts, at));
            let mut fact = match followed.map(|id| store.find(id).unwrap().unwrap()) {
                Some(one) => NewDatum::fact(one.one(v::SUBJECT).unwrap(), one.one(v::FIELD).unwrap())
                    .link(v::FOLLOWS, one.id)
                    .link(v::ADDED_BESIDE, one.one(v::FIELD).unwrap()),
                None => {
                    NewDatum::fact(cast.things[*thing], cast.fields[*field]).link(v::ADDED_BESIDE, cast.fields[*field])
                }
            };
            fact.content = Some(Content::Whole(6));
            if let Some(start) = start {
                fact = fact.link(v::STARTS_AT, cast.days[*start]);
            }
            capture(*by, fact)
        }
        Step::Remove { by, what, start } => pick(all, *what).map_or(Act::Nothing, |id| {
            let since = start.map_or(Ref::Recording, |start| cast.days[start].into());
            capture(*by, NewDatum::new().link(v::REMOVES, id).link(v::STARTS_AT, since))
        }),
        Step::Drop => Act::Drop,
    }
}

fn placed(mut datum: NewDatum, scope: bool, seen: Option<usize>, cast: &Cast, store: &Memory) -> NewDatum {
    if scope {
        datum = datum.link(v::CLAIMED_IN, cast.story);
    }
    let points = store.changes(BEGINNING, 9999).unwrap();
    match seen.map(|seen| points[seen % points.len()].point()) {
        Some(point) => datum.link(v::SEEN_AT, point),
        None => datum,
    }
}

/// What a question asks of.
#[derive(Clone, Debug, PartialEq)]
enum Asks {
    InView,
    Whole,
    Only(Vec<Id>),
}

impl Asks {
    fn of(&self, settings: &mut Settings) {
        settings.is_whole = *self == Asks::Whole;
        settings.only = match self {
            Asks::Only(these) => Some(these.clone()),
            _ => None,
        };
    }
}

/// Every kept answer, or those that some datums reach, with whether it stands.
fn kept(store: &dyn Store, cast: &Cast, from: Option<&[Id]>, asks: Asks, by: Option<Id>) -> Vec<Report> {
    let mut settings = Settings::of(cast.view, NOW);
    settings.scopes = vec![None, Some(cast.story)];
    settings.recorded_by = by.map(RecordedBy::Datum);
    asks.of(&mut settings);
    let reader = Reader::new(store, &settings).unwrap();
    let wanted = Wanted {
        from: from.map(<[Id]>::to_vec),
        states: vec![],
        after: None,
        most: 9999,
    };
    let found = Judge::new(&reader).unwrap().derived(&wanted).unwrap();
    assert_eq!(found.next, None);
    found.reports
}

/// Whatever a change made stale is found by asking what its datums reach (derive#R830).
fn reaches(store: &dyn Store, cast: &Cast, before: &[Report], after: &[Report], change: &[Id]) {
    let found = kept(store, cast, Some(change), Asks::InView, None);
    for report in after.iter().filter(|report| report.state == State::Stale) {
        let was = before.iter().find(|before| before.answer == report.answer);
        if was.is_some_and(|was| was.state != State::Stale) {
            assert!(
                found.contains(report),
                "{change:?} made {report:?} stale, and only reached {found:?}"
            );
        }
    }
    // What a question names counts as in the view (store#R12), and so it gives one that the view does not have.
    let reader = Reader::new(store, &Settings::of(cast.view, NOW)).unwrap();
    for report in &found {
        let is_let_in = change.contains(&report.answer) && !reader.is_shown(report.answer).unwrap();
        assert!(is_let_in || after.contains(report), "{change:?}: {report:?}");
    }
}

/// Every question worth asking of a small network, with its answer written out.
fn answers(store: &dyn Store, cast: &Cast, points: &[Id]) -> Vec<String> {
    let mut answers = vec![];
    let all_asks = [
        Asks::InView,
        Asks::Whole,
        Asks::Only(vec![cast.people[1], cast.people[2]]),
    ];
    let days = [None, Some(WorldTime::Point(cast.days[1]))];
    // Each point is asked for by its recording, and the first also by its time.
    let by_time = points.first().and_then(|point| store.recording(*point).unwrap());
    let by_time = by_time.map(|recording| Some(RecordedBy::Time(recording.at)));
    let by_datum = points.iter().map(|point| Some(RecordedBy::Datum(*point)));
    for recorded_by in by_time.into_iter().chain(by_datum).chain([None]) {
        for asks in &all_asks {
            for world_time in days {
                let mut settings = Settings::of(cast.view, NOW);
                settings.scopes = vec![None, Some(cast.story)];
                (settings.recorded_by, settings.world_time) = (recorded_by, world_time);
                asks.of(&mut settings);
                let reader = match Reader::new(store, &settings) {
                    Ok(reader) => reader,
                    Err(refusal) => {
                        answers.push(format!("{refusal:?}"));
                        continue;
                    }
                };
                threads(&reader, &of_anybody(store, &settings), &cast.things, cast.story);
                answers.push(newest(store, &reader));
                for thing in &cast.things {
                    // What a question names is in the view for that question alone (store#R12).
                    let reader = Reader::new(store, &settings).unwrap();
                    answers.push(format!("{:?}", reader.state(*thing)));
                    answers.push(what_became(&reader, *thing));
                    answers.push(format!("{:?}", reader.members(*thing)));
                    counted(&settings, &reader, *thing);
                    if *asks == Asks::InView {
                        in_parts(&reader, *thing, cast.story);
                        what_is_left(store, &settings, *thing, cast);
                    }
                    answers.push(format!("{:?}", reader.connecting(&[(None, *thing)], true)));
                    let both = [(None, *thing), (Some(v::FIELD), cast.fields[0])];
                    answers.push(format!("{:?}", reader.connecting(&both, true)));
                    let ways = [
                        Way::Pair(v::MEMBER, v::SET),
                        Way::Role(v::SUBJECT),
                        Way::Field(cast.fields[1]),
                    ];
                    answers.push(format!("{:?}", reader.follow(*thing, &ways, Some(3), 20)));
                }
            }
        }
    }
    answers
}

/// What became of each fact that does not hold. A field gives a fact or tells what became of it, and never both (R1033).
fn what_became<N: dna::ask::Network + ?Sized>(reader: &Reader<'_, N>, thing: Id) -> String {
    let mut told = String::new();
    reader.for_history();
    for state in reader.state_of_all(thing).into_iter().flatten() {
        let others = reader.others(thing, &state).unwrap();
        for other in &others.facts {
            let given = match &state.reading {
                Reading::Facts(facts) => facts.iter().any(|one| one.fact.id == other.fact.id),
                _ => state.summed.contains(&other.fact.id),
            };
            assert!(!given, "{state:?} {other:?}");
            let reasons = [&other.corrected_by, &other.removed_by, &other.ended_by];
            assert!(reasons.iter().filter(|by| !by.is_empty()).count() < 2, "{other:?}");
            let is_explained = reasons.iter().any(|by| !by.is_empty())
                || other.starts_later
                || other.fact.is_dropped()
                || state.unplaced.contains(&other.fact.id);
            assert!(is_explained, "{state:?} {other:?}");
        }
        told += &format!("{others:?}");
    }
    told
}

/// The same question of what anybody recorded, whether or not the view shows it: what a condition finds (R294), and what makes
/// a set a thread.
fn of_anybody<'s>(store: &'s dyn Store, settings: &Settings) -> Reader<'s, dyn Store + 's> {
    let settings = Settings {
        is_whole: true,
        only: None,
        ..settings.clone()
    };
    Reader::new(store, &settings).unwrap()
}

/// A question with a condition gives what the same question gives without the ones that asking for each finds (R294).
fn what_is_left(store: &dyn Store, settings: &Settings, thing: Id, cast: &Cast) {
    for (role, others) in [
        (v::SUBJECT, vec![]),
        (v::SUBJECT, vec![(Some(v::FIELD), cast.fields[0])]),
        (v::MEMBER, vec![(None, cast.things[0])]),
    ] {
        let only = Only {
            without: vec![Condition {
                role,
                others: others.clone(),
                step: None,
                author: None,
                content: None,
            }],
            which: None,
            merged_too: false,
            ended_too: false,
            after: None,
        };
        let Ok(asked) = Reader::new(store, settings).unwrap().only(only) else {
            continue;
        };
        let whoever = of_anybody(store, settings);
        // What a question names is in the view for that question alone (store#R12), so this one asks nothing else. It names
        // what the condition names, which can bring in what connects that.
        let reader = Reader::new(store, settings).unwrap();
        for id in others
            .iter()
            .flat_map(|(role, to)| role.iter().chain([to]))
            .chain([&role])
        {
            reader.named(*id).unwrap();
        }
        let is_left = |id: Id, at: usize| {
            let named = [vec![(Some(role), id)], others.clone()].concat();
            whoever.connecting(&named, false).unwrap()[at].matches.is_empty()
        };
        if let Ok(mut all) = reader.members(thing) {
            for (at, one) in all.iter_mut().enumerate() {
                one.members.retain(|member| is_left(member.datum, at));
            }
            assert_eq!(asked.members(thing).unwrap(), all, "{role:?} {others:?} {settings:?}");
        }
        if let Ok(mut all) = reader.connecting(&[(None, thing)], false) {
            for (at, one) in all.iter_mut().enumerate() {
                one.matches.retain(|one| is_left(one.datum, at));
            }
            assert_eq!(asked.connecting(&[(None, thing)], false).unwrap(), all);
        }
    }
}

/// Read part by part from either end, a long answer is the same as at once (R269, R270, R271, R272).
fn in_parts<N: dna::ask::Network + ?Sized>(reader: &Reader<'_, N>, thing: Id, story: Id) {
    for (at, scope) in [None, Some(story)].into_iter().enumerate() {
        let whole = reader.members(thing).map(|all| all[at].members.clone());
        let named = [(None, thing)];
        let matches = reader.connecting(&named, true).map(|all| all[at].clone());
        for (way, most) in [
            (Toward::End, 1),
            (Toward::Start, 1),
            (Toward::End, 3),
            (Toward::Start, 2),
        ] {
            let mut read = vec![];
            let mut after = None;
            let done = loop {
                match reader.members_part(thing, scope, after, way, most) {
                    Ok(part) => {
                        assert!(part.members.len() == most || !part.more);
                        after = part.members.last().map(|(place, member)| (*place, member.datum));
                        read.extend(part.members.into_iter().map(|(_, member)| member));
                        if !part.more {
                            break Ok(());
                        }
                    }
                    Err(refusal) => break Err(refusal),
                }
            };
            if way == Toward::Start {
                read.reverse();
            }
            assert_eq!(done.map(|()| read), whole, "{way:?} {most}");

            let (mut read, mut dropped, mut after) = (vec![], false, None);
            let done = loop {
                match reader.connecting_part(&named, true, scope, after, way, most) {
                    Ok(part) => {
                        after = part.matches.last().map(|one| one.datum);
                        dropped |= part.history_dropped;
                        read.push(part.matches);
                        if !part.more {
                            break Ok(());
                        }
                    }
                    Err(refusal) => break Err(refusal),
                }
            };
            read.iter_mut()
                .for_each(|part| part.sort_by_key(|one| (one.datum, one.roles.clone())));
            if way == Toward::Start {
                read.reverse();
            }
            let whole = matches.clone().map(|whole| (whole.matches, whole.history_dropped));
            assert_eq!(done.map(|()| (read.concat(), dropped)), whole, "{way:?} {most}");
        }
    }
}

/// What a datum that connects others is, told apart here on its own (R1040).
fn made(datum: &Datum) -> Made {
    let has = |role: Id| datum.one(role).is_some();
    let is_empty = datum.content().is_none() && !datum.is_gone();
    match () {
        () if has(v::RECORDED) || has(v::ERASED) || has(v::DROPPED) || has(v::COPIED) => Made::Held,
        () if has(v::SUBJECT) && has(v::FIELD) => Made::Fact,
        () if has(v::MEMBER) && has(v::SET) => Made::Membership,
        () if has(v::OF) && (has(v::ALIAS) || has(v::DUPLICATE)) => Made::Held,
        () if has(v::TYPED) && datum.all(v::TYPE).any(Id::is_vocabulary) => Made::Held,
        () if is_empty && (has(v::OF) || has(v::WITHDRAWS) || has(v::REMOVES)) => Made::Held,
        () if is_empty
            && has(v::VIEW)
            && [v::INCLUDES, v::READS, v::FIELD, v::MAY_DROP, v::MAY_ERASE]
                .into_iter()
                .any(has) =>
        {
            Made::Held
        }
        () => Made::Other,
    }
}

/// The count of what connects a datum in a role is how many a look at each finds (R1038), also of one kind (R1040) and
/// with what connects those that it was merged with (R1054).
fn counted<N: dna::ask::Network + ?Sized>(settings: &Settings, reader: &Reader<'_, N>, thing: Id) {
    let find = |id: Id| reader.network().find(id).unwrap().unwrap();
    let reader = Reader::new(reader.network(), settings).unwrap();
    for (at, role) in ROLES.into_iter().enumerate() {
        let Ok(whole) = reader.connecting(&[(Some(role), thing)], false) else {
            continue;
        };
        for one in &whole {
            let count = reader.count(role, thing, one.scope, 1000).unwrap();
            assert_eq!(count, (one.matches.len(), true), "{thing:?} {role:?} {:?}", one.scope);
        }
        // All of them for each role would take minutes, so the history picks one, for some of the roles.
        let kinds = [Made::Fact, Made::Membership, Made::Held, Made::Other];
        let kinds = kinds.into_iter().flat_map(|made| [Which::Only(made), Which::Not(made)]);
        let all: Vec<_> = kinds
            .flat_map(|which| [(Some(which), false), (Some(which), true)])
            .chain([(None, true)])
            .collect();
        let pick = at + format!("{thing:?}").bytes().map(usize::from).sum::<usize>();
        if pick.is_multiple_of(4) {
            let (which, merged_too) = all[pick / 4 % all.len()];
            let only = Only {
                which,
                merged_too,
                ..Default::default()
            };
            let some = Reader::new(reader.network(), settings).unwrap().only(only).unwrap();
            let asks = Reader::new(reader.network(), settings).unwrap();
            asks.named(thing).unwrap();
            let things = match merged_too {
                true => reader.merged(thing).unwrap(),
                false => vec![thing],
            };
            for scope in reader.scopes() {
                let mut left: Vec<Id> = vec![];
                for thing in &things {
                    let all = reader.connecting(&[(Some(role), *thing)], false).unwrap();
                    let all = all.into_iter().filter(|one| one.scope == *scope);
                    left.extend(all.flat_map(|one| one.matches).map(|one| one.datum));
                }
                left.sort_unstable();
                left.dedup();
                left.retain(|id| which.is_none_or(|which| which.takes(made(&find(*id)))));
                // Each look above names one of those that were merged. The question names only the thing, so it gives what is
                // seen by that (R1054, store#R12). To name another one that was removed would ask for the history (R1142).
                left.retain(|id| asks.is_shown(*id).unwrap());
                let of = format!("{which:?} {merged_too} {thing:?} {role:?} {scope:?}");
                let count = some.count(role, thing, *scope, 1000).unwrap();
                assert_eq!(count, (left.len(), true), "{of}");
                // One that stops early says so, and tells no more than there are.
                let (count, is_all) = some.count(role, thing, *scope, pick % 3).unwrap();
                let is_right = match is_all {
                    true => count == left.len(),
                    false => count <= left.len(),
                };
                assert!(is_right, "{count} {is_all} of {} {of}", left.len());
                // Without a role, each tells all the roles in which it connects any of them (R1054).
                let any = some.connecting_part(&[(None, thing)], false, *scope, None, Toward::Start, 1000);
                for one in any.unwrap().matches {
                    let links = find(one.datum).links;
                    let its = links
                        .iter()
                        .filter(|link| things.contains(&link.to))
                        .map(|link| link.role);
                    let (its, told): (HashSet<Id>, HashSet<Id>) =
                        (its.collect(), one.roles[0].iter().copied().collect());
                    assert_eq!(told, its, "{of}");
                }
                let (mut read, mut after) = (vec![], None);
                loop {
                    let named = [(Some(role), thing)];
                    let part = some.connecting_part(&named, false, *scope, after, Toward::Start, 2);
                    let part = part.unwrap();
                    read.extend(part.matches.iter().map(|one| one.datum));
                    after = read.last().copied();
                    if !part.more {
                        break;
                    }
                }
                left.reverse();
                assert_eq!(read, left, "{of}");
            }
        }
    }
}

/// The newest things and notes, read part by part, are those that a look at every datum finds (R1039).
fn newest<N: dna::ask::Network + ?Sized>(store: &dyn Store, reader: &Reader<'_, N>) -> String {
    use dna::ask::newest::newest;
    let changes = store.changes(BEGINNING, 9999).unwrap();
    let mut every: Vec<Id> = vec![];
    for change in &changes {
        // Only what was recorded together with a datum tells whether it is a part of that.
        let beside = |id: Id, roles: &[Id]| {
            let connects = |one: &Datum| roles.iter().any(|role| one.connects(Some(*role), id));
            change.datums.iter().any(connects)
        };
        for datum in &change.datums {
            let id = datum.id;
            let is_note = made(datum) == Made::Other
                && (matches!(datum.content(), Some(Content::Text(_))) || datum.one(v::ANSWERS).is_some());
            let is_named = |one: &Datum| one.connects(Some(v::SUBJECT), id) && one.connects(Some(v::FIELD), v::NAME);
            let is_used = beside(id, &[v::ALIAS, v::FIELD, v::STARTS_AT, v::ENDS_AT, v::READS, v::VIEW]);
            let is_kept = beside(id, &[v::MEMBER]) || change.datums.iter().any(is_named);
            let is_part = is_used && !is_kept || change.recording.why == Some(id);
            if (datum.links.is_empty() || is_note) && !is_part && !datum.is_gone() {
                every.push(id);
            }
        }
    }
    every.reverse();
    let read_by = |part_of: &dyn Fn(Option<Id>) -> Vec<Id>| {
        let (mut read, mut before): (Vec<Id>, _) = (vec![], None);
        loop {
            let part = part_of(before);
            read.extend(&part);
            before = part.last().copied();
            if part.len() < 3 {
                return read;
            }
        }
    };
    assert_eq!(
        read_by(&|before| newest(store, before, Toward::Start, 3, Id::AFTER_ALL).unwrap()),
        every
    );
    let mut oldest_first = read_by(&|after| newest(store, after, Toward::End, 3, Id::AFTER_ALL).unwrap());
    oldest_first.reverse();
    assert_eq!(oldest_first, every);
    // As of a point, which here is in the middle.
    if let Some(until) = every.get(every.len() / 2).copied() {
        let until = store.recording(until).unwrap().unwrap().id;
        let then: Vec<Id> = every.iter().copied().filter(|id| *id <= until).collect();
        assert_eq!(
            read_by(&|before| newest(store, before, Toward::Start, 3, until).unwrap()),
            then
        );
        let mut oldest_first = read_by(&|after| newest(store, after, Toward::End, 3, until).unwrap());
        oldest_first.reverse();
        assert_eq!(oldest_first, then);
    }
    // Each one that counts and stands is there, or one that it was merged with is, and none twice.
    let found = read_by(&|before| reader.newest(before, Toward::Start, 3).unwrap());
    let mut oldest_first = read_by(&|after| reader.newest(after, Toward::End, 3).unwrap());
    oldest_first.reverse();
    assert_eq!(oldest_first, found);
    let stands: Vec<Id> = every
        .iter()
        .copied()
        .filter(|id| {
            reader.is_given(*id).unwrap()
                && reader.stands(*id).unwrap()
                && reader.what_removed(*id, None).unwrap().is_empty()
        })
        .collect();
    assert!(found.iter().all(|id| stands.contains(id)));
    for one in &stands {
        let mut all = reader.merged(*one).unwrap();
        all.retain(|one| found.contains(one));
        // The one that stands for them all can be by somebody whom `--only` does not name (R239).
        let is_by_another = all.is_empty() && reader.is_filtered() && reader.merged(*one).unwrap().len() > 1;
        assert!(all.len() == 1 || is_by_another, "{one:?}");
    }
    format!("{found:?}")
}

/// The sets by their newest member are what a look at every set finds (R642).
fn threads<N: dna::ask::Network + ?Sized>(reader: &Reader<'_, N>, whoever: &Reader<'_, N>, sets: &[Id], story: Id) {
    for (at, scope) in [None, Some(story)].into_iter().enumerate() {
        let Ok((found, more)) = reader.threads(scope, 100) else {
            continue;
        };
        assert!(!more);
        let mut newest: Vec<(Id, Id)> = vec![];
        // A question that names a removed set is answered, but no list of threads has it (R1140, R1142).
        for set in sets.iter().filter(|set| !reader.is_away(**set).unwrap()) {
            let memberships = reader.connecting(&[(Some(v::SET), *set)], false).unwrap()[at]
                .matches
                .clone();
            let all = memberships.iter().map(|one| one.datum);
            let member = |id: &Id| reader.network().find(*id).unwrap().unwrap().one(v::MEMBER).is_some();
            // With so few members, all of them are among the last 100 (K30).
            let says = |id: Id| {
                let text = [(Some(v::SUBJECT), id), (Some(v::FIELD), v::TEXT)];
                !whoever.connecting(&text, false).unwrap()[at].matches.is_empty()
            };
            if reader.members(*set).unwrap()[at]
                .members
                .iter()
                .any(|one| says(one.datum))
            {
                newest.extend(all.filter(member).max().map(|membership| (membership, *set)));
            }
        }
        newest.sort_unstable();
        newest.reverse();
        let known = found
            .iter()
            .map(|one| (one.membership, one.set))
            .filter(|(_, set)| sets.contains(set));
        assert_eq!(known.collect::<Vec<_>>(), newest);
        let (first, more) = reader.threads(scope, 1).unwrap();
        assert_eq!((&first[..], more), (&found[..found.len().min(1)], found.len() > 1));
    }
}

/// What an adapter finds in its own way must be what a plain scan finds.
fn found(store: &dyn Store, cast: &Cast, all: &[Id]) -> Vec<String> {
    let mut found = vec![];
    for id in all.iter().chain(&cast.things).chain(&cast.fields).chain(&cast.people) {
        found.push(format!("{:?} {:?}", store.roles(*id), store.together(&[(None, *id)])));
    }
    let mut named: Vec<(Option<Id>, Id)> = vec![(None, cast.people[0]), (Some(v::BY), cast.people[1])];
    for (thing, field) in cast.things.iter().zip(&cast.fields) {
        named.extend([(None, *thing), (Some(v::SUBJECT), *thing), (Some(v::VALUE), *thing)]);
        named.extend([(None, *field), (Some(v::FIELD), *field)]);
    }
    named.extend(all.iter().take(3).map(|id| (Some(v::RECORDED), *id)));
    for one in &named {
        for other in &named {
            found.push(format!("{:?}", store.together(&[*one, *other])));
            found.push(format!("{:?}", store.together(&[*one, named[3], *other])));
        }
    }
    found
}

fn both(steps: &[Step], path: &Path) -> Result<(), TestCaseError> {
    let (mut memory, mut file) = (Memory::default(), Sqlite::open(path).unwrap());
    // What is quicker for many is used for every one here, and the store that is opened again below reads one by one.
    file.few = 0;
    let cast = new_view(&mut memory);
    new_view(&mut file);
    let (mut facts, mut all, mut points) = (vec![], vec![], vec![]);
    let mut stood: Vec<(Id, Vec<Report>)> = vec![];
    let schema = |store: &Memory| {
        let reader = Reader::new(store, &Settings::of(cast.view, NOW)).unwrap();
        reader.schema().clone()
    };
    for (at, step) in steps.iter().enumerate() {
        let before = kept(&memory, &cast, None, Asks::InView, None);
        let schema_before = schema(&memory);
        let point = memory.last().unwrap().unwrap().id;
        match act(step, &cast, &memory, &facts, &all) {
            Act::Capture(capture) => {
                let written = memory.capture(&capture, NOW);
                prop_assert_eq!(&file.capture(&capture, NOW), &written);
                for datum in written
                    .iter()
                    .flat_map(|written| &written.datums[..written.datums.len() - 1])
                {
                    all.push(datum.id);
                    facts.extend(datum.is_fact().then_some(datum.id));
                }
            }
            Act::Erase(request) => {
                prop_assert_eq!(file.erase(&request, NOW), memory.erase(&request, NOW));
            }
            Act::Drop => {
                let before = answers(&memory, &cast, &points);
                let dropped = memory.drop_replaced(Some(cast.view), cast.people[0], NOW);
                prop_assert_eq!(&file.drop_replaced(Some(cast.view), cast.people[0], NOW), &dropped);
                // R420, R421: an answer stays the same, or says that history was dropped.
                for (before, after) in before.iter().zip(answers(&memory, &cast, &points)) {
                    prop_assert!(
                        *before == after || after.contains("history_dropped: true"),
                        "{}\n{}",
                        before,
                        after
                    );
                }
            }
            Act::Nothing => {}
        }
        let after = kept(&memory, &cast, None, Asks::InView, None);
        let change: Vec<Id> = match memory.changes(point, 9999).unwrap().as_slice() {
            [] => vec![],
            changes => point
                .later(1)
                .until(changes[changes.len() - 1].point().later(1))
                .collect(),
        };
        // A change of the schema is the exception, also by a correction of what it says.
        if schema(&memory) == schema_before {
            reaches(&memory, &cast, &before, &after, &change);
        }
        if matches!(step, Step::Erase { .. } | Step::Drop) {
            stood.clear();
        }
        stood.push((memory.last().unwrap().unwrap().id, after));
        if at % 8 == 0 {
            points.push(memory.last().unwrap().unwrap().id);
        }
    }
    for (point, stood) in &stood {
        let again = kept(&memory, &cast, None, Asks::InView, Some(*point));
        prop_assert_eq!(&again, stood, "derive#R823");
    }
    // Asked one by one, each is the same (derive#R833).
    let mut settings = Settings::of(cast.view, NOW);
    settings.scopes = vec![None, Some(cast.story)];
    let reader = Reader::new(&memory, &settings).unwrap();
    for report in kept(&memory, &cast, None, Asks::InView, None) {
        let alone = Judge::new(&reader).unwrap().report(report.answer).unwrap();
        prop_assert_eq!(alone, report);
    }
    for asks in [Asks::InView, Asks::Whole, Asks::Only(vec![cast.people[1]])] {
        for point in points.iter().copied().map(Some).chain([None]) {
            let told = kept(&memory, &cast, None, asks.clone(), point);
            prop_assert_eq!(kept(&file, &cast, None, asks.clone(), point), told);
        }
        let told = kept(&memory, &cast, Some(&all), asks.clone(), None);
        prop_assert_eq!(kept(&file, &cast, Some(&all), asks, None), told);
    }
    let told = answers(&memory, &cast, &points);
    if std::env::var("SHOW").is_ok() {
        let count = |text: &str| told.iter().filter(|answer| answer.contains(text)).count();
        let gone = |kind| {
            memory
                .changes(BEGINNING, 9999)
                .unwrap()
                .iter()
                .filter(|change| change.kind == kind)
                .count()
        };
        let reports = kept(&memory, &cast, None, Asks::InView, None);
        for state in [State::Fresh, State::Unknown, State::Stale] {
            eprint!("{state:?}={} ", reports.iter().filter(|one| one.state == state).count());
        }
        eprintln!(
            "SHOW erased={} dropped={} said_dropped={} doubt={} unplaced={} corrected={}",
            gone(Kind::Erased),
            gone(Kind::Dropped),
            count("history_dropped: true"),
            count("in_doubt: true"),
            count("unplaced: [Id"),
            count("corrected: true")
        );
    }
    prop_assert_eq!(&answers(&file, &cast, &points), &told);
    prop_assert_eq!(found(&file, &cast, &all), found(&memory, &cast, &all));
    prop_assert_eq!(file.changes(BEGINNING, 9999), memory.changes(BEGINNING, 9999));
    let mut whole = file.changes(BEGINNING, 9999).unwrap();
    whole.reverse();
    // Read back part by part, it is the same list the other way round (R314 to R317).
    for store in [&file as &dyn Store, &memory] {
        let (mut read, mut before) = (vec![], None);
        loop {
            let part = store.changes_before(before, 2).unwrap();
            let Some(last) = part.last() else { break };
            before = Some(last.point());
            read.extend(part);
        }
        prop_assert_eq!(&read, &whole);
        prop_assert_eq!(store.changes_before(Some(BEGINNING), 2), Ok(vec![]));
        for other in [Id::FIRST_MINTED, v::SUBJECT] {
            prop_assert_eq!(store.changes_before(Some(other), 2), Err(Refusal::NotHeld(other)));
        }
    }
    drop(file);
    let file = Sqlite::open(path).unwrap();
    prop_assert_eq!(&answers(&file, &cast, &points), &told, "after opening the file again");
    // Whatever happened to it, a store that nothing damaged is whole (copy#R725).
    let checked = file.check().unwrap();
    prop_assert_eq!(&checked.problems, &vec![]);
    prop_assert_eq!(checked, memory.check().unwrap());
    Ok(())
}

/// For each of the four tests below, which run at the same time. Set `HISTORIES` for a longer run.
fn cases() -> u32 {
    std::env::var("HISTORIES")
        .ok()
        .and_then(|cases| cases.parse().ok())
        .unwrap_or(12)
}

fn history() -> impl Strategy<Value = Vec<Step>> {
    prop::collection::vec(step(), 1..40)
}

fn alike(steps: &[Step]) -> Result<(), TestCaseError> {
    let folder = tempfile::tempdir().unwrap();
    both(steps, &folder.path().join("dna.db"))
}

proptest! {
    #![proptest_config(ProptestConfig { cases: cases(), ..Default::default() })]
    #[test]
    fn both_stores_give_every_answer_alike_1(steps in history()) {
        alike(&steps)?;
    }
    #[test]
    fn both_stores_give_every_answer_alike_2(steps in history()) {
        alike(&steps)?;
    }
    #[test]
    fn both_stores_give_every_answer_alike_3(steps in history()) {
        alike(&steps)?;
    }
    #[test]
    fn both_stores_give_every_answer_alike_4(steps in history()) {
        alike(&steps)?;
    }
}

/// copy#R725: a random case. An answer to something that also withdraws and has no text is no note, and it is erased. Nothing
/// is damaged by that, so the check finds nothing.
#[test]
fn an_erased_answer_without_a_text_leaves_the_store_whole() {
    let steps = [
        Step::Derive {
            by: 0,
            from: vec![0],
            about: None,
            scope: false,
            seen: None,
        },
        Step::Read {
            by: 0,
            thing: 0,
            part: None,
            start: None,
            scope: false,
            seen: None,
        },
        Step::Note {
            by: 1,
            links: vec![(12, 2), (25, 1)],
            text: false,
        },
        Step::Read {
            by: 1,
            thing: 3,
            part: Some(8),
            start: Some(3),
            scope: true,
            seen: None,
        },
        Step::Read {
            by: 2,
            thing: 1,
            part: Some(8),
            start: None,
            scope: true,
            seen: Some(805),
        },
        Step::Erase { by: 1, what: 932 },
    ];
    alike(&steps).unwrap();
}

#[test]
fn a_thing_with_many_facts_is_found_alike() {
    let folder = tempfile::tempdir().unwrap();
    let mut memory = Memory::default();
    let mut file = Sqlite::open(&folder.path().join("dna.db")).unwrap();
    let cast = new_view(&mut memory);
    new_view(&mut file);
    let facts = (0..700).map(|at: usize| {
        let fact = NewDatum::fact(cast.things[at % 8 / 5], cast.fields[at % 3]).with(at as i64);
        fact.link(v::VALUE, cast.things[2 + at % 2])
    });
    let capture = Capture {
        datums: facts.collect(),
        by: Some(cast.people[0].into()),
        view: Some(cast.view),
        ..Default::default()
    };
    let written = memory.capture(&capture, NOW).unwrap();
    assert_eq!(file.capture(&capture, NOW).as_ref(), Ok(&written));
    let some = &written.ids()[..5];
    assert_eq!(found(&file, &cast, some), found(&memory, &cast, some));
    for thing in &cast.things[..2] {
        for field in &cast.fields[..3] {
            let named = [(Some(v::SUBJECT), *thing), (Some(v::FIELD), *field)];
            assert!(file.together(&named).unwrap().len() > 50);
        }
    }
}

/// In the file only, because the store in memory looks at every datum for each question.
#[test]
fn corrections_and_removals_can_go_on_for_any_length() {
    const LONG: usize = 3_000;
    for role in [v::WITHDRAWS, v::REMOVES] {
        let folder = tempfile::tempdir().unwrap();
        let mut store = Sqlite::open(&folder.path().join("dna.db")).unwrap();
        let cast = new_view(&mut store);
        let capture = |datum: NewDatum| Capture {
            datums: vec![datum],
            by: Some(cast.people[0].into()),
            view: Some(cast.view),
            ..Default::default()
        };
        let (thing, field) = (cast.things[0], cast.fields[0]);
        let fact = capture(NewDatum::fact(thing, field).with(1));
        let fact = store.capture(&fact, NOW).unwrap().ids()[0];
        // Each is captured with its recording, and names the one before.
        let links = (0..=LONG).map(|at| capture(NewDatum::new().link(role, fact.later(2 * at))));
        let links: Vec<Capture> = links.collect();
        let holds = |store: &Sqlite| {
            let reader = Reader::new(store, &Settings::of(cast.view, NOW)).unwrap();
            let Reading::Facts(facts) = &reader.field(thing, field).unwrap()[0].reading else {
                panic!("no facts");
            };
            facts.len()
        };
        assert!(store.capture_all(&links[..LONG], NOW).iter().all(Result::is_ok));
        assert_eq!(holds(&store), 1, "K24, ask#R1032");
        store.capture(&links[LONG], NOW).unwrap();
        assert_eq!(holds(&store), 0, "K24, ask#R1032");
    }
}

/// Of one shape so many datums, each captured by itself, with the first and the last that a question names.
fn shape_of(shape: &str, cast: &Cast, next: Id, many: usize) -> (Vec<NewDatum>, Id, Id) {
    // Each is captured with its recording.
    let nth = |n: usize| next.later(2 * n);
    let (thing, field) = (cast.things[0], cast.fields[0]);
    let fact = |n: usize| NewDatum::fact(thing, field).with(n as i64);
    let part = || {
        NewDatum::new()
            .link(v::VIEW, cast.view)
            .link(v::INCLUDES, cast.people[0])
    };
    let chain = |role: Id, datum: &dyn Fn(usize) -> NewDatum| -> Vec<NewDatum> {
        let link = |n: usize| match n {
            0 => datum(0),
            _ => datum(n).link(role, nth(n - 1)),
        };
        (0..many).map(link).collect()
    };
    let named = |n: usize| NewDatum::saying(format!("{n}").as_str());
    let merge = |one: Id, into: Id| NewDatum::new().link(v::DUPLICATE, one).link(v::OF, into);
    let (first, last) = (nth(0), nth(many - 1));
    match shape {
        "corrected" => (chain(v::REPLACES, &fact), first, last),
        "changed" => (
            chain(v::FOLLOWS, &|n| fact(n).link(v::STARTS_AT, Ref::Recording)),
            first,
            last,
        ),
        "with another" => {
            // Each replaces the one before and one beside that.
            let one = |n: usize| match n {
                0 | 1 => fact(n),
                _ if n % 2 == 1 => fact(n),
                _ => fact(n).link(v::REPLACES, nth(n - 2)).link(v::REPLACES, nth(n - 1)),
            };
            ((0..many).map(one).collect(), first, nth((many - 1) / 2 * 2))
        }
        "with a removed one" => {
            // The same, and what is replaced beside the chain removes the one before of its kind.
            let one = |n: usize| match n {
                0 => fact(0),
                1 => NewDatum::new().link(v::REMOVES, cast.things[1]),
                _ if n % 2 == 1 => NewDatum::new().link(v::REMOVES, nth(n - 2)),
                _ => fact(n).link(v::REPLACES, nth(n - 2)).link(v::REPLACES, nth(n - 1)),
            };
            ((0..many).map(one).collect(), first, nth((many - 1) / 2 * 2))
        }
        "sources" | "scopes" => {
            // The first names very many, and each that corrects it takes all of them over.
            let role = if shape == "sources" {
                v::DERIVED_FROM
            } else {
                v::CLAIMED_IN
            };
            let half = many / 2;
            let one = |n: usize| match n {
                _ if n < half => named(n),
                _ if n == half => (0..half).fold(fact(n), |fact, at| fact.link(role, nth(at))),
                _ => fact(n).link(v::REPLACES, nth(n - 1)),
            };
            ((0..many).map(one).collect(), nth(half), last)
        }
        "overtaken" => {
            let over = |n| fact(n).link(v::FOLLOWS, first).link(v::ADDED_BESIDE, first);
            let one = |n: usize| match n {
                0 => fact(0),
                1 => over(1),
                _ => over(n).link(v::REPLACES, nth(n - 1)),
            };
            ((0..many).map(one).collect(), first, first)
        }
        "facts" => (
            (0..many).map(|n| fact(n).link(v::ADDED_BESIDE, field)).collect(),
            first,
            last,
        ),
        "removals" => {
            let removals = (1..many).map(|_| NewDatum::new().link(v::REMOVES, first));
            ([fact(0)].into_iter().chain(removals).collect(), first, first)
        }
        "fields" => {
            let facts = (0..many).map(|n| NewDatum::fact(thing, nth(n)).with(n as i64));
            (
                (0..many).map(named).chain(facts).collect(),
                nth(many),
                nth(2 * many - 1),
            )
        }
        "merged" => {
            let merges = (0..many).map(|n| merge(nth(n), thing));
            ((0..many).map(named).chain(merges).collect(), first, last)
        }
        "circle" => {
            let merges = (0..many).map(|n| merge(nth(n), nth((n + 1) % many)));
            ((0..many).map(named).chain(merges).collect(), first, last)
        }
        "view" => {
            let mut all = chain(v::REPLACES, &|_| part());
            all.push(fact(0));
            (all, nth(many), nth(many))
        }
        _ => panic!("no shape {shape}"),
    }
}

/// derive#R1190, derive#R1191: a membership goes with its member and with its set. So a text that was worked out from it, from
/// a reading of it, or from what was noted of it, is stale without either, and without the membership itself. The report
/// names what was removed.
#[test]
fn a_membership_goes_with_its_member_and_with_its_set() {
    let folder = tempfile::tempdir().unwrap();
    let mut stores: [Box<dyn Store>; 2] = [
        Box::new(Memory::default()),
        Box::new(Sqlite::open(&folder.path().join("dna.db")).unwrap()),
    ];
    for store in &mut stores {
        let cast = new_view(store.as_mut());
        let [ben, trip] = [cast.things[0], cast.things[1]];
        let mut now = NOW;
        let mut put = |store: &mut dyn Store, datum: NewDatum| {
            now += 1_000_000;
            let capture = Capture {
                datums: vec![datum],
                by: Some(cast.people[0].into()),
                view: Some(cast.view),
                ..Default::default()
            };
            store.capture(&capture, now - 100_000_000).unwrap().ids()[0]
        };
        let member = put(store.as_mut(), NewDatum::new().link(v::MEMBER, ben).link(v::SET, trip));
        let reading = put(store.as_mut(), NewDatum::new().link(v::OF, member));
        let on = |source: Id| NewDatum::saying("a text").link(v::DERIVED_FROM, source);
        let role = put(store.as_mut(), NewDatum::fact(member, cast.fields[0]).with("driver"));
        let remark = put(store.as_mut(), NewDatum::fact(role, cast.fields[0]).with("since May"));
        let of_remark = put(store.as_mut(), NewDatum::new().link(v::OF, remark));
        let sources = [member, reading, role, remark, of_remark];
        let texts = sources.map(|source| put(store.as_mut(), on(source)));
        let check = |store: &dyn Store, change: Id, removed: &[Id]| {
            let found = kept(store, &cast, Some(&[change]), Asks::InView, None);
            assert_eq!(found, kept(store, &cast, None, Asks::InView, None), "R830: {removed:?}");
            assert_eq!(found.iter().map(|one| one.answer).collect::<Vec<_>>(), texts, "R830");
            for report in found {
                let was: Vec<Id> = report.because.iter().flat_map(|one| one.was.clone()).collect();
                assert_eq!(was, removed, "R1152: {report:?}");
                assert_eq!(report.state == State::Fresh, removed.is_empty(), "R1152: {report:?}");
            }
        };
        let remove = |what: Id| NewDatum::new().link(v::REMOVES, what);
        let no_trip = put(store.as_mut(), remove(trip));
        check(store.as_ref(), no_trip, &[trip]);
        let no_ben = put(store.as_mut(), remove(ben));
        check(store.as_ref(), no_ben, &[ben, trip]);
        let trip_again = put(store.as_mut(), remove(no_trip));
        check(store.as_ref(), trip_again, &[ben]);
        let ben_again = put(store.as_mut(), remove(no_ben));
        check(store.as_ref(), ben_again, &[]);
        let off_the_trip = put(store.as_mut(), remove(member));
        check(store.as_ref(), off_the_trip, &[member]);
        let on_the_trip = put(store.as_mut(), remove(off_the_trip));
        check(store.as_ref(), on_the_trip, &[]);
    }
}

/// derive#R830: what a removal reaches is asked after each one, so the readings of a thing are looked at once, and not once
/// for each datum that tells of it or names it.
#[test]
fn what_a_removal_reaches_does_not_take_the_square_of_what_tells_of_it() {
    const MANY: usize = 10_000;
    const LONGEST: Duration = Duration::from_secs(5);
    let check = |shape: &str| {
        let folder = tempfile::tempdir().unwrap();
        let mut store = Sqlite::open(&folder.path().join("dna.db")).unwrap();
        let cast = new_view(&mut store);
        let [ann, bo] = [cast.things[0], cast.things[1]];
        let reading = |of: Id| NewDatum::new().link(v::OF, of);
        let each = |_| match shape {
            "readings" => vec![reading(ann)],
            "aliases" => vec![NewDatum::new().link(v::ALIAS, cast.things[2]).link(v::OF, ann)],
            "facts of two" => vec![
                NewDatum::fact(ann, cast.fields[0]).link(v::SUBJECT, bo).with(1),
                reading(bo).link(v::PART, cast.fields[0]),
            ],
            "links to one" => vec![
                NewDatum::fact(ann, cast.fields[0]).link(v::VALUE, bo),
                reading(bo).link(v::PART, v::VALUE),
            ],
            "a long list" => vec![NewDatum::new().link(v::MEMBER, cast.things[2]).link(v::SET, ann)],
            _ => vec![
                NewDatum::new().link(v::MEMBER, bo).link(v::SET, ann),
                reading(bo).link(v::PART, v::MEMBER),
            ],
        };
        let mut capture = |datums: Vec<NewDatum>| {
            let capture = Capture {
                datums,
                by: Some(cast.people[0].into()),
                view: Some(cast.view),
                ..Default::default()
            };
            store.capture(&capture, NOW).unwrap().ids()
        };
        let all = capture((0..MANY).flat_map(each).collect());
        let source = if shape == "a long list" { all[MANY / 2] } else { ann };
        let answer = capture(vec![NewDatum::saying("a text").link(v::DERIVED_FROM, source)])[0];
        let removal = capture(vec![NewDatum::new().link(v::REMOVES, ann)])[0];
        let started = Instant::now();
        let found = kept(&store, &cast, Some(&[removal]), Asks::InView, None);
        let took = started.elapsed();
        assert_eq!(
            found.iter().map(|one| one.answer).collect::<Vec<_>>(),
            [answer],
            "{shape}"
        );
        assert!(took < LONGEST, "{shape}, {took:?}");
    };
    for shape in [
        "readings",
        "aliases",
        "facts of two",
        "links to one",
        "members",
        "a long list",
    ] {
        check(shape);
    }
}

/// It took minutes when each step of a chain or a group read the whole of it again, and gigabytes when each fact of an
/// answer repeated what it took over.
#[test]
fn no_shape_of_data_holds_up_a_question() {
    const MANY: usize = 3_000;
    const LONGEST: Duration = Duration::from_secs(10);
    /// In bytes, for each datum that was recorded.
    const LARGEST: usize = 1_000;
    let shapes = [
        "corrected",
        "changed",
        "with another",
        "with a removed one",
        "sources",
        "scopes",
        "overtaken",
        "removals",
        "facts",
        "fields",
        "merged",
        "circle",
        "view",
    ];
    let check = |shape: &str| {
        let folder = tempfile::tempdir().unwrap();
        let mut store = Sqlite::open(&folder.path().join("dna.db")).unwrap();
        let cast = new_view(&mut store);
        let next = store.last().unwrap().unwrap().id.later(1);
        // What holds in the place of a fact is still looked at in each scope of each correction.
        let many = if shape == "scopes" { MANY / 2 } else { MANY };
        let (datums, first, last) = shape_of(shape, &cast, next, many);
        let by = Some(cast.people[0].into());
        let capture = |datum| Capture {
            datums: vec![datum],
            by,
            view: Some(cast.view),
            ..Default::default()
        };
        let all: Vec<Capture> = datums.into_iter().map(capture).collect();
        assert!(store.capture_all(&all, NOW).iter().all(Result::is_ok), "{shape}");
        let mark = store.marks().unwrap()[0].1.clone();
        let text = |id: Id| match id.kind() {
            dna::datum::Kind::Minted(number) => format!("{mark}/{number}"),
            dna::datum::Kind::Word(_) => panic!("a word"),
        };
        let (thing, first, last) = (text(cast.things[0]), text(first), text(last));
        let view = text(cast.view);
        // One scope of the many, or none.
        let scopes = json!([(shape == "scopes").then(|| text(next))]);
        let asked = json!({ "view": view, "scopes": scopes });
        let mut questions = vec![
            json!({ "do": "state", "thing": thing, "others_too": true, "scopes_too": true, "asked": asked }),
            json!({ "do": "newest", "fields": [text(cast.fields[0])], "asked": asked }),
            json!({ "do": "get", "ids": [first, last], "view": view }),
            json!({ "do": "holding", "datums": [first, last], "asked": asked }),
            json!({ "do": "connecting", "connects": [{ "role": "subject", "to": thing }], "asked": asked }),
            json!({ "do": "search", "words": "t0", "asked": asked }),
        ];
        if !["merged", "circle", "removals", "with a removed one"].contains(&shape) {
            let by = text(cast.people[0]);
            let how = "recorded_wrongly";
            questions.push(json!({
                "do": "edit", "fact": last, "content": 1, "meaning": how, "view": view, "by": by,
            }));
        }
        for question in questions {
            let request: dna::api::Request = serde_json::from_value(question.clone()).unwrap();
            let started = Instant::now();
            let told = dna::api::run(&mut store, &request, NOW);
            let took = started.elapsed();
            assert!(took < LONGEST, "R1113: {shape}, {took:?}: {question}");
            let told = told.unwrap_or_else(|failure| panic!("{}: {question}", failure.message));
            let size = told.to_string().len();
            assert!(size < LARGEST * all.len(), "D153: {shape}, {size} bytes: {question}");
        }
    };
    std::thread::scope(|scope| {
        for shape in shapes {
            scope.spawn(move || check(shape));
        }
    });
}

fn file_holds(folder: &Path, secret: &[u8]) -> bool {
    let holds = |path| fs::read(path).unwrap().windows(secret.len()).any(|part| part == secret);
    fs::read_dir(folder).unwrap().any(|entry| holds(entry.unwrap().path()))
}

#[test]
fn an_erased_secret_is_in_no_file() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("dna.db");
    let mut store = Sqlite::open(&path).unwrap();
    let cast = new_view(&mut store);
    let secret = "correct-horse-battery-staple-".repeat(400);
    let by = Some(Ref::Held(cast.people[1]));
    let note = NewDatum::fact(cast.things[0], cast.fields[0]).with(secret.as_str());
    // It is also an alias, so it is in an index too.
    let alias = NewDatum::new().link(v::ALIAS, Ref::New(0)).link(v::OF, cast.things[0]);
    let ids = store
        .capture(
            &Capture {
                datums: vec![note, alias],
                by,
                view: Some(cast.view),
                ..Default::default()
            },
            NOW,
        )
        .unwrap()
        .ids();
    let small = NewDatum::saying("small-secret-in-a-crowd");
    let crowd = (0..200)
        .map(|n| NewDatum::saying(format!("neighbour {n}").as_str()))
        .chain([small])
        .collect();
    let small = *store
        .capture(
            &Capture {
                datums: crowd,
                by,
                view: Some(cast.view),
                ..Default::default()
            },
            NOW,
        )
        .unwrap()
        .ids()
        .last()
        .unwrap();
    assert!(file_holds(folder.path(), b"battery-staple") && file_holds(folder.path(), b"small-secret"));

    let request = |by, datums: &[Id]| Request {
        datums: datums.to_vec(),
        fields: vec![],
        by,
        why: None,
        what: Default::default(),
        view: None,
    };
    // R407: another reader of the file holds the log open.
    let reader = rusqlite::Connection::open(&path).unwrap();
    reader.execute_batch("begin; select count(*) from datum;").unwrap();
    let erased = store.erase(&request(cast.people[1], &[ids[0], small]), NOW).unwrap();
    assert!(erased.pending);
    assert_eq!(store.erasure(ids[0]), Ok(Some(Erasure::Pending)));
    assert!(
        store.find(ids[0]).unwrap().unwrap().is_erased(),
        "R401: nobody is given it while it is pending"
    );
    drop(reader);
    assert_eq!(store.finish_erasing(), Ok(false));
    assert_eq!(store.erasure(ids[0]), Ok(Some(Erasure::Finished)), "R408");
    assert!(
        !file_holds(folder.path(), b"battery-staple") && !file_holds(folder.path(), b"small-secret"),
        "R400"
    );

    let again = store.erase(&request(cast.people[0], &[ids[0]]), NOW).unwrap();
    assert_eq!((again.already_erased, again.record), (vec![ids[0]], None), "R413");
    assert_eq!(
        store.changes(BEGINNING, 999).unwrap().last().unwrap().kind,
        Kind::Erased,
        "R307"
    );
    let record = erased.record.unwrap();
    assert_eq!(
        store.erase(&request(cast.people[0], &[record]), NOW),
        Err(EraseRefusal::NotAllowed(record)),
        "R414"
    );
}

#[test]
fn a_store_that_cannot_be_used_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("dna.db");
    let mut store = Sqlite::open(&path).unwrap();
    new_view(&mut store);
    for other in [Id::FIRST_MINTED, v::SUBJECT] {
        assert_eq!(store.changes(other, 1), Err(Refusal::NotHeld(other)), "R312");
    }
    drop(store);
    let bytes = fs::read(&path).unwrap();
    fs::write(&path, &bytes[..bytes.len() / 2]).unwrap();
    assert!(matches!(Sqlite::open(&path).err(), Some(OpenRefusal::Damaged(_))), "R9");
    fs::write(&path, &bytes).unwrap();
    rusqlite::Connection::open(&path)
        .unwrap()
        .pragma_update(None, "user_version", 99)
        .unwrap();
    let newer = fs::read(&path).unwrap();
    assert_eq!(Sqlite::open(&path).err(), Some(OpenRefusal::Newer), "R10");
    assert_eq!(fs::read(&path).unwrap(), newer, "R10: left as it was");
}

#[test]
fn a_store_from_before_the_first_release_is_refused_and_left_alone() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("dna.db");
    new_view(&mut Sqlite::open(&path).unwrap());
    for form in 1..=3 {
        let file = rusqlite::Connection::open(&path).unwrap();
        file.pragma_update(None, "user_version", form).unwrap();
        drop(file);
        let before = fs::read(&path).unwrap();
        assert_eq!(
            Sqlite::open(&path).err(),
            Some(OpenRefusal::BeforeRelease),
            "R26: {form}"
        );
        assert!(fs::read(&path).unwrap() == before, "R26: {form}: it is left as it was");
    }
}

/// Words and what a store mints are two kinds of identity. In the file one lies below 0, and nobody may see that.
fn words_among_others(store: &mut dyn Store) -> Vec<String> {
    let cast = new_view(store);
    let me = cast.people[0];
    let put = |store: &mut dyn Store, datums: Vec<NewDatum>| {
        let capture = Capture {
            datums,
            by: Some(me.into()),
            view: Some(cast.view),
            ..Default::default()
        };
        store.capture(&capture, NOW).unwrap().ids()
    };
    let thing = put(store, vec![NewDatum::saying("a thing")])[0];
    // Several roles that are words, one that is not, and datums that name no field, one field and several.
    let mut pointing = vec![
        NewDatum::fact(thing, v::NAME).with("x"),
        NewDatum::fact(thing, v::NAME).link(v::FIELD, v::TEXT).with("y"),
        NewDatum::fact(thing, cast.fields[0]).link(v::FIELD, v::NAME).with("z"),
        NewDatum::new().link(cast.fields[1], thing),
        NewDatum::new().link(v::SUBJECT, thing),
    ];
    for role in [v::ANSWERS, v::OF, v::SUBJECT, v::DEALT_WITH, v::DERIVED_FROM] {
        pointing.push(NewDatum::new().link(role, thing).link(v::FIELD, v::READ_TO));
    }
    put(store, pointing);
    // One membership of three sets, of which two are words.
    let join = NewDatum::new().link(v::MEMBER, thing);
    let join = [v::NAME, thing, v::SUBJECT, v::CURRENT]
        .iter()
        .fold(join, |join, set| join.link(v::SET, *set));
    put(store, vec![join]);

    let mut told = vec![format!("{:?}", store.roles(thing).unwrap())];
    assert!(
        store.roles(thing).unwrap().is_sorted(),
        "words come first, by their numbers"
    );
    for role in [None, Some(v::SUBJECT), Some(v::DERIVED_FROM), Some(cast.fields[1])] {
        for to in [thing, v::NAME, v::TEXT] {
            let whole = store.together(&[(role, to)]).unwrap();
            for way in [Toward::End, Toward::Start] {
                let (mut read, mut after) = (vec![], None);
                loop {
                    let part = store.together_part(&[(role, to)], after, way, 2, None).unwrap();
                    let Some(last) = part.last() else { break };
                    after = Some(*last);
                    read.extend(part);
                }
                if way == Toward::Start {
                    read.reverse();
                }
                assert_eq!(read, whole, "{role:?} {to:?} {way:?}");
            }
            told.push(format!("{whole:?}"));
        }
    }
    let (mut sets, mut after) = (vec![], None);
    while let Some(next) = store.newest_memberships(after, 1).unwrap().pop() {
        after = Some(next);
        sets.push(next.1);
    }
    assert_eq!(
        sets[..4],
        [thing, v::CURRENT, v::NAME, v::SUBJECT],
        "the last set first"
    );
    told.push(format!("{sets:?}"));
    let mut every = store.sets().unwrap();
    every.sort_unstable();
    assert!(sets.iter().all(|set| every.binary_search(set).is_ok()), "{every:?}");
    assert!(every.windows(2).all(|two| two[0] != two[1]), "each once: {every:?}");
    told.push(format!("{every:?}"));
    assert_eq!(store.derivations(None, dna::ask::Toward::End, 9).unwrap().len(), 1);
    assert!(store.check().unwrap().is_whole());
    told
}

#[test]
fn words_and_what_a_store_mints_are_told_apart_alike() {
    let mut memory = Memory::default();
    let folder = tempfile::tempdir().unwrap();
    let mut file = Sqlite::open(&folder.path().join("dna.db")).unwrap();
    assert_eq!(words_among_others(&mut file), words_among_others(&mut memory), "R108");
}

/// No number that comes from outside is ever a word, whatever number the word has in the file.
#[test]
fn a_number_from_outside_is_never_a_word() {
    let folder = tempfile::tempdir().unwrap();
    let mut file = Sqlite::open(&folder.path().join("dna.db")).unwrap();
    for store in [&mut file as &mut dyn Store, &mut Memory::default()] {
        let first = new_view(store);
        let mark = store.marks().unwrap()[0].1.clone();
        let ask = |number: &str| {
            let get = json!({ "do": "get", "ids": [format!("{mark}/{number}")] });
            let told = dna::api::read(store, &serde_json::from_value(get).unwrap(), NOW);
            told.map(|told| told["datums"][0]["id"].clone())
                .map_err(|failure| failure.cause)
        };
        // Every number that a word has is one that the store minted here, or did not reach.
        let last = store.last().unwrap().unwrap().id;
        for (word, name) in v::ALL {
            let dna::datum::Kind::Word(word) = word.kind() else {
                unreachable!()
            };
            let number = word.number();
            let expected = if Id::minted(number.into()).unwrap() <= last {
                Ok(json!(format!("{mark}/{number}")))
            } else {
                Err("not-held")
            };
            assert_eq!(ask(&number.to_string()), expected, "R101, R138: {name}");
        }
        // No store gives these. As a signed number of 64 bits, the first is that of a word in the file.
        for number in [
            "18446744073709551615",
            "18446744073709551614",
            "9223372036854775809",
            "0",
            "-1",
        ] {
            assert_eq!(ask(number), Err("not-an-identity"), "R138");
        }
        assert_eq!(ask("9223372036854775807"), Err("not-held"), "R138");
        assert_eq!(first.people.len(), 3);
    }
}

fn dropping(store: &mut dyn Store) {
    let cast = new_view(store);
    let [me, ann, bob] = cast.people[..] else {
        unreachable!()
    };
    let (thing, field) = (cast.things[0], cast.fields[0]);
    let put = |store: &mut dyn Store, by: Id, datum: NewDatum| {
        store
            .capture(
                &Capture {
                    datums: vec![datum],
                    by: Some(by.into()),
                    view: Some(cast.view),
                    ..Default::default()
                },
                NOW,
            )
            .unwrap()
            .ids()[0]
    };
    let fact = |said: &str| NewDatum::fact(thing, field).with(said);
    let state = |store: &dyn Store, at: Option<Id>| {
        let mut settings = Settings::of(cast.view, NOW);
        settings.recorded_by = at.map(RecordedBy::Datum);
        Reader::new(store, &settings).unwrap().field(thing, field).unwrap()[0].clone()
    };
    let says = |state: &FieldState| match &state.reading {
        Reading::Facts(facts) => facts.iter().map(|standing| standing.fact.id).collect::<Vec<_>>(),
        other => panic!("{other:?}"),
    };

    let first = put(
        store,
        me,
        fact("zebra-in-the-first-draft").link(v::STARTS_AT, cast.days[0]),
    );
    let second = put(store, me, fact("second").link(v::REPLACES, first));
    let noted = put(store, me, fact("noted").link(v::REPLACES, second));
    let note = put(store, me, NewDatum::saying("why?").link(v::ANSWERS, second));
    // This view includes Ann and the other does not, which still reads the fact she replaced (R418).
    let hers = put(store, ann, NewDatum::fact(cast.things[1], field).with("hers"));
    let mine = put(store, me, NewDatum::fact(cast.things[2], field).with("mine"));
    let over_mine = put(
        store,
        ann,
        NewDatum::fact(cast.things[2], field)
            .with("over")
            .link(v::REPLACES, mine),
    );
    let withdrawn = put(store, me, fact("withdrawn"));
    put(store, me, NewDatum::new().link(v::WITHDRAWS, withdrawn));

    let one = views(&*store).unwrap()[0];
    assert_eq!(
        store.drop_replaced(Some(one), me, NOW),
        Err(DropRefusal::NotAllowed(one)),
        "R427"
    );
    let now = state(store, None);
    let dropped = store.drop_replaced(Some(cast.view), bob, NOW).unwrap();
    assert_eq!(
        dropped.dropped,
        [first],
        "R416 to R419: {second:?} {note:?} {hers:?} {over_mine:?}"
    );
    assert_eq!((state(store, None), says(&now)), (now.clone(), vec![noted]), "R421");
    let then = state(store, Some(first));
    assert_eq!((says(&then), then.history_dropped), (vec![], true), "R420");
    let reader = Reader::new(store, &Settings::of(cast.view, NOW)).unwrap();
    assert_eq!(reader.named(first).err(), Some(Refusal::Dropped(first)), "R424");
    let last = store.changes(BEGINNING, 999).unwrap().pop().unwrap();
    assert_eq!(
        (last.kind, last.recording.by, last.gone()),
        (Kind::Dropped, bob, vec![first]),
        "R426"
    );

    // R422: the replacement still starts where the dropped fact did.
    let mut early = Settings::of(cast.view, NOW);
    early.world_time = Some(WorldTime::Time(0));
    let early = Reader::new(store, &early).unwrap().field(thing, field).unwrap();
    assert_eq!(says(&early[0]), []);
    // R425: with both replacements gone, the field would read the dropped fact again.
    for replacement in [second, noted] {
        put(store, me, NewDatum::new().link(v::WITHDRAWS, replacement));
    }
    assert!(state(store, None).history_dropped);
    let connects = NewDatum::new().link(v::CONFIRMS, first);
    let late = store.capture(
        &Capture {
            datums: vec![connects],
            by: Some(me.into()),
            view: Some(cast.view),
            ..Default::default()
        },
        NOW,
    );
    assert!(matches!(late, Err(CaptureRefusal::Missing { .. })), "R428");
}

#[test]
fn only_what_nothing_depends_on_is_dropped() {
    dropping(&mut Memory::default());
    let folder = tempfile::tempdir().unwrap();
    dropping(&mut Sqlite::open(&folder.path().join("dna.db")).unwrap());
    assert!(!file_holds(folder.path(), b"zebra-in-the"), "R423");
}

#[test]
fn a_question_by_time_takes_in_the_moment_itself() {
    let folder = tempfile::tempdir().unwrap();
    let mut store = Sqlite::open(&folder.path().join("dna.db")).unwrap();
    let cast = new_view(&mut store);
    let capture = Capture {
        datums: vec![NewDatum::saying("x")],
        by: Some(cast.people[0].into()),
        view: Some(cast.view),
        ..Default::default()
    };
    let recording = store.capture(&capture, NOW).unwrap().recording;
    assert_eq!(store.last_until(recording.at).unwrap().unwrap(), recording, "R292");
    assert_ne!(store.last_until(recording.at - 1).unwrap().unwrap(), recording);
}

#[test]
fn a_store_whose_log_was_half_folded_in_is_not_damaged() {
    let (folder, copy) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let path = folder.path().join("dna.db");
    let mut store = Sqlite::open(&path).unwrap();
    let cast = new_view(&mut store);
    let texts = (0..500)
        .map(|at| NewDatum::saying(format!("{at} {}", "x".repeat(200)).as_str()))
        .collect();
    let capture = Capture {
        datums: texts,
        by: Some(cast.people[0].into()),
        view: Some(cast.view),
        ..Default::default()
    };
    let last = store.capture(&capture, NOW).unwrap().recording;
    let beside = |folder: &std::path::Path| folder.join("dna.db-wal");
    let (mut file, log) = (fs::read(&path).unwrap(), fs::read(beside(folder.path())).unwrap());
    drop(store);
    // The first page of the finished file is in place, and the rest is still only in the log.
    let finished = fs::read(&path).unwrap();
    assert!(file.len() < finished.len());
    file.resize(file.len().max(4096), 0);
    file[..4096].copy_from_slice(&finished[..4096]);
    let place = copy.path().join("dna.db");
    fs::write(&place, &file).unwrap();
    fs::write(beside(copy.path()), &log).unwrap();
    assert_eq!(Sqlite::open(&place).unwrap().last().unwrap(), Some(last));
    // Without its log, the same file has lost something.
    let cut = tempfile::tempdir().unwrap();
    let place = cut.path().join("dna.db");
    fs::write(&place, &file).unwrap();
    assert!(matches!(Sqlite::open(&place).err(), Some(OpenRefusal::Damaged(_))));
}

#[test]
fn a_store_that_was_only_half_made_is_made_again() {
    let (folder, copy) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let path = folder.path().join("dna.db");
    let file = rusqlite::Connection::open(&path).unwrap();
    file.execute_batch("create table x (y); drop table x; begin; create table x (y); insert into x values (1);")
        .unwrap();
    // As a process leaves it when it stops here: the file has changed, and the old pages are beside it.
    file.cache_flush().unwrap();
    for entry in fs::read_dir(folder.path()).unwrap().map(Result::unwrap) {
        fs::copy(entry.path(), copy.path().join(entry.file_name())).unwrap();
    }
    assert_eq!(fs::read_dir(copy.path()).unwrap().count(), 2);
    let mut store = Sqlite::open(&copy.path().join("dna.db")).unwrap();
    new_view(&mut store);
}

/// R27: the core refuses it, whoever calls it.
#[test]
fn neither_store_records_a_word_as_a_person() {
    let folder = tempfile::tempdir().unwrap();
    let (mut memory, mut file) = (
        Memory::default(),
        Sqlite::open(&folder.path().join("people.dna")).unwrap(),
    );
    for store in [&mut memory as &mut dyn Store, &mut file] {
        let cast = new_view(store);
        let before = store.last().unwrap();
        let word = v::AWAITS;
        let capture = Capture {
            datums: vec![NewDatum::saying("x")],
            by: Some(word.into()),
            view: Some(cast.view),
            ..Default::default()
        };
        assert_eq!(
            store.capture(&capture, NOW).unwrap_err(),
            Refusal::NotAPerson(word).into()
        );
        let me = Who::Held(cast.people[0]);
        let new = NewView {
            name: "three".into(),
            by: Some(Who::Held(word)),
            include: vec![me],
            ..Default::default()
        };
        assert_eq!(new.capture(&*store).unwrap_err(), Refusal::NotAPerson(word).into());
        let erase = Request {
            datums: vec![cast.things[0]],
            fields: vec![],
            by: word,
            why: None,
            what: Default::default(),
            view: None,
        };
        assert_eq!(store.erase(&erase, NOW).unwrap_err(), Refusal::NotAPerson(word).into());
        let dropped = store.drop_replaced(Some(cast.view), word, NOW);
        assert_eq!(dropped.unwrap_err(), Refusal::NotAPerson(word).into());
        assert_eq!(store.last().unwrap(), before, "nothing was recorded");
    }
}

/// R252, R725: a recording is a datum, and what it says is its time. So that can be an alias, as any text can.
#[test]
fn the_time_of_a_recording_can_be_a_handle() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().join("dna.db");
    let (mut memory, mut file) = (Memory::default(), Sqlite::open(&place).unwrap());
    for store in [&mut memory as &mut dyn Store, &mut file] {
        let cast = new_view(store);
        let point = store.last().unwrap().unwrap().id;
        let alias = NewDatum::default().link(v::ALIAS, point).link(v::OF, cast.people[1]);
        let capture = Capture {
            datums: vec![alias],
            by: Some(cast.people[0].into()),
            view: Some(cast.view),
            ..Default::default()
        };
        store.capture(&capture, NOW).unwrap();
        let time = store.find(point).unwrap().unwrap();
        let Some(Content::Text(time)) = time.content() else {
            panic!("{time:?}")
        };
        assert_eq!(store.aliases(time).unwrap(), [point]);
        assert_eq!(store.check().unwrap().problems, vec![]);
    }
    drop(file);
    let damaged = rusqlite::Connection::open(&place).unwrap();
    damaged.execute("update handle set text = 'another'", []).unwrap();
    drop(damaged);
    assert!(!Sqlite::open(&place).unwrap().check().unwrap().is_whole());
}

type Ask<'a> = dyn FnMut(Value) -> Value + 'a;

/// Asks, and records in the view `chat` what names no other.
fn in_chat(store: &mut dyn Store, mut request: Value) -> Value {
    if ["capture", "post"].iter().any(|does| request["do"] == *does) && request["view"].is_null() {
        request["view"] = "chat".into();
    }
    let read = serde_json::from_value(request.clone()).unwrap();
    dna::api::run(store, &read, NOW).unwrap_or_else(|failure| panic!("{failure:?}: {request}"))
}

/// K36, R216, R300, R668, R669: each wait of a message stands on its own, as the inbox and the thread ask for them.
#[test]
fn a_message_waits_for_each_person_on_its_own() {
    let folder = tempfile::tempdir().unwrap();
    let mut file = Sqlite::open(&folder.path().join("dna.db")).unwrap();
    for store in [&mut file as &mut dyn Store, &mut Memory::default()] {
        let mut ask = |request: Value| in_chat(store, request);
        let ana = ask(json!({ "do": "new-view", "name": "chat", "by": "Ana", "include": ["Ana"] }))["by"].clone();
        ask(
            json!({ "do": "new-view", "name": "one", "by": ana, "include": ["chat"], "reads": { "dna:awaits": "current" } }),
        );
        let made = ask(json!({ "do": "capture", "by": ana, "datums": [
            { "key": "ben" }, { "key": "cy" }, { "key": "dee" }, { "key": "thread" },
        ] }));
        let key = |key: &str| made["keys"][key].clone();
        let (ben, cy, dee) = (key("ben"), key("cy"), key("dee"));

        // Whether the waits in the state of a message disagree, and whom they name.
        let state = |ask: &mut Ask, message: &Value, view| {
            let asked = json!({ "view": view });
            let told = ask(json!({ "do": "state", "thing": message, "field": "dna:awaits", "asked": asked }));
            let field = &told["state"][0];
            let facts = field["facts"].as_array().cloned().unwrap_or_default();
            let named: Value = facts.iter().map(|fact| fact["connects"]["value"][0].clone()).collect();
            (field["disagree"] == json!(true), named)
        };
        // What still waits, asked from the side of a person or of a message.
        let waits = |ask: &mut Ask, role: &str, to: &Value, view: &str| {
            let told = ask(json!({
                "do": "connecting",
                "connects": [{ "role": role, "to": to }, { "role": "field", "to": "dna:awaits" }],
                "without": [
                    { "role": "answers", "step": "subject" },
                    { "role": "subject", "connects": [{ "role": "field", "to": "dna:dealt_with" }] },
                ],
                "asked": { "view": view },
            }));
            told["answers"][0]["datums"].as_array().unwrap().clone()
        };
        let inbox = |ask: &mut Ask, person: &Value| {
            let found = waits(ask, "value", person, "chat");
            found
                .iter()
                .map(|one| one["connects"]["subject"][0].clone())
                .collect::<Value>()
        };
        let still = |ask: &mut Ask, message: &Value, view: &str| {
            let found = waits(ask, "subject", message, view);
            found
                .iter()
                .map(|one| one["connects"]["value"][0].clone())
                .collect::<Value>()
        };
        let say = |ask: &mut Ask, datum: Value| {
            ask(json!({ "do": "capture", "by": ana, "datums": [datum] }))["ids"][0].clone()
        };
        let wait = |ask: &mut Ask, message: &Value, person: &Value| {
            say(
                ask,
                json!({ "connects": { "subject": message, "field": "dna:awaits", "value": person } }),
            )
        };
        let post = |ask: &mut Ask, more: Value| {
            let mut request = json!({ "do": "post", "thread": key("thread"), "text": "Shall we?", "by": ana });
            request
                .as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            ask(request)["message"].clone()
        };

        // Two together do not disagree.
        let both = post(&mut ask, json!({ "awaits": [ben, cy] }));
        assert_eq!(state(&mut ask, &both, "chat"), (false, json!([ben, cy])));
        assert_eq!(still(&mut ask, &both, "chat"), json!([ben, cy]));

        // One that is added later leaves the first.
        let message = post(&mut ask, json!({ "awaits": [ben] }));
        let for_cy = wait(&mut ask, &message, &cy);
        assert_eq!(state(&mut ask, &message, "chat"), (false, json!([ben, cy])));
        assert_eq!(inbox(&mut ask, &ben), json!([both, message]));
        assert_eq!(inbox(&mut ask, &cy), json!([both, message]));
        // A view can read them by a rule of its own.
        assert!(state(&mut ask, &both, "one").0);
        assert_eq!(state(&mut ask, &message, "one"), (false, json!([cy])));
        assert_eq!(still(&mut ask, &message, "one"), json!([cy]));

        // One that is taken back is gone for that person only.
        say(&mut ask, json!({ "connects": { "withdraws": for_cy } }));
        assert_eq!(state(&mut ask, &message, "chat"), (false, json!([ben])));
        assert_eq!(still(&mut ask, &message, "chat"), json!([ben]));
        assert_eq!(inbox(&mut ask, &cy), json!([both]));

        // Dealing with one ends it for the one it names, and taking that back brings it back.
        let for_cy = wait(&mut ask, &message, &cy);
        let dealt = json!({ "content": true, "connects": { "subject": for_cy, "field": "dna:dealt_with" } });
        let dealt = say(&mut ask, dealt);
        assert_eq!(still(&mut ask, &message, "chat"), json!([ben]));
        say(&mut ask, json!({ "connects": { "withdraws": dealt } }));
        assert_eq!(still(&mut ask, &message, "chat"), json!([ben, cy]));

        // One that is moved to somebody else has ended for the first, and does not come back when another is added.
        let moved =
            json!({ "do": "edit", "fact": for_cy, "value": dee, "meaning": "happened", "by": ana, "view": "chat" });
        ask(moved);
        assert_eq!(still(&mut ask, &message, "chat"), json!([ben, dee]));
        assert_eq!(state(&mut ask, &message, "chat"), (false, json!([ben, cy, dee])));
        wait(&mut ask, &message, &ana);
        assert_eq!(inbox(&mut ask, &cy), json!([both]));
        assert_eq!(still(&mut ask, &message, "chat"), json!([ben, dee, ana]));

        // An answer ends the wait for all, and only of the message that it answers.
        post(&mut ask, json!({ "answers": message }));
        assert_eq!(still(&mut ask, &message, "chat"), json!([]));
        assert_eq!(inbox(&mut ask, &ben), json!([both]));
        assert_eq!(inbox(&mut ask, &dee), json!([]));
    }
}

/// K49, R216, R300, R139, through the requests that an app makes.
#[test]
fn a_message_mentions_whom_the_app_names() {
    let folder = tempfile::tempdir().unwrap();
    let mut file = Sqlite::open(&folder.path().join("dna.db")).unwrap();
    for store in [&mut file as &mut dyn Store, &mut Memory::default()] {
        let mut ask = |request: Value| in_chat(store, request);
        let me = ask(json!({ "do": "new-view", "name": "chat", "by": "me", "include": ["me"] }))["by"].clone();
        ask(
            json!({ "do": "new-view", "name": "one", "by": me, "include": ["chat"], "reads": { "dna:mentions": "current" } }),
        );
        let made = ask(json!({ "do": "capture", "by": me, "datums": [
            { "key": "ben" }, { "content": "Ben", "connects": { "subject": "#ben", "field": "dna:name" } },
            { "key": "other" }, { "content": "Ben", "connects": { "subject": "#other", "field": "dna:name" } },
            { "key": "thread" },
            { "key": "both" }, { "content": "Both of you", "connects": { "subject": "#both", "field": "dna:text" } },
            { "key": "first", "connects": { "subject": "#both", "field": "dna:mentions", "value": "#ben" } },
            { "connects": { "subject": "#both", "field": "dna:mentions", "value": "#other" } },
        ] }));
        let key = |key: &str| made["keys"][key].clone();
        let (ben, other, both) = (key("ben"), key("other"), key("both"));

        // For each field of the state, whether it disagrees, and whom its facts name.
        let state = |ask: &mut Ask, message: &Value, view| {
            let asked = json!({ "view": view });
            let told = ask(json!({ "do": "state", "thing": message, "field": "dna:mentions", "asked": asked }));
            let field = &told["state"][0];
            let facts = field["facts"].as_array().cloned().unwrap_or_default();
            let named: Value = facts.iter().map(|fact| fact["connects"]["value"][0].clone()).collect();
            (field["disagree"] == json!(true), named, facts)
        };
        let whole = |ask: &mut Ask, message: &Value| {
            let (disagree, named, _) = state(ask, message, "chat");
            assert!(!disagree, "{named:?}");
            named
        };
        // The messages that mention somebody.
        let naming = |ask: &mut Ask, person: &Value| {
            let connects = json!([{ "role": "value", "to": person }, { "role": "field", "to": "dna:mentions" }]);
            let told = ask(json!({ "do": "connecting", "connects": connects, "asked": { "view": "chat" } }));
            let found = told["answers"][0]["datums"].as_array().unwrap().clone();
            found
                .iter()
                .map(|one| one["connects"]["subject"][0].clone())
                .collect::<Value>()
        };
        let mention = |ask: &mut Ask, message: &Value, person: &Value| {
            let fact = json!([{ "connects": { "subject": message, "field": "dna:mentions", "value": person } }]);
            ask(json!({ "do": "capture", "by": me, "datums": fact }))["ids"][0].clone()
        };

        // Two together, who have one name.
        assert_eq!(whole(&mut ask, &both), json!([ben, other]));
        assert_eq!(naming(&mut ask, &ben), json!([both]));
        // A view can read them by a rule of its own.
        assert!(state(&mut ask, &both, "one").0);

        // DNA reads no text, and a mention waits for nothing.
        let post = json!({ "do": "post", "thread": key("thread"), "text": "@Ben, have a look", "by": me });
        let message = ask(post)["message"].clone();
        assert_eq!(whole(&mut ask, &message), json!([]));
        assert_eq!(naming(&mut ask, &ben), json!([both]));

        // One is added later, and another after it.
        let first = mention(&mut ask, &message, &ben);
        let waits = json!([{ "role": "subject", "to": message }, { "role": "field", "to": "dna:awaits" }]);
        let waits = ask(json!({ "do": "connecting", "connects": waits, "asked": { "view": "chat" } }));
        assert_eq!(waits["answers"][0]["datums"], json!([]));
        mention(&mut ask, &message, &other);
        assert_eq!(whole(&mut ask, &message), json!([ben, other]));
        assert_eq!(naming(&mut ask, &other), json!([both, message]));
        assert_eq!(
            state(&mut ask, &message, "one").1,
            json!([other]),
            "the later one hides the first"
        );

        // A kept answer that was worked out from the message has to look again when one more is mentioned (R837).
        let kept = json!([{ "content": "it is for Ben", "connects": { "derived_from": message } }]);
        let kept = ask(json!({ "do": "capture", "by": me, "datums": kept }))["ids"][0].clone();
        let stands = |ask: &mut Ask| {
            let told = ask(json!({ "do": "fresh", "answers": [kept], "asked": { "view": "chat" } }));
            told["answers"][0]["state"].clone()
        };
        assert_eq!(stands(&mut ask), "fresh");
        let third = mention(&mut ask, &message, &me);
        assert_eq!(stands(&mut ask), "stale");
        ask(json!({ "do": "capture", "by": me, "datums": [{ "connects": { "withdraws": third } }] }));
        assert_eq!(stands(&mut ask), "fresh");

        // One is taken back.
        ask(json!({ "do": "capture", "by": me, "datums": [{ "connects": { "withdraws": first } }] }));
        assert_eq!(whole(&mut ask, &message), json!([other]));
        assert_eq!(naming(&mut ask, &ben), json!([both]));

        // An edit that says that the world changed leaves the earlier one in the state, and the later one names it.
        let first = key("first");
        let edit = json!({ "do": "edit", "fact": first, "value": me, "meaning": "happened", "by": me, "view": "chat" });
        ask(edit);
        let (disagree, named, facts) = state(&mut ask, &both, "chat");
        assert_eq!((disagree, named), (false, json!([ben, other, me])));
        assert_eq!(facts[2]["connects"]["follows"], json!([first]));
        // Asked from the side of the person, only what still holds is given.
        assert_eq!(naming(&mut ask, &ben), json!([]));
        assert_eq!(naming(&mut ask, &me), json!([both]));
        // One that says that it was a mistake takes its place.
        let edit = json!({ "do": "edit", "fact": facts[1]["id"], "value": ben, "meaning": "recorded_wrongly", "by": me,
            "view": "chat" });
        ask(edit);
        assert_eq!(whole(&mut ask, &both), json!([ben, me, ben]));
        assert_eq!(naming(&mut ask, &ben), json!([both]));

        // R220: a rule that cannot be used leaves the default one.
        let chat = ask(json!({ "do": "views" }))["views"][0]["id"].clone();
        let rule = json!([{ "connects": { "view": chat, "reads": "dna:mentions", "by_rule": "dna:happened" } }]);
        ask(json!({ "do": "capture", "by": me, "datums": rule }));
        assert_eq!(whole(&mut ask, &both).as_array().unwrap().len(), 3);
    }
}

#[test]
fn a_store_with_a_lost_replacement_opens() {
    // capture#R912. The file was written by DNA as it was before R911: a datum that says "pilot" replaces the fact
    // that Ann's job is "teacher", and names neither Ann nor the job.
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("old.dna");
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lost-replacement.dna"),
        &path,
    )
    .unwrap();
    let mut store = Sqlite::open(&path).unwrap();
    assert!(store.check().unwrap().is_whole());
    let ask = |store: &mut Sqlite, request: Value| {
        let request: dna::api::Request = serde_json::from_value(request).unwrap();
        dna::api::run(store, &request, NOW + 1_000_000).unwrap()
    };
    let changes = ask(&mut store, json!({ "do": "changes" }));
    let datums: Vec<Value> = changes["changes"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|change| change["datums"].as_array().unwrap().clone())
        .collect();
    let id = |content: &str| {
        let found = datums.iter().find(|datum| datum["content"] == content).unwrap();
        found["id"].clone()
    };
    let [me, ann, job, teacher, pilot] = ["me", "ann", "job", "teacher", "pilot"].map(id);
    let job_of_ann = |store: &mut Sqlite| {
        let state = json!({ "do": "state", "thing": ann, "field": job, "asked": { "view": "old" } });
        let facts = ask(store, state)["state"][0]["facts"].clone();
        let facts = facts.as_array().cloned().unwrap_or_default();
        facts
            .into_iter()
            .map(|fact| fact["content"].clone())
            .collect::<Vec<_>>()
    };
    let replacing =
        json!({ "do": "connecting", "connects": [{ "role": "replaces", "to": teacher }], "asked": { "view": "old" } });
    assert_eq!(job_of_ann(&mut store), Vec::<Value>::new(), "as before");
    assert_eq!(ask(&mut store, replacing)["answers"][0]["datums"][0]["id"], pilot);
    let capture = |datums: Value| json!({ "do": "capture", "by": me, "datums": datums, "view": "old" });
    ask(&mut store, capture(json!([{ "connects": { "withdraws": pilot } }])));
    assert_eq!(job_of_ann(&mut store), ["teacher"], "it can be withdrawn");
    ask(&mut store, json!({ "do": "erase", "datums": [pilot], "by": me }));
    let got = ask(&mut store, json!({ "do": "get", "ids": [pilot] }));
    assert_eq!(got["datums"][0]["gone"], "erased", "and erased by its identity");
    assert!(store.check().unwrap().is_whole());
}

/// R1003: a name and an alias are found by an index (D149), and still by the rule for letter case that a look at each would give.
#[test]
fn a_name_is_found_alike_whatever_its_letters() {
    let folder = tempfile::tempdir().unwrap();
    let mut sqlite = Sqlite::open(&folder.path().join("dna.db")).unwrap();
    let mut memory = Memory::default();
    let texts = [
        "Ann",
        "ann",
        "ANN",
        "Ann ",
        "Émile",
        "émile",
        "ÉMILE",
        "Straße",
        "STRASSE",
        "strasse",
        "\u{17f}am",
        "sam",
        "\u{212a}",
        "k",
        "ΌΣΟΣ",
        "όσος",
        "a\0B",
        "a\0b",
        "a\0É",
        "12",
        "",
    ];
    let say = |store: &mut dyn Store| {
        let cast = new_view(store);
        let me = cast.people[0];
        for text in texts {
            let mut datums = vec![NewDatum::new(), NewDatum::saying(text)];
            datums.push(NewDatum::fact(Ref::New(0), v::NAME).with(text));
            datums.push(NewDatum::fact(Ref::New(0), v::TEXT).with(text));
            datums.push(NewDatum::new().link(v::ALIAS, Ref::New(1)).link(v::OF, Ref::New(0)));
            // It is no text, and links to nothing that a name could be.
            datums.push(NewDatum::fact(Ref::New(0), v::NAME).with(12));
            let capture = Capture {
                datums,
                by: Some(me.into()),
                view: Some(cast.view),
                ..Default::default()
            };
            store.capture(&capture, NOW).unwrap();
        }
    };
    say(&mut sqlite);
    say(&mut memory);
    for text in texts {
        for field in [v::NAME, v::TEXT] {
            let sorted = |mut found: Vec<Id>| {
                found.sort_unstable();
                found
            };
            let all = sorted(memory.saying_in_any_case(field, text).unwrap());
            assert_eq!(
                sorted(sqlite.saying_in_any_case(field, text).unwrap()),
                all,
                "R1003: {text:?}"
            );
            let alike = texts.iter().filter(|one| caseless(one) == caseless(text)).count();
            assert_eq!(all.len(), alike, "R1003: {text:?}");
            let exact = sorted(memory.saying(field, text).unwrap());
            assert_eq!(sorted(sqlite.saying(field, text).unwrap()), exact, "R1003: {text:?}");
            assert_eq!(exact.len(), 1, "R1003: {text:?}");
        }
        let mut called = sqlite.aliases_in_any_case(text).unwrap();
        called.sort_unstable();
        let mut wanted = memory.aliases_in_any_case(text).unwrap();
        wanted.sort_unstable();
        assert_eq!(called, wanted, "R1003: {text:?}");
    }
}

/// R1038, R1040: more than are read one by one, at the size that a store has in use. Every kind begins in every way.
#[test]
fn one_of_another_kind_is_found_among_very_many() {
    let folder = tempfile::tempdir().unwrap();
    let mut memory = Memory::default();
    let mut file = Sqlite::open(&folder.path().join("dna.db")).unwrap();
    let cast = new_view(&mut memory);
    new_view(&mut file);
    let ([thing, set, other, ..], field) = (&cast.things[..], cast.fields[0]) else {
        unreachable!()
    };
    let datum = |links: &[(Id, Id)]| {
        let datum = NewDatum::default().with("a text");
        links.iter().fold(datum, |datum, (role, to)| datum.link(*role, *to))
    };
    let pairs = [
        [(v::SUBJECT, *other), (v::FIELD, field)],
        [(v::MEMBER, *other), (v::SET, *set)],
        [(v::ALIAS, *other), (v::OF, *other)],
    ];
    let roles = [v::FROM, v::VALUE, v::MEMBER, v::SET, v::BY];
    let mut datums = vec![];
    for role in roles {
        datums.push(datum(&[(role, *thing)]));
        datums.push(datum(&[(role, *thing), (v::FIELD, field)]));
        for [one, two] in pairs {
            for links in [
                [(role, *thing), one, two],
                [one, (role, *thing), two],
                [one, two, (role, *thing)],
            ] {
                datums.push(datum(&links));
            }
        }
    }
    // Of these there are very many: facts, memberships, and, below, recordings.
    let in_all = roles.map(|role| (role, *thing));
    for _ in 0..1001 {
        datums.push(datum(&[&pairs[0][..], &in_all[..]].concat()));
        datums.push(datum(&[(v::MEMBER, *thing), (v::SET, *set)]));
        datums.push(datum(&[(v::MEMBER, *other), (v::SET, *thing)]));
    }
    let mut captures = vec![Capture {
        datums,
        by: Some(cast.people[0].into()),
        view: Some(cast.view),
        ..Default::default()
    }];
    captures.extend((0..1001).map(|_| Capture {
        datums: vec![datum(&[])],
        by: Some(cast.people[0].into()),
        from: Some((*thing).into()),
        view: Some(cast.view),
        ..Default::default()
    }));
    for capture in &captures {
        let written = memory.capture(capture, NOW).unwrap();
        assert_eq!(file.capture(capture, NOW).as_ref(), Ok(&written));
    }
    let settings = Settings::of(cast.view, NOW);
    for role in roles {
        for made in [Made::Fact, Made::Membership, Made::Held, Made::Other] {
            for which in [Which::Only(made), Which::Not(made)] {
                let told = |store: &dyn Store| {
                    let only = Only {
                        which: Some(which),
                        ..Default::default()
                    };
                    let reader = Reader::new(store, &settings).unwrap().only(only).unwrap();
                    let named = [(Some(role), *thing)];
                    let part = reader.connecting_part(&named, false, None, None, Toward::Start, 9999);
                    let newest = reader.connecting_part(&named, false, None, None, Toward::Start, 30);
                    let count = reader.count(role, *thing, None, 100_000).unwrap();
                    let part = part.unwrap();
                    assert_eq!(count, (part.matches.len(), true), "{role:?} {which:?}");
                    assert_eq!(newest.unwrap().matches[..], part.matches[..part.matches.len().min(30)]);
                    part.matches
                };
                assert_eq!(told(&file), told(&memory), "{role:?} {which:?}");
            }
        }
    }
}

/// A note that replaces a word of DNA is an entry of the view that it was recorded in, and brings in what it names (K64).
#[test]
fn what_replaces_a_word_brings_in_the_same_in_both_stores() {
    let folder = tempfile::tempdir().unwrap();
    let mut stores: [Box<dyn Store>; 2] = [
        Box::new(Memory::default()),
        Box::new(Sqlite::open(&folder.path().join("a.dna")).unwrap()),
    ];
    for store in &mut stores {
        let cast = new_view(store.as_mut());
        let apart = NewView {
            name: "apart".into(),
            by: Some(Who::Held(cast.people[0])),
            ..Default::default()
        };
        let view = store.capture(&apart.capture(&**store).unwrap(), NOW).unwrap().ids()[0];
        // This view has it by the note alone.
        let thing = cast.things[0];
        let is_shown = |store: &dyn Store, id: Id| {
            let reader = Reader::new(store, &Settings::of(view, NOW)).unwrap();
            reader.is_shown(id).unwrap()
        };
        assert!(!is_shown(store.as_ref(), thing));
        let note = NewDatum::saying("a note").link(v::MEMBER, thing);
        let capture = Capture {
            datums: vec![note.link(v::REPLACES, v::NAME)],
            by: Some(cast.people[0].into()),
            view: Some(view),
            ..Default::default()
        };
        let note = store.capture(&capture, NOW).unwrap().ids()[0];
        assert!(is_shown(store.as_ref(), note) && is_shown(store.as_ref(), thing));
    }
}
