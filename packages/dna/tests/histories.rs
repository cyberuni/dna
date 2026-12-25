//! What must be true after every step on a value (capture#R1037), over all short histories and not over samples.
//!
//! Each history is made of the steps of two people on one field: a plain fact, a value added beside the others, a change,
//! a correction, or a removal. Every step names each value that holds, and starts at each of a few days.
//! `HISTORIES_DEEP=4` tries the histories of four steps too, which takes a few seconds in a release build.

use dna::{
    ask::{moment, *},
    capture::*,
    datum::{vocabulary as v, *},
    memory::Memory,
    store::Store,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use Step::*;

/// Who does it, a day of `DAYS`, and before them the step whose value is named.
#[derive(Clone, Copy, Debug)]
enum Step {
    Plain(usize, Option<usize>),
    Add(usize, Option<usize>),
    Change(usize, usize, Option<usize>),
    Correct(usize, usize, Option<usize>),
    Remove(usize, usize),
}

const NOW: i64 = 1_800_000_000_000_000;
/// The last one is still to come.
const DAYS: [&str; 4] = ["2012-01-01", "2015-01-01", "2018-01-01", "2031-01-01"];
const PLANNED: Option<usize> = Some(3);
const ASKED: [Option<&str>; 5] = [
    None,
    Some("2013-01-01"),
    Some("2016-01-01"),
    Some("2020-01-01"),
    Some("2040-01-01"),
];

fn date(text: &str) -> i64 {
    moment::parse(text).unwrap()
}

/// Whether the edits are requests of today, or the connections that 0.1.0 wrote.
#[derive(Clone, Copy, PartialEq)]
enum Written {
    Today,
    Before,
}

struct World {
    store: Memory,
    view: Id,
    people: [Id; 2],
    thing: Id,
    field: Id,
    days: Vec<Id>,
    now: i64,
    /// What each step recorded: a fact, or a removal.
    kept: Vec<Id>,
}

impl World {
    fn new() -> Self {
        let mut store = Memory::default();
        let names = ["ada", "bob", "thing", "field"].iter().chain(&DAYS);
        let capture = Capture {
            datums: names.map(|name| NewDatum::saying(*name)).collect(),
            by: Some(Ref::New(0)),
            ..Default::default()
        };
        let ids = store.capture(&capture, NOW).unwrap().ids();
        let view = NewView {
            name: "all".into(),
            by: Some(Who::Held(ids[0])),
            include: ids[..2].iter().map(|id| Who::Held(*id)).collect(),
            ..Default::default()
        };
        let view = view.capture(&store).unwrap();
        World {
            view: store.capture(&view, NOW + 1).unwrap().ids()[0],
            store,
            people: [ids[0], ids[1]],
            thing: ids[2],
            field: ids[3],
            days: ids[4..].to_vec(),
            now: NOW + 1_000_000,
            kept: vec![],
        }
    }

    fn after(steps: &[Step], written: Written) -> Self {
        let mut world = World::new();
        for step in steps {
            world.take(*step, written);
        }
        world
    }

    fn settings(&self) -> Settings {
        Settings::of(self.view, self.now)
    }

    fn put(&mut self, by: usize, datum: NewDatum, day: Option<usize>) {
        let datum = match day {
            Some(day) => datum.link(v::STARTS_AT, self.days[day]),
            None => datum,
        };
        let capture = Capture {
            datums: vec![datum],
            by: Some(self.people[by].into()),
            ..Default::default()
        };
        self.kept.push(self.store.capture(&capture, self.now).unwrap().ids()[0]);
    }

    fn take(&mut self, step: Step, written: Written) {
        self.now += 1_000_000;
        let fact = NewDatum::fact(self.thing, self.field).with("said");
        match step {
            Plain(by, day) => self.put(by, fact, day),
            Add(by, day) => self.put(by, fact.link(v::ADDED_BESIDE, self.field), day),
            Remove(named, by) => {
                let removal = NewDatum::new().link(v::REMOVES, self.kept[named]);
                self.put(by, removal.link(v::STARTS_AT, Ref::Recording), None);
            }
            Change(named, by, None) if written == Written::Before => {
                let fact = fact.link(v::FOLLOWS, self.kept[named]);
                self.put(by, fact.link(v::STARTS_AT, Ref::Recording), None);
            }
            Change(named, by, day) if written == Written::Before => {
                self.put(by, fact.link(v::FOLLOWS, self.kept[named]), day);
            }
            Correct(named, by, day) if written == Written::Before => {
                self.put(by, fact.link(v::REPLACES, self.kept[named]), day);
            }
            Change(named, by, day) | Correct(named, by, day) => {
                let meaning = match step {
                    Change(..) => Meaning::Happened,
                    _ => Meaning::RecordedWrongly,
                };
                let mut edit = Edit::of(self.kept[named], self.people[by]).to("said").meaning(meaning);
                if let Some(day) = day {
                    edit = edit.starting(Start::Point(self.days[day]));
                }
                let capture = edit.capture(&self.store, &self.settings()).unwrap();
                self.kept.push(self.store.capture(&capture, self.now).unwrap().ids()[0]);
            }
        }
        self.now += 1_000_000;
    }

    /// The steps whose values hold, now or at a moment.
    fn holds(&self, at: Option<&str>) -> Vec<usize> {
        let mut settings = self.settings();
        settings.world_time = at.map(|at| WorldTime::Time(date(at)));
        let reader = Reader::new(&self.store, &settings).unwrap();
        let mut held = vec![];
        for state in reader.field(self.thing, self.field).unwrap() {
            if let Reading::Facts(facts) = state.reading {
                let step = |id: Id| self.kept.iter().position(|one| *one == id).unwrap();
                held.extend(facts.iter().map(|one| step(one.fact.id)));
            }
        }
        held.sort();
        held
    }
}

/// What 0.1.0 answered for a history of plain facts, changes, and corrections, by its rules and not by its code:
/// a later fact of one source ends an earlier one, a change ends what it names from its start on, and a correction
/// stands in the place of what it names. It was compared with the code of 0.1.0 over the same histories.
fn before(steps: &[Step], at: Option<&str>) -> Vec<usize> {
    struct Value {
        by: usize,
        starts: i64,
        first: usize,
        chain: Vec<usize>,
        follows: Option<usize>,
        is_corrected: bool,
    }
    let mut all: Vec<Value> = vec![];
    for (at, step) in steps.iter().enumerate() {
        let on = |day: usize| date(DAYS[day]);
        let value = match *step {
            Plain(by, day) => Value {
                by,
                starts: day.map_or(i64::MIN, on),
                first: at,
                chain: vec![at],
                follows: None,
                is_corrected: false,
            },
            Change(named, by, day) => Value {
                by,
                starts: day.map_or(NOW + at as i64, on),
                first: at,
                chain: vec![at],
                follows: Some(named),
                is_corrected: false,
            },
            Correct(named, _, day) => {
                all[named].is_corrected = true;
                let old = &all[named];
                Value {
                    by: old.by,
                    starts: day.map_or(old.starts, on),
                    first: old.first,
                    chain: old.chain.iter().copied().chain([at]).collect(),
                    follows: old.follows,
                    is_corrected: false,
                }
            }
            Add(..) | Remove(..) => unreachable!("0.1.0 had neither"),
        };
        all.push(value);
    }
    let at = at.map_or(NOW + 1_000, date);
    let ends = |later: &Value, value: &Value| {
        let is_after = (later.starts, later.first) > (value.starts, value.first);
        let is_apart = later.first != value.first;
        !later.is_corrected
            && later.starts <= at
            && is_apart
            && (later.follows.is_some_and(|one| value.chain.contains(&one)) || later.by == value.by && is_after)
    };
    let holds = |value: &Value| !value.is_corrected && value.starts <= at && !all.iter().any(|one| ends(one, value));
    (0..all.len()).filter(|one| holds(&all[*one])).collect()
}

fn starts_later(steps: &[Step], at: usize) -> bool {
    match steps[at] {
        Correct(named, _, None) => starts_later(steps, named),
        Plain(_, day) | Add(_, day) | Change(_, _, day) | Correct(_, _, day) => day == PLANNED,
        Remove(..) => false,
    }
}

/// Who is the source of a value, and whether its line began with a plain fact.
fn line(steps: &[Step], at: usize) -> (usize, bool) {
    match steps[at] {
        Plain(by, _) => (by, true),
        Add(by, _) => (by, false),
        Change(named, by, _) => (by, line(steps, named).1),
        Correct(named, ..) => line(steps, named),
        Remove(..) => unreachable!("a removal has no value"),
    }
}

/// The rule of capture#R1037 that the last step broke.
fn broken(steps: &[Step], held: &[usize], holds: &[usize]) -> Option<&'static str> {
    let new = steps.len() - 1;
    let ended = |besides: Option<usize>| held.iter().any(|one| Some(*one) != besides && !holds.contains(one));
    let is_back = holds.iter().any(|one| *one != new && !held.contains(one));
    let is_planned = starts_later(steps, new);
    let (named, may_be_back) = match steps[new] {
        Plain(..) => {
            let own = |one: usize| line(steps, one) == line(steps, new);
            // A removal says that nothing holds after it, also instead of a value that is said later and starts before.
            let was_removed = steps.iter().any(|step| matches!(*step, Remove(named, _) if own(named)));
            let is_left_empty = !held.is_empty() && holds.is_empty() && !was_removed;
            let ends_another = held.iter().any(|one| !holds.contains(one) && !own(*one));
            return (is_back || is_left_empty || ends_another).then_some("a plain fact ends only its own line");
        }
        Add(..) => (None, false),
        Change(named, ..) if is_planned => (Some(named), false),
        Change(named, ..) => (Some(named), false),
        // What the corrected value had ended goes on until the later start.
        Correct(named, ..) => (Some(named), is_planned),
        Remove(named, _) => (Some(named), false),
    };
    let is_recorded = !matches!(steps[new], Remove(..));
    if is_recorded && holds.contains(&new) == is_planned {
        return Some("the new value holds from its start on");
    }
    if is_back && !may_be_back {
        return Some("no value comes back");
    }
    if ended(named) {
        return Some("no other value ends");
    }
    match (steps[new], named) {
        (Remove(..), Some(named)) if holds.contains(&named) => Some("a removed value does not hold"),
        _ => None,
    }
}

/// Everything that can come next, where only values that hold are named.
fn next(held: &[usize]) -> Vec<Step> {
    let mut all = vec![];
    for by in [0, 1] {
        for day in [None, Some(0), Some(1), Some(2), PLANNED] {
            all.extend([Plain(by, day), Add(by, day)]);
            all.extend(
                held.iter()
                    .flat_map(|one| [Change(*one, by, day), Correct(*one, by, day)]),
            );
        }
        all.extend(held.iter().map(|one| Remove(*one, by)));
    }
    all
}

fn check(steps: &mut Vec<Step>, held: &[usize], deep: usize, tried: &AtomicUsize) {
    let world = World::after(steps, Written::Today);
    let holds = world.holds(None);
    tried.fetch_add(1, Ordering::Relaxed);
    let rule = broken(steps, held, &holds);
    assert!(rule.is_none(), "R1037: {rule:?}: {steps:?}: {held:?}, then {holds:?}");
    if !steps.iter().any(|step| matches!(step, Add(..) | Remove(..))) {
        // A store that 0.1.0 wrote gives the answers of 0.1.0.
        let old = World::after(steps, Written::Before);
        for at in ASKED {
            assert_eq!(old.holds(at), before(steps, at), "R213, R1019: {steps:?} at {at:?}");
        }
        // An edit of today leaves something else only where 0.1.0 broke one of the rules.
        if holds != before(steps, None) {
            let mut earlier = vec![];
            let broke = (1..=steps.len()).any(|count| {
                let now = before(&steps[..count], None);
                let broke = broken(&steps[..count], &earlier, &now).is_some();
                earlier = now;
                broke
            });
            assert!(broke, "R1037: {steps:?} left {holds:?}, and not what 0.1.0 left");
        }
    }
    if steps.len() < deep {
        for step in next(&holds) {
            steps.push(step);
            check(steps, &holds, deep, tried);
            steps.pop();
        }
    }
}

#[test]
fn every_short_history_keeps_the_rules_of_an_edit() {
    let deep = std::env::var("HISTORIES_DEEP").map_or(3, |deep| deep.parse().unwrap());
    // The two people are alike, so the first step is always by the same one.
    let mut jobs = vec![];
    let tried = AtomicUsize::new(0);
    for first in next(&[])
        .into_iter()
        .filter(|step| matches!(step, Plain(0, _) | Add(0, _)))
    {
        check(&mut vec![first], &[], 1, &tried);
        let held = World::after(&[first], Written::Today).holds(None);
        jobs.extend(
            next(&held)
                .into_iter()
                .map(|second| (vec![first, second], held.clone())),
        );
    }
    let taken = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(4, |count| count.get());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some((steps, held)) = jobs.get(taken.fetch_add(1, Ordering::Relaxed)) {
                    check(&mut steps.clone(), held, deep, &tried);
                }
            });
        }
    });
    let tried = tried.into_inner();
    assert!(tried > 17_000, "{tried} histories");
}

/// The value that is left, by the step that said it.
fn left(steps: &[Step]) -> Vec<usize> {
    World::after(steps, Written::Today).holds(None)
}

#[test]
fn an_edit_from_an_earlier_time_leaves_its_own_value() {
    let (y2012, y2015, y2018) = (Some(0), Some(1), Some(2));
    // What a plain fact had ended does not come back when that one is changed from its own start or before.
    for by in [0, 1] {
        for day in [y2015, y2012] {
            assert_eq!(
                left(&[Plain(0, None), Plain(0, y2015), Change(1, by, day)]),
                [2],
                "R1021"
            );
        }
    }
    // A plan that is moved up to now.
    assert_eq!(
        left(&[Plain(0, None), Plain(0, PLANNED), Change(1, 0, None)]),
        [2],
        "R1037"
    );
    // A correction from before the values that came before it.
    let story = [
        Plain(0, y2015),
        Change(0, 0, None),
        Change(1, 0, None),
        Correct(2, 0, y2012),
    ];
    assert_eq!(left(&story), [3], "R1036");
    // A plain fact after an edit from an earlier time ends it.
    assert_eq!(
        left(&[Plain(0, y2012), Change(0, 0, y2012), Plain(0, y2015)]),
        [2],
        "R1037"
    );
    // A removed value of one's own is no reason that nothing holds.
    let story = [Plain(0, None), Plain(1, y2018), Remove(1, 1), Change(0, 1, y2015)];
    assert_eq!(left(&story), [3], "R1036");
}
