//! What was taken back by a removal that also withdraws it is passed over when a field is read (ask#R1344).

use dna::{
    ask::*,
    capture::*,
    datum::{vocabulary as v, *},
    memory::Memory,
    store::Store,
};

const DAY: i64 = 86_400_000_000;
const START: i64 = 20_000 * DAY;

/// Each step is recorded a day after the one before.
struct World {
    store: Memory,
    view: Id,
    ada: Id,
    bot: Id,
    ben: Id,
    eve: Id,
    job: Id,
    day: i64,
}

impl World {
    fn new() -> World {
        let mut store = Memory::default();
        let view = NewView {
            name: "mission".into(),
            by: Some(Who::Named("Ada".into())),
            ..Default::default()
        };
        let written = store.capture(&view.capture(&store).unwrap(), START).unwrap();
        let ada = written.recording.by;
        let mut world = World {
            view: written.ids()[0],
            store,
            ada,
            bot: ada,
            ben: ada,
            eve: ada,
            job: ada,
            day: 0,
        };
        let made = ["Bot", "Ben", "Eve", "job"].map(NewDatum::saying).to_vec();
        let made = world.by(ada, made);
        (world.bot, world.ben, world.eve, world.job) = (made[0], made[1], made[2], made[3]);
        world
    }

    fn by(&mut self, who: Id, datums: Vec<NewDatum>) -> Vec<Id> {
        self.day += 1;
        let capture = Capture {
            datums,
            by: Some(who.into()),
            view: Some(self.view),
            ..Default::default()
        };
        self.store.capture(&capture, START + self.day * DAY).unwrap().ids()
    }

    fn says(&mut self, who: Id, job: &str) -> Id {
        let fact = NewDatum::fact(self.eve, self.job).with(job);
        self.by(who, vec![fact])[0]
    }

    fn edits(&mut self, who: Id, fact: Id, job: &str, meaning: Meaning) -> Id {
        self.day += 1;
        let now = START + self.day * DAY;
        let edit = Edit {
            content: Some(job.into()),
            meaning: Some(meaning),
            ..Edit::of(fact, who)
        };
        let capture = edit.capture(&self.store, &Settings::of(self.view, now)).unwrap();
        self.store.capture(&capture, now).unwrap().ids()[0]
    }

    fn taken_back(&mut self, these: &[Id]) -> Id {
        let mut removal = NewDatum::new();
        for id in these {
            removal = removal.link(v::REMOVES, *id).link(v::WITHDRAWS, *id);
        }
        self.by(self.ada, vec![removal.link(v::STARTS_AT, Ref::Recording)])[0]
    }

    /// The jobs of Eve on a day, or now, by what was recorded by a day.
    fn jobs(&self, on: Option<i64>, by: Option<i64>) -> Vec<String> {
        let settings = Settings {
            world_time: on.map(|day| WorldTime::Time(START + day * DAY + 1)),
            recorded_by: by.map(|day| RecordedBy::Time(START + day * DAY + 1)),
            ..Settings::of(self.view, START + self.day * DAY + 1)
        };
        let reader = Reader::new(&self.store, &settings).unwrap();
        let Reading::Facts(facts) = &reader.field(self.eve, self.job).unwrap()[0].reading else {
            panic!()
        };
        let mut said: Vec<String> = facts
            .iter()
            .map(|one| match one.fact.content() {
                Some(Content::Text(text)) => text.clone(),
                other => panic!("{other:?}"),
            })
            .collect();
        said.sort_unstable();
        said
    }
}

use Meaning::{Happened, RecordedWrongly};

#[test]
fn what_follows_it_follows_what_it_followed_or_replaced() {
    for bots in [Happened, RecordedWrongly] {
        for twice in [false, true] {
            let mut w = World::new();
            let pilot = w.says(w.ada, "pilot");
            let mut of_bot = vec![w.edits(w.bot, pilot, "cook", bots)];
            if twice {
                of_bot.push(w.edits(w.bot, of_bot[0], "queen", bots));
            }
            w.edits(w.ben, of_bot[of_bot.len() - 1], "captain", Happened);
            let changed = w.day;
            w.taken_back(&of_bot);
            let case = format!("R1344: {bots:?}, twice: {twice}");
            assert_eq!(w.jobs(None, None), ["captain"], "{case}");
            assert_eq!(w.jobs(Some(changed - 1), None), ["pilot"], "{case}");
            assert_eq!(w.jobs(Some(changed), None), ["captain"], "{case}");
            let bots = if twice { "queen" } else { "cook" };
            assert_eq!(w.jobs(None, Some(changed - 1)), [bots], "R1341: as recorded by then");
        }
    }
}

#[test]
fn a_fact_that_follows_it_keeps_its_line_when_there_is_nothing_to_follow() {
    let mut w = World::new();
    let (eve, job) = (w.eve, w.job);
    // Another job beside the first begins a line of its own, and a change of it stays in that line.
    w.says(w.ben, "pilot");
    let beside = NewDatum::fact(eve, job).with("cook").link(v::ADDED_BESIDE, job);
    let cook = w.by(w.bot, vec![beside])[0];
    w.edits(w.ben, cook, "captain", Happened);
    assert_eq!(w.jobs(None, None), ["captain", "pilot"]);
    w.taken_back(&[cook]);
    assert_eq!(
        w.jobs(None, None),
        ["captain", "pilot"],
        "R1344: neither ends the other"
    );
}

#[test]
fn only_a_removal_that_counts_has_something_passed_over() {
    let chain = |w: &mut World| {
        let pilot = w.says(w.ada, "pilot");
        let cook = w.edits(w.bot, pilot, "cook", Happened);
        w.edits(w.ben, cook, "captain", Happened);
        cook
    };
    let mut w = World::new();
    let cook = chain(&mut w);
    w.by(w.ada, vec![NewDatum::new().link(v::WITHDRAWS, cook)]);
    assert_eq!(w.jobs(None, None), ["captain", "pilot"], "R1344: as in 0.1.0");

    let mut w = World::new();
    let cook = chain(&mut w);
    let removal = w.taken_back(&[cook]);
    let undo = w.taken_back(&[removal]);
    let changed = w.day - 2;
    assert_eq!(w.jobs(None, None), ["captain"]);
    assert_eq!(w.jobs(Some(changed - 1), None), ["cook"], "R1132: as before the first");
    w.taken_back(&[undo]);
    assert_eq!(w.jobs(Some(changed - 1), None), ["pilot"], "R1132: and back again");

    // One that is only removed names the datum as withdrawn still, and has nothing passed over.
    let mut w = World::new();
    let cook = chain(&mut w);
    let removal = w.taken_back(&[cook]);
    let undo = NewDatum::new()
        .link(v::REMOVES, removal)
        .link(v::STARTS_AT, Ref::Recording);
    w.by(w.ada, vec![undo]);
    assert_eq!(w.jobs(None, None), ["captain", "pilot"], "R1344");
}

/// R1341: what Bot corrected is as it was before, and so is what Ada said beside it since.
#[test]
fn what_was_said_beside_it_stands_beside_what_it_replaced() {
    let mut w = World::new();
    w.says(w.ada, "pilot");
    let other = w.says(w.ben, "nurse");
    let pilot = {
        let settings = Settings::of(w.view, START + w.day * DAY);
        let reader = Reader::new(&w.store, &settings).unwrap();
        let Reading::Facts(facts) = &reader.field(w.eve, w.job).unwrap()[0].reading else {
            panic!()
        };
        facts.iter().map(|one| one.fact.id).min().unwrap()
    };
    let cook = w.edits(w.bot, pilot, "cook", RecordedWrongly);
    w.edits(w.ada, other, "doctor", Happened);
    assert_eq!(w.jobs(None, None), ["cook", "doctor"]);
    w.taken_back(&[cook]);
    assert_eq!(w.jobs(None, None), ["doctor", "pilot"], "R1341");
}

/// An edit of what stays has to regard what comes back, in whichever order the starts are.
#[test]
fn a_change_after_it_leaves_one_value() {
    for bots in [Happened, RecordedWrongly] {
        for by in 0..3 {
            for days in [None, Some(1), Some(2), Some(3), Some(4), Some(5), Some(6)] {
                let mut w = World::new();
                let by = [w.ada, w.ben, w.bot][by];
                let pilot = w.says(w.ada, "pilot");
                let cook = w.edits(w.bot, pilot, "cook", bots);
                let captain = w.edits(w.ben, cook, "captain", Happened);
                w.taken_back(&[cook]);
                w.day += 1;
                let now = START + w.day * DAY;
                let edit = Edit {
                    content: Some("admiral".into()),
                    meaning: Some(Happened),
                    start: days.map(|days| Start::Date(moment::format(now - days * DAY))),
                    ..Edit::of(captain, by)
                };
                let capture = edit.capture(&w.store, &Settings::of(w.view, now)).unwrap();
                w.store.capture(&capture, now).unwrap();
                assert_eq!(w.jobs(None, None), ["admiral"], "R1037: {bots:?}, {days:?}");
            }
        }
    }
}
