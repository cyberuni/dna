//! The criteria of `.agents/spec/store/ask` and `capture`, by number.

use dna::{
    ask::{moment, *},
    capture::*,
    datum::{vocabulary as v, *},
    memory::Memory,
    store::Store,
};

const NOW: i64 = 1_800_000_000_000_000;

struct World {
    store: Memory,
    view: Id,
    me: Id,
    now: i64,
}

impl World {
    fn new() -> Self {
        let mut store = Memory::default();
        let new_view = NewView {
            name: "writing".into(),
            by: Some(Who::Named("me".into())),
            include: vec![Who::Named("me".into())],
            ..Default::default()
        };
        let new_view = new_view.capture(&store).unwrap();
        let written = store.capture(&new_view, NOW).unwrap();
        World {
            view: written.ids()[0],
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
        self.put(part.link(v::VIEW, self.view))
    }

    fn settings(&self) -> Settings {
        Settings::of(self.view, self.now)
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
        self.put(NewDatum::new().link(v::SUBJECT, story).link(v::TIMELINE, line));
        let chapters = (1..=count)
            .map(|at| {
                let chapter = self.named(&format!("chapter-{at}"));
                self.put(NewDatum::saying(at).link(v::MEMBER, chapter).link(v::SET, line));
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
            (s.scopes, s.world_time) = (vec![Some(story)], chapter.map(|c| WorldTime::Point(chapters[c - 1])))
        });
        one(&reader.unwrap(), ann, arms)
    };
    assert_eq!(
        (at(&w, Some(4)), at(&w, Some(5)), at(&w, Some(10)), at(&w, None)),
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
    let wrong = w.with(|s| (s.scopes, s.world_time) = (vec![Some(story)], Some(WorldTime::Point(real))));
    assert_eq!(wrong.err(), Some(not_on_timeline(Some(real), story)));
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
    w.part(NewDatum::new().link(v::INCLUDES, bob));
    let fixed = w
        .edit(Edit::of(new, bob).to(32).meaning(Meaning::RecordedWrongly))
        .unwrap();
    assert_eq!(one(&w.ask(), ann, age), [fixed]);
    // R238: a claim of Bob's own is a disagreement.
    let claim = w.by(bob, vec![NewDatum::fact(ann, age).with(40)])[0];
    assert_eq!(one(&w.ask(), ann, age), [fixed, claim]);

    // R126: with no start given, it starts when it was recorded.
    let birthday = w.edit(Edit::of(fixed, w.me).to(33).meaning(Meaning::Happened)).unwrap();
    assert_eq!(one(&w.ask(), ann, age), [claim, birthday]);
    let bad = w.put(NewDatum::fact(ann, age).with(1).link(v::STARTS_AT, ann));
    assert_eq!(w.ask().field(ann, age).unwrap()[0].unplaced, [bad], "R223");
}

#[test]
fn only_the_included_count_and_nobody_includes_themselves() {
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
    let view = w.view;
    let admit = NewDatum::new().link(v::VIEW, view).link(v::INCLUDES, eve);
    w.by(eve, vec![admit.clone()]);
    assert_eq!(one(&w.ask(), ann, age), [fact], "R208, R18");
    let every = w.with(|s| s.whose = Whose::Every).unwrap();
    assert_eq!(one(&every, ann, age), [lie], "R240");
    let only = w.with(|s| s.whose = Whose::Only(vec![eve])).unwrap();
    assert_eq!(one(&only, ann, age), [lie], "R239");
    let added = w.put(admit);
    assert_eq!(one(&w.ask(), ann, age), [lie], "R241: her earlier datums count too");
    let before = w.with(|s| s.recorded_by = Some(RecordedBy::Datum(lie))).unwrap();
    assert_eq!(one(&before, ann, age), [fact], "R231, R286: she was not included then");
    w.put(NewDatum::new().link(v::WITHDRAWS, added));
    assert_eq!(one(&w.ask(), ann, age), [fact], "R241");
}

#[test]
fn fields_are_read_by_their_rule() {
    let mut w = World::new();
    let (acme, trades, log, odd) = (w.named("acme"), w.named("trades"), w.named("log"), w.named("odd"));
    w.part(NewDatum::new().link(v::READS, trades).link(v::BY_RULE, v::SUM));
    w.part(NewDatum::new().link(v::READS, log).link(v::BY_RULE, v::EVERY));
    w.part(NewDatum::new().link(v::READS, odd).link(v::BY_RULE, acme));
    let read = |w: &World, field| w.ask().field(acme, field).unwrap()[0].clone();
    assert_eq!(read(&w, trades).reading, Reading::Facts(vec![]), "R221");
    w.put(NewDatum::fact(acme, trades).with(100));
    w.put(NewDatum::fact(acme, trades).with(-30));
    assert_eq!(read(&w, trades).reading, Reading::Total(Content::Whole(70)), "R218");
    let ahead = w.named("2900-01-01");
    w.put(NewDatum::fact(acme, trades).with("later").link(v::STARTS_AT, ahead));
    assert_eq!(
        read(&w, trades).reading,
        Reading::Total(Content::Whole(70)),
        "R219: not yet"
    );
    let word = w.put(NewDatum::fact(acme, trades).with("many"));
    assert_eq!(read(&w, trades).reading, Reading::NoTotal(vec![word]), "R219");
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
    // A total says which of its facts rest on a corrected cause.
    let (stock, order) = (w.named("stock"), w.named("order"));
    w.part(NewDatum::new().link(v::READS, stock).link(v::BY_RULE, v::SUM));
    let bought = w.put(NewDatum::fact(acme, stock).with(5).link(v::BECAUSE, order));
    w.put(NewDatum::fact(acme, stock).with(2));
    assert!(read(&w, stock).total_in_doubt.is_empty(), "R287");
    w.put(NewDatum::new().link(v::WITHDRAWS, order));
    let total = read(&w, stock);
    assert_eq!(total.reading, Reading::Total(Content::Whole(7)), "R287");
    assert_eq!(total.total_in_doubt, [bought], "R287");
}

/// U1: a thread keeps its order when a message is edited.
#[test]
fn a_thread() {
    let mut w = World::new();
    let (thread, text) = (w.named("thread"), w.named("text"));
    assert!(w.ask().members(thread).unwrap()[0].members.is_empty(), "R250");
    let post = |w: &mut World, said: &str, at: Option<f64>| {
        let mut place = NewDatum::new().link(v::MEMBER, Ref::New(0)).link(v::SET, thread);
        place.content = at.map(Content::Fraction);
        w.by(
            w.me,
            vec![NewDatum::new(), NewDatum::fact(Ref::New(0), text).with(said), place],
        )
    };
    let last = post(&mut w, "no place", None);
    let (two, one_) = (post(&mut w, "second", Some(2.0)), post(&mut w, "first", Some(1.0)));
    let order = |w: &World| {
        w.ask().members(thread).unwrap()[0]
            .members
            .iter()
            .map(|m| m.datum)
            .collect::<Vec<_>>()
    };
    assert_eq!(order(&w), [one_[0], two[0], last[0]], "R246, R247");
    let edited = w
        .edit(Edit::of(one_[1], w.me).to("First!").meaning(Meaning::RecordedWrongly))
        .unwrap();
    assert_eq!(
        (order(&w)[0], one(&w.ask(), one_[0], text)),
        (one_[0], vec![edited]),
        "R249"
    );
    let itself = w.put(NewDatum::saying(9).link(v::MEMBER, thread).link(v::SET, thread));
    assert!(order(&w).contains(&thread), "R245");
    w.put(NewDatum::new().link(v::WITHDRAWS, itself));
    assert!(!order(&w).contains(&thread), "R243");
}

/// U3: one datum, whatever it is called.
#[test]
fn handles_and_merges() {
    let mut w = World::new();
    let (issue, copy, status) = (w.named("issue"), w.named("copy"), w.named("status"));
    for alias in ["cyberuni/dna#12", "cyberuni/core#3"] {
        w.by(
            w.me,
            vec![
                NewDatum::saying(alias),
                NewDatum::new().link(v::ALIAS, Ref::New(0)).link(v::OF, issue),
            ],
        );
    }
    assert_eq!(w.ask().by_alias("cyberuni/dna#12").unwrap(), [issue], "R252");
    assert_eq!(w.ask().by_alias("nothing").unwrap(), [], "R253");
    let bob = w.named("bob");
    w.part(NewDatum::new().link(v::INCLUDES, bob));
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
        joins.push(w.put(NewDatum::new().link(v::MEMBER, people[a]).link(v::SET, people[b])));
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
    assert_eq!((ids(&all), all.more), (people[1..].to_vec(), false), "R265, R284");
    assert_eq!(
        all.reached[3].way,
        [people[0], joins[2], people[2], joins[3], people[3], joins[4], people[4]]
    );
    let some = far(&w, None, 3);
    assert_eq!((ids(&some), some.more), (people[1..4].to_vec(), true), "R266");
    w.put(NewDatum::new().link(v::WITHDRAWS, joins[3]));
    assert_eq!(ids(&far(&w, None, 99)).len(), 2, "R264");

    let friend = w.put(NewDatum::fact(people[0], knows).link(v::VALUE, people[4]));
    let by_field = w.ask().follow(people[4], &[Way::Field(knows)], None, 9).unwrap()[0].clone();
    assert_eq!(by_field.reached[0].way, [people[4], friend, people[0]]);
    let found = w
        .ask()
        .connecting(&[(Some(v::SUBJECT), people[0]), (None, people[4])], false)
        .unwrap()[0]
        .matches
        .clone();
    assert_eq!(
        (found.len(), found[0].datum, found[0].roles.clone()),
        (1, friend, vec![vec![v::SUBJECT], vec![v::VALUE]]),
        "R260"
    );
    w.put(NewDatum::new().link(v::WITHDRAWS, friend));
    let named = [(Some(v::SUBJECT), people[0])];
    assert!(w.ask().connecting(&named, false).unwrap()[0].matches.is_empty(), "R262");
    assert!(
        w.ask().connecting(&named, true).unwrap()[0].matches[0].corrected,
        "R261"
    );

    // Each connected in two roles, and named in either order.
    let both = NewDatum::fact(people[0], knows)
        .link(v::VALUE, people[1])
        .link(v::OF, people[0]);
    let both = w.put(both.link(v::OF, people[1]));
    let (one, other) = (vec![v::SUBJECT, v::OF], vec![v::VALUE, v::OF]);
    let sorted = |mut roles: Vec<Id>| {
        roles.sort_unstable();
        roles
    };
    let (one, other) = (sorted(one), sorted(other));
    let asked = |named: &[(Option<Id>, Id)]| w.ask().connecting(named, false).unwrap()[0].matches.clone();
    for (named, roles) in [([0, 1], [&one, &other]), ([1, 0], [&other, &one])] {
        let found = asked(&named.map(|at| (None, people[at])));
        let found: Vec<_> = found.iter().filter(|one| one.datum == both).collect();
        assert_eq!(found.len(), 1, "R260: given once");
        assert_eq!(found[0].roles.iter().collect::<Vec<_>>(), roles, "R260");
    }
    // The same datum named twice: each naming has the roles that it asks for.
    let twice = asked(&[(Some(v::OF), people[0]), (None, people[0])]);
    let twice = twice.iter().find(|one| one.datum == both).unwrap();
    assert_eq!(twice.roles, [vec![v::OF], one], "R260");
}

#[test]
fn what_is_refused() {
    let mut w = World::new();
    let never = Id::minted(999_999).unwrap();
    assert_eq!(w.ask().state(never), Err(Refusal::NotHeld(never)), "R222");
    assert_eq!(w.with(|s| s.view = None).err(), Some(Refusal::NoView), "R16");
    assert_eq!(
        w.with(|s| s.recorded_by = Some(RecordedBy::Time(i64::MAX))).err(),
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
    assert_eq!(refused(vec![NewDatum::new()], None), CaptureRefusal::NoAuthor, "R115");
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
        vec![NewDatum::new(), NewDatum::new().link(v::REPLACES, Ref::New(0))],
        me,
    );
    assert_eq!(own, CaptureRefusal::CorrectsItsOwnCapture(1), "R120");
    let forged = refused(vec![NewDatum::new().link(v::RECORDED, v::BY)], me);
    assert_eq!(forged, CaptureRefusal::OnlyDnaWrites(0), "R117");
    let again = NewView {
        name: "writing".into(),
        by: Some(Who::Held(w.me)),
        include: vec![Who::Held(w.me)],
        ..Default::default()
    };
    assert_eq!(again.capture(&w.store), Err(CaptureRefusal::NameInUse(w.view)), "R15");
    assert_eq!(runner(&w.store).unwrap(), Some(w.me), "R20");
}

#[test]
fn time_only_goes_forward() {
    let mut w = World::new();
    w.now = NOW - 1_000_000_000;
    let (a, b) = (w.named("a"), w.named("b"));
    let at = |id| w.store.recording(id).unwrap().unwrap().at;
    assert!(NOW < at(a) && at(a) < at(b), "R110: also when the clock was set back");
}

#[test]
fn a_life_told_in_one_capture_has_its_order_from_the_starts() {
    let mut w = World::new();
    let (ann, age, y1) = (w.named("ann"), w.named("age"), w.named("2020-01-01"));
    // "She was 41, and turned 42 then", as an agent says it: at once, and the first with no start.
    let me = w.me;
    let told = w.by(
        me,
        vec![
            NewDatum::fact(ann, age).with(41),
            NewDatum::fact(ann, age).with(42).link(v::STARTS_AT, y1),
        ],
    );
    assert_eq!(one(&w.ask(), ann, age), [told[1]], "R213");
    let before = w
        .with(|s| s.world_time = Some(WorldTime::Time(moment::parse("2019-01-01").unwrap())))
        .unwrap();
    assert_eq!(one(&before, ann, age), [told[0]]);
    // Two that start together contradict each other, whichever is written first.
    let home = w.named("home");
    let both = w.by(
        me,
        vec![
            NewDatum::fact(ann, home).with("Oslo"),
            NewDatum::fact(ann, home).with("Rome"),
        ],
    );
    assert_eq!(one(&w.ask(), ann, home), both);
}

fn time(text: &str) -> Option<WorldTime> {
    Some(WorldTime::Time(moment::parse(text).unwrap()))
}

#[test]
fn a_replacement_stands_in_the_place_of_what_it_replaced() {
    let mut w = World::new();
    let (story, chapters) = w.story("a", 9);
    let (other, _) = w.story("b", 2);
    let (ann, job, battle) = (w.named("ann"), w.named("job"), w.named("battle"));
    let smith = w.put(NewDatum::fact(ann, job).with("smith").link(v::CLAIMED_IN, story));
    let told = NewDatum::fact(ann, job)
        .with("captain")
        .link(v::CLAIMED_IN, story)
        .link(v::STARTS_AT, chapters[2])
        .link(v::ENDS_AT, chapters[6])
        .link(v::BECAUSE, battle)
        .link(v::FOLLOWS, smith);
    let captain = w.put(told);
    let fix = |fact: Id, said: &str| NewDatum::fact(ann, job).with(said).link(v::REPLACES, fact);
    // Someone else fixes it, and says nothing but the new value.
    let bob = w.named("bob");
    w.part(NewDatum::new().link(v::INCLUDES, bob));
    let major = w.by(bob, vec![fix(captain, "major")])[0];
    let at = |w: &World, scope: Id, chapter: Option<usize>| {
        let time = chapter.map(|chapter| WorldTime::Point(chapters[chapter - 1]));
        let reader = w
            .with(|s| (s.scopes, s.world_time) = (vec![Some(scope)], time))
            .unwrap();
        one(&reader, ann, job)
    };
    assert_eq!(at(&w, story, Some(2)), [smith], "R209: its start");
    assert_eq!(at(&w, story, Some(3)), [major], "R209: its scope and what it follows");
    assert_eq!(
        at(&w, story, Some(8)),
        [],
        "R209: its end. R214: what it ended does not come back"
    );
    w.put(NewDatum::new().link(v::WITHDRAWS, battle));
    let reader = w
        .with(|s| (s.scopes, s.world_time) = (vec![Some(story)], Some(WorldTime::Point(chapters[3]))))
        .unwrap();
    let Reading::Facts(standing) = &reader.field(ann, job).unwrap()[0].reading else {
        panic!()
    };
    assert!(standing[0].in_doubt, "R209: its cause");
    // Its source is still mine, so a later fact of mine ends it.
    let later = w.put(
        NewDatum::fact(ann, job)
            .with("cook")
            .link(v::CLAIMED_IN, story)
            .link(v::STARTS_AT, chapters[4]),
    );
    assert_eq!(at(&w, story, Some(5)), [later], "R209: its source");

    let moved = w.put(
        fix(later, "cook")
            .link(v::CLAIMED_IN, other)
            .link(v::STARTS_AT, v::NAME),
    );
    assert_eq!(at(&w, story, Some(5)), [major], "R210");
    let reader = w.with(|s| s.scopes = vec![Some(other)]).unwrap();
    assert_eq!(reader.field(ann, job).unwrap()[0].unplaced, [moved], "R210");
}

#[test]
fn what_follows_a_fact_ends_it() {
    let mut w = World::new();
    let (ann, home, bob) = (w.named("ann"), w.named("home"), w.named("bob"));
    let (y1, y2) = (w.named("2020-01-01"), w.named("2022-01-01"));
    w.part(NewDatum::new().link(v::INCLUDES, bob));
    let oslo = w.put(NewDatum::fact(ann, home).with("Oslo"));
    let rome = NewDatum::fact(ann, home).with("Rome").link(v::STARTS_AT, y1);
    let rome = w.by(bob, vec![rome.link(v::FOLLOWS, oslo).link(v::ENDS_AT, y2)])[0];
    let on = |w: &World, day: &str| one(&w.with(|s| s.world_time = time(day)).unwrap(), ann, home);
    assert_eq!(
        (on(&w, "2019-05-05"), on(&w, "2021-05-05")),
        (vec![oslo], vec![rome]),
        "R211"
    );
    assert_eq!(on(&w, "2023-05-05"), [], "R214");
    let gone = w.put(NewDatum::fact(bob, home).with("Bonn"));
    w.put(NewDatum::new().link(v::WITHDRAWS, gone));
    assert_eq!(one(&w.ask(), bob, home), [], "R205");
    let bergen = w
        .edit(Edit::of(oslo, w.me).to("Bergen").meaning(Meaning::RecordedWrongly))
        .unwrap();
    assert_eq!(
        (on(&w, "2019-05-05"), on(&w, "2021-05-05")),
        (vec![bergen], vec![rome]),
        "R212"
    );

    // Inside one capture, `follows` gives the order that equal starts do not (R211, R213).
    let me = w.me;
    let pet = w.named("pet");
    let cat = w.by(me, vec![NewDatum::fact(ann, pet).with("cat")])[0];
    let dog = NewDatum::fact(ann, pet)
        .with("dog")
        .link(v::STARTS_AT, y1)
        .link(v::FOLLOWS, cat);
    let fox = NewDatum::fact(ann, pet)
        .with("fox")
        .link(v::STARTS_AT, y1)
        .link(v::FOLLOWS, Ref::New(0));
    let both = w.by(me, vec![dog, fox]);
    assert_eq!(one(&w.ask(), ann, pet), [both[1]], "R211, R213");

    // Two fixes of one fact are rivals for its place, whatever their starts (D67).
    let fix = |said: &str| NewDatum::fact(ann, pet).with(said).link(v::REPLACES, both[1]);
    let early = w.put(fix("owl").link(v::STARTS_AT, y1));
    let late = w.put(fix("eel").link(v::STARTS_AT, y2));
    assert_eq!(one(&w.ask(), ann, pet), [early, late], "R213");
}

#[test]
fn the_settings_choose_scope_and_time() {
    let mut w = World::new();
    let ((a, in_a), (b, in_b)) = (w.story("a", 3), w.story("b", 3));
    let (sun, fate, past, ahead) = (
        w.named("sun"),
        w.named("fate"),
        w.named("1900-01-01"),
        w.named("2900-01-01"),
    );
    let real = w.put(NewDatum::fact(sun, fate).with("shines"));
    let state = w.ask().field(sun, fate).unwrap();
    assert_eq!(
        (facts(&state[0]), state[0].rule_unusable),
        (vec![real], false),
        "R200, R216"
    );
    let bright = w.put(NewDatum::fact(a, fate).with("is told").link(v::STARTS_AT, past));
    w.put(NewDatum::fact(a, fate).with("is forgotten").link(v::STARTS_AT, ahead));
    assert_eq!(one(&w.ask(), a, fate), [bright], "R229: the present");
    assert_eq!(
        one(
            &w.with(|s| s.world_time = Some(WorldTime::Time(i64::MIN))).unwrap(),
            sun,
            fate
        ),
        [real],
        "R233"
    );

    let claim = |said: &str, scope: Id, at: Id| {
        NewDatum::fact(sun, fate)
            .with(said)
            .link(v::CLAIMED_IN, scope)
            .link(v::STARTS_AT, at)
    };
    // Captured against the order of the story on purpose.
    let end_a = w.put(claim("implodes", a, in_a[2]));
    let mid_a = w.put(claim("dims", a, in_a[1]));
    let end_b = w.put(claim("grows", b, in_b[0]));
    let of = |scopes: Vec<Option<Id>>, at: Option<WorldTime>| {
        let reader = w.with(|s| (s.scopes, s.world_time) = (scopes, at)).unwrap();
        let states = reader.field(sun, fate).unwrap();
        states
            .iter()
            .map(|state| (state.scope, facts(state)))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        of(vec![Some(a)], None),
        [(Some(a), vec![end_a])],
        "R227, and R229: the last point"
    );
    assert_eq!(
        of(vec![Some(a)], Some(WorldTime::Point(in_a[1]))),
        [(Some(a), vec![mid_a])],
        "R234"
    );
    assert_eq!(
        of(vec![Some(a), None], None),
        [(Some(a), vec![end_a]), (None, vec![real])],
        "R227, R228"
    );
    assert_eq!(
        of(vec![Some(a), Some(b)], None),
        [(Some(a), vec![end_a]), (Some(b), vec![end_b])],
        "R228"
    );
}

#[test]
fn members_once_and_only_of_this_set() {
    let mut w = World::new();
    let (all, some, x, y) = (w.named("all"), w.named("some"), w.named("x"), w.named("y"));
    let join = |member: Id, set: Id, at: i64| NewDatum::saying(at).link(v::MEMBER, member).link(v::SET, set);
    for (member, set, at) in [(x, all, 1), (some, all, 2), (x, all, 3), (y, some, 1)] {
        w.put(join(member, set, at));
    }
    let of = |w: &World, set: Id| {
        let members = w.ask().members(set).unwrap();
        members[0].members.iter().map(|member| member.datum).collect::<Vec<_>>()
    };
    assert_eq!(
        of(&w, all),
        [x, some],
        "R244: y is a member of a member. R248: x is there once"
    );
    // R276, R277: a question is about the datum it names.
    let merge = w.put(NewDatum::new().link(v::DUPLICATE, some).link(v::OF, all));
    assert_eq!((of(&w, all), of(&w, some)), (vec![x, some], vec![y]), "R276");
    let connecting = |w: &World, id: Id| {
        let found = w.ask().connecting(&[(None, id)], false).unwrap();
        found[0]
            .matches
            .iter()
            .flat_map(|one| one.roles[0].iter().map(|role| (one.datum, *role)))
            .collect::<Vec<_>>()
    };
    let steps = w
        .ask()
        .follow(some, &[Way::Pair(v::SET, v::MEMBER)], Some(1), 9)
        .unwrap()[0]
        .clone();
    assert_eq!(
        steps.reached.iter().map(|one| one.datum).collect::<Vec<_>>(),
        [all, y],
        "R276: and not x, which is a member of what it was merged into"
    );
    assert!(connecting(&w, some).contains(&(merge, v::DUPLICATE)), "R277");
    assert!(connecting(&w, all).contains(&(merge, v::OF)), "R277");
    assert!(
        !connecting(&w, all).iter().any(|(_, role)| *role == v::DUPLICATE),
        "R276"
    );
    w.put(NewDatum::new().link(v::WITHDRAWS, merge));
    assert!(!connecting(&w, some).contains(&(merge, v::DUPLICATE)), "R277");
}

#[test]
fn one_handle_of_several_and_merges_in_a_chain() {
    let mut w = World::new();
    let [a, b, c, field] = ["a", "b", "c", "field"].map(|name| w.named(name));
    for of in [a, b] {
        let alias = NewDatum::new().link(v::ALIAS, Ref::New(0)).link(v::OF, of);
        w.by(w.me, vec![NewDatum::saying("both"), alias]);
    }
    assert_eq!(w.ask().by_alias("both").unwrap(), [a, b], "R254");
    for (duplicate, of) in [(a, b), (b, c)] {
        w.put(NewDatum::new().link(v::DUPLICATE, duplicate).link(v::OF, of));
    }
    let every = w.put(
        NewDatum::new()
            .link(v::READS, field)
            .link(v::BY_RULE, v::EVERY)
            .link(v::VIEW, w.view),
    );
    assert!(w.store.find(every).unwrap().is_some());
    let said: Vec<Id> = [a, b, c]
        .iter()
        .map(|thing| w.put(NewDatum::fact(*thing, field).with(1)))
        .collect();
    for thing in [a, b, c] {
        assert_eq!(one(&w.ask(), thing, field), said, "R256");
    }
}

#[test]
fn what_connects_a_datum_now() {
    let mut w = World::new();
    let (ann, rome, home) = (w.named("ann"), w.named("rome"), w.named("home"));
    let (y1, y2) = (w.named("2020-01-01"), w.named("2021-01-01"));
    let lives = |from: Id| NewDatum::fact(ann, home).link(v::VALUE, rome).link(v::STARTS_AT, from);
    let first = w.put(lives(y1));
    let second = w.put(lives(y2));
    let ended = w.put(NewDatum::new().link(home, rome).link(v::ENDS_AT, y1));
    let always = w.put(NewDatum::new().link(v::VALUE, rome).link(v::OF, rome));
    let found = |w: &World, role: Option<Id>, corrected_too: bool| {
        let found = w.ask().connecting(&[(role, rome)], corrected_too).unwrap();
        found[0]
            .matches
            .iter()
            .flat_map(|one| one.roles[0].iter().map(|role| (one.datum, *role)))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        found(&w, Some(v::VALUE), false),
        [(second, v::VALUE), (always, v::VALUE)],
        "R258: {first:?} ended"
    );
    assert_eq!(found(&w, Some(home), false), [], "R258: {ended:?} is over");
    let (value, of) = (v::VALUE, v::OF);
    let recording = w.store.recording(rome).unwrap().unwrap().id;
    assert_eq!(
        found(&w, None, false),
        [(recording, v::RECORDED), (second, value), (always, value), (always, of)],
        "R259"
    );
    // A corrected one comes at whatever time it held.
    w.put(NewDatum::new().link(v::WITHDRAWS, ended));
    assert_eq!(found(&w, Some(home), true), [(ended, home)], "R261");
    assert_eq!(found(&w, Some(home), false), [], "R261");
    let nowhere = w.ask().follow(rome, &[Way::Field(rome)], None, 9).unwrap()[0].clone();
    assert_eq!((nowhere.reached, nowhere.more), (vec![], false), "R267");
}

#[test]
fn parts_go_on_while_others_capture() {
    let mut w = World::new();
    let set = w.named("set");
    let join = |w: &mut World, at: i64| {
        let member = w.named("member");
        w.put(NewDatum::saying(at).link(v::MEMBER, member).link(v::SET, set));
        member
    };
    let before: Vec<Id> = [10, 20, 30, 40].map(|at| join(&mut w, at)).into();
    let part = |w: &World, after| w.ask().members_part(set, None, after, Toward::End, 2).unwrap();
    let ids = |part: &MembersPart| part.members.iter().map(|(_, member)| member.datum).collect::<Vec<_>>();
    let first = part(&w, None);
    let (_, ahead) = (join(&mut w, 5), join(&mut w, 25));
    let (place, last) = *first.members.last().unwrap();
    let second = part(&w, Some((place, last.datum)));
    let (place, last) = *second.members.last().unwrap();
    let third = part(&w, Some((place, last.datum)));
    let given = [ids(&first), ids(&second), ids(&third)].concat();
    assert_eq!(given, [before[0], before[1], ahead, before[2], before[3]], "R273");
    assert!(!third.more);
}

#[test]
fn one_capture_has_no_order_in_time() {
    let mut w = World::new();
    let (ann, arms, battle, me) = (w.named("ann"), w.named("arms"), w.named("battle"), w.me);
    let lost = w.put(NewDatum::fact(ann, arms).with(1).link(v::BECAUSE, battle));
    let doubt = |w: &World| {
        let reader = w.ask();
        let Reading::Facts(standing) = &reader.field(ann, arms).unwrap()[0].reading else {
            panic!()
        };
        standing[0].in_doubt
    };
    let both = vec![
        NewDatum::new().link(v::CONFIRMS, lost),
        NewDatum::new().link(v::WITHDRAWS, battle),
    ];
    w.by(me, both);
    assert!(!doubt(&w), "R225: confirmed together with the correction");
    w.put(NewDatum::new().link(v::WITHDRAWS, battle));
    assert!(doubt(&w), "R224");

    // A fix of an old fact, captured with a new fact: neither ends the other.
    let home = w.named("home");
    let old = w.put(NewDatum::fact(ann, home).with("Olso"));
    let pair = vec![
        NewDatum::fact(ann, home).with("Oslo").link(v::REPLACES, old),
        NewDatum::fact(ann, home).with("Rome"),
    ];
    let pair = w.by(me, pair);
    assert_eq!(one(&w.ask(), ann, home), pair, "R213");
}

#[test]
fn a_scope_gives_only_its_own_connections() {
    let mut w = World::new();
    let (ann, story, job) = (w.named("ann"), w.named("story"), w.named("job"));
    let claims: Vec<Id> = (0..3)
        .map(|at| {
            let field = w.named(&format!("field {at}"));
            w.put(NewDatum::fact(ann, field).with(at).link(v::CLAIMED_IN, story))
        })
        .collect();
    let real = w.put(NewDatum::fact(ann, job).with("nurse"));
    let alias = w.by(
        w.me,
        vec![
            NewDatum::saying("people/ann"),
            NewDatum::new().link(v::ALIAS, Ref::New(0)).link(v::OF, ann),
        ],
    )[1];
    let gone = w.put(NewDatum::new().link(v::WITHDRAWS, ann));
    w.put(NewDatum::new().link(v::WITHDRAWS, gone));
    let recording = w.store.recording(ann).unwrap().unwrap().id;
    let reader = w.with(|s| s.scopes = vec![Some(story), None]).unwrap();
    let ids = |matches: &[Match]| matches.iter().map(|one| one.datum).collect::<Vec<_>>();
    let found = reader.connecting(&[(None, ann)], false).unwrap();
    assert_eq!(ids(&found[0].matches), claims, "R258: the story");
    assert_eq!(ids(&found[1].matches), [recording, real, alias], "R258: no scope");
    let found = reader.connecting(&[(None, ann)], true).unwrap();
    assert!(
        ids(&found[0].matches).contains(&gone),
        "R261: a correction is of every scope"
    );
    assert!(ids(&found[1].matches).contains(&gone), "R261");
    // R269, R270, R271: the number is for each scope.
    for (scope, all) in [(Some(story), 3), (None, 3)] {
        let part = reader
            .connecting_part(&[(None, ann)], false, scope, None, Toward::End, 2)
            .unwrap();
        assert_eq!((part.matches.len(), part.more), (2, all > 2), "R270, R271");
    }
}

#[test]
fn steps_inside_a_story_reach_its_people() {
    let mut w = World::new();
    let (story, knows) = (w.named("story"), w.named("knows"));
    let [ann, bob, eve] = ["ann", "bob", "eve"].map(|name| w.named(name));
    let joins = |a: Id, b: Id| NewDatum::fact(a, knows).link(v::VALUE, b);
    w.put(joins(ann, bob).link(v::CLAIMED_IN, story));
    w.put(joins(ann, eve));
    let reached = |scope: Option<Id>| {
        let reader = w.with(|s| s.scopes = vec![scope]).unwrap();
        let found = reader.follow(ann, &[Way::Field(knows)], None, 9).unwrap()[0].clone();
        found.reached.iter().map(|one| one.datum).collect::<Vec<_>>()
    };
    assert_eq!(
        reached(Some(story)),
        [bob],
        "R264: the fact is of the story, and Bob need not be"
    );
    assert_eq!(reached(None), [eve], "R264");
}

#[test]
fn a_replacement_may_name_its_own_source() {
    let mut w = World::new();
    let (ann, age) = (w.named("ann"), w.named("age"));
    let [paper, registry] = ["paper", "registry"].map(|name| w.named(name));
    let from = |w: &mut World, source: Id, datum: NewDatum| {
        let capture = Capture {
            datums: vec![datum],
            by: Some(w.me.into()),
            from: Some(source.into()),
            ..Default::default()
        };
        w.store.capture(&capture, w.now).unwrap().ids()[0]
    };
    let old = from(&mut w, paper, NewDatum::fact(ann, age).with(30));
    let fixed = from(
        &mut w,
        registry,
        NewDatum::fact(ann, age).with(31).link(v::REPLACES, old),
    );
    // A later fact of the paper is another source now, and one of the registry is the same.
    let paper_says = from(&mut w, paper, NewDatum::fact(ann, age).with(40));
    assert_eq!(one(&w.ask(), ann, age), [fixed, paper_says], "R209");
    let registry_says = from(&mut w, registry, NewDatum::fact(ann, age).with(41));
    assert_eq!(one(&w.ask(), ann, age), [paper_says, registry_says], "R209");
    // A correction that names no source has that of what it corrected, whoever made it.
    let (home, bob) = (w.named("home"), w.named("bob"));
    let said = from(&mut w, paper, NewDatum::fact(ann, home).with("Olso"));
    w.part(NewDatum::new().link(v::INCLUDES, bob));
    w.by(
        bob,
        vec![NewDatum::fact(ann, home).with("Oslo").link(v::REPLACES, said)],
    );
    let source = |w: &World, field| match &w.ask().field(ann, field).unwrap()[0].reading {
        Reading::Facts(facts) => facts.iter().map(|one| (one.recording.by, one.source)).collect(),
        _ => vec![],
    };
    assert_eq!(source(&w, home), [(bob, paper)], "R282");
    assert_eq!(source(&w, age), [(w.me, paper), (w.me, registry)], "R282");
}

#[test]
fn each_view_reads_with_its_own_schema() {
    let mut w = World::new();
    let (ann, job, bob) = (w.named("ann"), w.named("job"), w.named("bob"));
    let other = NewView {
        name: "log".into(),
        by: Some(Who::Held(w.me)),
        include: vec![Who::Held(w.me), Who::Named("eve".into()), Who::Named("eve".into())],
        reads: vec![(job, v::EVERY)],
        ..Default::default()
    };
    let other = other.capture(&w.store).unwrap();
    let written = w.store.capture(&other, w.now).unwrap();
    let log = written.ids()[0];
    let eves = written.ids().into_iter().filter(|id| {
        let datum = w.store.find(*id).unwrap().unwrap();
        datum.content() == Some(&Content::Text("eve".into()))
    });
    assert_eq!(eves.count(), 1, "R25: one name is one person");
    // No schema mentions "job" here, and it can be captured and asked about.
    let jobs = ["smith", "captain"].map(|job_is| w.put(NewDatum::fact(ann, job).with(job_is)));
    assert_eq!(one(&w.ask(), ann, job), [jobs[1]], "R13, R17");
    let in_log = w.with(|s| s.view = Some(log)).unwrap();
    assert_eq!(one(&in_log, ann, job), jobs, "R13");
    // Bob is not included, so his change of the schema is kept and has no effect.
    let change = NewDatum::new().link(v::READS, job).link(v::BY_RULE, v::EVERY);
    let change = change.link(v::VIEW, w.view);
    let kept = w.by(bob, vec![change.clone()])[0];
    assert!(w.store.find(kept).unwrap().is_some(), "R18");
    assert_eq!(one(&w.ask(), ann, job), [jobs[1]], "R18");
    w.put(change);
    assert_eq!(one(&w.ask(), ann, job), jobs, "R18");
    // Every part of a schema is a datum with its recording.
    let parts = w.store.attached(log, Some(v::VIEW)).unwrap();
    assert_eq!(parts.len(), 4, "R19: three included and a rule");
    for (_, part) in parts {
        assert_eq!(w.store.recording(part).unwrap().unwrap().by, w.me, "R19");
    }
    w.part(NewDatum::new().link(v::INCLUDES, bob));
    let his = w.by(bob, vec![NewDatum::fact(ann, job).with("king")])[0];
    assert_eq!(
        one(&w.ask(), ann, job),
        [jobs[0], jobs[1], his],
        "R12: one included since"
    );
}

#[test]
fn a_membership_off_the_timeline_of_its_story_does_not_hold() {
    let mut w = World::new();
    let (story, chapters) = w.story("a", 3);
    let (guild, ann, bob, off) = (w.named("guild"), w.named("ann"), w.named("bob"), w.named("off"));
    let joins = |who: Id| {
        let one = NewDatum::new().link(v::MEMBER, who).link(v::SET, guild);
        one.link(v::CLAIMED_IN, story).link(v::STARTS_AT, chapters[0])
    };
    w.put(joins(ann).link(v::ENDS_AT, off));
    w.put(joins(bob));
    let time = Some(WorldTime::Point(chapters[1]));
    let reader = w
        .with(|s| (s.scopes, s.world_time) = (vec![Some(story)], time))
        .unwrap();
    let found = reader.members(guild).unwrap()[0].members.clone();
    assert_eq!(found.iter().map(|one| one.datum).collect::<Vec<_>>(), [bob], "R223");
    let ways = [Way::Pair(v::SET, v::MEMBER)];
    let near = reader.follow(guild, &ways, Some(1), 9).unwrap()[0].clone();
    assert_eq!(
        near.reached.iter().map(|one| one.datum).collect::<Vec<_>>(),
        [bob],
        "R223"
    );
}

#[test]
fn an_alias_leads_only_while_it_holds() {
    let mut w = World::new();
    let (issue, story, end) = (w.named("issue"), w.named("story"), w.named("2020-01-01"));
    let alias = NewDatum::new().link(v::ALIAS, Ref::New(0)).link(v::OF, issue);
    let me = w.me;
    w.by(me, vec![NewDatum::saying("old/1"), alias.clone().link(v::ENDS_AT, end)]);
    w.by(me, vec![NewDatum::saying("told/1"), alias.link(v::CLAIMED_IN, story)]);
    assert_eq!(w.ask().by_alias("old/1").unwrap(), [], "R252, R253: ended");
    let then = time("2019-01-01");
    let before = w.with(|s| s.world_time = then).unwrap();
    assert_eq!(before.by_alias("old/1").unwrap(), [issue], "R252");
    assert_eq!(w.ask().by_alias("told/1").unwrap(), [issue], "R252: whatever its scope");
    let (tale, chapters) = w.story("tale", 2);
    let inside = w.with(|s| (s.scopes, s.world_time) = (vec![Some(tale)], Some(WorldTime::Point(chapters[0]))));
    let refused = inside.unwrap().by_alias("told/1");
    assert_eq!(
        refused,
        Err(Refusal::NotOnTimeline {
            point: Some(chapters[0]),
            scope: None
        }),
        "R281"
    );
    let in_tale = w.with(|s| s.scopes = vec![Some(tale)]).unwrap();
    assert_eq!(in_tale.by_alias("told/1").unwrap(), [issue], "R281: at the present");
    assert_eq!(in_tale.by_alias("old/1").unwrap(), [], "R281: at the present");
    let dated = w.with(|s| (s.scopes, s.world_time) = (vec![Some(tale)], then));
    assert_eq!(dated.err(), Some(not_on_timeline(None, tale)), "R236, R281");
    // The refusal names the one that cannot be asked, and not only that there is one.
    let two = w.with(|s| (s.scopes, s.world_time) = (vec![None, Some(tale)], then));
    assert_eq!(two.err(), Some(not_on_timeline(None, tale)), "R236");
}

fn not_on_timeline(point: Option<Id>, scope: Id) -> Refusal {
    Refusal::NotOnTimeline {
        point,
        scope: Some(scope),
    }
}

#[test]
fn a_withdrawn_merge_leaves_the_others() {
    let mut w = World::new();
    let field = w.named("note");
    let [a, b, c] = ["a", "b", "c"].map(|name| w.named(name));
    w.part(NewDatum::new().link(v::READS, field).link(v::BY_RULE, v::EVERY));
    let [on_a, on_b, on_c] = [a, b, c].map(|thing| w.put(NewDatum::fact(thing, field).with("x")));
    let merge = |x: Id, y: Id| NewDatum::new().link(v::DUPLICATE, x).link(v::OF, y);
    w.put(merge(a, b));
    let second = w.put(merge(b, c));
    assert_eq!(one(&w.ask(), a, field), [on_a, on_b, on_c], "R256");
    w.put(NewDatum::new().link(v::WITHDRAWS, second));
    assert_eq!(one(&w.ask(), b, field), [on_a, on_b], "R257: still joined to a");
    assert_eq!(one(&w.ask(), c, field), [on_c], "R257");
}

#[test]
fn a_followed_fact_connects_no_longer() {
    let mut w = World::new();
    let [ann, acme, initech] = ["ann", "acme", "initech"].map(|name| w.named(name));
    for (rule, still) in [(v::CURRENT, false), (v::EVERY, false), (v::SUM, true)] {
        let field = w.named("field");
        w.part(NewDatum::new().link(v::READS, field).link(v::BY_RULE, rule));
        let first = w.put(NewDatum::fact(ann, field).link(v::VALUE, acme));
        w.put(
            NewDatum::fact(ann, field)
                .link(v::VALUE, initech)
                .link(v::FOLLOWS, first),
        );
        let named = [(Some(v::VALUE), acme), (Some(v::FIELD), field)];
        let found = w.ask().connecting(&named, false).unwrap()[0].matches.len();
        assert_eq!(found, usize::from(still), "R258: {rule:?}");
    }
}

#[test]
fn what_a_question_says_of_odd_facts() {
    let mut w = World::new();
    let (story, _) = w.story("a", 2);
    let [ann, job, acme, off] = ["ann", "job", "acme", "off"].map(|name| w.named(name));
    // A field whose only fact is off the timeline is still told of.
    let lost = NewDatum::fact(ann, job)
        .link(v::STARTS_AT, off)
        .link(v::CLAIMED_IN, story);
    let lost = w.put(lost);
    let state = w.with(|s| s.scopes = vec![Some(story)]).unwrap().state(ann).unwrap();
    assert_eq!((state.len(), &state[0].unplaced), (1, &vec![lost]), "R201, R223");
    let inside = w.with(|s| s.scopes = vec![Some(story)]).unwrap();
    let matches = inside.connecting(&[(Some(v::SUBJECT), ann)], false).unwrap()[0]
        .matches
        .len();
    assert_eq!(matches, 0, "R223");
    // A withdrawn follower ends nothing, also in a field that is read as "every".
    w.part(NewDatum::new().link(v::READS, job).link(v::BY_RULE, v::EVERY));
    let first = w.put(NewDatum::fact(ann, job).link(v::VALUE, acme));
    let next = w.put(NewDatum::fact(ann, job).with("none").link(v::FOLLOWS, first));
    let found = |w: &World| {
        let any_role = [(None, ann), (Some(v::VALUE), acme)];
        let found = w.ask().connecting(&any_role, false).unwrap();
        found[0].matches.iter().map(|one| one.datum).collect::<Vec<_>>()
    };
    assert_eq!(found(&w), [], "R258");
    w.put(NewDatum::new().link(v::WITHDRAWS, next));
    assert_eq!(found(&w), [first], "R258, R260");
}

#[test]
fn what_a_question_leaves_out() {
    let mut w = World::new();
    let [ann, age, project, next_year] = ["ann", "age", "project", "2900-01-01"].map(|name| w.named(name));
    let now = w.put(NewDatum::fact(ann, age).with(31).link(v::CLAIMED_IN, project));
    let later = NewDatum::fact(ann, age).with(32).link(v::CLAIMED_IN, project);
    let later = w.put(later.link(v::STARTS_AT, next_year));
    let at = |date: &str| {
        let reader = w.with(|s| (s.scopes, s.world_time) = (vec![Some(project)], time(date)));
        one(&reader.unwrap(), ann, age)
    };
    assert_eq!((at("2899-01-01"), at("2901-01-01")), (vec![now], vec![later]), "R288");
    let never = Id::minted(999_999).unwrap();
    let refused = w.with(|s| s.recorded_by = Some(RecordedBy::Datum(never))).err();
    assert_eq!(refused, Some(Refusal::NotHeld(never)), "R289");
    assert!(w.ask().connecting(&[], false).unwrap()[0].matches.is_empty(), "R290");
    assert!(w.ask().follow(ann, &[], None, 9).unwrap()[0].reached.is_empty(), "R291");
    let early = w.named("early");
    let new = NewView {
        name: "new".into(),
        by: Some(Who::Held(w.me)),
        include: vec![Who::Held(w.me)],
        ..Default::default()
    };
    let new = new.capture(&w.store).unwrap();
    let new = w.store.capture(&new, w.now).unwrap().ids()[0];
    let refused = w.with(|s| (s.view, s.recorded_by) = (Some(new), Some(RecordedBy::Datum(early))));
    assert_eq!(refused.err(), Some(Refusal::NotYetAView(new)), "R293");
    let refused = w.with(|s| s.view = Some(early));
    assert_eq!(refused.err(), Some(Refusal::NotAView(early)), "R293");
}

#[test]
fn what_followed_a_replaced_fact_ends_its_replacement_under_every_rule() {
    let mut w = World::new();
    let [ann, friend, bob, cat, dan] = ["ann", "friend", "bob", "cat", "dan"].map(|name| w.named(name));
    w.part(NewDatum::new().link(v::READS, friend).link(v::BY_RULE, v::EVERY));
    let first = w.put(NewDatum::fact(ann, friend).link(v::VALUE, bob));
    let second = w.put(NewDatum::fact(ann, friend).link(v::VALUE, cat).link(v::FOLLOWS, first));
    let replacement = w.put(NewDatum::fact(ann, friend).link(v::VALUE, dan).link(v::REPLACES, first));
    let leads = |w: &World, to| {
        w.ask().connecting(&[(Some(v::VALUE), to)], false).unwrap()[0]
            .matches
            .clone()
    };
    assert!(leads(&w, dan).is_empty(), "R212: it was followed");
    assert_eq!(leads(&w, cat).len(), 1, "R212");
    // A point takes in its own change, and nothing after it.
    let corrected = |by| {
        let reader = w.with(|s| s.recorded_by = Some(RecordedBy::Datum(by))).unwrap();
        let answer = reader.connecting(&[(Some(v::SUBJECT), ann)], true).unwrap();
        let seen = answer[0].matches.iter().map(|one| (one.datum, one.corrected));
        seen.collect::<Vec<_>>()
    };
    assert_eq!(corrected(first), [(first, false)], "R292");
    assert_eq!(corrected(replacement), [(first, true), (second, false)], "R292");
}

fn date(text: &str) -> i64 {
    moment::parse(text).unwrap()
}

fn at(w: &World, text: &str, thing: Id, field: Id) -> Vec<Id> {
    let reader = w.with(|s| s.world_time = Some(WorldTime::Time(date(text)))).unwrap();
    one(&reader, thing, field)
}

fn beside(thing: Id, field: Id, says: &str) -> NewDatum {
    NewDatum::fact(thing, field).with(says).link(v::ADDED_BESIDE, field)
}

fn removes(what: Id) -> NewDatum {
    NewDatum::new()
        .link(v::REMOVES, what)
        .link(v::STARTS_AT, Ref::Recording)
}

/// Who and what the tests of lines and removals are about, with days to start from.
fn people(w: &mut World) -> [Id; 5] {
    ["ann", "job", "2010-01-01", "2020-01-01", "2040-01-01"].map(|text| w.named(text))
}

#[test]
fn facts_of_different_lines_never_end_each_other() {
    let mut w = World::new();
    let [ann, job, _, y2020, _] = people(&mut w);
    // R1019, whichever is plain, has a start, or was captured last.
    let plain = |says: &str| NewDatum::fact(ann, job).with(says);
    let nurse = w.put(plain("nurse").link(v::STARTS_AT, y2020));
    let vet = w.put(beside(ann, job, "vet"));
    let cook = w.put(beside(ann, job, "cook"));
    assert_eq!(one(&w.ask(), ann, job), [nurse, vet, cook], "R1019");
    let pilot = w.put(plain("pilot").link(v::STARTS_AT, Ref::Recording));
    assert_eq!(one(&w.ask(), ann, job), [vet, cook, pilot], "R213, R1019");
    // A change and a correction stay in the line of what they name, through any number of steps.
    let happened = |fact, by| Edit::of(fact, by).meaning(Meaning::Happened);
    let wrongly = |fact, by| Edit::of(fact, by).meaning(Meaning::RecordedWrongly);
    let judge = w.edit(wrongly(vet, w.me).to("judge")).unwrap();
    let baker = w.edit(happened(judge, w.me).to("baker")).unwrap();
    assert_eq!(one(&w.ask(), ann, job), [cook, pilot, baker], "R1019");
    let clerk = w.edit(happened(pilot, w.me).to("clerk")).unwrap();
    assert_eq!(one(&w.ask(), ann, job), [cook, baker, clerk], "R1019, R1021");
}

#[test]
fn in_one_line_a_later_start_of_the_same_source_ends_an_earlier_one() {
    let mut w = World::new();
    let [ann, job, _, _, y2040] = people(&mut w);
    for first in [beside(ann, job, "nurse"), NewDatum::fact(ann, job).with("nurse")] {
        let nurse = w.put(first);
        let happened = |fact, by| Edit::of(fact, by).meaning(Meaning::Happened);
        let plan = happened(nurse, w.me).to("doctor").starting(Start::Point(y2040));
        let doctor = w.edit(plan).unwrap();
        let vet = w.edit(happened(nurse, w.me).to("vet")).unwrap();
        let surgeon = w.edit(happened(vet, w.me).to("surgeon")).unwrap();
        assert_eq!(one(&w.ask(), ann, job), [surgeon], "R1019");
        assert_eq!(at(&w, "2041-01-01", ann, job), [doctor], "R1019");
        for gone in [doctor, surgeon] {
            w.put(NewDatum::new().link(v::REMOVES, gone));
        }
        w.put(removes(vet));
        w.put(removes(nurse));
    }
    // What two sources say of one fact is a disagreement, also in one line.
    let bob = w.named("bob");
    w.part(NewDatum::new().link(v::INCLUDES, bob));
    let nurse = w.put(beside(ann, job, "nurse"));
    let mine = w
        .edit(Edit::of(nurse, w.me).to("a").meaning(Meaning::Happened))
        .unwrap();
    let his = w.edit(Edit::of(nurse, bob).to("b").meaning(Meaning::Happened)).unwrap();
    assert_eq!(one(&w.ask(), ann, job), [mine, his], "R1019");
}

#[test]
fn a_program_that_names_the_first_fact_each_time_has_one_value() {
    let mut w = World::new();
    let [ann, _, y2010, y2020, _] = people(&mut w);
    for (field, is_beside) in [("status", false), ("mood", true)] {
        let status = w.named(field);
        let mut todo = NewDatum::fact(ann, status).with("todo").link(v::STARTS_AT, y2020);
        if is_beside {
            todo = todo.link(v::ADDED_BESIDE, status);
        }
        let todo = w.put(todo);
        for says in ["doing", "review", "done"] {
            let edit = Edit::of(todo, w.me).meaning(Meaning::Happened).to(says);
            let new = w.edit(edit).unwrap();
            assert_eq!(one(&w.ask(), ann, status), [new], "R1021: {says}");
        }
        // One from an earlier time holds until the one after it starts.
        let early = Edit::of(todo, w.me).meaning(Meaning::Happened).to("early");
        let early = w.edit(early.starting(Start::Point(y2010))).unwrap();
        assert_eq!(at(&w, "2021-01-01", ann, status), [early], "R1021");
        let held = one(&w.ask(), ann, status);
        assert!(held.len() == 1 && held != [early], "R1021: {held:?}");
    }
}

#[test]
fn a_change_from_before_an_earlier_value_holds() {
    let mut w = World::new();
    let [ann, _, y2010, y2020, _] = people(&mut w);
    for (field, is_beside) in [("job", false), ("role", true)] {
        let job = w.named(field);
        let mut nurse = NewDatum::fact(ann, job).with("nurse").link(v::STARTS_AT, y2020);
        if is_beside {
            nurse = nurse.link(v::ADDED_BESIDE, job);
        }
        let nurse = w.put(nurse);
        let boss = w
            .edit(Edit::of(nurse, w.me).meaning(Meaning::Happened).to("boss"))
            .unwrap();
        let cook = Edit::of(boss, w.me).meaning(Meaning::Happened).to("cook");
        let cook = w.edit(cook.starting(Start::Point(y2010))).unwrap();
        assert_eq!(one(&w.ask(), ann, job), [cook], "R1036");
        assert_eq!(at(&w, "2021-01-01", ann, job), [cook], "R1036");
        let follows: Vec<Id> = w.store.find(cook).unwrap().unwrap().all(v::FOLLOWS).collect();
        assert_eq!(follows, [boss, nurse], "R1036");
    }
}

#[test]
fn whatever_is_changed_in_whatever_order_one_value_holds() {
    // A simple series of numbers, the same in every run.
    let mut seed = 1u64;
    let mut pick = |below: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as usize % below
    };
    let days = ["2012-01-01", "2016-01-01", "2020-01-01", "2032-01-01", "2036-01-01"];
    for round in 0..300 {
        let mut w = World::new();
        let [ann, job, ..] = people(&mut w);
        let points = days.map(|day| w.named(day));
        let mut first = NewDatum::fact(ann, job).with("0");
        if round % 2 == 0 {
            first = first.link(v::ADDED_BESIDE, job);
        }
        let mut story = vec![];
        let mut earliest = i64::MIN;
        if pick(3) > 0 {
            let day = pick(3);
            first = first.link(v::STARTS_AT, points[day]);
            earliest = date(days[day]);
            story.push((0, Some(day)));
        }
        let mut facts = vec![w.put(first)];
        for says in 1..=1 + pick(5) {
            // Any of them can be named, also one that was changed long ago.
            let named = pick(facts.len());
            let mut edit = Edit::of(facts[named], w.me).meaning(Meaning::Happened);
            let day = Some(pick(8)).filter(|day| *day < days.len());
            if let Some(day) = day {
                edit = edit.starting(Start::Point(points[day]));
                earliest = earliest.min(date(days[day]));
            }
            facts.push(w.edit(edit.to(says as i64)).unwrap());
            story.push((named, day));
        }
        for asked in ["2013-01-01", "2017-01-01", "2021-01-01", "2033-01-01", "2037-01-01"] {
            let held = at(&w, asked, ann, job);
            let least = usize::from(date(asked) >= earliest);
            assert!(
                (least..=1).contains(&held.len()),
                "R1021, R1036: {held:?} hold at {asked}: {story:?}, {facts:?}"
            );
        }
        assert_eq!(one(&w.ask(), ann, job).len(), 1, "R1021, R1036: {story:?}");
    }
}

#[test]
fn a_change_ends_only_the_fact_that_it_names() {
    let mut w = World::new();
    let [ann, pet, y2010, y2020, _] = people(&mut w);
    let both = ["cat", "dog"].map(|says| NewDatum::fact(ann, pet).with(says));
    let ids = w.by(w.me, both.to_vec());
    let is_beside = |w: &World, id: Id| w.store.find(id).unwrap().unwrap().one(v::ADDED_BESIDE).is_some();
    let happened = |fact, by| Edit::of(fact, by).meaning(Meaning::Happened);
    let eel = w.edit(happened(ids[0], w.me).to("eel")).unwrap();
    assert_eq!(one(&w.ask(), ann, pet), [ids[1], eel], "R1021");
    assert!(is_beside(&w, eel), "R1021");
    // With no other there, the change is what it was in 0.1.0.
    let bob = w.named("bob");
    w.part(NewDatum::new().link(v::INCLUDES, bob));
    let size = w.named("size");
    let small = w.put(NewDatum::fact(ann, size).with("s").link(v::STARTS_AT, y2020));
    let large = w.edit(happened(small, w.me).to("l")).unwrap();
    assert!(!is_beside(&w, large), "R1021");
    // From before the start of what it follows, it would be ended by that.
    let medium = happened(large, w.me).to("m").starting(Start::Point(y2010));
    let medium = w.edit(medium).unwrap();
    assert!(is_beside(&w, medium), "R1021");
    assert_eq!(one(&w.ask(), ann, size), [medium], "R1021");
}

#[test]
fn a_removal_ends_a_fact_from_its_start_on() {
    let mut w = World::new();
    let [ann, job, y2010, y2020, y2040] = people(&mut w);
    let nurse = w.put(NewDatum::fact(ann, job).with("nurse").link(v::STARTS_AT, y2010));
    let doctor = w.put(NewDatum::fact(ann, job).with("doctor").link(v::STARTS_AT, y2020));
    let before = w.store.last().unwrap().unwrap().id;
    let removal = w.put(removes(doctor));
    // What gave way to it stays ended, and the past answers as before.
    assert_eq!(one(&w.ask(), ann, job), [], "R1032");
    assert_eq!(at(&w, "2021-01-01", ann, job), [doctor], "R1032");
    assert_eq!(at(&w, "2015-01-01", ann, job), [nurse], "R1032");
    let then = w.with(|s| s.recorded_by = Some(RecordedBy::Datum(before))).unwrap();
    assert_eq!(one(&then, ann, job), [doctor], "R1032");
    let found = w.ask().connecting(&[(Some(v::SUBJECT), ann)], false).unwrap();
    assert_eq!(found[0].matches, [], "R1032");
    let found = w.ask().connecting(&[(Some(v::SUBJECT), ann)], true).unwrap();
    assert_eq!(found[0].matches.len(), 1, "R1035");
    assert_eq!(
        (found[0].matches[0].corrected, &found[0].matches[0].removed_by),
        (false, &vec![removal])
    );
    // Withdrawn, it ended nothing. Removed itself, it ends the fact only until then.
    let undo = w.put(NewDatum::new().link(v::WITHDRAWS, removal));
    assert_eq!(one(&w.ask(), ann, job), [doctor], "R1032");
    w.put(NewDatum::new().link(v::WITHDRAWS, undo));
    assert_eq!(one(&w.ask(), ann, job), [], "R1032");
    w.put(NewDatum::new().link(v::REMOVES, removal).link(v::STARTS_AT, y2040));
    assert_eq!(one(&w.ask(), ann, job), [], "R1032");
    assert_eq!(at(&w, "2041-01-01", ann, job), [doctor], "R1032");
}

#[test]
fn a_removal_counts_by_who_captured_it_and_stays_through_a_correction() {
    let mut w = World::new();
    let [ann, job, ..] = people(&mut w);
    let bob = w.named("bob");
    let nurse = w.put(beside(ann, job, "nurse"));
    w.by(bob, vec![removes(nurse)]);
    assert_eq!(one(&w.ask(), ann, job), [nurse], "R1032");
    let every = w.with(|s| s.whose = Whose::Every).unwrap();
    assert_eq!(one(&every, ann, job), [], "R1032");
    w.part(NewDatum::new().link(v::INCLUDES, bob));
    assert_eq!(one(&w.ask(), ann, job), [], "R1032");
    // The right words of a fact that is gone do not bring it back.
    let fixed = w.put(NewDatum::fact(ann, job).with("a nurse").link(v::REPLACES, nurse));
    assert_eq!(one(&w.ask(), ann, job), [], "R1032");
    let state = &w.ask().field(ann, job).unwrap()[0];
    let others = w.ask().others(ann, state).unwrap().facts;
    let told: Vec<_> = others
        .iter()
        .map(|one| (one.fact.id, one.corrected_by.len(), one.removed_by.len()))
        .collect();
    assert_eq!(told, [(nurse, 1, 0), (fixed, 0, 1)], "R1033");
    // An edit of it is refused, because who edits did not see the removal.
    let edit = Edit::of(fixed, w.me).to("vet").meaning(Meaning::Happened);
    assert_eq!(w.edit(edit), Err(CaptureRefusal::Removed(fixed)), "R1034");
    // A removal names what was there before it.
    let capture = Capture {
        datums: vec![beside(ann, job, "x"), NewDatum::new().link(v::REMOVES, Ref::New(0))],
        by: Some(w.me.into()),
        ..Default::default()
    };
    let refused = w.store.capture(&capture, w.now);
    assert_eq!(refused, Err(CaptureRefusal::CorrectsItsOwnCapture(1)), "R120");
}

#[test]
fn a_plan_that_was_cancelled_ends_nothing() {
    let mut w = World::new();
    let [ann, job, _, _, y2040] = people(&mut w);
    let nurse = w.put(NewDatum::fact(ann, job).with("nurse"));
    for follows in [false, true] {
        let mut plan = NewDatum::fact(ann, job).with("doctor").link(v::STARTS_AT, y2040);
        if follows {
            plan = plan.link(v::FOLLOWS, nurse);
        }
        let plan = w.put(plan);
        assert_eq!(at(&w, "2041-01-01", ann, job), [plan], "R213");
        w.put(removes(plan));
        assert_eq!(at(&w, "2041-01-01", ann, job), [nurse], "R1032");
    }
}

#[test]
fn a_removal_holds_under_every_rule_and_in_a_story() {
    let mut w = World::new();
    let [ann, job, ..] = people(&mut w);
    let sum = w.named("sum");
    w.part(NewDatum::new().link(v::READS, job).link(v::BY_RULE, v::EVERY));
    w.part(NewDatum::new().link(v::READS, sum).link(v::BY_RULE, v::SUM));
    let nurse = w.put(NewDatum::fact(ann, job).with("nurse"));
    w.put(removes(nurse));
    assert_eq!(one(&w.ask(), ann, job), [], "R1032");
    let [two, three] = [2, 3].map(|says| w.put(NewDatum::fact(ann, sum).with(says)));
    w.put(removes(two));
    let total = w.ask().field(ann, sum).unwrap()[0].clone();
    assert_eq!(
        (total.reading, total.summed),
        (Reading::Total(Content::Whole(3)), vec![three]),
        "R1032"
    );
    // In a story the start of the removal is a point of its timeline. A date is none there, so it removes nothing.
    let (story, chapters) = w.story("s", 5);
    let arms = w.named("arms");
    let two = w.put(NewDatum::fact(ann, arms).with(2).link(v::CLAIMED_IN, story));
    let in_story = |w: &World, chapter: usize| {
        let point = Some(WorldTime::Point(chapters[chapter - 1]));
        one(
            &w.with(|s| (s.scopes, s.world_time) = (vec![Some(story)], point))
                .unwrap(),
            ann,
            arms,
        )
    };
    w.put(removes(two));
    assert_eq!(in_story(&w, 5), [two], "R1032");
    w.put(NewDatum::new().link(v::REMOVES, two).link(v::STARTS_AT, chapters[2]));
    assert_eq!((in_story(&w, 2), in_story(&w, 3)), (vec![two], vec![]), "R1032");
}

#[test]
fn anything_that_connects_can_be_removed() {
    let mut w = World::new();
    let [ann, set, ..] = people(&mut w);
    let place = w.put(NewDatum::new().link(v::MEMBER, ann).link(v::SET, set));
    let text = w.named("the-ann");
    let alias = w.put(NewDatum::new().link(v::ALIAS, text).link(v::OF, ann));
    assert_eq!(w.ask().by_alias("the-ann").unwrap(), [ann]);
    for one in [place, alias] {
        w.put(removes(one));
    }
    assert_eq!(w.ask().members(set).unwrap()[0].members, [], "R1032");
    assert_eq!(w.ask().by_alias("the-ann").unwrap(), [], "R1032");
}

#[test]
fn what_became_of_each_fact_is_told() {
    let mut w = World::new();
    let [ann, job, y2010, y2020, y2040] = people(&mut w);
    let fact = |says: &str, starts: Id| NewDatum::fact(ann, job).with(says).link(v::STARTS_AT, starts);
    let first = w.put(fact("a", y2010));
    let second = w.put(fact("b", y2020));
    let ended = w.put(beside(ann, job, "c").link(v::ENDS_AT, y2020));
    let plan = w.put(fact("d", y2040));
    let wrong = w.put(beside(ann, job, "e"));
    let right = w
        .edit(Edit::of(wrong, w.me).to("f").meaning(Meaning::RecordedWrongly))
        .unwrap();
    let gone = w.put(beside(ann, job, "g"));
    let removal = w.put(removes(gone));
    let reader = w.ask();
    let state = &reader.field(ann, job).unwrap()[0];
    assert_eq!(facts(state), [second, right], "R1033");
    let others = reader.others(ann, state).unwrap();
    assert!(!others.history_dropped);
    let told: Vec<_> = others
        .facts
        .iter()
        .map(|one| {
            let by = [&one.corrected_by, &one.removed_by, &one.ended_by].map(|by| by.clone());
            (one.fact.id, by, one.starts_later)
        })
        .collect();
    assert_eq!(
        told,
        [
            (first, [vec![], vec![], vec![second]], false),
            (ended, [vec![], vec![], vec![]], false),
            (plan, [vec![], vec![], vec![]], true),
            (wrong, [vec![right], vec![], vec![]], false),
            (gone, [vec![], vec![removal], vec![]], false),
        ],
        "R1033"
    );
}

#[test]
fn a_removal_that_is_over_leaves_what_ended_the_fact_meanwhile() {
    let mut w = World::new();
    let [ann, job, y2010, y2020, _] = people(&mut w);
    let nurse = w.put(NewDatum::fact(ann, job).with("nurse").link(v::STARTS_AT, y2010));
    let removal = w.put(NewDatum::new().link(v::REMOVES, nurse).link(v::STARTS_AT, y2010));
    w.put(NewDatum::new().link(v::REMOVES, removal).link(v::STARTS_AT, y2020));
    let vet = w.put(NewDatum::fact(ann, job).with("vet").link(v::FOLLOWS, nurse));
    let reader = w.ask();
    let state = &reader.field(ann, job).unwrap()[0];
    assert_eq!(facts(state), [vet]);
    let other = reader.others(ann, state).unwrap().facts.remove(0);
    assert_eq!((other.removed_by, other.ended_by), (vec![], vec![vet]), "R1033");
}

#[test]
fn removals_that_remove_each_other_in_a_circle_have_an_answer() {
    let mut w = World::new();
    let [ann, job, ..] = people(&mut w);
    // The smallest: one that removes what it replaced, and so itself.
    let nurse = w.named("nurse");
    let own = w.put(NewDatum::new().link(v::REMOVES, nurse).link(v::REPLACES, nurse));
    let found = w.ask().connecting(&[(Some(v::REMOVES), nurse)], true).unwrap();
    assert_eq!((found[0].matches.len(), found[0].matches[0].datum), (1, own), "R1032");
    assert_eq!(found[0].matches[0].removed_by, [], "R1032");
    // One that takes back a removal, and replaces what was removed.
    let cook = w.put(NewDatum::fact(ann, job).with("cook"));
    let removal = w.put(NewDatum::new().link(v::REMOVES, cook));
    let vet = NewDatum::fact(ann, job).with("vet").link(v::REPLACES, cook);
    let vet = w.put(vet.link(v::REMOVES, removal));
    let removed = |w: &World, id| w.ask().what_removed(id, None).unwrap();
    assert_eq!(one(&w.ask(), ann, job), [vet], "R1032");
    assert_eq!((removed(&w, vet), removed(&w, removal)), (vec![], vec![vet]), "R1032");
    // What is outside of the circle removes as ever.
    let last = w.put(NewDatum::new().link(v::REMOVES, vet));
    assert_eq!(one(&w.ask(), ann, job), [], "R1032");
    assert_eq!((removed(&w, vet), removed(&w, removal)), (vec![last], vec![]), "R1032");
    // So it is also when something else removes one of a circle of three.
    let nurse = w.put(NewDatum::fact(ann, job).with("nurse"));
    let one_of = w.put(NewDatum::new().link(v::REMOVES, nurse));
    let two = w.put(NewDatum::new().link(v::REMOVES, one_of));
    let three = NewDatum::fact(ann, job).with("clerk").link(v::REPLACES, nurse);
    let three = w.put(three.link(v::REMOVES, two));
    assert_eq!(removed(&w, one_of), [], "R1032");
    let other = w.put(NewDatum::new().link(v::REMOVES, two));
    assert_eq!(
        (removed(&w, two), removed(&w, three)),
        (vec![three, other], vec![]),
        "R1032"
    );
    assert_eq!(one(&w.ask(), ann, job), [three], "R1032");
    w.put(removes(three));
    // Without a circle, one that replaced what was removed is removed with it.
    let first = w.put(NewDatum::new().link(v::REMOVES, last));
    w.put(NewDatum::new().link(v::REMOVES, first));
    let again = w.put(NewDatum::new().link(v::REPLACES, first));
    assert_eq!(removed(&w, again).len(), 1, "R1032");
    assert_eq!(one(&w.ask(), ann, job), [], "R1032");
}

#[test]
fn the_text_of_a_removal_that_was_taken_back_can_be_corrected() {
    let mut w = World::new();
    let [ann, job, ..] = people(&mut w);
    let cook = w.put(NewDatum::fact(ann, job).with("cook"));
    let removal = w.put(removes(cook).with("she left"));
    let vet = NewDatum::fact(ann, job).with("vet").link(v::REPLACES, cook);
    let vet = w.put(vet.link(v::REMOVES, removal));
    assert_eq!(one(&w.ask(), ann, job), [vet], "R1032");
    // It removes the same as before, and is no later removal than it was.
    let corrected = w.put(NewDatum::saying("she left in May").link(v::REPLACES, removal));
    assert_eq!(one(&w.ask(), ann, job), [vet], "R1032");
    assert_eq!(w.ask().what_removed(corrected, None).unwrap(), [vet], "R1032");
    // One that says itself what it removes is a new one.
    w.put(removes(cook).link(v::REPLACES, corrected));
    assert_eq!(one(&w.ask(), ann, job), [], "R1032");
}

#[test]
fn a_datum_that_replaced_several_is_removed_with_each_of_them() {
    for which in 0..3 {
        let mut w = World::new();
        let [ann, job, ..] = people(&mut w);
        let first = w.put(beside(ann, job, "cook"));
        let second = w.put(beside(ann, job, "chef"));
        let third = w.put(beside(ann, job, "baker").link(v::REPLACES, second));
        let both = NewDatum::fact(ann, job).with("head cook");
        let both = w.put(both.link(v::REPLACES, first).link(v::REPLACES, third));
        assert_eq!(one(&w.ask(), ann, job), [both]);
        let removal = w.put(removes([first, second, third][which]));
        assert_eq!(one(&w.ask(), ann, job), [], "R1032");
        assert_eq!(w.ask().what_removed(both, None).unwrap(), [removal], "R1032");
    }
}

/// What a datum of a short history names, by the place of each in it.
#[derive(Clone, Debug, Default)]
struct Named {
    replaces: Vec<usize>,
    removes: Option<usize>,
}

/// Which removals are in effect for each datum, written from the words of R1032 and not from the code.
fn removed_by_the_words(all: &[Named]) -> Vec<Vec<usize>> {
    let count = all.len();
    // Each names only earlier ones, so one pass is enough for what goes through any number of steps.
    let (mut stands_for, mut says): (Vec<Vec<usize>>, Vec<Vec<usize>>) = (vec![], vec![]);
    for (at, one) in all.iter().enumerate() {
        let mut own: Vec<usize> = vec![at];
        own.extend(one.replaces.iter().flat_map(|old| stands_for[*old].clone()));
        // The datums that say what this one removes.
        let said: Vec<usize> = match one.removes {
            Some(_) => vec![at],
            None => one.replaces.iter().flat_map(|old| says[*old].clone()).collect(),
        };
        stands_for.push(own);
        says.push(said);
    }
    let is_corrected = |at: usize| all.iter().any(|one| one.replaces.contains(&at));
    let removes = |by: usize, what: usize| {
        let mut named = says[by].iter().filter_map(|one| all[*one].removes);
        !is_corrected(by) && named.any(|named| stands_for[what].contains(&named))
    };
    // What each removes, itself or through others.
    let row = |by: usize| (0..count).map(|what| removes(by, what)).collect();
    let mut leads: Vec<Vec<bool>> = (0..count).map(row).collect();
    for through in 0..count {
        let further = leads[through].clone();
        for row in leads.iter_mut().filter(|row| row[through]) {
            row.iter_mut().zip(&further).for_each(|(one, more)| *one |= *more);
        }
    }
    let place = |at: usize| (says[at].iter().max().copied().unwrap_or(at), at);
    let counts = |by: usize, what: usize| {
        let is_circle = by == what || leads[by][what] && leads[what][by];
        removes(by, what) && (!is_circle || place(by) > place(what))
    };
    fn in_effect(what: usize, count: usize, counts: &dyn Fn(usize, usize) -> bool) -> Vec<usize> {
        let is_removed = |by: &usize| !in_effect(*by, count, counts).is_empty();
        (0..count).filter(|by| counts(*by, what) && !is_removed(by)).collect()
    }
    (0..count).map(|what| in_effect(what, count, &counts)).collect()
}

/// Every history of so many datums, each of which replaces up to two earlier ones and removes up to one.
fn short_histories(count: usize) -> Vec<Vec<Named>> {
    let mut all = vec![vec![]];
    for at in 0..count {
        let mut replaces = vec![vec![]];
        replaces.extend((0..at).map(|one| vec![one]));
        replaces.extend((0..at).flat_map(|one| (0..at).filter(move |two| *two != one).map(move |two| vec![one, two])));
        let removes: Vec<Option<usize>> = (0..at).map(Some).chain([None]).collect();
        let mut longer = vec![];
        for history in &all {
            for replaces in &replaces {
                for removes in &removes {
                    let (replaces, removes) = (replaces.clone(), *removes);
                    longer.push([&history[..], &[Named { replaces, removes }]].concat());
                }
            }
        }
        all = longer;
    }
    all
}

#[test]
fn every_short_history_of_removals_is_read_by_the_words() {
    let deep = std::env::var("HISTORIES_DEEP").map_or(4, |deep| deep.parse().unwrap());
    let histories = short_histories(deep);
    assert!(histories.len() > 1000);
    println!("{} histories", histories.len());
    for history in histories {
        let mut w = World::new();
        let mut ids: Vec<Id> = vec![];
        for named in &history {
            let mut datum = NewDatum::saying("said");
            for replaced in &named.replaces {
                datum = datum.link(v::REPLACES, ids[*replaced]);
            }
            if let Some(removed) = named.removes {
                datum = datum.link(v::REMOVES, ids[removed]);
            }
            ids.push(w.put(datum));
        }
        let reader = w.ask();
        for (at, by) in removed_by_the_words(&history).into_iter().enumerate() {
            let mut found = reader.what_removed(ids[at], None).unwrap();
            found.sort_unstable();
            let by: Vec<Id> = by.into_iter().map(|by| ids[by]).collect();
            assert_eq!(found, by, "R1032: {at} of {history:?}");
        }
    }
}

#[test]
fn a_state_says_whether_a_rule_is_set() {
    let mut w = World::new();
    let [ann, job, ..] = people(&mut w);
    assert!(!w.ask().schema().sets_rule(job), "R1020");
    assert!(
        !w.ask().schema().sets_rule(v::MENTIONS),
        "R1020: a rule of DNA is no rule of the view"
    );
    w.part(NewDatum::new().link(v::READS, job).link(v::BY_RULE, v::CURRENT));
    assert!(w.ask().schema().sets_rule(job), "R1020");
    let _ = ann;
}

#[test]
fn a_merge_and_its_end_leave_lines_and_removals_as_they_are() {
    let mut w = World::new();
    let [ann, job, ..] = people(&mut w);
    let anna = w.named("anna");
    let nurse = w.put(beside(ann, job, "nurse"));
    let vet = w.put(beside(anna, job, "vet"));
    let cook = w.put(NewDatum::fact(anna, job).with("cook"));
    let merge = w.put(NewDatum::new().link(v::DUPLICATE, anna).link(v::OF, ann));
    for thing in [ann, anna] {
        assert_eq!(one(&w.ask(), thing, job), [nurse, vet, cook], "R1019");
    }
    w.put(removes(vet));
    for thing in [ann, anna] {
        assert_eq!(one(&w.ask(), thing, job), [nurse, cook], "R1032");
    }
    w.put(NewDatum::new().link(v::WITHDRAWS, merge));
    assert_eq!(
        (one(&w.ask(), ann, job), one(&w.ask(), anna, job)),
        (vec![nurse], vec![cook]),
        "R1032"
    );
}
