//! What must be true after every step on a value (capture#R1037), over all short histories and not over samples.
//!
//! Each history is made of the steps of two people on one field: a plain fact, a value added beside the others, a change,
//! a correction, or a removal. Every step names each value that holds or is planned, and starts at each of a few days.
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
            view: Some(self.view),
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

/// The steps whose values hold now, and at a date after every plan.
#[derive(Clone, Default, PartialEq, Debug)]
struct Held {
    now: Vec<usize>,
    later: Vec<usize>,
}

const LATER: Option<&str> = ASKED[4];

/// Whether no other plan was made that stands, so that what does not hold later is what this one would have ended.
fn is_only_plan(steps: &[Step], named: usize) -> bool {
    let stands = |one: usize| {
        let is_gone = |step: &Step| matches!(*step, Correct(old, ..) | Remove(old, _) if old == one);
        !steps.iter().any(is_gone)
    };
    (0..steps.len()).all(|one| one == named || !stands(one) || !starts_later(steps, one))
}

/// The rule of capture#R1037 that the last step broke.
fn broken(steps: &[Step], held: &Held, holds: &Held) -> Option<&'static str> {
    let new = steps.len() - 1;
    let is_back = holds.now.iter().any(|one| *one != new && !held.now.contains(one));
    let is_planned = starts_later(steps, new);
    let (named, may_be_back) = match steps[new] {
        Plain(..) => {
            let own = |one: usize| line(steps, one) == line(steps, new);
            // A removal says that nothing holds after it, also instead of a value that is said later and starts before.
            let was_removed = steps.iter().any(|step| matches!(*step, Remove(named, _) if own(named)));
            let is_left_empty = !held.now.is_empty() && holds.now.is_empty() && !was_removed;
            let ends_another = held.now.iter().any(|one| !holds.now.contains(one) && !own(*one));
            return (is_back || is_left_empty || ends_another).then_some("a plain fact ends only its own line");
        }
        Add(..) => (None, false),
        Change(named, ..) => (Some(named), false),
        // What the corrected value had ended goes on until the later start.
        Correct(named, ..) => (Some(named), is_planned),
        Remove(named, _) => (Some(named), false),
    };
    let is_removal = matches!(steps[new], Remove(..));
    if !is_removal && holds.now.contains(&new) == is_planned {
        return Some("the new value holds from its start on");
    }
    if is_back && !may_be_back {
        return Some("no value comes back");
    }
    // A plan that is moved up to now ends what it would have ended.
    let was_plan = named.is_some_and(|named| !held.now.contains(&named));
    let is_moved = was_plan && !is_planned && !is_removal;
    let mut others = held.now.iter().filter(|one| Some(**one) != named);
    if others.any(|one| !holds.now.contains(one) && !(is_moved && !held.later.contains(one))) {
        return Some("no other value ends");
    }
    let is_only_plan = named.is_some_and(|named| is_only_plan(&steps[..new], named));
    let mut others = held.now.iter().filter(|one| Some(**one) != named);
    if is_moved && is_only_plan && others.any(|one| holds.now.contains(one) && !held.later.contains(one)) {
        return Some("a plan that is moved up ends what it would have ended");
    }
    if let Some(named) = named {
        if is_removal && (holds.now.contains(&named) || holds.later.contains(&named)) {
            return Some("a removed value does not hold");
        }
        if !is_removal && !is_planned && held.later.contains(&named) && !holds.later.contains(&new) {
            return Some("the new value holds at a later date where the named one did");
        }
    }
    None
}

/// Everything that can come next, where only values that hold or are planned are named.
fn next(held: &Held) -> Vec<Step> {
    let plans = held.later.iter().filter(|one| !held.now.contains(one));
    let named: Vec<usize> = held.now.iter().chain(plans).copied().collect();
    let mut all = vec![];
    for by in [0, 1] {
        for day in [None, Some(0), Some(1), Some(2), PLANNED] {
            all.extend([Plain(by, day), Add(by, day)]);
            all.extend(
                named
                    .iter()
                    .flat_map(|one| [Change(*one, by, day), Correct(*one, by, day)]),
            );
        }
        all.extend(named.iter().map(|one| Remove(*one, by)));
    }
    all
}

/// What the steps so far left, and whether they left it in 0.1.0 too, after each of them.
#[derive(Clone)]
struct Left {
    today: Held,
    is_as_before: bool,
}

fn check(steps: &[Step], left: &Left, tried: &AtomicUsize) -> Left {
    let world = World::after(steps, Written::Today);
    let today = Held {
        now: world.holds(None),
        later: world.holds(LATER),
    };
    tried.fetch_add(1, Ordering::Relaxed);
    let rule = broken(steps, &left.today, &today);
    assert!(
        rule.is_none(),
        "R1037: {rule:?}: {steps:?}: {:?}, then {today:?}",
        left.today
    );
    if steps.iter().any(|step| matches!(step, Add(..) | Remove(..))) {
        return Left {
            today,
            is_as_before: false,
        };
    }
    // A store that 0.1.0 wrote gives the answers of 0.1.0.
    let old = World::after(steps, Written::Before);
    for at in ASKED {
        assert_eq!(old.holds(at), before(steps, at), "R213, R1019: {steps:?} at {at:?}");
    }
    let old = Held {
        now: before(steps, None),
        later: before(steps, LATER),
    };
    // The first step that leaves something else than 0.1.0 did is one where 0.1.0 broke one of the rules.
    // With several plans, only the store knows which of them would have ended a value.
    let is_known = match steps[steps.len() - 1] {
        Change(named, ..) | Correct(named, ..) => {
            left.today.now.contains(&named) || is_only_plan(&steps[..steps.len() - 1], named)
        }
        _ => true,
    };
    if is_known && left.is_as_before && old.now != today.now {
        let rule = broken(steps, &left.today, &old);
        assert!(rule.is_some(), "R1037: {steps:?} left {today:?}, and in 0.1.0 {old:?}");
    }
    Left {
        is_as_before: left.is_as_before && today == old,
        today,
    }
}

fn check_all(steps: &mut Vec<Step>, left: &Left, deep: usize, tried: &AtomicUsize) {
    let left = check(steps, left, tried);
    if steps.len() < deep {
        for step in next(&left.today) {
            steps.push(step);
            check_all(steps, &left, deep, tried);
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
    for first in next(&Held::default())
        .into_iter()
        .filter(|step| matches!(step, Plain(0, _) | Add(0, _)))
    {
        let nothing = Left {
            today: Held::default(),
            is_as_before: true,
        };
        let left = check(&[first], &nothing, &tried);
        let seconds = next(&left.today).into_iter();
        jobs.extend(seconds.map(|second| (vec![first, second], left.clone())));
    }
    let taken = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(4, |count| count.get());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some((steps, left)) = jobs.get(taken.fetch_add(1, Ordering::Relaxed)) {
                    check_all(&mut steps.clone(), left, deep, &tried);
                }
            });
        }
    });
    let tried = tried.into_inner();
    println!("{tried} histories");
    assert!(tried > 20_000, "{tried} histories");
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
    // A plan that another person moved up to now ends nothing more, and ends what it would have ended.
    let story = [
        Plain(0, y2018),
        Change(0, 0, PLANNED),
        Change(1, 1, None),
        Change(2, 0, None),
    ];
    assert_eq!(World::after(&story, Written::Today).holds(LATER), [3], "R1037");
    assert_eq!(
        left(&[Plain(0, y2018), Plain(0, PLANNED), Change(1, 1, None)]),
        [2],
        "R1037"
    );
    // The same where the value that gave way to the plan was corrected to a plan too.
    let story = [
        Plain(0, None),
        Change(0, 0, PLANNED),
        Correct(0, 0, PLANNED),
        Change(1, 1, None),
        Change(3, 0, None),
    ];
    assert_eq!(World::after(&story, Written::Today).holds(LATER), [4], "R1037");
    // A value that overtook a plan did not come from it, so it goes on beside a change of what the plan was made from.
    let story = [
        Plain(0, None),
        Change(0, 1, PLANNED),
        Plain(1, PLANNED),
        Correct(2, 0, y2012),
        Change(0, 1, None),
    ];
    assert_eq!(left(&story), [3, 4], "R1021");
    // Nor does an edit of that value end what the plan was made from.
    let story = [
        Plain(0, None),
        Change(0, 1, PLANNED),
        Plain(1, PLANNED),
        Change(2, 1, None),
        Correct(3, 0, y2012),
    ];
    assert_eq!(left(&story), [0, 4], "R1036");
    // It goes on at a later date too.
    let story = [
        Plain(0, None),
        Change(0, 1, PLANNED),
        Plain(1, PLANNED),
        Change(2, 1, None),
        Change(0, 1, PLANNED),
    ];
    assert_eq!(World::after(&story, Written::Today).holds(LATER), [3, 4], "R1021");
    // A plan that would have ended the named value ends the new one.
    let story = [
        Plain(0, Some(1)),
        Plain(0, PLANNED),
        Correct(1, 0, y2012),
        Correct(2, 1, PLANNED),
        Change(0, 0, None),
    ];
    assert_eq!(World::after(&story, Written::Today).holds(LATER), [3], "R1021");
    // So does one that overtook it, however it came to be planned.
    let begin = [Plain(0, None), Change(0, 1, PLANNED), Plain(1, PLANNED)];
    let detour = [Change(2, 1, None), Correct(3, 1, PLANNED)];
    let end = [Change(0, 1, None)];
    let plain = World::after(&[&begin[..], &end].concat(), Written::Today);
    assert_eq!((plain.holds(None), plain.holds(LATER)), (vec![3], vec![2]), "R1021");
    let story = World::after(&[&begin[..], &detour, &end].concat(), Written::Today);
    assert_eq!((story.holds(None), story.holds(LATER)), (vec![5], vec![4]), "R1021");
    // Two values that hold beside each other both came from the first one, by a plan that was moved up.
    let story = [
        Add(0, y2012),
        Change(0, 1, y2015),
        Change(1, 1, PLANNED),
        Correct(1, 1, PLANNED),
        Change(2, 0, y2018),
    ];
    assert_eq!(left(&story), [0, 4]);
    let edited = |edit: Step| left(&[&story[..], &[edit]].concat());
    assert_eq!(edited(Change(4, 1, y2012)), [0, 5], "R1036");
    assert_eq!(edited(Correct(4, 0, y2012)), [0, 5], "R1036");
    assert_eq!(edited(Change(0, 1, None)), [4, 5], "R1021");
    // Nor does what came from the named value, and has ended since, end the new one.
    let story = [
        Plain(0, y2012),
        Change(0, 0, y2015),
        Correct(1, 0, y2018),
        Change(2, 1, PLANNED),
        Correct(2, 0, PLANNED),
        Change(3, 1, None),
        Change(5, 0, y2012),
        Change(6, 0, y2015),
        Change(0, 1, y2012),
    ];
    assert_eq!(left(&story), [7, 8], "R1021");
}

/// Longer histories are too many to try all, so these are drawn. `HISTORIES_LONG` says how many.
#[test]
fn long_histories_keep_the_rules_of_an_edit() {
    let count: u64 = std::env::var("HISTORIES_LONG").map_or(4_000, |count| count.parse().unwrap());
    let workers = std::thread::available_parallelism().map_or(4, |count| count.get()) as u64;
    std::thread::scope(|scope| {
        for worker in 0..workers {
            scope.spawn(move || {
                for seed in (worker..count).step_by(workers as usize) {
                    let mut state = (seed + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                    let mut draw = |of: usize| {
                        state ^= state << 13;
                        state ^= state >> 7;
                        state ^= state << 17;
                        (state >> 11) as usize % of
                    };
                    let (mut steps, mut held) = (vec![], Held::default());
                    for _ in 0..6 + seed % 4 {
                        let all = next(&held);
                        steps.push(all[draw(all.len())]);
                        let world = World::after(&steps, Written::Today);
                        let today = Held {
                            now: world.holds(None),
                            later: world.holds(LATER),
                        };
                        let rule = broken(&steps, &held, &today);
                        // A plain fact is no edit. From 6 steps on it can still end another value (D154).
                        if rule.is_some() && matches!(steps.last(), Some(Plain(..))) {
                            break;
                        }
                        assert!(rule.is_none(), "R1037: {rule:?}: {steps:?}: {held:?}, then {today:?}");
                        held = today;
                    }
                }
            });
        }
    });
}

/// Every history of five steps that begins so. In them, one plan of a person overtakes another one.
#[test]
fn two_plans_in_one_line_keep_the_rules_of_an_edit() {
    let tried = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for day in [None, Some(0), Some(1), Some(2)] {
            let tried = &tried;
            scope.spawn(move || {
                let mut left = Left {
                    today: Held::default(),
                    is_as_before: true,
                };
                let mut steps = vec![];
                for step in [Plain(0, day), Change(0, 1, PLANNED)] {
                    steps.push(step);
                    left = check(&steps, &left, tried);
                }
                steps.push(Plain(1, PLANNED));
                check_all(&mut steps, &left, 5, tried);
            });
        }
    });
    let tried = tried.into_inner();
    println!("{tried} histories");
    assert!(tried > 5_000, "{tried} histories");
}
