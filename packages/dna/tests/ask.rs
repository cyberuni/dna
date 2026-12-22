//! The criteria of `.agents/spec/store/ask` and `capture`, by number.

use dna::{
    ask::{moment, *},
    capture::*,
    datum::{vocabulary as v, *},
    memory::Memory,
};

const NOW: i64 = 1_800_000_000_000_000;

struct World {
    store: Memory,
    instance: Id,
    me: Id,
    now: i64,
}

impl World {
    fn new() -> Self {
        let mut store = Memory::default();
        let set_up = NewInstance {
            name: "writing".into(),
            by: Some(Who::Named("me".into())),
            voices: vec![Who::Named("me".into())],
            ..Default::default()
        };
        let set_up = set_up.capture(&store).unwrap();
        let written = store.capture(&set_up, NOW).unwrap();
        World {
            instance: written.ids()[0],
            me: written.recording.by,
            store,
            now: NOW + 1_000_000,
        }
    }

    fn by(&mut self, who: Id, datums: Vec<NewDatum>) -> Vec<Id> {
        let capture = Capture {
            datums,
            by: Some(who.into()),
            ..Default::default()
        };
        self.store.capture(&capture, self.now).unwrap().ids()
    }

    fn put(&mut self, datum: NewDatum) -> Id {
        self.by(self.me, vec![datum])[0]
    }

    fn named(&mut self, name: &str) -> Id {
        self.put(NewDatum::saying(name))
    }

    fn part(&mut self, part: NewDatum) -> Id {
        self.put(part.link(v::INSTANCE, self.instance))
    }

    fn settings(&self) -> Settings {
        Settings::of(self.instance, self.now)
    }

    fn ask(&self) -> Reader<'_, Memory> {
        Reader::new(&self.store, &self.settings()).unwrap()
    }

    fn with(&self, change: impl FnOnce(&mut Settings)) -> Result<Reader<'_, Memory>, Refusal> {
        let mut settings = self.settings();
        change(&mut settings);
        Reader::new(&self.store, &settings)
    }

    fn edit(&mut self, edit: Edit) -> Result<Id, CaptureRefusal> {
        let capture = edit.capture(&self.store, &self.settings())?;
        Ok(self.store.capture(&capture, self.now)?.ids()[0])
    }

    /// A story whose timeline is chapters 1 to `count`.
    fn story(&mut self, name: &str, count: i64) -> (Id, Vec<Id>) {
        let (story, line) = (self.named(name), self.named("chapters"));
        self.put(
            NewDatum::new()
                .link(v::SUBJECT, story)
                .link(v::TIMELINE, line),
        );
        let chapters = (1..=count)
            .map(|at| {
                let chapter = self.named(&format!("chapter-{at}"));
                self.put(
                    NewDatum::saying(at)
                        .link(v::MEMBER, chapter)
                        .link(v::SET, line),
                );
                chapter
            })
            .collect();
        (story, chapters)
    }
}

fn facts(state: &FieldState) -> Vec<Id> {
    match &state.reading {
        Reading::Facts(facts) => facts.iter().map(|standing| standing.fact.id).collect(),
        other => panic!("{other:?}"),
    }
}

fn one(reader: &Reader<'_, Memory>, thing: Id, field: Id) -> Vec<Id> {
    facts(&reader.field(thing, field).unwrap()[0])
}

/// U2: "who is Ann at chapter 10?" is still the best test.
#[test]
fn ann_at_a_chapter() {
    let mut w = World::new();
    let (story, chapters) = w.story("the long road", 12);
    let (ann, arms, battle) = (w.named("ann"), w.named("arms"), w.named("battle"));
    let in_story = |datum: NewDatum| datum.link(v::CLAIMED_IN, story);
    let two = w.put(in_story(NewDatum::fact(ann, arms).with(2)));
    let lost = NewDatum::fact(ann, arms)
        .with(1)
        .link(v::STARTS_AT, chapters[4])
        .link(v::BECAUSE, battle)
        .link(v::FOLLOWS, two);
    let lost = w.put(in_story(lost));

    let at = |w: &World, chapter: Option<usize>| {
        let reader = w.with(|s| {
            (s.scopes, s.world_time) = (
                vec![Some(story)],
                chapter.map(|c| WorldTime::Point(chapters[c - 1])),
            )
        });
        one(&reader.unwrap(), ann, arms)
    };
    assert_eq!(
        (
            at(&w, Some(4)),
            at(&w, Some(5)),
            at(&w, Some(10)),
            at(&w, None)
        ),
        (vec![two], vec![lost], vec![lost], vec![lost])
    );
    assert_eq!(
        one(&w.ask(), ann, arms),
        [],
        "R226: a story's facts are never read as real"
    );

    // R224, R225: the battle turns out to be a mistake.
    let doubt = |w: &World| {
        let reader = w.with(|s| s.scopes = vec![Some(story)]).unwrap();
        match &reader.field(ann, arms).unwrap()[0].reading {
            Reading::Facts(facts) => facts[0].in_doubt,
            _ => unreachable!(),
        }
    };
    assert!(!doubt(&w));
    w.put(NewDatum::new().link(v::WITHDRAWS, battle));
    assert!(doubt(&w));
    w.put(NewDatum::new().link(v::CONFIRMS, lost));
    assert!(!doubt(&w));

    // R127, R236: a story has its own time.
    assert_eq!(
        w.edit(Edit::of(lost, w.me).to(0).meaning(Meaning::Happened)),
        Err(CaptureRefusal::When)
    );
    let real = w.named("2026-01-01");
    let wrong =
        w.with(|s| (s.scopes, s.world_time) = (vec![Some(story)], Some(WorldTime::Point(real))));
    assert_eq!(wrong.err(), Some(Refusal::NotOnTimeline(Some(real))));
}

#[test]
fn edits_and_corrections() {
    let mut w = World::new();
    let (note, text) = (w.named("note"), w.named("text"));
    let first = w.put(NewDatum::fact(note, text).with("teh"));
    assert_eq!(
        w.edit(Edit::of(first, w.me).to("the")),
        Err(CaptureRefusal::WhichMeaning),
        "R128"
    );
    let wrongly = |fact, by| Edit::of(fact, by).meaning(Meaning::RecordedWrongly);
    let second = w.edit(wrongly(first, w.me).to("the")).unwrap();
    assert_eq!(one(&w.ask(), note, text), [second], "R202");
    let third = w.edit(wrongly(second, w.me).to("then")).unwrap();
    assert_eq!(
        one(&w.ask(), note, text),
        [third],
        "R203: a second edit does not bring the first text back"
    );
    let gone = w.put(NewDatum::new().link(v::WITHDRAWS, second));
    assert_eq!(one(&w.ask(), note, text), [third], "R204");
    let undone = w.put(NewDatum::new().link(v::WITHDRAWS, third));
    assert_eq!(
        one(&w.ask(), note, text),
        [first],
        "R206: nothing uncorrected corrects the first"
    );
    w.put(NewDatum::new().link(v::WITHDRAWS, undone));
    assert_eq!(one(&w.ask(), note, text), [third], "R207");
    let _ = gone;

    // R129, R237: two edits of one fact are a disagreement, also by one author.
    let one_way = w.edit(wrongly(third, w.me).to("a")).unwrap();
    let other_way = w.edit(wrongly(third, w.me).to("b")).unwrap();
    assert_eq!(one(&w.ask(), note, text), [one_way, other_way]);

    assert_eq!(
        w.edit(wrongly(note, w.me).to("x")),
        Err(CaptureRefusal::NotAFact(note)),
        "R130"
    );
}

#[test]
fn a_later_fact_ends_an_earlier_one_from_the_same_source() {
    let mut w = World::new();
    let (ann, age) = (w.named("ann"), w.named("age"));
    let (y1, y2) = (w.named("2020-01-01"), w.named("2021-01-01"));
    // Captured in the wrong order on purpose: the later start wins, not the later recording.
    let new = w.put(NewDatum::fact(ann, age).with(31).link(v::STARTS_AT, y2));
    let old = w.put(NewDatum::fact(ann, age).with(30).link(v::STARTS_AT, y1));
    assert_eq!(one(&w.ask(), ann, age), [new], "R213");
    let then = w
        .with(|s| s.world_time = Some(WorldTime::Time(moment::parse("2020-06-01").unwrap())))
        .unwrap();
    assert_eq!(one(&then, ann, age), [old], "R232");
    let before = w.with(|s| s.world_time = Some(WorldTime::Time(0))).unwrap();
    assert_eq!(one(&before, ann, age), [], "R215");

    // Someone else's fix of the later fact does not revive the earlier one (K19).
    let bob = w.named("bob");
    w.part(NewDatum::new().link(v::VOICE, bob));
    let fixed = w
        .edit(Edit::of(new, bob).to(32).meaning(Meaning::RecordedWrongly))
        .unwrap();
    assert_eq!(one(&w.ask(), ann, age), [fixed]);
    // R238: a claim of Bob's own is a disagreement.
    let claim = w.by(bob, vec![NewDatum::fact(ann, age).with(40)])[0];
    assert_eq!(one(&w.ask(), ann, age), [fixed, claim]);

    // R126: with no start given, it starts when it was recorded.
    let birthday = w
        .edit(Edit::of(fixed, w.me).to(33).meaning(Meaning::Happened))
        .unwrap();
    assert_eq!(one(&w.ask(), ann, age), [claim, birthday]);
    let bad = w.put(NewDatum::fact(ann, age).with(1).link(v::STARTS_AT, ann));
    assert_eq!(w.ask().field(ann, age).unwrap()[0].unplaced, [bad], "R223");
}

#[test]
fn only_voices_count_and_nobody_admits_themselves() {
    let mut w = World::new();
    let (ann, age, eve) = (w.named("ann"), w.named("age"), w.named("eve"));
    let fact = w.put(NewDatum::fact(ann, age).with(31));
    let lie = w.by(
        eve,
        vec![
            NewDatum::fact(ann, age).with(99),
            NewDatum::new().link(v::WITHDRAWS, fact),
        ],
    )[0];
    let instance = w.instance;
    let admit = NewDatum::new()
        .link(v::INSTANCE, instance)
        .link(v::VOICE, eve);
    w.by(eve, vec![admit.clone()]);
    assert_eq!(one(&w.ask(), ann, age), [fact], "R208, R242");
    let every = w.with(|s| s.voices = Voices::Every).unwrap();
    assert_eq!(one(&every, ann, age), [lie], "R240");
    let only = w.with(|s| s.voices = Voices::Only(vec![eve])).unwrap();
    assert_eq!(one(&only, ann, age), [lie], "R239");
    let voice = w.put(admit);
    assert_eq!(
        one(&w.ask(), ann, age),
        [lie],
        "R241: her earlier datums count too"
    );
    let before = w
        .with(|s| s.recorded_by = Some(RecordedBy::Datum(lie)))
        .unwrap();
    assert_eq!(one(&before, ann, age), [fact], "R231");
    w.put(NewDatum::new().link(v::WITHDRAWS, voice));
    assert_eq!(one(&w.ask(), ann, age), [fact], "R241");
}

#[test]
fn fields_are_read_by_their_rule() {
    let mut w = World::new();
    let (acme, trades, log, odd) = (
        w.named("acme"),
        w.named("trades"),
        w.named("log"),
        w.named("odd"),
    );
    w.part(
        NewDatum::new()
            .link(v::READS, trades)
            .link(v::BY_RULE, v::SUM),
    );
    w.part(
        NewDatum::new()
            .link(v::READS, log)
            .link(v::BY_RULE, v::EVERY),
    );
    w.part(NewDatum::new().link(v::READS, odd).link(v::BY_RULE, acme));
    let read = |w: &World, field| w.ask().field(acme, field).unwrap()[0].clone();
    assert_eq!(read(&w, trades).reading, Reading::Facts(vec![]), "R221");
    w.put(NewDatum::fact(acme, trades).with(100));
    w.put(NewDatum::fact(acme, trades).with(-30));
    assert_eq!(
        read(&w, trades).reading,
        Reading::Total(Content::Whole(70)),
        "R218"
    );
    let word = w.put(NewDatum::fact(acme, trades).with("many"));
    assert_eq!(
        read(&w, trades).reading,
        Reading::NoTotal(vec![word]),
        "R219"
    );
    let entries: Vec<_> = ["a", "b"]
        .map(|entry| w.put(NewDatum::fact(acme, log).with(entry)))
        .into();
    assert_eq!(facts(&read(&w, log)), entries, "R217");
    w.put(NewDatum::fact(acme, odd).with(1));
    let last = w.put(NewDatum::fact(acme, odd).with(2));
    assert_eq!(
        (facts(&read(&w, odd)), read(&w, odd).rule_unusable),
        (vec![last], true),
        "R220"
    );
    assert_eq!(w.ask().state(acme).unwrap().len(), 3, "R201");
}

/// U1: a thread keeps its order when a message is edited.
#[test]
fn a_thread() {
    let mut w = World::new();
    let (thread, text) = (w.named("thread"), w.named("text"));
    assert!(
        w.ask().members(thread).unwrap()[0].members.is_empty(),
        "R250"
    );
    let post = |w: &mut World, said: &str, at: Option<f64>| {
        let mut place = NewDatum::new()
            .link(v::MEMBER, Ref::New(0))
            .link(v::SET, thread);
        place.content = at.map(Content::Fraction);
        w.by(
            w.me,
            vec![
                NewDatum::new(),
                NewDatum::fact(Ref::New(0), text).with(said),
                place,
            ],
        )
    };
    let last = post(&mut w, "no place", None);
    let (two, one_) = (
        post(&mut w, "second", Some(2.0)),
        post(&mut w, "first", Some(1.0)),
    );
    let order = |w: &World| {
        w.ask().members(thread).unwrap()[0]
            .members
            .iter()
            .map(|m| m.datum)
            .collect::<Vec<_>>()
    };
    assert_eq!(order(&w), [one_[0], two[0], last[0]], "R246, R247");
    let edited = w
        .edit(
            Edit::of(one_[1], w.me)
                .to("First!")
                .meaning(Meaning::RecordedWrongly),
        )
        .unwrap();
    assert_eq!(
        (order(&w)[0], one(&w.ask(), one_[0], text)),
        (one_[0], vec![edited]),
        "R249"
    );
    let itself = w.put(
        NewDatum::saying(9)
            .link(v::MEMBER, thread)
            .link(v::SET, thread),
    );
    assert!(order(&w).contains(&thread), "R245");
    w.put(NewDatum::new().link(v::WITHDRAWS, itself));
    assert!(!order(&w).contains(&thread), "R243");
}

/// U3: one datum, whatever it is called.
#[test]
fn handles_and_merges() {
    let mut w = World::new();
    let (issue, copy, status) = (w.named("issue"), w.named("copy"), w.named("status"));
    for handle in ["cyberuni/dna#12", "cyberuni/core#3"] {
        w.by(
            w.me,
            vec![
                NewDatum::saying(handle),
                NewDatum::new()
                    .link(v::ALIAS, Ref::New(0))
                    .link(v::OF, issue),
            ],
        );
    }
    assert_eq!(
        w.ask().by_handle("cyberuni/dna#12").unwrap(),
        [issue],
        "R252"
    );
    assert_eq!(w.ask().by_handle("nothing").unwrap(), [], "R253");
    let bob = w.named("bob");
    w.part(NewDatum::new().link(v::VOICE, bob));
    let open = w.put(NewDatum::fact(issue, status).with("open"));
    let done = w.by(bob, vec![NewDatum::fact(copy, status).with("done")])[0];
    let merge = w.put(NewDatum::new().link(v::DUPLICATE, copy).link(v::OF, issue));
    assert_eq!(
        (one(&w.ask(), issue, status), one(&w.ask(), copy, status)),
        (vec![open, done], vec![open, done]),
        "R255"
    );
    w.put(NewDatum::new().link(v::WITHDRAWS, merge));
    assert_eq!(
        (one(&w.ask(), issue, status), one(&w.ask(), copy, status)),
        (vec![open], vec![done]),
        "R257"
    );
}

#[test]
fn connections_and_steps() {
    let mut w = World::new();
    let knows = w.named("knows");
    let people: Vec<Id> = (0..5).map(|n| w.named(&format!("p{n}"))).collect();
    let mut joins = vec![];
    for (a, b) in [(0, 1), (1, 2), (2, 0), (2, 3), (3, 4)] {
        // Each source says one thing about each person, so give the second friend of p2 a follow-free pair.
        joins.push(
            w.put(
                NewDatum::new()
                    .link(v::MEMBER, people[a])
                    .link(v::SET, people[b]),
            ),
        );
    }
    let far = |w: &World, steps, most| {
        w.ask()
            .follow(people[0], &[Way::Pair(v::MEMBER, v::SET)], steps, most)
            .unwrap()[0]
            .clone()
    };
    let ids = |steps: &Steps| steps.reached.iter().map(|r| r.datum).collect::<Vec<_>>();
    assert_eq!(ids(&far(&w, Some(1), 99)), [people[1], people[2]], "R263");
    let all = far(&w, None, 99);
    assert_eq!((ids(&all), all.more), (people[1..].to_vec(), false), "R265");
    assert_eq!(
        all.reached[3].way,
        [people[0], joins[2], people[2], joins[3], people[3], joins[4], people[4]]
    );
    let some = far(&w, None, 3);
    assert_eq!(
        (ids(&some), some.more),
        (people[1..4].to_vec(), true),
        "R266"
    );
    w.put(NewDatum::new().link(v::WITHDRAWS, joins[3]));
    assert_eq!(ids(&far(&w, None, 99)).len(), 2, "R264");

    let friend = w.put(NewDatum::fact(people[0], knows).link(v::VALUE, people[4]));
    let by_field = w
        .ask()
        .follow(people[4], &[Way::Field(knows)], None, 9)
        .unwrap()[0]
        .clone();
    assert_eq!(by_field.reached[0].way, [people[4], friend, people[0]]);
    let found = w
        .ask()
        .connecting(&[(Some(v::SUBJECT), people[0]), (None, people[4])], false)
        .unwrap();
    assert_eq!(
        (found.len(), found[0].datum, found[0].roles.clone()),
        (1, friend, vec![v::SUBJECT, v::VALUE]),
        "R260"
    );
    w.put(NewDatum::new().link(v::WITHDRAWS, friend));
    let named = [(Some(v::SUBJECT), people[0])];
    assert!(
        w.ask().connecting(&named, false).unwrap().is_empty(),
        "R262"
    );
    assert!(
        w.ask().connecting(&named, true).unwrap()[0].corrected,
        "R261"
    );
}

#[test]
fn what_is_refused() {
    let mut w = World::new();
    let never = Id(999_999);
    assert_eq!(w.ask().state(never), Err(Refusal::NotHeld(never)), "R222");
    assert_eq!(
        w.with(|s| s.instance = None).err(),
        Some(Refusal::NoInstance),
        "R16"
    );
    assert_eq!(
        w.with(|s| s.recorded_by = Some(RecordedBy::Time(i64::MAX)))
            .err(),
        Some(Refusal::LaterThanNow),
        "R235"
    );
    let me = Some(Ref::Held(w.me));
    let mut refused = |datums, by| {
        w.store
            .capture(
                &Capture {
                    datums,
                    by,
                    ..Default::default()
                },
                NOW,
            )
            .unwrap_err()
    };
    assert_eq!(refused(vec![], me), CaptureRefusal::NoDatum, "R114");
    assert_eq!(
        refused(vec![NewDatum::new()], None),
        CaptureRefusal::NoAuthor,
        "R115"
    );
    let missing = refused(vec![NewDatum::new().link(v::VALUE, never)], me);
    assert_eq!(
        missing,
        CaptureRefusal::Missing {
            datum: Some(0),
            role: v::VALUE.into(),
            to: never.into()
        },
        "R116"
    );
    let own = refused(
        vec![
            NewDatum::new(),
            NewDatum::new().link(v::REPLACES, Ref::New(0)),
        ],
        me,
    );
    assert_eq!(own, CaptureRefusal::CorrectsItsOwnCapture(1), "R120");
    let forged = refused(vec![NewDatum::new().link(v::RECORDED, v::BY)], me);
    assert_eq!(forged, CaptureRefusal::OnlyDnaWrites(0), "R117");
    let again = NewInstance {
        name: "writing".into(),
        by: Some(Who::Held(w.me)),
        voices: vec![Who::Held(w.me)],
        ..Default::default()
    };
    assert_eq!(
        again.capture(&w.store),
        Err(CaptureRefusal::NameInUse(w.instance)),
        "R15"
    );
    assert_eq!(runner(&w.store).unwrap(), Some(w.me), "R20");
}

#[test]
fn time_only_goes_forward() {
    let mut w = World::new();
    w.now = NOW - 1_000_000_000;
    let (a, b) = (w.named("a"), w.named("b"));
    let at = |id| w.store.recording(id).unwrap().unwrap().at;
    assert!(
        NOW < at(a) && at(a) < at(b),
        "R110: also when the clock was set back"
    );
}
