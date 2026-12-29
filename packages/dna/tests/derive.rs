//! The criteria of `.agents/spec/store/derive`, by number.

use proptest::prelude::*;

use dna::{
    ask::*,
    capture::*,
    datum::{vocabulary as v, *},
    derive::*,
    forget,
    memory::Memory,
    store::Store,
};

const NOW: i64 = 1_800_000_000_000_000;
const DAY: i64 = 86_400_000_000;

struct World {
    store: Memory,
    view: Id,
    me: Id,
    now: i64,
}

fn read(of: Id) -> NewDatum {
    NewDatum::new().link(v::OF, of)
}

impl World {
    fn new() -> Self {
        Self::with(|_| {})
    }

    fn with(change: impl FnOnce(&mut NewView)) -> Self {
        let mut store = Memory::default();
        let mut new_view = NewView {
            name: "work".into(),
            by: Some(Who::Named("me".into())),
            include: vec![Who::Named("me".into())],
            ..Default::default()
        };
        change(&mut new_view);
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
            view: Some(self.view),
            ..Default::default()
        };
        self.now += 1_000_000;
        self.store.capture(&capture, self.now).unwrap().ids()
    }

    fn put(&mut self, datum: NewDatum) -> Id {
        self.by(self.me, vec![datum])[0]
    }

    fn named(&mut self, name: &str) -> Id {
        self.put(NewDatum::saying(name))
    }

    fn fact(&mut self, thing: Id, field: Id, says: i64) -> Id {
        self.put(NewDatum::fact(thing, field).with(says))
    }

    /// A conclusion that rests on these.
    fn answer(&mut self, sources: &[Id]) -> Id {
        self.put(derived(sources))
    }

    fn withdraw(&mut self, what: Id) -> Id {
        self.put(NewDatum::new().link(v::WITHDRAWS, what))
    }

    fn point(&self) -> Id {
        self.store.last().unwrap().unwrap().id
    }

    fn settings(&self) -> Settings {
        Settings::of(self.view, self.now)
    }

    fn report_with(&self, answer: Id, change: impl FnOnce(&mut Settings)) -> Result<Report, FreshRefusal> {
        let mut settings = self.settings();
        change(&mut settings);
        let reader = Reader::new(&self.store, &settings)?;
        Judge::new(&reader)?.report(answer)
    }

    fn report(&self, answer: Id) -> Report {
        self.report_with(answer, |_| {}).unwrap()
    }

    fn state(&self, answer: Id) -> State {
        self.report(answer).state
    }

    /// The only reason, without what differs.
    fn why(&self, answer: Id) -> Cause {
        let report = self.report(answer);
        assert_eq!(report.because.len(), 1, "{report:?}");
        report.because[0].cause
    }

    fn derived(&self, wanted: Wanted) -> Derived {
        let reader = Reader::new(&self.store, &self.settings()).unwrap();
        Judge::new(&reader).unwrap().derived(&wanted).unwrap()
    }

    fn found(&self, from: Option<&[Id]>) -> Vec<Id> {
        let found = self.derived(all(from));
        assert_eq!(found.next, None);
        found.reports.iter().map(|report| report.answer).collect()
    }

    fn erase(&mut self, datum: Id) {
        let request = forget::Request {
            datums: vec![datum],
            fields: vec![],
            by: self.me,
            why: None,
            what: Default::default(),
            view: None,
        };
        self.now += 1_000_000;
        self.store.erase(&request, self.now).unwrap();
    }
}

fn derived(sources: &[Id]) -> NewDatum {
    let answer = NewDatum::saying("a conclusion");
    sources
        .iter()
        .fold(answer, |answer, id| answer.link(v::DERIVED_FROM, *id))
}

fn all(from: Option<&[Id]>) -> Wanted {
    Wanted {
        from: from.map(<[Id]>::to_vec),
        states: vec![],
        after: None,
        most: 100,
    }
}

use State::{Fresh, Stale, Unknown};

#[test]
fn an_answer_is_stale_once_a_fact_it_rests_on_is_corrected() {
    let mut w = World::new();
    let (ann, age) = (w.named("ann"), w.named("age"));
    let fact = w.fact(ann, age, 30);
    let answer = w.answer(&[fact]);
    assert_eq!(
        w.report(answer),
        Report {
            answer,
            state: Fresh,
            because: vec![]
        },
        "R800"
    );

    let new = w.put(NewDatum::fact(ann, age).with(31).link(v::REPLACES, fact));
    let reason = Reason {
        source: fact,
        cause: Cause::Corrected,
        was: vec![fact],
        now: vec![new],
        totals: vec![],
    };
    assert_eq!(
        w.report(answer),
        Report {
            answer,
            state: Stale,
            because: vec![reason]
        },
        "R801 R822"
    );
    // The correction taken back.
    w.withdraw(new);
    assert_eq!(w.state(answer), Fresh, "R837");
}

#[test]
fn a_correction_made_while_its_author_was_thinking_is_noticed() {
    let mut w = World::new();
    let (ann, age) = (w.named("ann"), w.named("age"));
    let fact = w.fact(ann, age, 30);
    let before = w.point();
    w.withdraw(fact);
    let after = w.point();
    let careless = w.answer(&[fact]);
    assert_eq!(w.why(careless), Cause::Corrected, "R801");
    let careful = w.put(derived(&[fact]).link(v::SEEN_AT, before));
    assert_eq!(w.why(careful), Cause::Corrected, "R801");
    let knowing = w.put(derived(&[fact]).link(v::SEEN_AT, after));
    assert_eq!(w.state(knowing), Fresh, "R801: about what was withdrawn");

    // One capture that corrects its own source.
    let fact = w.fact(ann, age, 31);
    let both = vec![derived(&[fact]), NewDatum::new().link(v::WITHDRAWS, fact)];
    let answer = w.by(w.me, both)[0];
    assert_eq!(w.why(answer), Cause::Corrected, "R801");
}

#[test]
fn a_fact_that_another_one_ended_makes_an_answer_stale() {
    let mut w = World::new();
    let (issue, state) = (w.named("issue"), w.named("state"));
    let open = w.put(NewDatum::fact(issue, state).with("open"));
    let (note, before) = (w.answer(&[open]), w.point());
    let closed = w.put(NewDatum::fact(issue, state).with("closed"));
    let reason = Reason {
        source: open,
        cause: Cause::Changed,
        was: vec![open],
        now: vec![closed],
        totals: vec![],
    };
    assert_eq!(w.report(note).because, [reason], "R802");

    let late = w.answer(&[open]);
    assert_eq!(w.why(late), Cause::CannotTell(Why::EndedBefore), "R820");
    assert_eq!(w.state(late), Unknown, "R820");
    let at = w.point();
    let history = w.put(derived(&[open]).link(v::SEEN_AT, at));
    assert_eq!(w.state(history), Fresh, "R820");
    let slow = w.put(derived(&[open]).link(v::SEEN_AT, before));
    assert_eq!(
        w.state(slow),
        Stale,
        "R802: it ended between the moment read and the capture"
    );
}

#[test]
fn every_and_a_sum_have_their_own_ends() {
    let mut w = World::new();
    let (ann, trips, hours) = (w.named("ann"), w.named("trips"), w.named("hours"));
    for (field, rule) in [(trips, v::EVERY), (hours, v::SUM)] {
        w.put(
            NewDatum::new()
                .link(v::VIEW, w.view)
                .link(v::READS, field)
                .link(v::BY_RULE, rule),
        );
    }
    let end = w.put(NewDatum::saying(moment::format(w.now + DAY).as_str()));
    let trip = w.put(NewDatum::fact(ann, trips).with(1).link(v::ENDS_AT, end));
    let hour = w.put(NewDatum::fact(ann, hours).with(2).link(v::ENDS_AT, end));
    let (on_trip, on_hour) = (w.answer(&[trip]), w.answer(&[hour]));
    let total = w.put(read(ann).link(v::PART, hours));
    let on_total = w.answer(&[total]);
    for answer in [on_trip, on_hour, on_total] {
        assert_eq!(w.state(answer), Fresh);
    }
    w.fact(ann, trips, 5);
    assert_eq!(w.state(on_hour), Fresh);
    w.now += 2 * DAY;
    assert_eq!((w.state(on_trip), w.state(on_hour)), (Fresh, Stale), "R802");
    assert_eq!(w.state(on_total), Stale, "R808 R837: another total");
}

#[test]
fn a_stale_answer_about_a_sum_says_what_changed() {
    let mut w = World::new();
    let (ann, hours) = (w.named("ann"), w.named("hours"));
    let rule = NewDatum::new().link(v::VIEW, w.view).link(v::READS, hours);
    w.put(rule.link(v::BY_RULE, v::SUM));
    let (three, four) = (w.fact(ann, hours, 3), w.fact(ann, hours, 4));
    let total = w.put(read(ann).link(v::PART, hours));
    let [on_fact, on_total, on_ann] = [four, total, ann].map(|source| w.answer(&[source]));
    let five = w.put(NewDatum::fact(ann, hours).with(5).link(v::REPLACES, four));

    let fact = &w.report(on_fact).because[0];
    assert_eq!((&fact.was, &fact.now), (&vec![four], &vec![three, five]), "R802");
    for answer in [on_total, on_ann] {
        let reason = &w.report(answer).because[0];
        assert_eq!((&reason.was, &reason.now), (&vec![four], &vec![five]), "R822");
        let told = OtherTotal {
            thing: ann,
            scope: None,
            field: hours,
            was: Some(7.into()),
            now: Some(8.into()),
        };
        assert_eq!(reason.totals, [told], "R822");
    }
    // Another fact and the same total: the source gives what it gave (K41).
    let again = w.answer(&[total]);
    w.put(NewDatum::fact(ann, hours).with(5).link(v::REPLACES, five));
    assert_eq!(w.state(again), Fresh, "R800");
}

#[test]
fn an_answer_about_a_sum_is_judged_by_each_of_its_facts() {
    let mut w = World::new();
    let [ann, bob, hours] = ["ann", "bob", "hours"].map(|name| w.named(name));
    let reads = |w: &World, rule| {
        let part = NewDatum::new().link(v::VIEW, w.view).link(v::READS, hours);
        part.link(v::BY_RULE, rule)
    };
    let sum = w.put(reads(&w, v::SUM));
    let (three, _) = (w.fact(ann, hours, 3), w.fact(ann, hours, 4));
    w.fact(bob, hours, 4);
    let of_both = w.put(read(ann).link(v::OF, bob).link(v::PART, hours));
    let of_ann = w.put(read(ann).link(v::PART, hours));
    let on_both = w.answer(&[of_both]);
    let ten = w.fact(ann, hours, 10);
    let reason = &w.report(on_both).because[0];
    assert_eq!((&reason.was, &reason.now), (&vec![], &vec![ten]), "R822");
    let [total] = &reason.totals[..] else {
        panic!("{reason:?}")
    };
    assert_eq!(
        (total.thing, &total.was, &total.now),
        (ann, &Some(7.into()), &Some(17.into())),
        "R822"
    );

    // What was worked out from Ann is no news about her (R812).
    let on_ann = w.answer(&[ann]);
    w.put(derived(&[ann]).link(v::SUBJECT, ann).link(v::FIELD, hours));
    assert_eq!(w.state(on_ann), Fresh, "R812");

    let answers = [w.answer(&[of_ann]), w.answer(&[ann])];
    assert_eq!(answers.map(|answer| w.state(answer)), [Fresh, Fresh]);
    w.erase(three);
    assert_eq!(answers.map(|answer| w.state(answer)), [Stale, Stale], "R803");

    // Read by another rule, each fact is given itself.
    let bobs = w.put(read(bob).link(v::PART, hours));
    let on_bob = w.answer(&[bobs]);
    let more = w.fact(bob, hours, 1);
    w.withdraw(sum);
    let reason = &w.report(on_bob).because[0];
    assert!(reason.now.contains(&more), "R822: {reason:?}");
    assert_eq!(reason.totals[0].now, None, "R822");
}

#[test]
fn a_reading_that_is_a_stale_answer_makes_what_rests_on_it_stale() {
    let mut w = World::new();
    let (ann, age, home) = (w.named("ann"), w.named("age"), w.named("home"));
    let fact = w.fact(ann, age, 30);
    w.fact(ann, home, 1);
    let reading = w.put(read(ann).link(v::PART, home).link(v::DERIVED_FROM, fact));
    let answer = w.answer(&[reading]);
    assert_eq!(w.state(answer), Fresh);
    w.withdraw(fact);
    assert_eq!(w.why(answer), Cause::Derived(Stale), "R810");
}

#[test]
fn erasing_reaches_what_was_derived() {
    let mut w = World::new();
    let (ann, home, rome) = (w.named("ann"), w.named("home"), w.named("rome"));
    let fact = w.put(NewDatum::fact(ann, home).link(v::VALUE, rome));
    let (on_fact, on_ann) = (w.answer(&[fact]), w.answer(&[ann]));
    w.erase(rome);
    assert_eq!(
        (w.why(on_fact), w.why(on_ann)),
        (Cause::Erased, Cause::Erased),
        "R803: the value"
    );
    let after = w.point();
    let later = w.put(derived(&[ann]).link(v::SEEN_AT, after));
    assert_eq!(w.state(later), Fresh, "R803");

    let secret = w.named("secret");
    w.erase(secret);
    let gone = w.point();
    let careless = w.answer(&[secret]);
    assert_eq!(w.why(careless), Cause::Erased, "R803: erased before the capture");
    let knowing = w.put(derived(&[secret]).link(v::SEEN_AT, gone));
    assert_eq!(w.state(knowing), Fresh, "R803");
}

#[test]
fn a_new_fact_reaches_the_summary_of_a_thing_and_of_its_field() {
    let mut w = World::new();
    let (ann, age, home) = (w.named("ann"), w.named("age"), w.named("home"));
    let old = w.fact(ann, age, 30);
    let reading = w.put(read(ann).link(v::PART, age));
    let (whole, part) = (w.answer(&[ann]), w.answer(&[reading]));
    let new = w.fact(ann, home, 1);
    assert_eq!((w.state(whole), w.state(part)), (Stale, Fresh), "R804 R805");
    assert_eq!(w.report(whole).because[0].now, [new], "R822");
    let next = w.fact(ann, age, 31);
    let reason = Reason {
        source: reading,
        cause: Cause::Changed,
        was: vec![old],
        now: vec![next],
        totals: vec![],
    };
    assert_eq!(w.report(part).because, [reason], "R805 R822");
}

#[test]
fn a_merge_and_another_reading_rule_change_what_a_thing_gives() {
    let mut w = World::new();
    let (ann, anne, age) = (w.named("ann"), w.named("anne"), w.named("age"));
    w.fact(ann, age, 30);
    w.fact(anne, age, 40);
    let answer = w.answer(&[ann]);
    let merge = w.put(NewDatum::new().link(v::DUPLICATE, anne).link(v::OF, ann));
    assert_eq!(w.state(answer), Stale, "R837");
    assert!(w.found(Some(&[merge])).contains(&answer), "R829");
    w.withdraw(merge);
    assert_eq!(w.state(answer), Fresh, "R837");
    w.put(
        NewDatum::new()
            .link(v::VIEW, w.view)
            .link(v::READS, age)
            .link(v::BY_RULE, v::SUM),
    );
    assert_eq!(w.state(answer), Stale, "R837");
}

#[test]
fn an_effect_reaches_the_answer_about_its_cause() {
    let mut w = World::new();
    let (ann, arms, battle) = (w.named("ann"), w.named("arms"), w.named("battle"));
    let reading = w.put(read(battle).link(v::PART, v::BECAUSE));
    let (effects, about) = (w.answer(&[reading]), w.answer(&[battle]));
    assert_eq!(w.state(effects), Fresh, "R818: none is an answer");
    let lost = w.put(NewDatum::fact(ann, arms).with(1).link(v::BECAUSE, battle));
    assert_eq!((w.state(effects), w.state(about)), (Stale, Fresh), "R806 R811");
    let later = w.answer(&[reading]);
    w.withdraw(lost);
    assert_eq!(w.state(later), Stale, "R806");
}

#[test]
fn a_thread_gives_its_list() {
    let mut w = World::new();
    let (thread, first, second) = (w.named("thread"), w.named("first"), w.named("second"));
    let join = |member, set, at: i64| NewDatum::saying(at).link(v::MEMBER, member).link(v::SET, set);
    let place = w.put(join(first, thread, 1));
    let said = w.put(NewDatum::fact(first, v::TEXT).with("hello"));
    let reading = w.put(read(thread).link(v::PART, v::SET));
    let answers = [w.answer(&[thread]), w.answer(&[reading])];
    let named = w.answer(&[thread, first]);

    // Reading it, and keeping something about it, is no news (R812).
    w.put(NewDatum::fact(thread, v::READ_TO).link(v::VALUE, first));
    let field = w.named("summary");
    w.put(
        NewDatum::fact(thread, field)
            .with("greetings")
            .link(v::DERIVED_FROM, reading),
    );
    w.put(NewDatum::fact(first, v::AWAITS).link(v::VALUE, w.me));
    for answer in answers.into_iter().chain([named]) {
        assert_eq!(w.state(answer), Fresh, "R812");
    }
    w.put(NewDatum::fact(first, v::TEXT).with("hello!").link(v::REPLACES, said));
    assert_eq!(answers.map(|answer| w.state(answer)), [Fresh, Fresh], "R807");
    assert_eq!(w.state(named), Stale, "R807");

    let point = w.point();
    let next = w.put(join(second, thread, 2));
    assert_eq!(answers.map(|answer| w.state(answer)), [Stale, Stale], "R807");
    w.withdraw(next);
    assert_eq!(answers.map(|answer| w.state(answer)), [Fresh, Fresh]);
    w.put(join(first, thread, 5).link(v::REPLACES, place));
    assert_eq!(
        answers.map(|answer| w.state(answer)),
        [Stale, Stale],
        "R807: another place"
    );
    let earlier = w.report_with(answers[0], |s| s.recorded_by = Some(RecordedBy::Datum(point)));
    assert_eq!(earlier.unwrap().state, Fresh, "R823");
}

#[test]
fn time_alone_makes_an_answer_stale() {
    let mut w = World::new();
    let (ann, job) = (w.named("ann"), w.named("job"));
    w.fact(ann, job, 1);
    let start = w.put(NewDatum::saying(moment::format(w.now + DAY).as_str()));
    w.put(NewDatum::fact(ann, job).with(2).link(v::STARTS_AT, start));
    let answer = w.answer(&[ann]);
    let point = w.point();
    assert_eq!(w.state(answer), Fresh);
    w.now += 2 * DAY;
    assert_eq!(w.state(answer), Stale, "R808");
    let then = w.report_with(answer, |s| s.recorded_by = Some(RecordedBy::Datum(point)));
    assert_eq!(then.unwrap().state, Fresh, "R823: the present is that of the point");
}

#[test]
fn doubt_reaches_an_answer_until_the_fact_is_confirmed() {
    let mut w = World::new();
    let (ann, arms, battle) = (w.named("ann"), w.named("arms"), w.named("battle"));
    let fact = w.put(NewDatum::fact(ann, arms).with(1).link(v::BECAUSE, battle));
    let answers = [w.answer(&[fact]), w.answer(&[ann])];
    let correction = w.withdraw(battle);
    for answer in answers {
        assert_eq!(w.why(answer), Cause::InDoubt, "R809");
        assert!(w.found(Some(&[correction])).contains(&answer), "R830");
    }
    w.put(NewDatum::new().link(v::CONFIRMS, fact));
    assert_eq!(answers.map(|answer| w.state(answer)), [Fresh, Fresh], "R809");
}

#[test]
fn what_an_answer_rests_on_passes_on_its_state() {
    let mut w = World::new();
    let (ann, age, risk) = (w.named("ann"), w.named("age"), w.named("risk"));
    let fact = w.fact(ann, age, 30);
    let mut chain = vec![w.answer(&[fact])];
    for _ in 0..3000 {
        chain.push(w.by(w.me, vec![derived(&[*chain.last().unwrap()])])[0]);
        if chain.len() > 60 {
            break;
        }
    }
    let last = *chain.last().unwrap();
    // A fact that was worked out, read as part of its thing.
    let bob = w.named("bob");
    w.put(NewDatum::fact(bob, risk).with(1).link(v::DERIVED_FROM, fact));
    let about = w.answer(&[bob]);
    assert_eq!((w.state(last), w.state(about)), (Fresh, Fresh));
    w.withdraw(fact);
    assert_eq!(
        (w.why(last), w.why(about)),
        (Cause::Derived(Stale), Cause::Derived(Stale)),
        "R810"
    );

    let bare = w.put(NewDatum::new());
    let unsure = w.answer(&[bare]);
    let on_it = w.answer(&[unsure]);
    assert_eq!(w.why(on_it), Cause::Derived(Unknown), "R810");

    let two = |one: usize, other: usize| NewDatum::saying(one as i64).link(v::DERIVED_FROM, Ref::New(other));
    let me = w.me;
    let loop_ = w.by(me, vec![two(0, 1), two(1, 0)]);
    assert_eq!(w.state(loop_[0]), Fresh, "R810");
    let fact = w.fact(ann, age, 32);
    let loop_ = w.by(me, vec![two(0, 1), two(1, 0).link(v::DERIVED_FROM, fact)]);
    w.withdraw(fact);
    assert_eq!((w.state(loop_[0]), w.state(loop_[1])), (Stale, Stale), "R810");
}

#[test]
fn whoever_recorded_it_changes_a_report() {
    let mut w = World::new();
    let (ann, age, stranger) = (w.named("ann"), w.named("age"), w.named("stranger"));
    let fact = w.fact(ann, age, 30);
    let answers = [w.answer(&[fact]), w.answer(&[ann])];
    w.by(stranger, vec![NewDatum::new().link(v::WITHDRAWS, fact)]);
    assert_eq!(answers.map(|answer| w.state(answer)), [Stale, Stale], "R813");
    let every = w.report_with(answers[0], |s| s.is_whole = true).unwrap();
    assert_eq!(every.state, Stale, "R813");

    let claim = w.by(stranger, vec![NewDatum::fact(ann, age).with(99)])[0];
    let on_claim = w.answer(&[claim]);
    assert_eq!(w.state(on_claim), Fresh, "R816");
    // It is stale also by what was recorded in another view.
    let other = NewView {
        name: "other".into(),
        by: Some(Who::Held(stranger)),
        ..Default::default()
    };
    let other = other.capture(&w.store).unwrap();
    let other = w.store.capture(&other, w.now).unwrap().recording.view;
    let capture = Capture {
        datums: vec![NewDatum::fact(ann, age).with(98).link(v::REPLACES, claim)],
        by: Some(stranger.into()),
        view: other,
        ..Default::default()
    };
    let said = w.store.capture(&capture, w.now).unwrap().ids()[0];
    assert_eq!(w.state(on_claim), Stale, "R813");
    assert!(w.found(Some(&[said])).contains(&on_claim), "R813, R829");
}

#[test]
fn a_reading_is_looked_at_and_not_only_what_it_reads() {
    let mut w = World::new();
    let (ann, home, bot) = (w.named("Ann"), w.named("home"), w.named("bot"));
    w.fact(ann, home, 1);
    let theirs = w.by(bot, vec![read(ann).link(v::PART, home)])[0];
    let on_theirs = w.answer(&[theirs]);
    assert_eq!(w.state(on_theirs), Fresh, "R816");

    let mine = w.put(read(ann).link(v::PART, home).with("what I read"));
    let on_mine = w.answer(&[mine]);
    assert_eq!(w.state(on_mine), Fresh, "R800");
    w.erase(mine);
    assert_eq!(w.why(on_mine), Cause::Erased, "R803: a reading is a source");

    // What it gives makes the answer stale, whoever read it.
    w.fact(ann, home, 2);
    assert_eq!(w.state(on_theirs), Stale, "R805, R816");
}

#[test]
fn an_erased_source_is_named_whoever_recorded_it() {
    let mut w = World::new();
    let (ann, home, bot) = (w.named("Ann"), w.named("home"), w.named("bot"));
    let claim = w.by(bot, vec![NewDatum::fact(ann, home).with(1)])[0];
    let answer = w.answer(&[claim]);
    assert_eq!(w.state(answer), Fresh, "R816");
    w.erase(claim);
    assert_eq!(w.why(answer), Cause::Erased, "R803, R816: something makes it stale");
}

#[test]
fn who_ann_is_at_chapter_ten_stands_when_chapter_twelve_is_written() {
    let mut w = World::new();
    let (story, line) = (w.named("the long road"), w.named("chapters"));
    w.put(NewDatum::new().link(v::SUBJECT, story).link(v::TIMELINE, line));
    let mut chapters = vec![];
    for at in 1..=12i64 {
        let chapter = w.named(&format!("chapter-{at}"));
        w.put(NewDatum::saying(at).link(v::MEMBER, chapter).link(v::SET, line));
        chapters.push(chapter);
    }
    let (ann, arms) = (w.named("ann"), w.named("arms"));
    let fact = |says: i64, at: usize| {
        let fact = NewDatum::fact(ann, arms).with(says).link(v::CLAIMED_IN, story);
        fact.link(v::STARTS_AT, chapters[at - 1])
    };
    w.put(fact(2, 1));
    let reading = |w: &mut World| w.put(read(ann).link(v::PART, arms).link(v::CLAIMED_IN, story));
    let latest = reading(&mut w);
    let at_ten = w.put(read(ann).link(v::CLAIMED_IN, story).link(v::STARTS_AT, chapters[9]));
    let (latest, at_ten) = (w.answer(&[latest]), w.answer(&[at_ten]));
    let outside = w.answer(&[ann]);
    let inside = w.put(derived(&[ann]).link(v::CLAIMED_IN, story));
    w.put(fact(1, 12));
    assert_eq!((w.state(latest), w.state(at_ten)), (Stale, Fresh), "R814");
    assert_eq!((w.state(outside), w.state(inside)), (Fresh, Stale), "R814");
    w.put(fact(1, 5));
    assert_eq!(w.state(at_ten), Stale, "R814");
    let elsewhere = w.named("chapter-99");
    let wrong = w.put(read(ann).link(v::CLAIMED_IN, story).link(v::STARTS_AT, elsewhere));
    let wrong = w.answer(&[wrong]);
    assert_eq!(w.why(wrong), Cause::CannotTell(Why::UnclearMoment), "R821");
}

#[test]
fn an_edited_answer_keeps_its_sources() {
    let mut w = World::new();
    let (ann, age, note) = (w.named("ann"), w.named("age"), w.named("note"));
    let fact = w.fact(ann, age, 30);
    let old = w.put(NewDatum::fact(ann, note).with("yung").link(v::DERIVED_FROM, fact));
    let edit = Edit::of(old, w.me).to("young").meaning(Meaning::RecordedWrongly);
    let edit = edit.capture(&w.store, &w.settings()).unwrap();
    let new = w.store.capture(&edit, w.now).unwrap().ids()[0];
    assert_eq!(w.state(new), Fresh, "R815");
    assert_eq!(w.found(None), [new], "R832");
    w.withdraw(fact);
    assert_eq!(w.state(new), Stale, "R815");
    assert_eq!(w.found(Some(&[fact])), [new], "R829");
}

#[test]
fn an_answer_is_no_news_about_the_field_it_is_kept_in() {
    let mut w = World::new();
    let (ann, note) = (w.named("ann"), w.named("note"));
    w.put(NewDatum::fact(ann, note).with("tall"));
    let point = w.point();
    let reading = w.put(read(ann).link(v::PART, note).link(v::SEEN_AT, point));
    let answer = w.put(
        NewDatum::fact(ann, note)
            .with("very tall")
            .link(v::DERIVED_FROM, reading),
    );
    assert_eq!(w.state(answer), Fresh, "K40");
}

#[test]
fn dna_says_unknown_where_fresh_would_be_a_guess() {
    let mut w = World::new();
    let (ann, age) = (w.named("ann"), w.named("age"));
    let bare = w.put(NewDatum::new());
    let unused = w.named("section 3");
    let section = w.put(read(ann).link(v::PART, unused));
    let seen = w.put(NewDatum::new().link(v::OBSERVED, ann).link(v::VERSION, unused));
    for (source, why) in [
        (bare, Why::NothingKnown),
        (section, Why::UnusedPart),
        (seen, Why::AnotherStore),
    ] {
        let answer = w.answer(&[source]);
        assert_eq!(
            (w.state(answer), w.why(answer)),
            (Unknown, Cause::CannotTell(why)),
            "R817 R818 R819"
        );
    }
    let bob = w.named("bob");
    w.fact(bob, age, 3);
    let none = w.put(read(ann).link(v::PART, age));
    let none = w.answer(&[none]);
    assert_eq!(w.state(none), Fresh, "R818: the field is used, and empty here");

    let fact = w.fact(ann, age, 30);
    assert_eq!(w.state(none), Stale, "R806");
    let late = w.put(NewDatum::saying("2999-01-01"));
    for moment in [unused, late] {
        let answer = w.put(derived(&[fact]).link(v::SEEN_AT, moment));
        assert_eq!(w.why(answer), Cause::CannotTell(Why::UnclearMoment), "R821");
    }
    let both = w.answer(&[bare, fact]);
    w.withdraw(fact);
    assert_eq!(
        (w.state(both), w.why(both)),
        (Stale, Cause::Corrected),
        "R817: stale comes first"
    );
}

#[test]
fn dropped_history_makes_an_answer_stale() {
    let mut w = World::new();
    let (ann, age) = (w.named("ann"), w.named("age"));
    w.put(NewDatum::new().link(v::VIEW, w.view).link(v::MAY_DROP, age));
    let fact = w.fact(ann, age, 30);
    let answer = w.answer(&[ann]);
    w.put(NewDatum::fact(ann, age).with(31).link(v::REPLACES, fact));
    let dropped = w.store.drop_replaced(Some(w.view), w.me, w.now).unwrap();
    assert_eq!(dropped.dropped, [fact]);
    assert_eq!(w.state(answer), Stale, "R838");
    let found = w.found(Some(&[dropped.record.unwrap(), fact]));
    assert_eq!(found, [answer], "R830");
}

#[test]
fn a_question_that_makes_no_sense_is_refused_and_asking_changes_nothing() {
    let mut w = World::new();
    let ann = w.named("ann");
    let answer = w.answer(&[ann]);
    let point = w.point();
    let ask = |id| w.report_with(id, |_| {});
    assert_eq!(ask(ann), Err(FreshRefusal::NotDerived(ann)), "R825");
    assert_eq!(
        ask(Id::minted(9999).unwrap()),
        Err(FreshRefusal::Asking(Refusal::NotHeld(Id::minted(9999).unwrap()))),
        "R824"
    );
    let recording = w.store.recording(ann).unwrap().unwrap().id;
    let early = w.report_with(answer, |s| s.recorded_by = Some(RecordedBy::Datum(recording)));
    assert_eq!(early, Err(FreshRefusal::Asking(Refusal::NotHeld(answer))), "R824");
    let reader = Reader::new(&w.store, &w.settings()).unwrap();
    let missing = Judge::new(&reader)
        .unwrap()
        .derived(&all(Some(&[Id::minted(9999).unwrap()])));
    assert_eq!(
        missing,
        Err(FreshRefusal::Asking(Refusal::NotHeld(Id::minted(9999).unwrap()))),
        "R824"
    );
    assert_eq!(w.point(), point, "R827");
}

#[test]
fn what_was_derived_is_found_from_a_thing_and_from_a_change() {
    let mut w = World::new();
    let (issue, state, other) = (w.named("issue"), w.named("state"), w.named("other"));
    let open = w.put(NewDatum::fact(issue, state).with("open"));
    let note = w.answer(&[open]);
    let on_note = w.answer(&[note]);
    let apart = w.answer(&[other]);
    assert_eq!(w.found(Some(&[issue])), [note, on_note], "R829");
    assert_eq!(w.found(Some(&[open])), [note, on_note], "R829");
    assert_eq!(w.found(None), [note, on_note, apart], "R831 R832");
    let closed = w.put(NewDatum::fact(issue, state).with("closed"));
    assert_eq!(w.found(Some(&[closed])), [note, on_note], "R830");
    let empty = w.named("nothing");
    assert_eq!(w.found(Some(&[empty])), [], "R836");
    let stale = |state| {
        let found = w.derived(Wanted {
            states: vec![state],
            ..all(None)
        });
        found.reports.iter().map(|one| one.answer).collect::<Vec<_>>()
    };
    assert_eq!(
        (stale(Stale), stale(Fresh), stale(Unknown)),
        (vec![note, on_note], vec![apart], vec![]),
        "R833"
    );
    let story = w.named("story");
    let told = w.put(derived(&[open]).link(v::CLAIMED_IN, story));
    assert!(!w.found(None).contains(&told), "R832");
    w.withdraw(apart);
    assert_eq!(w.found(None), [note, on_note], "R832");
}

#[test]
fn everything_derived_is_read_in_parts() {
    let mut w = World::new();
    let (ann, age) = (w.named("ann"), w.named("age"));
    let fact = w.fact(ann, age, 30);
    let me = w.me;
    let mut answers = w.by(me, (0..1100).map(|_| derived(&[ann])).collect());
    let stale = w.answer(&[fact]);
    answers.push(stale);
    let read_all = |states: Vec<State>, most| {
        let (mut found, mut parts, mut after) = (vec![], 0, None);
        loop {
            let part = w.derived(Wanted {
                from: None,
                states: states.clone(),
                after,
                most,
            });
            assert!(part.reports.len() <= most, "R834");
            found.extend(part.reports.iter().map(|one| one.answer));
            parts += 1;
            after = part.next;
            if after.is_none() {
                return (found, parts);
            }
        }
    };
    assert_eq!(read_all(vec![], 400), (answers.clone(), 3), "R835");
    assert_eq!(
        read_all(vec![Stale], 10),
        (vec![], 2),
        "R834: a part that finds none says where to go on"
    );
}

/// store#R12: only what a question names counts as in the view for it. A kept answer that a question finds is not named by
/// it, and neither is the one that it goes on after, which the view need not have. What these were merged with stays out.
///
/// ask#R832 ask#R835
#[test]
fn what_is_derived_in_parts_brings_nothing_into_the_view() {
    let mut w = World::with(|view| view.include = vec![]);
    let (source, field) = (w.named("source"), w.named("field"));
    let other = NewView {
        name: "other".into(),
        by: Some(Who::Held(w.me)),
        ..Default::default()
    };
    let other = w.store.capture(&other.capture(&w.store).unwrap(), w.now).unwrap().ids()[0];
    let mine = w.view;
    let mut put = |view: Id, datum: NewDatum| {
        w.view = view;
        w.put(datum)
    };
    // By turns, so that a part ends at one that only the other view has. A merge with a fact does not bring in the other.
    let ours = NewDatum::fact(source, field).with(1).link(v::DERIVED_FROM, source);
    let ours = put(mine, ours);
    let theirs = put(other, derived(&[source]));
    let ours_too = put(mine, derived(&[source]));
    let theirs_too = put(other, derived(&[source]));
    put(
        other,
        NewDatum::new().link(v::DUPLICATE, theirs).link(v::OF, theirs_too),
    );
    let last = put(other, derived(&[source]));
    put(other, NewDatum::new().link(v::DUPLICATE, last).link(v::OF, ours));
    w.view = mine;
    for from in [None, Some(vec![source])] {
        for most in 1..=4 {
            let (mut found, mut after) = (vec![], None);
            loop {
                let part = w.derived(Wanted {
                    from: from.clone(),
                    states: vec![],
                    after,
                    most,
                });
                found.extend(part.reports.iter().map(|one| one.answer));
                after = part.next;
                if after.is_none() {
                    break;
                }
            }
            assert_eq!(found, [ours, ours_too], "{from:?}, {most} at a time");
        }
        // Whoever goes on after one that the view does not have gets no more than that either.
        let after = Some(theirs);
        let part = w.derived(Wanted {
            from,
            states: vec![],
            after,
            most: 9,
        });
        let found: Vec<Id> = part.reports.iter().map(|one| one.answer).collect();
        assert_eq!(found, [ours_too]);
    }
}

#[test]
fn a_change_reaches_every_thing_that_the_ended_fact_was_about() {
    let mut w = World::new();
    let (ann, bob, home) = (w.named("ann"), w.named("bob"), w.named("home"));
    let shared = w.put(NewDatum::fact(ann, home).link(v::SUBJECT, bob).with("rome"));
    let answer = w.answer(&[bob]);
    let moved = w.put(NewDatum::fact(ann, home).with("oslo").link(v::FOLLOWS, shared));
    assert_eq!(w.state(answer), Stale, "R804");
    assert_eq!(w.found(Some(&[moved])), [answer], "R829 R830");
}

#[test]
fn a_dropped_answer_leaves_its_sources_to_its_replacement() {
    let mut w = World::new();
    let (ann, age, note) = (w.named("ann"), w.named("age"), w.named("note"));
    w.put(NewDatum::new().link(v::VIEW, w.view).link(v::MAY_DROP, note));
    let fact = w.fact(ann, age, 30);
    let old = w.put(NewDatum::fact(ann, note).with("yung").link(v::DERIVED_FROM, fact));
    let point = w.point();
    let new = w.put(NewDatum::fact(ann, note).with("young").link(v::REPLACES, old));
    let dropped = w.store.drop_replaced(Some(w.view), w.me, w.now).unwrap();
    assert_eq!(dropped.dropped, [old]);
    assert_eq!((w.state(new), w.found(None)), (Fresh, vec![new]), "R815");
    assert_eq!(
        w.report_with(old, |_| {}),
        Err(FreshRefusal::Asking(Refusal::Dropped(old)))
    );
    assert!(!w.derived(all(None)).history_dropped);
    let mut settings = w.settings();
    settings.recorded_by = Some(RecordedBy::Datum(point));
    let reader = Reader::new(&w.store, &settings).unwrap();
    let then = Judge::new(&reader).unwrap().derived(&all(None)).unwrap();
    assert_eq!((then.reports, then.history_dropped), (vec![], true), "R832");
    w.withdraw(fact);
    assert_eq!(w.state(new), Stale, "R815");
}

#[test]
fn a_late_replacement_is_neither_lost_nor_given_twice() {
    let mut w = World::new();
    let ann = w.named("ann");
    let (first, second) = (w.answer(&[ann]), w.answer(&[ann]));
    let late = |w: &mut World| w.put(NewDatum::saying("better").link(v::REPLACES, first));
    let (one, other) = (late(&mut w), late(&mut w));
    let part = |after| {
        w.derived(Wanted {
            most: 1,
            after,
            ..all(None)
        })
    };
    let ids = |part: &Derived| part.reports.iter().map(|one| one.answer).collect::<Vec<_>>();
    let begin = part(None);
    assert_eq!(
        (ids(&begin), begin.next),
        (vec![one, other], Some(first)),
        "R834: one place is never split"
    );
    let rest = part(begin.next);
    assert_eq!((ids(&rest), rest.next), (vec![second], None), "R835");
}

#[test]
fn a_change_reaches_what_gave_the_fact_that_it_ended() {
    let mut w = World::new();
    let (ann, home, rome) = (w.named("ann"), w.named("home"), w.named("rome"));
    w.put(NewDatum::fact(ann, home).link(v::VALUE, rome));
    let who_lives_there = w.put(read(rome).link(v::PART, v::VALUE));
    let answer = w.answer(&[who_lives_there]);
    let moved = w.put(NewDatum::fact(ann, home).with("oslo"));
    assert_eq!(w.state(answer), Stale, "R806");
    assert_eq!(w.found(Some(&[moved])), [answer], "R830");
}

#[test]
fn a_fact_that_was_removed_changes_an_answer_and_does_not_correct_it() {
    let mut w = World::new();
    let [ann, job] = ["ann", "job"].map(|text| w.named(text));
    let nurse = w.fact(ann, job, 1);
    let about_her = w.put(read(ann));
    let (of_fact, of_ann) = (w.answer(&[nurse]), w.answer(&[about_her]));
    let removal = w.put(
        NewDatum::new()
            .link(v::REMOVES, nurse)
            .link(v::STARTS_AT, Ref::Recording),
    );
    for answer in [of_fact, of_ann] {
        let report = w.report(answer);
        assert_eq!(
            (report.state, report.because[0].cause),
            (Stale, Cause::Changed),
            "ask#R1032"
        );
        assert_eq!(
            (&report.because[0].was, &report.because[0].now),
            (&vec![nurse], &vec![])
        );
    }
    assert_eq!(w.found(Some(&[removal])), [of_fact, of_ann], "R834");
    // A kept answer that was removed itself is given no longer.
    w.put(
        NewDatum::new()
            .link(v::REMOVES, of_ann)
            .link(v::STARTS_AT, Ref::Recording),
    );
    assert_eq!(w.found(None), [of_fact], "ask#R1032");
}

#[test]
fn what_ends_or_removes_a_datum_reaches_what_was_derived_from_its_replacement() {
    for role in [v::FOLLOWS, v::REMOVES] {
        let mut w = World::new();
        let [rome, trip] = ["rome", "trip"].map(|text| w.named(text));
        let place = || NewDatum::new().link(v::MEMBER, rome).link(v::SET, trip);
        let first = w.put(place());
        let second = w.put(place().link(v::REPLACES, first));
        let answer = w.answer(&[second]);
        // It names the first one, and ends the second with it.
        let end = w.put(NewDatum::new().link(role, first));
        assert_eq!(w.state(answer), Stale, "ask#R972, ask#R1032");
        assert_eq!(w.found(Some(&[end])), [answer], "R830");
        let back = w.put(NewDatum::new().link(v::WITHDRAWS, end));
        assert_eq!(w.found(Some(&[back])), [answer], "R830");
    }
}

/// R830: what tells of a thing names it as its subject, its member, or what it is of, and goes with it in each case.
#[test]
fn a_removed_thing_reaches_what_was_derived_from_all_that_tells_of_it() {
    let mut w = World::new();
    let [ann, trip, note, bo] = ["Ann", "a trip", "a note", "Bo"].map(|name| w.named(name));
    let member = NewDatum::new().link(v::MEMBER, ann).link(v::SET, trip);
    let member = w.put(member);
    let typed = w.put(NewDatum::new().link(v::TYPED, ann).link(v::TYPE, v::NAME));
    let word = w.named("ann-lee");
    let alias = w.put(NewDatum::new().link(v::ALIAS, word).link(v::OF, ann));
    let merge = w.put(NewDatum::new().link(v::OF, note).link(v::DUPLICATE, bo));
    let remark = w.put(NewDatum::fact(member, v::WHY).with("she asked"));
    let read_member = w.put(read(member));
    // The set gives its members, so it changes too.
    let sources = [member, typed, alias, remark, read_member, trip];
    let answers = sources.map(|source| w.answer(&[source]));
    let of_merge = w.answer(&[merge]);
    let on_answer = w.answer(&[answers[0]]);
    let removal = w.put(NewDatum::new().link(v::REMOVES, ann));
    let mut stale = answers.to_vec();
    stale.push(on_answer);
    for one in &stale {
        assert_eq!(w.state(*one), State::Stale, "R1152: {one:?}");
    }
    assert_eq!(w.state(of_merge), State::Fresh);
    assert_eq!(w.found(Some(&[removal])), stale, "R830");
    // One removal takes both that were merged, and the merge goes with them.
    let both = NewDatum::new().link(v::REMOVES, note).link(v::REMOVES, bo);
    let both = w.put(both);
    assert_eq!(w.state(of_merge), State::Stale);
    assert_eq!(w.found(Some(&[both])), [of_merge], "R830");
}

/// R830: a membership goes with its set too (ask#R1141), so which sets a member is in changes.
#[test]
fn a_removed_set_reaches_what_was_derived_from_the_sets_of_a_member() {
    let mut w = World::new();
    let [ben, trip] = ["Ben", "a trip"].map(|name| w.named(name));
    w.put(NewDatum::new().link(v::MEMBER, ben).link(v::SET, trip));
    let sets = w.put(read(ben).link(v::PART, v::MEMBER));
    let answer = w.answer(&[sets]);
    assert_eq!(w.state(answer), State::Fresh);
    let removal = w.put(NewDatum::new().link(v::REMOVES, trip));
    assert_eq!(w.state(answer), State::Stale);
    assert_eq!(w.found(Some(&[removal])), [answer], "R830");
}

/// R1152: a removed thing is looked for at the time of a reading, which may not have been known at the moment read.
#[test]
fn a_reading_of_a_removed_thing_as_of_a_day_that_was_not_known_is_unclear() {
    let mut w = World::new();
    let ann = w.named("Ann");
    let before = w.point();
    let day = w.named("2020-06-01");
    let reading = w.put(read(ann).link(v::STARTS_AT, day).link(v::SEEN_AT, before));
    let answer = w.answer(&[reading]);
    let is_unclear = |report: &Report| {
        let causes: Vec<Cause> = report.because.iter().map(|one| one.cause).collect();
        assert_eq!(causes, [Cause::CannotTell(Why::UnclearMoment)], "{report:?}");
    };
    is_unclear(&w.report(answer));
    // A start that was known, and is on no timeline, does not hide a removal.
    let chapter = w.named("a chapter");
    let off = w.put(read(ann).link(v::STARTS_AT, chapter));
    let of_off = w.answer(&[off]);
    assert_eq!(w.state(of_off), State::Unknown, "R821");
    let removal = w.put(NewDatum::new().link(v::REMOVES, ann));
    is_unclear(&w.report(answer));
    assert_eq!(w.state(of_off), State::Stale, "R1152");
    assert_eq!(w.found(Some(&[removal])), [answer, of_off]);
}

#[test]
fn a_timeline_reaches_what_was_derived_from_its_scope() {
    let mut w = World::new();
    let [ann, job, story, line] = ["ann", "job", "story", "chapters"].map(|text| w.named(text));
    let [one, two] = ["one", "two"].map(|text| w.named(text));
    for (at, chapter) in [(1, one), (2, two)] {
        w.put(NewDatum::saying(at).link(v::MEMBER, chapter).link(v::SET, line));
    }
    let nurse = NewDatum::fact(ann, job).with("nurse").link(v::CLAIMED_IN, story);
    let nurse = w.put(nurse.link(v::STARTS_AT, one));
    let vet = w.put(NewDatum::fact(ann, job).with("vet").link(v::REPLACES, nurse));
    let about_her = w.put(read(ann).link(v::CLAIMED_IN, story));
    // Without a timeline, the chapter is no point at which it can hold.
    let before = w.answer(&[about_her]);
    let gives = w.put(NewDatum::new().link(v::SUBJECT, story).link(v::TIMELINE, line));
    assert_eq!(w.state(before), Stale, "R837");
    assert_eq!(w.found(Some(&[gives])), [before], "R830");
    let after = [w.answer(&[vet]), w.answer(&[about_her])];
    let gone = w.withdraw(gives);
    for answer in after {
        assert_eq!(w.state(answer), Stale, "R837");
    }
    let found = w.found(Some(&[gone]));
    assert!(after.iter().all(|answer| found.contains(answer)), "R830");
}

/// What can happen in a story that gets a timeline and gives it up again. A number picks one of the datums so far, a
/// chapter, or a timeline.
#[derive(Clone, Copy, Debug)]
enum InStory {
    Timeline(usize),
    Fact {
        starts: Option<usize>,
        ends: Option<usize>,
    },
    Place(Option<usize>),
    Replace(usize),
    Withdraw(usize),
    Remove(usize, Option<usize>),
    Follow(usize, Option<usize>),
    Answer {
        of: usize,
        starts: Option<usize>,
        inside: bool,
    },
}

fn in_story() -> impl Strategy<Value = InStory> {
    let which = || 0..12usize;
    let chapter = || prop::option::of(0..4usize);
    prop_oneof![
        3 => (0..2usize).prop_map(InStory::Timeline),
        3 => (chapter(), chapter()).prop_map(|(starts, ends)| InStory::Fact { starts, ends }),
        1 => chapter().prop_map(InStory::Place),
        1 => which().prop_map(InStory::Replace),
        2 => which().prop_map(InStory::Withdraw),
        1 => (which(), chapter()).prop_map(|(what, starts)| InStory::Remove(what, starts)),
        1 => (which(), chapter()).prop_map(|(what, starts)| InStory::Follow(what, starts)),
        4 => (which(), chapter(), any::<bool>())
            .prop_map(|(of, starts, inside)| InStory::Answer { of, starts, inside }),
    ]
}

/// Whatever one step makes stale is found by asking what its datums reach.
fn each_step_reaches_what_it_makes_stale(steps: &[InStory]) -> Result<(), TestCaseError> {
    let mut w = World::new();
    let [ann, job, story] = ["ann", "job", "story"].map(|text| w.named(text));
    let lines = ["chapters", "parts"].map(|text| w.named(text));
    // The last two are dates, which are points where the story has no timeline of its own.
    let points = ["one", "two", "2020-01-01", "2021-01-01"].map(|text| w.named(text));
    for (line, order) in lines.into_iter().zip([[0, 1], [1, 0]]) {
        for (at, point) in order.into_iter().enumerate() {
            let place = NewDatum::saying(at as i64).link(v::MEMBER, points[point]);
            w.put(place.link(v::SET, line));
        }
    }
    let at = |datum: NewDatum, role: Id, point: Option<usize>| match point {
        Some(point) => datum.link(role, points[point]),
        None => datum,
    };
    let mut said: Vec<Id> = vec![];
    let given = |w: &World, from: Option<&[Id]>| {
        let mut settings = w.settings();
        settings.scopes = vec![None, Some(story)];
        let reader = Reader::new(&w.store, &settings).unwrap();
        let given = Judge::new(&reader).unwrap().derived(&all(from));
        given.unwrap().reports
    };
    for step in steps {
        let pick = |which: usize| (!said.is_empty()).then(|| said[which % said.len()]);
        let datum = match *step {
            InStory::Timeline(line) => NewDatum::new().link(v::SUBJECT, story).link(v::TIMELINE, lines[line]),
            InStory::Fact { starts, ends } => {
                let fact = NewDatum::fact(ann, job).with("nurse").link(v::CLAIMED_IN, story);
                at(at(fact, v::STARTS_AT, starts), v::ENDS_AT, ends)
            }
            InStory::Place(starts) => {
                let place = NewDatum::new().link(v::MEMBER, job).link(v::SET, ann);
                at(place.link(v::CLAIMED_IN, story), v::STARTS_AT, starts)
            }
            InStory::Answer { of, starts, inside } => {
                let source = match of {
                    0..4 => {
                        let reading = at(read(ann), v::STARTS_AT, starts);
                        w.put(if inside {
                            reading.link(v::CLAIMED_IN, story)
                        } else {
                            reading
                        })
                    }
                    4 => ann,
                    of => pick(of).unwrap_or(ann),
                };
                let answer = derived(&[source]);
                if inside {
                    answer.link(v::CLAIMED_IN, story)
                } else {
                    answer
                }
            }
            InStory::Replace(which)
            | InStory::Withdraw(which)
            | InStory::Remove(which, _)
            | InStory::Follow(which, _) => {
                let Some(named) = pick(which) else { continue };
                let is_fact = w.store.find(named).unwrap().unwrap().is_fact();
                let same = if is_fact {
                    NewDatum::fact(ann, job)
                } else {
                    NewDatum::new()
                };
                match *step {
                    InStory::Replace(_) => same.with("vet").link(v::REPLACES, named),
                    InStory::Follow(_, starts) => {
                        let next = same.with("cook").link(v::FOLLOWS, named).link(v::CLAIMED_IN, story);
                        at(next, v::STARTS_AT, starts)
                    }
                    InStory::Remove(_, starts) => at(NewDatum::new().link(v::REMOVES, named), v::STARTS_AT, starts),
                    _ => NewDatum::new().link(v::WITHDRAWS, named),
                }
            }
        };
        let before = given(&w, None);
        let new = w.put(datum);
        let after = given(&w, None);
        let found = given(&w, Some(&[new, w.point()]));
        for report in after.iter().filter(|report| report.state == Stale) {
            let was = before.iter().find(|one| one.answer == report.answer);
            if was.is_some_and(|was| was.state != Stale) {
                prop_assert!(
                    found.contains(report),
                    "R830: {step:?} made {report:?} stale, and reached {found:?}"
                );
            }
        }
        said.push(new);
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: std::env::var("CASES").ok().and_then(|cases| cases.parse().ok()).unwrap_or(1000),
        failure_persistence: None,
        ..Default::default()
    })]

    #[test]
    fn a_change_in_a_story_reaches_all_that_it_makes_stale(steps in prop::collection::vec(in_story(), 3..=8)) {
        each_step_reaches_what_it_makes_stale(&steps)?;
    }
}
