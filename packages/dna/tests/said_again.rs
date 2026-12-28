//! What must be true of a text that is said again (capture#R1074, derive#R1086), over random histories of the text and of
//! the fact that it was worked out from.
//!
//! Right after it is said again it is fresh, whatever happened to its source, and the next change of what it rests on
//! makes it stale. And at no moment is a text fresh, in any view, when a source of it does not hold there.

use dna::{
    ask::*,
    capture::*,
    datum::{vocabulary as v, *},
    derive::*,
    forget,
    memory::Memory,
    sqlite::Sqlite,
    store::Store,
};
use proptest::prelude::*;
use std::collections::BTreeSet;

const NOW: i64 = 1_800_000_000_000_000;
const YEAR: i64 = 365 * 86_400_000_000;
/// It is still to come, until time passes.
const LATER: &str = "2031-01-01";
/// How many views count the first of the four people.
const VIEWS: usize = 8;

/// The first number is who does it, and the second says which of the facts that hold or are planned is meant.
#[derive(Clone, Copy, Debug)]
enum Step {
    Plain(usize, bool),
    Beside(usize),
    Change(usize, usize),
    Correct(usize, usize),
    Remove(usize, usize),
    Plan(usize, usize),
    Erase(usize),
    /// The second thing, which has a fact of the same field, is one with the first.
    Merge(usize),
    Pass,
    SayAgain(usize),
    CorrectTheText(usize),
    /// The first person says it again in the view that leaves the others out.
    SayAgainAlone,
    /// The same, and the capture gives one of the facts a new value too, whatever became of it. The first person does it,
    /// and the last says in which view.
    SayAgainWith(usize, usize),
    /// A program records a text on any of the facts, whatever became of it.
    Capture(usize),
}

struct World {
    store: Memory,
    view: Id,
    /// It counts only the first person.
    alone: Id,
    /// Each view that counts the first person: with nobody else, some of the others, or all of them.
    views: Vec<Id>,
    people: [Id; 4],
    things: [Id; 2],
    field: Id,
    /// What the text is about, and its field.
    about: [Id; 2],
    now: i64,
    facts: Vec<Id>,
    text: Id,
    said: i64,
}

impl World {
    fn new(of_the_thing: bool) -> Self {
        let mut store = Memory::default();
        let names = ["ada", "bob", "cleo", "cleo again", "job", "dan", "plan", "carol", "eve"];
        let capture = Capture {
            datums: names.iter().map(|name| NewDatum::saying(*name)).collect(),
            by: Some(Ref::New(0)),
            ..Default::default()
        };
        let ids = store.capture(&capture, NOW).unwrap().ids();
        let people = [ids[0], ids[1], ids[7], ids[8]];
        let mut views = vec![];
        for others in 0..VIEWS {
            let is_counted = |at: usize| at == 0 || others >> (at - 1) & 1 == 1;
            let include = (0..people.len()).filter(|at| is_counted(*at));
            let view = NewView {
                name: format!("view {others}"),
                by: Some(Who::Held(ids[0])),
                include: include.map(|at| Who::Held(people[at])).collect(),
                ..Default::default()
            };
            let view = view.capture(&store).unwrap();
            views.push(store.capture(&view, NOW + 1 + others as i64).unwrap().ids()[0]);
        }
        let mut world = World {
            view: views[VIEWS - 1],
            alone: views[0],
            views,
            store,
            people,
            things: [ids[2], ids[3]],
            field: ids[4],
            about: [ids[5], ids[6]],
            now: NOW + 1_000_000,
            facts: vec![],
            text: ids[0],
            said: 0,
        };
        for thing in world.things {
            let fact = world.put(0, NewDatum::fact(thing, world.field).with("nurse"));
            world.facts.push(fact);
        }
        let source = if of_the_thing { ids[2] } else { world.facts[0] };
        world.text = world.put(
            0,
            NewDatum::fact(ids[5], ids[6])
                .with("ask the nurse")
                .link(v::DERIVED_FROM, source),
        );
        world
    }

    fn put(&mut self, by: usize, datum: NewDatum) -> Id {
        self.keep(Capture {
            datums: vec![datum],
            by: Some(self.people[by].into()),
            ..Default::default()
        })
    }

    fn keep(&mut self, capture: Capture) -> Id {
        self.now += 1_000_000;
        let id = self.store.capture(&capture, self.now).unwrap().ids()[0];
        self.now += 1_000_000;
        id
    }

    fn settings(&self) -> Settings {
        Settings::of(self.view, self.now)
    }

    fn reader(&self) -> Reader<'_, Memory> {
        Reader::new(&self.store, &self.settings()).unwrap()
    }

    /// The facts that hold now, and with them the planned ones.
    fn open(&self) -> (Vec<Id>, Vec<Id>) {
        let reader = self.reader();
        let (mut holds, mut planned) = (BTreeSet::new(), BTreeSet::new());
        for thing in self.things {
            for state in reader.field(thing, self.field).unwrap() {
                for other in reader.others(thing, &state).unwrap().facts {
                    let is_left = other.corrected_by.is_empty() && other.removed_by.is_empty();
                    if other.starts_later && is_left && other.ended_by.is_empty() {
                        planned.insert(other.fact.id);
                    }
                }
                if let Reading::Facts(facts) = state.reading {
                    holds.extend(facts.into_iter().map(|one| one.fact.id));
                }
            }
        }
        (holds.into_iter().collect(), planned.into_iter().collect())
    }

    fn edit(&mut self, by: usize, fact: Id, meaning: Meaning, start: Option<Start>) -> Id {
        self.edit_in(self.view, by, fact, meaning, start)
    }

    fn edit_in(&mut self, view: Id, by: usize, fact: Id, meaning: Meaning, start: Option<Start>) -> Id {
        self.said += 1;
        let mut edit = Edit::of(fact, self.people[by]).to(self.said).meaning(meaning);
        edit.start = start;
        let capture = edit.capture(&self.store, &Settings::of(view, self.now)).unwrap();
        self.keep(capture)
    }

    fn take(&mut self, step: Step) {
        let (holds, planned) = self.open();
        let all = [holds, planned].concat();
        let one = |which: usize| (!all.is_empty()).then(|| all[which % all.len()]);
        self.said += 1;
        let fact = |world: &World, thing: usize| NewDatum::fact(world.things[thing], world.field).with(world.said);
        match step {
            Step::Plain(by, second) => {
                let id = self.put(by, fact(self, usize::from(second)));
                self.facts.push(id);
            }
            Step::Beside(by) => {
                let id = self.put(by, fact(self, 0).link(v::ADDED_BESIDE, self.field));
                self.facts.push(id);
            }
            Step::Change(by, which) | Step::Correct(by, which) | Step::Plan(by, which) => {
                let Some(named) = one(which) else { return };
                let (meaning, start) = match step {
                    Step::Correct(..) => (Meaning::RecordedWrongly, None),
                    Step::Plan(..) => (Meaning::Happened, Some(Start::Date(LATER.into()))),
                    _ => (Meaning::Happened, None),
                };
                let id = self.edit(by, named, meaning, start);
                self.facts.push(id);
            }
            Step::Remove(by, which) => {
                let Some(named) = one(which) else { return };
                let removal = NewDatum::new().link(v::REMOVES, named);
                self.put(by, removal.link(v::STARTS_AT, Ref::Recording));
            }
            Step::Erase(which) => {
                let Some(named) = one(which) else { return };
                let request = forget::Request {
                    datums: vec![named],
                    fields: vec![],
                    by: self.store.recording(named).unwrap().unwrap().by,
                    why: None,
                    what: Default::default(),
                    view: None,
                    recorded_in: None,
                };
                self.now += 1_000_000;
                self.store.erase(&request, self.now).unwrap();
                self.now += 1_000_000;
            }
            Step::Merge(by) => {
                let merge = NewDatum::new().link(v::DUPLICATE, self.things[1]);
                self.put(by, merge.link(v::OF, self.things[0]));
            }
            Step::Pass => self.now += 5 * YEAR,
            Step::SayAgain(by) => self.text = self.edit(by, self.text, Meaning::Happened, None),
            Step::CorrectTheText(by) => self.text = self.edit(by, self.text, Meaning::RecordedWrongly, None),
            Step::SayAgainAlone => self.text = self.edit_in(self.alone, 0, self.text, Meaning::Happened, None),
            Step::SayAgainWith(which, view) => {
                let view = self.views[view];
                let fact = self.facts[which % self.facts.len()];
                let [text, fact] = [self.text, fact].map(|one| {
                    let edit = Edit::of(one, self.people[0]).to(self.said);
                    edit.meaning(Meaning::Happened)
                });
                // One that was removed cannot be changed.
                if let Ok(edited) = Edited::of(&self.store, &Settings::of(view, self.now), &[text, fact]) {
                    self.now += 1_000_000;
                    let ids = self.store.capture(&edited.capture, self.now).unwrap().ids();
                    self.now += 1_000_000;
                    self.text = ids[0];
                    self.facts.push(ids[edited.at[1]]);
                }
            }
            Step::Capture(which) => {
                let source = self.facts[which % self.facts.len()];
                let text = NewDatum::fact(self.about[0], self.about[1]).with(self.said);
                self.text = self.put(0, text.link(v::DERIVED_FROM, source));
            }
        }
    }

    fn sources(&self) -> Vec<Id> {
        sources_of(&self.reader(), self.text).unwrap()
    }

    fn report(&self) -> Report {
        self.report_in(self.view)
    }

    fn report_in(&self, view: Id) -> Report {
        let reader = Reader::new(&self.store, &Settings::of(view, self.now)).unwrap();
        Judge::new(&reader).unwrap().report(self.text).unwrap()
    }

    /// The sources of the text that do not hold in a view, each with why nothing does in its place.
    fn ended_in(&self, view: Id) -> Vec<(Id, Option<Gone>)> {
        let reader = Reader::new(&self.store, &Settings::of(view, self.now)).unwrap();
        let sources = self
            .sources()
            .into_iter()
            .map(|one| (one, in_its_place(&reader, one).unwrap()));
        let ended = sources.filter(|(one, place)| !place.now.contains(one));
        ended.map(|(one, place)| (one, place.gone)).collect()
    }

    /// Everything that a fact came from, by what it replaced and followed.
    fn before(&self, fact: Id) -> BTreeSet<Id> {
        let (mut open, mut found) = (vec![fact], BTreeSet::new());
        while let Some(at) = open.pop() {
            let datum = self.store.find(at).unwrap().unwrap();
            for role in [v::REPLACES, v::FOLLOWS] {
                open.extend(datum.all(role).filter(|one| found.insert(*one)).collect::<Vec<_>>());
            }
        }
        found
    }
}

fn step() -> impl Strategy<Value = Step> {
    let (who, which) = (0..4usize, 0..4usize);
    let both = || (0..4usize, 0..4usize);
    prop_oneof![
        2 => (who.clone(), any::<bool>()).prop_map(|(by, second)| Step::Plain(by, second)),
        1 => who.clone().prop_map(Step::Beside),
        4 => both().prop_map(|(by, which)| Step::Change(by, which)),
        2 => both().prop_map(|(by, which)| Step::Correct(by, which)),
        2 => both().prop_map(|(by, which)| Step::Remove(by, which)),
        2 => both().prop_map(|(by, which)| Step::Plan(by, which)),
        1 => which.prop_map(Step::Erase),
        1 => who.clone().prop_map(Step::Merge),
        1 => Just(Step::Pass),
        4 => who.clone().prop_map(Step::SayAgain),
        1 => who.prop_map(Step::CorrectTheText),
        2 => Just(Step::SayAgainAlone),
        3 => (0..8usize, 0..VIEWS).prop_map(|(which, view)| Step::SayAgainWith(which, view)),
        2 => (0..8usize).prop_map(Step::Capture),
    ]
}

fn after(of_the_thing: bool, steps: &[Step]) -> World {
    let mut world = World::new(of_the_thing);
    for step in steps {
        world.take(*step);
    }
    world
}

fn check(of_the_thing: bool, steps: &[Step]) -> Result<(), TestCaseError> {
    let mut world = World::new(of_the_thing);
    // It is said again at the end of each history too.
    let steps: Vec<Step> = steps.iter().copied().chain([Step::SayAgain(0)]).collect();
    for (nth, step) in steps.iter().copied().enumerate() {
        let had = world.sources();
        let could_tell = had.is_empty() || {
            let report = world.report();
            !report
                .because
                .iter()
                .any(|one| one.cause == Cause::CannotTell(Why::EndedBefore))
        };
        let uncounted = world.ended_in(world.alone);
        let (text, now) = (world.text, world.now);
        world.take(step);
        let sources = world.sources();
        if let (Step::SayAgainWith(..), true) = (step, world.text != text) {
            // Nothing that the capture itself ended is named, so no source ended between the two.
            let new = *world.facts.last().unwrap();
            let settings = Settings::of(world.view, now);
            let held_before = |id: Id| {
                let reader = Reader::new(
                    &world.store,
                    &Settings {
                        recorded_by: Some(RecordedBy::Time(now)),
                        ..settings.clone()
                    },
                );
                in_its_place(&reader.unwrap(), id).unwrap().now.contains(&id)
            };
            // A view that does not count a merge cannot know that the two things are one.
            let is_merged = steps[..nth].iter().any(|step| matches!(step, Step::Merge(1..)));
            for (source, _) in world.ended_in(world.view) {
                if is_merged && !matches!(step, Step::SayAgainWith(_, view) if view == VIEWS - 1) {
                    continue;
                }
                prop_assert!(source != new && !held_before(source), "R1074: {}", source);
                // Nor one in whose place the new value of the capture holds, but what holds in the view that it was said in
                // is what the text rests on, whatever others made of it.
                let place = in_its_place(&world.reader(), source).unwrap();
                let Step::SayAgainWith(_, view) = step else { continue };
                if !world.ended_in(world.views[view]).iter().any(|(one, _)| *one == source) {
                    continue;
                }
                prop_assert!(!place.now.contains(&new), "R1074: {} gave way to {}", source, new);
            }
            // The same in the view that it was said in, also when that cannot tell who changed the source before.
            if let Step::SayAgainWith(_, view) = step {
                let settings = Settings::of(world.views[view], world.now);
                let reader = Reader::new(&world.store, &settings).unwrap();
                for (source, _) in world.ended_in(world.views[view]) {
                    let place = in_its_place(&reader, source).unwrap();
                    prop_assert!(!place.now.contains(&new), "R1074: {} gave way to {} there", source, new);
                }
            }
        }
        for &view in &world.views {
            let ended = world.ended_in(view);
            if !sources.is_empty() && !ended.is_empty() {
                let report = world.report_in(view);
                prop_assert_ne!(report.state, State::Fresh, "R820, R1089: {:?}", ended);
            }
        }
        if let Step::SayAgainAlone = step {
            // A source is not lost because the view does not count who recorded it.
            for (source, gone) in uncounted {
                prop_assert!(
                    gone != Some(Gone::NotCounted) || sources.contains(&source),
                    "R1074: {}",
                    source
                );
            }
            if !sources.is_empty() {
                let report = world.report_in(world.alone);
                let is_uncounted = |one: &Reason| one.cause == Cause::CannotTell(Why::NotCounted);
                prop_assert!(report.because.iter().all(is_uncounted), "R1074: {:?}", report);
            }
        }
        if let Step::CorrectTheText(_) = step {
            if could_tell {
                prop_assert_eq!(&sources, &had, "R1074");
            }
            let ended = Cause::CannotTell(Why::EndedBefore);
            if could_tell && !world.sources().is_empty() {
                prop_assert!(!world.report().because.iter().any(|one| one.cause == ended), "R1074");
            }
        }
        if !matches!(step, Step::SayAgain(_)) {
            continue;
        }
        let (holds, planned) = world.open();
        // What holds and came from a source is what the text rests on now.
        for fact in &holds {
            let is_erased = world.store.find(*fact).unwrap().unwrap().is_erased();
            let before = world.before(*fact);
            if !is_erased && had.iter().any(|one| before.contains(one) || one == fact) {
                prop_assert!(sources.contains(fact), "R1086: {} of {:?} in {:?}", fact, had, sources);
            }
        }
        let open = [&holds[..], &planned].concat();
        if sources.is_empty() {
            prop_assert!(!is_kept(&world.reader(), world.text).unwrap(), "R1074");
            continue;
        }
        let report = world.report();
        prop_assert_eq!(report.state, State::Fresh, "R1074: {:?}", report);
        // A plan that comes true is no change.
        if sources.iter().all(|source| planned.contains(source)) {
            let mut then = after(of_the_thing, &steps[..=nth]);
            then.take(Step::Pass);
            prop_assert_eq!(then.report().state, State::Fresh, "R1089");
            // Then it is as any that holds.
            if then.open().0.contains(&sources[0]) {
                then.edit(0, sources[0], Meaning::Happened, None);
                prop_assert_eq!(then.report().state, State::Stale, "R1089");
            }
        }
        // The next change of what it rests on makes it stale.
        for source in sources {
            for how in 0..3 {
                let mut then = after(of_the_thing, &steps[..=nth]);
                if source == then.things[0] {
                    then.take(Step::Beside(how % 2));
                } else {
                    prop_assert!(open.contains(&source), "R1086: {}", source);
                    match how {
                        0 => drop(then.edit(0, source, Meaning::Happened, None)),
                        1 => drop(then.edit(1, source, Meaning::RecordedWrongly, None)),
                        _ => {
                            let removal = NewDatum::new().link(v::REMOVES, source);
                            then.put(0, removal.link(v::STARTS_AT, Ref::Recording));
                        }
                    }
                }
                prop_assert_eq!(then.report().state, State::Stale, "R837, R1089: {} {}", source, how);
            }
        }
    }
    Ok(())
}

/// How long it takes to follow a source that was changed so many times, in a store that finds what connects a datum.
fn following(times: i64) -> std::time::Duration {
    let folder = tempfile::tempdir().unwrap();
    let mut store = Sqlite::open(&folder.path().join("dna.db")).unwrap();
    let ids = ["ada", "cleo", "job"].map(NewDatum::saying);
    let mut capture = Capture {
        datums: ids.into_iter().collect(),
        by: Some(Ref::New(0)),
        ..Default::default()
    };
    let ids = store.capture(&capture, NOW).unwrap().ids();
    let view = NewView {
        name: "all".into(),
        by: Some(Who::Held(ids[0])),
        include: vec![Who::Held(ids[0])],
        ..Default::default()
    };
    let view = view.capture(&store).unwrap();
    let view = store.capture(&view, NOW).unwrap().ids()[0];
    capture.by = Some(ids[0].into());
    let mut all: Vec<Id> = vec![];
    for at in 0..times {
        let fact = NewDatum::fact(ids[1], ids[2]).with(at);
        let fact = fact.link(v::STARTS_AT, Ref::Recording);
        capture.datums = vec![match all.last() {
            Some(last) => fact.link(v::FOLLOWS, *last),
            None => fact,
        }];
        all.push(store.capture(&capture, NOW + at * 1_000_000).unwrap().ids()[0]);
    }
    let (first, last) = (all[0], all[all.len() - 1]);
    let settings = Settings::of(view, NOW + times * 1_000_000);
    let took = |_| {
        let started = std::time::Instant::now();
        assert_eq!(
            in_its_place(&Reader::new(&store, &settings).unwrap(), first)
                .unwrap()
                .now,
            [last],
            "R1086"
        );
        started.elapsed()
    };
    (0..5).map(took).min().unwrap()
}

#[test]
fn a_source_that_was_changed_many_times_is_followed_quickly() {
    let (few, many) = (following(300), following(3_000));
    eprintln!("SHOW {few:?} {many:?}");
    // The field is looked at once, and not once for each change, which would take a hundred times as long.
    assert!(many < few * 40, "R1086: {few:?}, and then {many:?}");
}

#[test]
fn a_source_that_the_view_leaves_out_gives_way_also_when_a_plan_follows_it() {
    use Step::*;
    // The second person changed the source and planned the next value. The view counts neither.
    let steps = [Change(1, 0), Plan(1, 1), SayAgain(0), SayAgainWith(2, 0)];
    for of_the_thing in [false, true] {
        check(of_the_thing, &steps).unwrap();
    }
}

#[test]
fn a_source_that_a_third_person_changed_gives_way_to_an_edit_beside_it() {
    use Step::*;
    // The other thing has the first of the facts that hold. The second person changes what the text rests on, and the
    // third changes that. The view counts neither.
    let changed = [Change(1, 0), SayAgain(0), Change(2, 1), SayAgainWith(3, 0)];
    // The same with a plan after it, so what the edit names is not the last.
    let planned = [Change(1, 0), SayAgain(0), Change(2, 1), Plan(1, 1), SayAgainWith(3, 0)];
    for steps in [&changed[..], &planned] {
        check(false, steps).unwrap();
        let world = after(false, steps);
        assert_eq!(world.sources(), [*world.facts.last().unwrap()], "R1074: {steps:?}");
        for &view in &world.views {
            assert_eq!(world.report_in(view).state, State::Fresh, "R1074: {steps:?}");
        }
    }
}

/// The second and the third person make facts, and the first, whose view counts neither, says a text again.
fn a_text_on(world: &mut World, source: Id) -> Id {
    let text = NewDatum::fact(world.about[0], world.about[1]).with("a text");
    world.text = world.put(0, text.link(v::DERIVED_FROM, source));
    world.text
}

/// The edits by the first person, in the view that counts nobody else.
fn at_once(world: &World, facts: &[Id], from: Option<Id>) -> Result<Edited, CaptureRefusal> {
    let edits: Vec<Edit> = facts
        .iter()
        .map(|fact| {
            let mut edit = Edit::of(*fact, world.people[0]).to("new").meaning(Meaning::Happened);
            edit.derived_from = from.map(|from| vec![from]);
            edit
        })
        .collect();
    Edited::of(&world.store, &Settings::of(world.alone, world.now), &edits)
}

#[test]
fn a_source_gives_way_to_an_edit_of_any_datum_on_the_way_from_it() {
    use Meaning::*;
    // Who made each next value from which one and how, which one is removed, what the text rests on, and what is changed.
    type Way = (&'static [(usize, usize, Meaning)], Option<usize>, usize, usize);
    let ways: [Way; 5] = [
        (&[(1, 0, Happened)], None, 0, 0),
        (&[(2, 0, Happened)], None, 0, 0),
        (&[(2, 0, Happened), (1, 1, Happened)], None, 0, 1),
        // What follows a fact also ends what had replaced it.
        (&[(1, 0, RecordedWrongly), (1, 1, Happened)], None, 1, 0),
        (
            &[(1, 0, RecordedWrongly), (2, 1, Happened), (2, 0, RecordedWrongly)],
            Some(1),
            1,
            2,
        ),
    ];
    for (nth, (made, removed, source, changed)) in ways.into_iter().enumerate() {
        let mut world = World::new(false);
        let first = NewDatum::fact(world.things[0], world.field).with("first");
        let mut facts = vec![world.put(1, first)];
        for (by, from, meaning) in made {
            let next = world.edit(*by, facts[*from], *meaning, None);
            facts.push(next);
        }
        if let Some(removed) = removed {
            world.put(1, NewDatum::new().link(v::REMOVES, facts[removed]));
        }
        let text = a_text_on(&mut world, facts[source]);
        let edited = at_once(&world, &[text, facts[changed]], None).unwrap();
        world.now += 1_000_000;
        let ids = world.store.capture(&edited.capture, world.now).unwrap().ids();
        world.text = ids[0];
        assert_eq!(world.sources(), [ids[edited.at[1]]], "R1074: {nth}");
        assert_eq!(world.report_in(world.alone).state, State::Fresh, "R1074: {nth}");
    }
}

#[test]
fn no_two_facts_of_one_step_rest_on_each_other() {
    let mut world = World::new(false);
    let first = NewDatum::fact(world.things[0], world.field).with("first");
    let mut facts = vec![world.put(1, first)];
    for by in [2, 3] {
        let next = world.edit(by, facts[facts.len() - 1], Meaning::Happened, None);
        facts.push(next);
        if by == 2 {
            let refused = at_once(&world, &[facts[0], facts[1]], Some(facts[0])).unwrap_err();
            assert!(
                matches!(refused, CaptureRefusal::SourceEnded { .. }),
                "R1087: {refused:?}"
            );
        }
    }
    let edited = at_once(&world, &[facts[1], facts[2]], Some(facts[0])).unwrap();
    for at in edited.at {
        let mut sources = edited.capture.datums[at].links.iter();
        let is_held = |link: &Link<Ref>| link.role != Ref::Held(v::DERIVED_FROM) || matches!(link.to, Ref::Held(_));
        assert!(sources.all(is_held), "R1074: {at}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: std::env::var("CASES").ok().and_then(|cases| cases.parse().ok()).unwrap_or(400),
        failure_persistence: None,
        ..Default::default()
    })]

    #[test]
    fn a_text_that_is_said_again_rests_on_what_holds_now(
        of_the_thing in prop::bool::weighted(0.2),
        steps in prop::collection::vec(step(), 4..=6),
    ) {
        check(of_the_thing, &steps)?;
    }
}
