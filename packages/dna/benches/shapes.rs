//! Measures shapes of data in which one thing goes on for very long, such as a fact that was corrected 20,000 times. The
//! time of a question may grow no faster than its shape. It only runs by hand:
//!
//! ```text
//! cargo bench --bench shapes                          # every shape at 1000, 2000, 4000 and 20000
//! cargo bench --bench shapes -- <shape> [size ...]    # those whose name begins so
//! ```

use dna::{
    api,
    capture::*,
    datum::{vocabulary as v, *},
    sqlite::Sqlite,
    store::Store,
};
use serde_json::{json, Value};
use std::{sync::OnceLock, time::Instant};

const NOW: i64 = 1_800_000_000_000_000;
const SIZES: [usize; 4] = [1000, 2000, 4000, 20_000];
/// A question that took longer is not asked of a larger shape.
const TOO_LONG: f64 = 6.0;

struct Built {
    store: Sqlite,
    _folder: tempfile::TempDir,
    me: Id,
    view: Id,
    thing: Id,
    field: Id,
    /// Captures that are kept together.
    waiting: Vec<Capture>,
    next: Id,
}

impl Built {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let mut store = Sqlite::open(&folder.path().join("dna.db")).unwrap();
        let me = Who::Named("me".into());
        let view = NewView {
            name: "main".into(),
            by: Some(me.clone()),
            include: vec![me],
            ..Default::default()
        };
        let written = store.capture(&view.capture(&store).unwrap(), NOW).unwrap();
        let (view, me) = (written.ids()[0], written.recording.by);
        let mut built = Built {
            next: written.recording.id.later(1),
            store,
            _folder: folder,
            me,
            view,
            thing: view,
            field: view,
            waiting: vec![],
        };
        built.thing = built.put(NewDatum::saying("Ann"));
        built.field = built.put(NewDatum::saying("job"));
        built
    }

    /// Captures one datum, and tells the identity that it gets.
    fn put(&mut self, datum: NewDatum) -> Id {
        self.put_all(vec![datum])
    }

    /// The same of several in one capture, and tells the identity of the first.
    fn put_all(&mut self, datums: Vec<NewDatum>) -> Id {
        let first = self.next;
        self.next = first.later(datums.len() + 1);
        self.waiting.push(Capture {
            datums,
            by: Some(self.me.into()),
            ..Default::default()
        });
        first
    }

    fn keep(&mut self) {
        let written = self.store.capture_all(&std::mem::take(&mut self.waiting), NOW);
        let last = written.into_iter().map(Result::unwrap).next_back().unwrap();
        assert_eq!(last.recording.id.later(1), self.next);
    }

    fn fact(&self, value: &str) -> NewDatum {
        NewDatum::fact(self.thing, self.field).with(value)
    }

    fn text(&self, id: Id) -> String {
        match id.kind() {
            Kind::Minted(number) => format!("{}/{number}", self.store.marks().unwrap()[0].1),
            Kind::Word(_) => v::named_as(id).into(),
        }
    }
}

/// Builds a shape of a size, and tells the datums to ask about.
type Shape = fn(&mut Built, usize) -> Vec<Id>;

/// Each datum of a chain connects the one before.
fn chain(built: &mut Built, size: usize, first: NewDatum, next: impl Fn(&Built, Id, usize) -> NewDatum) -> Vec<Id> {
    let first = built.put(first);
    let mut last = first;
    for at in 1..size {
        let datum = next(built, last, at);
        last = built.put(datum);
    }
    vec![first, last]
}

fn merge(one: Id, into: Id) -> NewDatum {
    NewDatum::new().link(v::DUPLICATE, one).link(v::OF, into)
}

fn things(built: &mut Built, size: usize) -> Vec<Id> {
    let one = |at| NewDatum::saying(format!("thing {at}").as_str());
    (0..size).map(|at| built.put(one(at))).collect()
}

/// Memberships that connect more than a member and a set, and facts that link to the thing between them.
fn more_than_a_pair(built: &mut Built, size: usize, facts: usize) -> Vec<Id> {
    let set = built.put(NewDatum::saying("set"));
    let member = built.put(NewDatum::saying("member"));
    for at in 0..size.max(facts) {
        if at < size {
            let membership = NewDatum::new().link(v::MEMBER, member).link(v::SET, set);
            built.put(membership.link(v::ANSWERS, set));
        }
        if at < facts {
            built.put(NewDatum::fact(member, built.field).link(v::VALUE, built.thing));
        }
    }
    let fact = built.fact("v0");
    let fact = built.put(fact);
    vec![fact, fact]
}

const SHAPES: &[(&str, Shape)] = &[
    ("corrected in a row", |built, size| {
        let first = built.fact("v0");
        let next = |built: &Built, last, at| built.fact(&format!("v{at}")).link(v::REPLACES, last);
        chain(built, size, first, next)
    }),
    ("corrected each on its own", |built, size| {
        let first = built.fact("v0");
        let first = built.put(first);
        let mut last = first;
        for at in 1..size {
            last = built.put(built.fact(&format!("v{at}")).link(v::REPLACES, first));
        }
        vec![first, last]
    }),
    ("changed in a row", |built, size| {
        let first = built.fact("v0");
        let next = |built: &Built, last, at| {
            let fact = built.fact(&format!("v{at}")).link(v::FOLLOWS, last);
            fact.link(v::STARTS_AT, Ref::Recording)
        };
        chain(built, size, first, next)
    }),
    ("changed each on its own", |built, size| {
        let first = built.fact("v0");
        let first = built.put(first);
        let mut last = first;
        for at in 1..size {
            let fact = built.fact(&format!("v{at}")).link(v::FOLLOWS, first);
            last = built.put(fact.link(v::STARTS_AT, Ref::Recording));
        }
        vec![first, last]
    }),
    ("corrected in a row, each time with another", |built, size| {
        let first = built.fact("v0");
        let mut last = built.put(first);
        let first = last;
        for at in 1..size / 2 {
            let beside = built.put(built.fact("beside"));
            let both = built.fact(&format!("v{at}")).link(v::REPLACES, last);
            last = built.put(both.link(v::REPLACES, beside));
        }
        vec![first, last]
    }),
    (
        "corrected in a row, each time with one that is removed",
        |built, size| {
            let first = built.fact("v0");
            let mut last = built.put(first);
            let first = last;
            let mut removal = built.thing;
            for at in 1..size / 2 {
                removal = built.put(NewDatum::new().link(v::REMOVES, removal));
                let both = built.fact(&format!("v{at}")).link(v::REPLACES, last);
                last = built.put(both.link(v::REPLACES, removal));
            }
            vec![first, last]
        },
    ),
    ("a fact with many sources, corrected in a row", |built, size| {
        let mut first = built.fact("v0");
        for one in things(built, size / 2) {
            first = first.link(v::DERIVED_FROM, one);
        }
        chain(built, size / 2, first, |built, last, at| {
            built.fact(&format!("v{at}")).link(v::REPLACES, last)
        })
    }),
    ("facts each in a scope of its own", |built, size| {
        let ids: Vec<Id> = things(built, size)
            .into_iter()
            .map(|scope| built.put(built.fact("v").link(v::CLAIMED_IN, scope)))
            .collect();
        vec![ids[0], ids[size - 1]]
    }),
    ("overtaken by a fact that is corrected in a row", |built, size| {
        let plan = built.fact("plan");
        let plan = built.put(plan);
        let over = move |built: &Built, at| {
            let fact = built.fact(&format!("v{at}"));
            fact.link(v::FOLLOWS, plan).link(v::ADDED_BESIDE, plan)
        };
        let first = over(built, 0).link(v::FOLLOWS, built.thing);
        chain(built, size, first, |built, last, at| {
            over(built, at).link(v::REPLACES, last)
        });
        vec![plan, plan]
    }),
    ("said again", |built, size| {
        let ids: Vec<Id> = (0..size).map(|at| built.put(built.fact(&format!("v{at}")))).collect();
        vec![ids[0], ids[size - 1]]
    }),
    ("said at once", |built, size| {
        let all = (0..size).map(|at| built.fact(&format!("v{at}"))).collect();
        let first = built.put_all(all);
        vec![first, first.later(size - 1)]
    }),
    ("said beside each other", |built, size| {
        let one = |built: &Built, at| built.fact(&format!("v{at}")).link(v::ADDED_BESIDE, built.field);
        let ids: Vec<Id> = (0..size).map(|at| built.put(one(built, at))).collect();
        vec![ids[0], ids[size - 1]]
    }),
    ("removed again and again", |built, size| {
        let fact = built.fact("v0");
        let fact = built.put(fact);
        for _ in 1..size {
            built.put(NewDatum::new().link(v::REMOVES, fact));
        }
        vec![fact, fact]
    }),
    ("removals of removals", |built, size| {
        let fact = built.fact("v0");
        let ends = chain(built, size, fact, |_, last, _| NewDatum::new().link(v::REMOVES, last));
        vec![ends[0], ends[0]]
    }),
    ("a removal corrected in a row", |built, size| {
        let fact = built.fact("v0");
        let fact = built.put(fact);
        let first = NewDatum::new().link(v::REMOVES, fact);
        chain(built, size, first, |_, last, _| {
            NewDatum::saying("because").link(v::REPLACES, last)
        });
        vec![fact, fact]
    }),
    ("corrected, and each removed", |built, size| {
        let first = built.fact("v0");
        let mut last = built.put(first);
        let first = last;
        for at in 1..size / 2 {
            built.put(NewDatum::new().link(v::REMOVES, last));
            last = built.put(built.fact(&format!("v{at}")).link(v::REPLACES, last));
        }
        vec![first, last]
    }),
    ("a note corrected in a row", |built, size| {
        let first = NewDatum::saying("a note").link(v::ANSWERS, built.thing);
        let about = built.thing;
        chain(built, size, first, |_, last, _| {
            NewDatum::saying("a note")
                .link(v::ANSWERS, about)
                .link(v::REPLACES, last)
        })
    }),
    ("merged in a circle", |built, size| {
        let all = things(built, size);
        for at in 0..size {
            built.put(merge(all[at], all[(at + 1) % size]));
        }
        built.thing = all[0];
        vec![all[0], all[size - 1]]
    }),
    ("merged in a row", |built, size| {
        let all = things(built, size);
        for pair in all.windows(2) {
            built.put(merge(pair[0], pair[1]));
        }
        built.thing = all[0];
        vec![all[0], all[size - 1]]
    }),
    ("merged into one", |built, size| {
        let all = things(built, size);
        for one in &all[1..] {
            built.put(merge(*one, all[0]));
        }
        built.thing = all[0];
        vec![all[0], all[size - 1]]
    }),
    ("one merged into all", |built, size| {
        let all = things(built, size);
        for one in &all[1..] {
            built.put(merge(all[0], *one));
        }
        built.thing = all[0];
        vec![all[0], all[size - 1]]
    }),
    ("an answer corrected in a row", |built, size| {
        let first = built.fact("v0").link(v::DERIVED_FROM, built.thing);
        let next = |built: &Built, last, at| built.fact(&format!("v{at}")).link(v::REPLACES, last);
        let ends = chain(built, size, first, next);
        built.thing = ends[1];
        ends
    }),
    ("an answer corrected each on its own", |built, size| {
        let first = built.fact("v0").link(v::DERIVED_FROM, built.thing);
        let first = built.put(first);
        let mut last = first;
        for at in 1..size {
            last = built.put(built.fact(&format!("v{at}")).link(v::REPLACES, first));
        }
        vec![first, last]
    }),
    ("answers from answers", |built, size| {
        let first = NewDatum::saying("thing 0").link(v::DERIVED_FROM, built.thing);
        chain(built, size, first, |_, last, _| {
            NewDatum::saying("thing").link(v::DERIVED_FROM, last)
        })
    }),
    ("many answers from one thing", |built, size| {
        let one = |thing| NewDatum::saying("thing").link(v::DERIVED_FROM, thing);
        let ids: Vec<Id> = (0..size).map(|_| built.put(one(built.thing))).collect();
        let fact = built.fact("v0");
        vec![built.put(fact), ids[size - 1]]
    }),
    ("an answer from many things", |built, size| {
        let mut answer = NewDatum::saying("thing");
        for one in things(built, size) {
            answer = answer.link(v::DERIVED_FROM, one);
            built.put(NewDatum::fact(one, built.field).with(1));
        }
        let answer = built.put(answer);
        vec![answer, answer]
    }),
    ("a fact from many that the view does not count", |built, size| {
        let me = built.me;
        built.me = built.put(NewDatum::saying("somebody else"));
        let mut answer = built.fact("v0");
        for one in things(built, size) {
            let source = built.put(NewDatum::fact(one, built.field).with(1));
            answer = answer.link(v::DERIVED_FROM, source);
        }
        built.me = me;
        let answer = built.put(answer);
        vec![answer, answer]
    }),
    ("a view corrected in a row", |built, size| {
        let (me, view) = (built.me, built.view);
        let part = move || NewDatum::new().link(v::VIEW, view).link(v::INCLUDES, me);
        chain(built, size, part(), move |_, last, _| part().link(v::REPLACES, last));
        let fact = built.fact("v0");
        let fact = built.put(fact);
        vec![fact, fact]
    }),
    ("a view with many parts", |built, size| {
        for one in things(built, size) {
            built.put(NewDatum::new().link(v::VIEW, built.view).link(v::INCLUDES, one));
        }
        let fact = built.fact("v0");
        let fact = built.put(fact);
        vec![fact, fact]
    }),
    ("a view part corrected again and again", |built, size| {
        let (me, view) = (built.me, built.view);
        let part = move || NewDatum::new().link(v::VIEW, view).link(v::INCLUDES, me);
        let first = built.put(part());
        for _ in 1..size {
            built.put(part().link(v::REPLACES, first));
        }
        let fact = built.fact("v0");
        let fact = built.put(fact);
        vec![fact, fact]
    }),
    ("many fields", |built, size| {
        let fields = things(built, size);
        let ids: Vec<Id> = fields
            .iter()
            .map(|field| built.put(NewDatum::fact(built.thing, *field).with(1)))
            .collect();
        built.field = fields[0];
        vec![ids[0], ids[size - 1]]
    }),
    ("many facts in ten fields", |built, size| {
        let fields = things(built, 10);
        let one = |built: &Built, at: usize| {
            NewDatum::fact(built.thing, fields[at % 10])
                .with(at as i64)
                .link(v::ADDED_BESIDE, fields[at % 10])
        };
        let ids: Vec<Id> = (0..size).map(|at| built.put(one(built, at))).collect();
        built.field = fields[0];
        vec![ids[0], ids[size - 1]]
    }),
    ("memberships that connect more", |built, size| {
        more_than_a_pair(built, size, 2000)
    }),
    ("links between memberships that connect more", |built, size| {
        more_than_a_pair(built, size, size)
    }),
];

fn questions(built: &Built, about: &[Id]) -> Vec<(String, Value)> {
    let text = |id| built.text(id);
    let (thing, field, view) = (text(built.thing), text(built.field), text(built.view));
    let asked = json!({ "view": view });
    let mut all = vec![
        ("newest", json!({ "do": "newest", "most": 30, "asked": asked })),
        ("state", json!({ "do": "state", "thing": thing, "asked": asked })),
        (
            "state, others too",
            json!({ "do": "state", "thing": thing, "others_too": true, "scopes_too": true, "asked": asked }),
        ),
        (
            "one field",
            json!({ "do": "state", "thing": thing, "field": field, "asked": asked }),
        ),
        (
            "search",
            json!({ "do": "search", "words": "thing v1", "most": 30, "asked": asked }),
        ),
        (
            "search, history too",
            json!({ "do": "search", "words": "v1", "history_too": true, "most": 30, "asked": asked }),
        ),
        ("words", json!({ "do": "words", "words": "thing", "asked": asked })),
        (
            "aliases",
            json!({ "do": "aliases", "of": thing, "asked": asked }),
        ),
        (
            "connecting",
            json!({ "do": "connecting", "connects": [{ "role": "subject", "to": thing }], "count_to": 100_000,
                    "merged_too": true, "part": { "from": "last", "most": 30 }, "asked": asked }),
        ),
        (
            "connecting, no facts",
            json!({ "do": "connecting", "connects": [{ "role": "answers", "to": thing }], "count_to": 100_000, "not_kind": "membership",
                    "merged_too": true, "part": { "from": "last", "most": 30 }, "asked": asked }),
        ),
        (
            "linked, facts left out",
            json!({ "do": "connecting", "connects": [{ "role": "value", "to": thing }], "count_to": 100_000, "not_kind": "fact",
                    "part": { "from": "last", "most": 30 }, "asked": asked }),
        ),
        ("author", json!({ "do": "connecting", "connects": [{ "role": "by", "to": text(built.me) }], "count_to": 100_000, "not_kind": "held",
                    "part": { "from": "last", "most": 30 }, "asked": asked })),
        ("views", json!({ "do": "views" })),
        ("derived", json!({ "do": "derived", "from": [text(about[0])], "asked": asked })),
        ("every answer", json!({ "do": "derived", "asked": asked })),
        (
            "derived from",
            json!({ "do": "search", "derived_from": [thing], "stale": true, "most": 1, "asked": asked }),
        ),
    ]
    .into_iter()
    .map(|(name, request)| (name.to_owned(), request))
    .collect::<Vec<_>>();
    for (name, id) in [("first", about[0]), ("last", about[1])] {
        let id = text(id);
        all.push((format!("get {name}"), json!({ "do": "get", "ids": [id], "view": view })));
        all.push((
            format!("holding {name}"),
            json!({ "do": "holding", "datums": [id], "asked": asked }),
        ));
    }
    all
}

/// For how many seconds this thread has worked. On a machine that others use too, that says more than a clock does, and
/// where the system does not tell it, the clock has to do.
fn worked() -> f64 {
    static BEGAN: OnceLock<Instant> = OnceLock::new();
    let told = std::fs::read_to_string("/proc/thread-self/schedstat").ok();
    let worked = told.and_then(|told| told.split(' ').next()?.parse::<f64>().ok());
    worked.map_or_else(
        || BEGAN.get_or_init(Instant::now).elapsed().as_secs_f64(),
        |worked| worked / 1e9,
    )
}

/// The most memory that this program had since it was last cleared, in MB. `None` where the system does not tell.
fn most_memory() -> Option<f64> {
    let told = std::fs::read_to_string("/proc/self/status").ok()?;
    let row = told.lines().find_map(|row| row.strip_prefix("VmHWM:"))?;
    let kilobytes: f64 = row.trim().strip_suffix(" kB")?.parse().ok()?;
    Some(kilobytes / 1024.0)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).filter(|arg| arg != "--bench").collect();
    let only = args.first().cloned().unwrap_or_default();
    let mut sizes: Vec<usize> = args.iter().skip(1).map(|size| size.parse().expect("a size")).collect();
    if sizes.is_empty() {
        sizes = SIZES.to_vec();
    }
    for (name, shape) in SHAPES.iter().filter(|(name, _)| name.starts_with(&only)) {
        let mut rows: Vec<(String, Vec<Option<f64>>)> = vec![];
        for (nth, size) in sizes.iter().enumerate() {
            let mut built = Built::new();
            let about = shape(&mut built, *size);
            built.keep();
            let edit = json!({ "do": "edit", "fact": built.text(about[1]), "content": "new", "meaning": "recorded-wrongly",
                               "by": built.text(built.me), "view": built.text(built.view) });
            let mut all = questions(&built, &about);
            let mut change = edit.clone();
            change["meaning"] = "happened".into();
            all.push(("correct it".into(), edit));
            all.push(("change it".into(), change));
            let mut largest = 0;
            let _ = std::fs::write("/proc/self/clear_refs", "5");
            for (at, (question, request)) in all.into_iter().enumerate() {
                if rows.len() <= at {
                    rows.push((question, vec![]));
                }
                let took = &mut rows[at].1;
                if nth > 0 && took[nth - 1].is_none_or(|took| took > TOO_LONG / 4.0) {
                    took.push(None);
                    continue;
                }
                let request: api::Request = serde_json::from_value(request).unwrap();
                let started = worked();
                match request.changes_the_store() {
                    // Refused where the last one is no fact, or was removed, and that takes its time too.
                    true => drop(api::run(&mut built.store, &request, NOW)),
                    false => {
                        let told = built.store.at_one_moment(|store| api::read(store, &request, NOW));
                        largest = largest.max(told.unwrap().unwrap().to_string().len());
                    }
                }
                took.push(Some(worked() - started));
            }
            let most = most_memory().map_or(String::new(), |most| format!(", and it took up to {most:.0} MB in all"));
            println!("{name}, {size}: the largest answer has {} KB{most}", largest / 1000);
        }
        println!("{name}: {sizes:?}, in ms");
        for (question, took) in rows {
            let took: Vec<String> = took
                .iter()
                .map(|took| took.map_or("-".into(), |took| format!("{:.1}", took * 1000.0)))
                .collect();
            println!(
                "  {question:<24}{}",
                took.iter().map(|took| format!("{took:>10}")).collect::<String>()
            );
        }
    }
}
