//! The things and notes that a search finds: `.agents/spec/store/ask` R1061 to R1073. Random stores are searched, and
//! compared with a look at every datum, written here once more from the words of the spec.

use dna::{
    ask::{
        newest::is_for_itself,
        search::{is_equal, Limits},
        *,
    },
    capture::*,
    datum::{vocabulary as v, *},
    derive::{self, Judge, State},
    follow::BEGINNING,
    forget::Request,
    memory::Memory,
    sqlite::Sqlite,
    store::Store,
};
use proptest::prelude::*;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, HashSet},
    rc::Rc,
};

const NOW: i64 = 1_800_000_000_000_000;

/// A datum with numbers that pick from what there is when it is captured.
#[derive(Clone, Debug)]
struct Raw {
    content: usize,
    links: Vec<(usize, usize)>,
}

#[derive(Clone, Debug)]
enum Step {
    /// Several datums at once, by one person, perhaps with one of them as the reason.
    Capture {
        by: usize,
        datums: Vec<Raw>,
        why: Option<usize>,
    },
    /// A fact of a thing, as an application would write it.
    Fact {
        by: usize,
        thing: usize,
        field: usize,
        content: usize,
        value: Option<usize>,
        how: usize,
        other: usize,
    },
    /// A thing with a name of its own words, or in a fact.
    Thing {
        by: usize,
        name: usize,
        alias: Option<usize>,
        plain: bool,
    },
    Join(usize, usize, usize, usize),
    /// Something that is there becomes an alias of a thing, in this view or in the other one.
    Alias(usize, usize, usize, bool),
    /// Something is recorded for itself in the other view.
    Elsewhere(usize, usize),
    Edit(usize, usize, usize, bool),
    Erase(usize),
    Drop,
}

const ROLES: [Id; 24] = [
    v::SUBJECT,
    v::SUBJECT,
    v::SUBJECT,
    v::FIELD,
    v::FIELD,
    v::VALUE,
    v::VALUE,
    v::STARTS_AT,
    v::ENDS_AT,
    v::FOLLOWS,
    v::REPLACES,
    v::WITHDRAWS,
    v::REMOVES,
    v::MEMBER,
    v::SET,
    v::CLAIMED_IN,
    v::ALIAS,
    v::DUPLICATE,
    v::OF,
    v::DERIVED_FROM,
    v::DERIVED_FROM,
    v::ANSWERS,
    v::TYPED,
    v::READS,
];

fn contents() -> Vec<Option<Content>> {
    let text = |text: &str| Some(Content::Text(text.into()));
    vec![
        None,
        text("Ada"),
        text("ada nurse"),
        text("Nurse"),
        text("nurse"),
        text("Éclair"),
        text("éCLAIR ada"),
        text("a=b, 'q' \"r\"\nnurse"),
        text(""),
        text(&"nurse ".repeat(20)),
        text(&("nurse ".repeat(20) + "ada")),
        Some(Content::Whole(2)),
        Some(Content::Fraction(2.0)),
        Some(Content::Whole(0)),
        Some(Content::Fraction(-0.0)),
        Some(Content::Fraction(0.5)),
        Some(Content::Truth(true)),
    ]
}

fn step() -> impl Strategy<Value = Step> {
    let n = 0..1000usize;
    let datum = (n.clone(), prop::collection::vec((0..ROLES.len(), n.clone()), 0..4))
        .prop_map(|(content, links)| Raw { content, links });
    let captured = (
        0..3usize,
        prop::collection::vec(datum, 1..5),
        prop::option::weighted(0.2, n.clone()),
    );
    let fact = (
        0..3usize,
        n.clone(),
        n.clone(),
        n.clone(),
        prop::option::weighted(0.3, n.clone()),
        0..14usize,
        n.clone(),
    );
    prop_oneof![
        3 => captured.prop_map(|(by, datums, why)| Step::Capture { by, datums, why }),
        10 => fact.prop_map(|(by, thing, field, content, value, how, other)| Step::Fact { by, thing, field, content, value, how, other }),
        4 => (0..3usize, n.clone(), prop::option::weighted(0.5, n.clone()), any::<bool>())
            .prop_map(|(by, name, alias, plain)| Step::Thing { by, name, alias, plain }),
        3 => (0..3usize, 0..5usize, n.clone(), n.clone()).prop_map(|(by, role, one, other)| Step::Join(by, role, one, other)),
        3 => (0..3usize, n.clone(), n.clone(), any::<bool>()).prop_map(|(by, fact, content, happened)| Step::Edit(by, fact, content, happened)),
        4 => (0..3usize, n.clone(), n.clone(), any::<bool>()).prop_map(|(by, text, of, is_here)| Step::Alias(by, text, of, is_here)),
        2 => (0..3usize, n.clone()).prop_map(|(by, content)| Step::Elsewhere(by, content)),
        1 => n.prop_map(Step::Erase),
        1 => Just(Step::Drop),
    ]
}

struct World {
    view: Id,
    /// Another view, in which the first things are.
    first: Id,
    people: Vec<Id>,
    fields: Vec<Id>,
    days: Vec<Id>,
    stories: Vec<Id>,
    things: Vec<Id>,
    facts: Vec<Id>,
    all: Vec<Id>,
    points: Vec<Id>,
}

fn new_world(store: &mut dyn Store) -> World {
    let me = || Who::Named("me".into());
    let first = NewView {
        name: "one".into(),
        by: Some(me()),
        include: vec![me(), Who::Named("ann".into())],
        ..Default::default()
    };
    let first = store.capture(&first.capture(&*store).unwrap(), NOW).unwrap();
    let me = first.recording.by;
    let first_view = first.recording.view.unwrap();
    let mut named = |names: &[&str]| {
        let capture = Capture {
            datums: names.iter().map(|name| NewDatum::saying(*name)).collect(),
            by: Some(me.into()),
            view: first.recording.view,
            ..Default::default()
        };
        store.capture(&capture, NOW).unwrap().ids()
    };
    let stranger = named(&["stranger"])[0];
    let mut fields = named(&["job", "every", "sum"]);
    fields.push(v::NAME);
    let days = named(&["2020-01-01", "2040-01-01"]);
    let stories = named(&["story", "tale"]);
    let things = named(&["Ada", "nurse", "x"]);
    let second = NewView {
        name: "two".into(),
        by: Some(Who::Held(me)),
        include: vec![Who::Held(me)],
        reads: vec![(fields[1], v::EVERY), (fields[2], v::SUM)],
        may_drop: vec![fields[0]],
        ..Default::default()
    };
    let view = store.capture(&second.capture(&*store).unwrap(), NOW).unwrap().ids()[0];
    let ann = first
        .datums
        .iter()
        .find(|one| one.content() == Some(&Content::Text("ann".into())))
        .unwrap()
        .id;
    World {
        view,
        first: first_view,
        people: vec![me, ann, stranger],
        fields,
        days,
        stories,
        all: things.clone(),
        things,
        facts: vec![],
        points: vec![],
    }
}

fn pick<T: Clone>(from: &[T], at: usize) -> T {
    from[at % from.len()].clone()
}

/// What a step captures.
fn capture_of(step: &Step, world: &World, store: &Memory) -> Option<Capture> {
    let capture = |by: usize, datums: Vec<NewDatum>| Capture {
        datums,
        by: Some(world.people[by].into()),
        view: Some(world.view),
        ..Default::default()
    };
    let content = |at: usize| pick(&contents(), at);
    Some(match step {
        Step::Capture { by, datums, why } => {
            let known = [&world.all[..], &world.stories, &world.days, &world.fields].concat();
            let made = datums.iter().map(|one| {
                let mut datum = NewDatum::new();
                datum.content = content(one.content);
                for (role, to) in &one.links {
                    let to = match to % 3 {
                        0 => Ref::New(to % datums.len()),
                        _ => pick(&known, *to).into(),
                    };
                    datum = datum.link(ROLES[*role], to);
                }
                datum
            });
            let mut capture = capture(*by, made.collect());
            capture.why = why.map(|why| match why % 2 {
                0 => Ref::New(why % datums.len()),
                _ => pick(&world.all, why).into(),
            });
            capture
        }
        Step::Fact {
            by,
            thing,
            field,
            content: said,
            value,
            how,
            other,
        } => {
            // A few things, so that much is said of each.
            let mut fact = NewDatum::fact(pick(&world.things, thing % 7), pick(&world.fields, *field));
            match value {
                Some(value) => fact = fact.link(v::VALUE, pick(&world.things, value % 7)),
                None => fact.content = content(*said),
            }
            match how {
                0 => fact = fact.link(v::CLAIMED_IN, pick(&world.stories, *other)),
                1 => fact = fact.link(v::STARTS_AT, pick(&world.days, *other)),
                2 | 3 => fact = fact.link(v::DERIVED_FROM, pick(&world.all, *other)),
                4 => fact = fact.link(v::DERIVED_FROM, pick(&world.things, *other)),
                5 if !world.facts.is_empty() => {
                    fact.links[0].to = pick(&world.facts, *other).into();
                }
                6 => fact = fact.link(v::SUBJECT, pick(&world.things, *other)),
                7 => fact = fact.link(v::FIELD, pick(&world.fields, *other)),
                8 => fact.links.reverse(),
                _ => {}
            }
            capture(*by, vec![fact])
        }
        Step::Thing { by, name, alias, plain } => {
            let mut datums = vec![NewDatum::new()];
            match plain {
                true => datums[0].content = content(*name),
                false => {
                    let mut fact = NewDatum::fact(Ref::New(0), v::NAME);
                    fact.content = content(*name);
                    datums.push(fact);
                }
            }
            if let Some(alias) = alias {
                datums.push(NewDatum {
                    content: content(*alias),
                    links: vec![],
                });
                let text = Ref::New(datums.len() - 1);
                datums.push(NewDatum::new().link(v::ALIAS, text).link(v::OF, Ref::New(0)));
            }
            capture(*by, datums)
        }
        Step::Join(by, role, one, other) => {
            let (role, to) = [
                (v::DUPLICATE, v::OF),
                (v::DUPLICATE, v::OF),
                (v::REMOVES, v::STARTS_AT),
                (v::WITHDRAWS, v::WITHDRAWS),
                (v::MEMBER, v::SET),
            ][*role];
            let datum = NewDatum::new();
            let datum = match role {
                v::DUPLICATE | v::MEMBER => {
                    let datum = datum.link(role, pick(&world.things, *one));
                    datum.link(to, pick(&world.things, *other))
                }
                v::REMOVES => datum.link(role, pick(&world.all, *one)).link(to, Ref::Recording),
                _ => datum.link(role, pick(&world.all, *one)),
            };
            capture(*by, vec![datum])
        }
        Step::Alias(by, text, of, is_here) => {
            let datum = NewDatum::new().link(v::ALIAS, pick(&world.all, *text));
            let mut capture = capture(*by, vec![datum.link(v::OF, pick(&world.things, *of))]);
            capture.view = Some(if *is_here { world.view } else { world.first });
            capture
        }
        Step::Elsewhere(by, said) => {
            let mut datum = NewDatum::new();
            datum.content = content(*said);
            let mut capture = capture(*by, vec![datum]);
            capture.view = Some(world.first);
            capture
        }
        Step::Edit(by, fact, said, happened) => {
            if world.facts.is_empty() {
                return None;
            }
            let mut edit = Edit::of(pick(&world.facts, *fact), world.people[*by]);
            edit.content = content(*said);
            edit.meaning = Some(match happened {
                true => Meaning::Happened,
                false => Meaning::RecordedWrongly,
            });
            edit.capture(store, &Settings::of(world.view, NOW)).ok()?
        }
        Step::Erase(_) | Step::Drop => return None,
    })
}

#[derive(Clone, Debug, Default)]
struct Asked {
    words: Option<&'static str>,
    facts: Vec<(Id, Is)>,
    from: Vec<Id>,
    /// `stale`, or what DNA cannot tell of, which it gives beside it (R1088).
    state: Option<State>,
    history_too: bool,
}

fn made(datum: &Datum) -> Made {
    Made::of(&datum.links, datum.content().is_none() && !datum.is_gone())
}

/// The spec in plain words, with no regard to how long it takes.
struct Plain<'r, 'n, N: Network + ?Sized> {
    reader: &'r Reader<'n, N>,
    judge: Option<Rc<RefCell<Judge<'n, N>>>>,
    asked: &'r Asked,
    all: Vec<Datum>,
    listed: Vec<Id>,
    /// The same search without the history.
    without: &'r Reader<'n, N>,
}

/// What a part reads of a datum: that it is an alias of something, what it says itself, or both. A part for kept answers reads
/// an alias only where its text stands as itself.
#[derive(Clone, Copy, PartialEq)]
enum Read {
    Alias,
    Itself,
    Both,
    Kept,
}

/// A datum, whether it holds, and whether it says what the thing is called.
type Why = BTreeMap<Id, (bool, bool)>;

impl<N: Network + ?Sized> Plain<'_, '_, N> {
    fn find(&self, id: Id) -> Datum {
        self.reader.network().find(id).unwrap().unwrap()
    }

    /// Those that connect a datum in a role and were recorded by the moment that is asked about.
    fn beside(&self, role: Id, to: Id) -> impl Iterator<Item = &Datum> {
        self.all.iter().filter(move |one| one.connects(Some(role), to))
    }

    /// For each thing that a datum tells of: whether it is a name of it, and whether that holds (R1063).
    fn tells(&self, id: Id, scope: Option<Id>, seen: &mut HashSet<Id>) -> Vec<(Id, bool, bool)> {
        if !seen.insert(id) {
            return vec![];
        }
        let datum = self.find(id);
        let to: Vec<Id> = match made(&datum) {
            Made::Fact => datum.all(v::SUBJECT).collect(),
            Made::Membership => datum.all(v::MEMBER).collect(),
            Made::Held => datum.all(v::OF).chain(datum.all(v::TYPED)).collect(),
            Made::Other => return self.tells_of_text(&datum, scope, seen),
        };
        let is_name = datum.connects(Some(v::FIELD), v::NAME);
        let mut told = vec![];
        for to in to {
            if made(&self.find(to)) == Made::Other {
                told.push((to, is_name, true));
                continue;
            }
            let of_it = self.tells(to, scope, seen);
            told.extend(of_it.iter().map(|(thing, ..)| (*thing, false, true)));
            if of_it.is_empty() {
                told.push((to, false, true));
            }
        }
        told
    }

    /// For each datum that a text is an alias of, the same. What connects it says so, and nothing else (R1064).
    fn is_alias_of(&self, datum: &Datum) -> Vec<(Id, bool, bool)> {
        let mut told = vec![];
        if !matches!(datum.content(), Some(Content::Text(_))) {
            return told;
        }
        for alias in self.beside(v::ALIAS, datum.id) {
            // One that was erased leads nowhere, also when its text stays (forget#R1160).
            if self.reader.is_given(alias.id).unwrap() && !alias.is_erased() {
                let holds = !self.reader.is_corrected(alias.id).unwrap() && self.in_time(alias.id, None);
                told.extend(alias.all(v::OF).map(|of| (of, true, holds)));
            }
        }
        told
    }

    /// What a text is was decided when it was recorded (R1005), so nothing here asks whether something made it an alias later.
    fn tells_of_text(&self, datum: &Datum, scope: Option<Id>, seen: &mut HashSet<Id>) -> Vec<(Id, bool, bool)> {
        let id = datum.id;
        let mut told = vec![];
        if !is_for_itself(datum) {
            return told;
        }
        let recording = self.reader.recording(id).unwrap();
        if let Some(recording) = recording.as_ref().filter(|recording| recording.why == Some(id)) {
            for one in self
                .find(recording.id)
                .all(v::RECORDED)
                .take(100)
                .filter(|one| *one != id)
            {
                let as_alias = match seen.contains(&one) {
                    true => vec![],
                    false => self.is_alias_of(&self.find(one)),
                };
                told.extend(
                    as_alias
                        .into_iter()
                        .chain(self.tells(one, scope, seen))
                        .map(|(thing, _, holds)| (thing, false, holds)),
                );
            }
        }
        let is_spoken_of = self.beside(v::SUBJECT, id).any(|fact| {
            let is_of = self.reader.scopes_of(fact.id).unwrap();
            // A name of no scope counts in every scope (R1064).
            let is_name = fact.is_fact() && fact.all(v::FIELD).all(|field| field == v::NAME);
            let scope = scope.filter(|_| !(is_name && is_of.is_empty()));
            made(fact) == Made::Fact
                && self.reader.is_shown(fact.id).unwrap()
                && scope.map_or(is_of.is_empty(), |scope| is_of.contains(&scope))
                && (self.asked.history_too || self.stands(fact.id, scope))
        });
        if is_spoken_of || !self.is_a_part(datum) {
            told.push((id, datum.links.is_empty(), true));
        }
        told
    }

    /// Whether it was recorded only as a part of what was recorded together with it (R1039).
    fn is_a_part(&self, datum: &Datum) -> bool {
        let id = datum.id;
        let Some(recording) = self.reader.recording(id).unwrap() else {
            return false;
        };
        let together: Vec<Datum> = self
            .find(recording.id)
            .all(v::RECORDED)
            .map(|one| self.find(one))
            .collect();
        let is_used = [v::ALIAS, v::FIELD, v::STARTS_AT, v::ENDS_AT, v::READS, v::VIEW]
            .iter()
            .any(|role| together.iter().any(|one| one.connects(Some(*role), id)));
        let is_kept = together.iter().any(|one| {
            one.connects(Some(v::MEMBER), id)
                || one.connects(Some(v::SUBJECT), id) && one.connects(Some(v::FIELD), v::NAME)
        });
        recording.why == Some(id) || is_used && !is_kept
    }

    fn in_time(&self, id: Id, scope: Option<Id>) -> bool {
        self.reader.holds_in_time(id, scope).unwrap()
    }

    fn stands(&self, id: Id, scope: Option<Id>) -> bool {
        self.reader.stands(id).unwrap() && self.in_time(id, scope)
    }

    /// The one that is given of those that were merged (R1064).
    fn given(&self, thing: Id) -> Option<Id> {
        let mut all = self.reader.merged(thing).unwrap();
        if let [one] = all[..] {
            return self.may_be_given(one).then_some(one);
        }
        all.retain(|one| !one.is_vocabulary() && self.may_be_given(*one));
        let listed = all.iter().copied().find(|one| self.listed.contains(one));
        // What is old never takes the place of what the search gives without the history.
        let is_there = |one: &Id| self.without.is_shown(*one).unwrap() && !self.is_gone(*one);
        let there = all.iter().copied().filter(is_there).min();
        listed.or(there).or(all.into_iter().min())
    }

    fn may_be_given(&self, id: Id) -> bool {
        if id.is_vocabulary() {
            return true;
        }
        let is_there = !self.find(id).is_dropped() && self.reader.is_shown(id).unwrap();
        is_there && (self.asked.history_too || !self.is_gone(id))
    }

    /// Whether it was corrected or removed.
    fn is_gone(&self, id: Id) -> bool {
        self.reader.is_corrected(id).unwrap() || !self.reader.what_removed(id, None).unwrap().is_empty()
    }

    /// Whether a text is told as itself in a scope, and not only as an alias (R1390).
    fn stands_as_itself(&self, datum: &Datum, scope: Option<Id>) -> bool {
        let is_gone = || {
            self.is_gone(datum.id)
                || !self.reader.what_removed(datum.id, scope).unwrap().is_empty()
                || self.reader.is_gone_along(datum.id, &[]).unwrap()
        };
        self.reader.is_given(datum.id).unwrap() && (self.asked.history_too || !is_gone())
    }

    /// What a datum tells of by what it says itself, when it counts in a scope.
    fn says_itself(&self, datum: &Datum, scope: Option<Id>) -> Vec<(Id, bool, bool)> {
        let id = datum.id;
        let scopes = self.reader.scopes_of(id).unwrap();
        let is_name = datum.is_fact() && datum.all(v::FIELD).all(|field| field == v::NAME);
        let of_none = scopes.is_empty() && (datum.links.is_empty() || is_name);
        let its = match scope {
            _ if of_none => None,
            Some(scope) if scopes.contains(&scope) => Some(scope),
            None if scopes.is_empty() => None,
            _ if (datum.is_correction() || datum.is_removal()) && !datum.is_fact() => scope,
            _ => return vec![],
        };
        let holds = self.stands(id, its);
        let told = self.tells(id, scope, &mut HashSet::new()).into_iter();
        told.map(|(thing, is_name, alias_holds)| (thing, is_name, holds && alias_holds))
            .collect()
    }

    /// What fits one part, by the thing that it tells of.
    fn part(
        &self,
        scope: Option<Id>,
        read: Read,
        fits: &dyn Fn(&Datum) -> bool,
        late: &dyn Fn(Id) -> bool,
    ) -> BTreeMap<Id, Why> {
        let mut found: BTreeMap<Id, Why> = BTreeMap::new();
        for datum in &self.all {
            let id = datum.id;
            if datum.is_dropped() || !fits(datum) {
                continue;
            }
            let mut told = vec![];
            if read != Read::Itself && (read != Read::Kept || self.stands_as_itself(datum, scope)) {
                told = self.is_alias_of(datum);
            }
            if read != Read::Alias && self.reader.is_given(id).unwrap() {
                told.extend(self.says_itself(datum, scope));
            }
            for (thing, is_name, holds) in told {
                if !holds && !self.asked.history_too {
                    continue;
                }
                let Some(thing) = self.given(thing) else { continue };
                if late(id) {
                    let known = found.entry(thing).or_default().entry(id).or_insert((holds, is_name));
                    *known = (*known).max((holds, is_name));
                }
            }
        }
        found
    }

    /// The sources that a kept answer names, or that the first of those that it replaced names.
    fn sources(&self, id: Id) -> Vec<Id> {
        let mut at = Some(id);
        while let Some(datum) = at.map(|id| self.find(id)) {
            let named: Vec<Id> = datum.all(v::DERIVED_FROM).collect();
            if !named.is_empty() {
                return named;
            }
            at = datum.one(v::REPLACES);
        }
        vec![]
    }

    /// The sources of which one makes an answer worked out from this datum (R1073).
    fn touched_by(&self, id: Id) -> BTreeSet<Id> {
        let merged = |id: Id| self.reader.merged(id).unwrap();
        let readings = |of: Id, fits: &dyn Fn(Vec<Id>) -> bool| -> Vec<Id> {
            let is = |one: &&Datum| {
                let is_reading = !one
                    .links
                    .iter()
                    .any(|link| [v::ALIAS, v::DUPLICATE].contains(&link.role));
                is_reading && fits(one.all(v::PART).collect())
            };
            self.beside(v::OF, of).filter(is).map(|one| one.id).collect()
        };
        let mut touched = BTreeSet::from([id]);
        for one in merged(id) {
            touched.insert(one);
            touched.extend(readings(one, &|_| true));
            touched.extend(self.beside(v::SUBJECT, one).map(|one| one.id));
        }
        let datum = self.find(id);
        for about in datum.all(v::SUBJECT).flat_map(merged) {
            touched.insert(about);
            let is_of_field = |part: &Id| datum.connects(Some(v::FIELD), *part);
            touched.extend(readings(about, &|parts| {
                parts.is_empty() || parts.iter().any(is_of_field)
            }));
        }
        touched.extend(datum.all(v::SET));
        for link in &datum.links {
            let is_its = |parts: Vec<Id>| match parts.is_empty() {
                true => link.role == v::SET,
                false => parts.contains(&link.role),
            };
            touched.extend(readings(link.to, &is_its));
        }
        touched
    }

    /// Everything that was worked out from a datum.
    fn worked_out(&self, from: Id) -> BTreeSet<Id> {
        let answers: Vec<(Id, Vec<Id>)> = self.all.iter().map(|one| (one.id, self.sources(one.id))).collect();
        let mut touched = self.touched_by(from);
        let mut found = BTreeSet::new();
        loop {
            let is_new =
                |(id, sources): &&(Id, Vec<Id>)| !found.contains(id) && sources.iter().any(|one| touched.contains(one));
            let new: Vec<Id> = answers.iter().filter(is_new).map(|(id, _)| *id).collect();
            if new.is_empty() {
                return found;
            }
            for one in &new {
                touched.extend(self.touched_by(*one));
            }
            found.extend(new);
        }
    }

    /// Every thing that fits, with what fits each part, and whether it is found by name.
    fn search(&self, scope: Option<Id>) -> BTreeMap<Id, (bool, Vec<Why>)> {
        let mut parts = vec![];
        let mut by_name: Option<BTreeSet<Id>> = None;
        for word in self
            .asked
            .words
            .and_then(Words::of)
            .iter()
            .flat_map(|words| words.each())
        {
            let pieces = self.asked.words.unwrap().split(' ');
            let its = pieces.filter(|piece| Words::of(piece).unwrap().each().any(|one| one == word));
            let numbers: Vec<f64> = its.filter_map(|piece| piece.parse().ok()).collect();
            let is_said = |one: &Datum| one.links.is_empty() || made(one) == Made::Fact;
            let holds = |one: &Datum| match one.content() {
                Some(Content::Text(text)) => word.held_by(text),
                Some(Content::Whole(whole)) => is_said(one) && numbers.contains(&(*whole as f64)),
                Some(Content::Fraction(fraction)) => is_said(one) && numbers.contains(fraction),
                _ => false,
            };
            let part = self.part(scope, Read::Both, &holds, &|_| true);
            let is_named = |why: &Why| why.values().any(|(holds, is_name)| *holds && *is_name);
            let named: BTreeSet<Id> = part
                .iter()
                .filter(|(_, why)| is_named(why))
                .map(|(id, _)| *id)
                .collect();
            by_name = Some(by_name.map_or(named.clone(), |all| &all & &named));
            parts.push(part);
        }
        for (field, is) in &self.asked.facts {
            if *field == v::ALIAS {
                let fits = |one: &Datum| match is {
                    Is::Content(asked @ Content::Text(_)) => one.content().is_some_and(|held| is_equal(held, asked)),
                    _ => false,
                };
                parts.push(self.part(scope, Read::Alias, &fits, &|_| true));
                continue;
            }
            let fits = |one: &Datum| {
                made(one) == Made::Fact
                    && one.connects(Some(v::FIELD), *field)
                    && match is {
                        Is::Content(content) => one.content().is_some_and(|held| is_equal(held, content)),
                        Is::Datum(to) => {
                            let merged = self.reader.merged(*to).unwrap();
                            one.all(v::VALUE).any(|one| merged.contains(&one))
                        }
                    }
            };
            parts.push(self.part(scope, Read::Itself, &fits, &|_| true));
        }
        if let (Some(judge), true) = (&self.judge, self.asked.state.is_some() || !self.asked.from.is_empty()) {
            let derived: Vec<BTreeSet<Id>> = self.asked.from.iter().map(|from| self.worked_out(*from)).collect();
            let fits = |one: &Datum| {
                !self.sources(one.id).is_empty() && derived.iter().all(|derived| derived.contains(&one.id))
            };
            let is_stale = |id| {
                let is = |state| judge.borrow_mut().report_on_found(id).unwrap().state == state;
                self.asked.state.is_none_or(is)
            };
            parts.push(self.part(scope, Read::Kept, &fits, &is_stale));
        }
        let mut found = BTreeMap::new();
        for thing in parts[0].keys() {
            if let Some(why) = parts.iter().map(|part| part.get(thing).cloned()).collect() {
                let by_name = by_name.as_ref().is_some_and(|names| names.contains(thing));
                found.insert(*thing, (by_name, why));
            }
        }
        found
    }
}

fn searched<'n>(
    store: &'n dyn Store,
    settings: &Settings,
    asked: &Asked,
    limits: Limits,
) -> (Vec<FoundIn>, Reader<'n, dyn Store + 'n>) {
    let reader = Reader::new(store, settings).unwrap();
    let mut search = Search {
        words: asked.words.map(|words| (words.to_owned(), Words::of(words).unwrap())),
        facts: asked.facts.clone(),
        history_too: asked.history_too,
        most: 1000,
        limits,
        kept: None,
    };
    if asked.state.is_some() || !asked.from.is_empty() {
        let judge = Rc::new(RefCell::new(Judge::new(&reader).unwrap()));
        let kept = derive::kept(&judge, &asked.from, asked.state, limits.proposed).unwrap();
        search.kept = Some(RefCell::new(kept));
    }
    let found = reader.search(&search).unwrap();
    drop(search);
    (found, reader)
}

/// So few that every one of them is reached.
fn small(at: usize) -> Limits {
    Limits {
        proposed: 1 + at % 4,
        borne_on: 1 + at % 7,
        judged: 1 + at % 2,
        things: 1 + at % 3,
        of_a_thing: 2 + at % 9,
    }
}

fn compare(
    memory: &Memory,
    file: &Sqlite,
    world: &World,
    settings: &Settings,
    asked: &Asked,
) -> Result<usize, TestCaseError> {
    let of = format!("{asked:?} {settings:?}");
    let (found, reader) = searched(memory, settings, asked, Limits::default());
    let (in_file, ..) = searched(file, settings, asked, Limits::default());
    prop_assert_eq!(&in_file, &found, "both stores alike: {}", of);
    let cut = reader.moment_cut();
    let mut all: Vec<Datum> = vec![];
    for change in memory.changes(BEGINNING, 9999).unwrap() {
        all.extend(change.datums.iter().filter(|one| one.id <= cut).cloned());
    }
    all.sort_by_key(|one| one.id);
    all.dedup_by_key(|one| one.id);
    let needs_judge = asked.state.is_some() || !asked.from.is_empty();
    let judge = needs_judge.then(|| Rc::new(RefCell::new(Judge::new(&reader).unwrap())));
    // Which of those that were merged is given does not depend on whose records are asked for (R239).
    let of_anybody = Settings {
        only: None,
        ..settings.clone()
    };
    let of_anybody = Reader::new(memory, &of_anybody).unwrap();
    let now = Asked {
        history_too: false,
        ..asked.clone()
    };
    let (_, without) = searched(memory, settings, &now, Limits::default());
    let plain = Plain {
        reader: &reader,
        judge,
        asked,
        all,
        listed: of_anybody.newest(None, Toward::Start, 9999).unwrap(),
        without: &without,
    };
    let mut every = 0;
    for one in &found {
        let whole = plain.search(one.scope);
        let mut order: Vec<(bool, Id)> = whole.iter().map(|(id, (by_name, _))| (*by_name, *id)).collect();
        order.sort_by_key(|one| std::cmp::Reverse(*one));
        let told: Vec<(bool, Id)> = one.found.iter().map(|one| (one.by_name, one.datum)).collect();
        prop_assert_eq!(&told, &order, "R1061, R1065: {} {:?}", of, one.scope);
        prop_assert!(one.counted_all && one.count == order.len(), "R1065: {}", of);
        every += order.len();
        for one in &one.found {
            let parts = &whole[&one.datum].1;
            let mut open: BTreeSet<usize> = (0..parts.len()).collect();
            // Every kept answer that was asked for is given or counted.
            if needs_judge {
                let kept = &parts[parts.len() - 1];
                let given = one.fits.iter().filter(|fit| kept.contains_key(&fit.datum)).count();
                prop_assert_eq!(given + one.more_fits, kept.len(), "R1066: {} {:?}", of, one);
                prop_assert!(one.more_fits == 0 || one.fits.len() == 10, "R1066: {}", of);
            } else {
                prop_assert_eq!(one.more_fits, 0);
            }
            for fit in &one.fits {
                let its: Vec<usize> = (0..parts.len())
                    .filter(|at| parts[*at].contains_key(&fit.datum))
                    .collect();
                let is_kept = needs_judge && its.contains(&(parts.len() - 1));
                prop_assert!(
                    its.iter().any(|at| open.remove(at)) || open.is_empty() && is_kept,
                    "R1066: {} {:?}",
                    of,
                    one
                );
                open.retain(|at| !its.contains(at));
                prop_assert!(
                    its.iter().all(|at| parts[*at][&fit.datum].0 == fit.holds),
                    "R1066: {}",
                    of
                );
            }
            prop_assert!(open.is_empty(), "R1066: {} {:?}", of, one);
        }
        // Scopes in which something fits that does not fit here (R1069).
        let also: Vec<Id> = world
            .stories
            .iter()
            .copied()
            .filter(|story| !settings.scopes.contains(&Some(*story)) && settings.world_time.is_none())
            .filter(|story| {
                let is_of = |id: &Id| reader.scopes_of(*id).unwrap().contains(story);
                let there = plain.search(Some(*story));
                let mut others = there.iter().filter(|(thing, _)| !whole.contains_key(thing));
                others.any(|(_, (_, parts))| parts.iter().any(|why| why.keys().any(is_of)))
            })
            .collect();
        if settings.world_time.is_none() {
            let told: Vec<Id> = one
                .also_in
                .iter()
                .copied()
                .filter(|one| world.stories.contains(one))
                .collect();
            prop_assert_eq!(told, also, "R1069: {}", of);
        }
    }
    // With limits that are passed at once, it says so, and nothing else is given (R1068).
    for at in [every, every + settings.scopes.len() * 5, every + 11] {
        for store in [memory as &dyn Store, file] {
            let (some, ..) = searched(store, settings, asked, small(at));
            for (some, whole) in some.iter().zip(&found) {
                let known: HashSet<Id> = whole.found.iter().map(|one| one.datum).collect();
                prop_assert!(some.found.iter().all(|one| known.contains(&one.datum)), "R1068: {}", of);
                prop_assert_eq!(some.count, some.found.len());
                if some.counted_all {
                    prop_assert_eq!(some.count, whole.count, "R1068: {} {:?}", of, small(at));
                }
            }
        }
    }
    Ok(every)
}

/// Whether a text was recorded only for an alias (R1005): that and its connection are of one capture, which neither names it as
/// its reason, nor gives it a name, nor puts it in a set.
fn is_only_an_alias(store: &Memory, datum: &Datum) -> bool {
    let Some(recording) = store.recording(datum.id).unwrap() else {
        return false;
    };
    let captured = store.find(recording.id).unwrap().unwrap();
    let together: Vec<Datum> = captured
        .all(v::RECORDED)
        .map(|one| store.find(one).unwrap().unwrap())
        .collect();
    let is_its = |role: Id, one: &Datum| one.connects(Some(role), datum.id);
    let is_kept = together
        .iter()
        .any(|one| is_its(v::MEMBER, one) || is_its(v::SUBJECT, one) && one.connects(Some(v::FIELD), v::NAME));
    is_for_itself(datum)
        && recording.why != Some(datum.id)
        && !is_kept
        && together.iter().any(|one| is_its(v::ALIAS, one))
}

/// A search finds each alias that is listed, and the question for words has each text as what it was recorded as (R1005).
fn compare_aliases(
    memory: &Memory,
    file: &Sqlite,
    settings: &Settings,
    word: &'static str,
) -> Result<(), TestCaseError> {
    let reader = Reader::new(memory as &dyn Store, settings).unwrap();
    let aliases = reader.aliased(None, None, false).unwrap();
    let is_wanted = |id: Id| {
        let by = || memory.recording(id).unwrap().unwrap().by;
        settings.only.as_ref().is_none_or(|only| only.contains(&by()))
    };
    for one in &aliases {
        let all = reader.merged(one.of).unwrap();
        if !is_wanted(one.connection) {
            continue;
        }
        let is_there = |one: &Id| {
            one.is_vocabulary()
                || reader.is_shown(*one).unwrap()
                    && !reader.is_corrected(*one).unwrap()
                    && reader.what_removed(*one, None).unwrap().is_empty()
                    && !memory.find(*one).unwrap().unwrap().is_dropped()
        };
        // No search finds a word of DNA by its text.
        if one.text.is_vocabulary() || !all.iter().any(is_there) {
            continue;
        }
        let words = Words::of(&one.alias).map(|_| &*one.alias.clone().leak());
        let as_fact = vec![(v::ALIAS, Is::Content(Content::Text(one.alias.clone())))];
        for (words, facts) in [(words, vec![]), (None, as_fact)] {
            if words.is_none() && facts.is_empty() {
                continue;
            }
            let asked = Asked {
                words,
                facts,
                ..Default::default()
            };
            let (found, ..) = searched(memory, settings, &asked, Limits::default());
            for scope in &found {
                let is_found = scope.found.iter().any(|found| all.contains(&found.datum));
                prop_assert!(is_found, "R1064: {:?} {:?} {:?}", one, asked, settings);
            }
        }
    }
    let words = Words::of(word).unwrap();
    let is_away = |id: Id| reader.is_away(id).unwrap();
    let is_about = |datum: &Datum| {
        let is_of_none = reader.scopes_of(datum.id).unwrap().is_empty();
        is_of_none || (datum.is_correction() || datum.is_removal()) && !datum.is_fact()
    };
    let mut expected = BTreeMap::new();
    for one in memory.holding(&words, None, Toward::End, 9999).unwrap() {
        let datum = memory.find(one.datum).unwrap().unwrap();
        let id = datum.id;
        if !matches!(datum.content(), Some(Content::Text(text)) if words.held_by(text)) || id > reader.moment_cut() {
            continue;
        }
        let is_only_an_alias = is_only_an_alias(memory, &datum);
        let mut leads: BTreeSet<Id> = aliases
            .iter()
            .filter(|one| one.text == id && is_wanted(one.connection))
            .map(|one| one.of)
            .collect();
        let is_given = reader.is_given(id).unwrap();
        let is_spoken_of = memory
            .attached(id, Some(v::SUBJECT))
            .unwrap()
            .into_iter()
            .any(|(_, fact)| {
                made(&memory.find(fact).unwrap().unwrap()) == Made::Fact
                    && reader.is_shown(fact).unwrap()
                    && reader.scopes_of(fact).unwrap().is_empty()
                    && reader.stands(fact).unwrap()
                    && reader.holds_in_time(fact, None).unwrap()
            });
        // Also one that the view does not show keeps the text of what is removed.
        let (mut is_of_any, mut is_of_removed) = (false, true);
        for (_, alias) in memory.attached(id, Some(v::ALIAS)).unwrap() {
            if reader.stands(alias).unwrap() {
                for of in memory.find(alias).unwrap().unwrap().all(v::OF) {
                    is_of_any = true;
                    is_of_removed = is_of_removed && is_away(of);
                }
            }
        }
        let goes_as_label = is_only_an_alias && is_of_any && is_of_removed && !is_spoken_of;
        let is_gone = goes_as_label
            || match datum.links.is_empty() {
                true => is_away(id),
                false => reader.is_gone_along(id, &[]).unwrap(),
            };
        let counts = reader.stands(id).unwrap() && is_about(&datum) && reader.holds_in_time(id, None).unwrap();
        // R1390: where it does not stand as itself, only the alias is told.
        let stands = is_given && !is_gone && counts;
        if !stands && (leads.is_empty() || datum.is_gone()) {
            continue;
        }
        if stands && (!is_only_an_alias || is_spoken_of) {
            let subjects: Vec<Id> = datum.all(v::SUBJECT).collect();
            let is_name = datum.connects(Some(v::FIELD), v::NAME) && subjects.len() == 1;
            leads.insert(if is_name { subjects[0] } else { id });
        }
        let leads: BTreeSet<Id> = leads.into_iter().map(|one| reader.merged_into(one).unwrap()).collect();
        expected.insert(id, leads);
    }
    for store in [memory as &dyn Store, file] {
        let reader = Reader::new(store, settings).unwrap();
        let part = reader
            .holding_part(&words, false, None, None, Toward::End, 9999)
            .unwrap();
        let mut listing = Listing::default();
        let (mut found, mut listed) = (BTreeMap::new(), BTreeMap::new());
        for one in &part.matches {
            let leads = reader.leads(&words, one.datum, None, &mut listing).unwrap();
            if leads.is_none() {
                *listed.entry(one.datum).or_insert(0) += 1;
            }
            for lead in leads.iter().flatten() {
                *listed.entry(lead.datum).or_insert(0) += usize::from(lead.listed);
            }
            let leads = leads.map_or(BTreeSet::from([one.datum]), |leads| {
                leads.iter().map(|lead| lead.datum).collect()
            });
            found.insert(one.datum, leads);
        }
        prop_assert_eq!(&found, &expected, "R1005: {} {:?}", word, settings);
        prop_assert!(listed.values().all(|times| *times == 1), "R1005: {:?}", listed);
    }
    Ok(())
}

fn check(steps: &[Step], seed: usize) -> Result<(), TestCaseError> {
    let folder = tempfile::tempdir().unwrap();
    let (mut memory, mut file) = (Memory::default(), Sqlite::open(&folder.path().join("a.dna")).unwrap());
    file.few = seed % 2 * 1000;
    let mut world = new_world(&mut memory);
    new_world(&mut file);
    for step in steps {
        if let Some(capture) = capture_of(step, &world, &memory) {
            let written = memory.capture(&capture, NOW);
            prop_assert_eq!(&file.capture(&capture, NOW), &written);
            let Ok(written) = written else { continue };
            for datum in &written.datums[..written.datums.len() - 1] {
                world.all.push(datum.id);
                world.facts.extend(datum.is_fact().then_some(datum.id));
                if made(datum) == Made::Other {
                    world.things.push(datum.id);
                }
            }
            world.points.push(written.recording.id);
        }
        match step {
            Step::Erase(what) => {
                let request = Request {
                    datums: vec![pick(&world.all, *what)],
                    fields: vec![],
                    by: world.people[0],
                    why: None,
                    what: Default::default(),
                    view: None,
                };
                prop_assert_eq!(file.erase(&request, NOW), memory.erase(&request, NOW));
            }
            Step::Drop => {
                let dropped = memory.drop_replaced(Some(world.view), world.people[0], NOW);
                prop_assert_eq!(&file.drop_replaced(Some(world.view), world.people[0], NOW), &dropped);
            }
            _ => {}
        }
    }
    let texts = [
        "nurse",
        "ada",
        "Ada Nurse",
        "éclair",
        "a",
        "nur ecl",
        "2",
        "0.5 nurse",
        "0",
    ];
    let mut hits = 0;
    for at in 0..24 {
        let at = seed.wrapping_mul(31).wrapping_add(at * 7919);
        let fact = |at: usize| {
            let is = match at % 3 {
                0 => Is::Datum(pick(&world.things, at / 3 % 7)),
                _ => Is::Content(pick(&contents()[1..], at / 3).unwrap()),
            };
            let field = match at / 7 % 9 {
                8 => v::ALIAS,
                _ => pick(&world.fields, at / 7),
            };
            (field, is)
        };
        let state = if (at / 18).is_multiple_of(3) {
            State::Unknown
        } else {
            State::Stale
        };
        let mut asked = Asked {
            history_too: at.is_multiple_of(5),
            ..Default::default()
        };
        match at % 9 {
            0 => asked.words = Some(pick(&texts, at / 9)),
            1 => asked.facts = vec![fact(at / 9)],
            2 => {
                asked.words = Some(pick(&texts, at / 9));
                asked.facts = vec![fact(at / 11)];
            }
            3 => asked.state = Some(state),
            4 => asked.from = vec![pick(&world.all, at / 9)],
            5 => {
                asked.from = vec![pick(&world.things, at / 9 % 7)];
                asked.state = at.is_multiple_of(2).then_some(state);
            }
            6 => {
                asked.from = vec![pick(&world.things, at / 9 % 7)];
                asked.words = Some(pick(&texts, at / 9));
            }
            7 => asked.facts = vec![fact(at / 9), fact(at / 13)],
            _ => {
                asked.words = Some(pick(&texts, at / 9));
                asked.state = at.is_multiple_of(2).then_some(state);
            }
        }
        let mut settings = Settings::of(world.view, NOW);
        settings.scopes = match at / 3 % 4 {
            0 => vec![Some(world.stories[0])],
            1 => vec![None, Some(world.stories[1])],
            _ => vec![None],
        };
        match at / 5 % 6 {
            0 => settings.is_whole = true,
            1 => settings.only = Some(vec![world.people[1]]),
            _ => {}
        }
        if (at / 7).is_multiple_of(5) && !world.points.is_empty() {
            let point = pick(&world.points, at / 2);
            // What was recorded later is not known then, and is refused.
            if asked.from.iter().all(|from| *from < point) {
                settings.recorded_by = Some(RecordedBy::Datum(point));
            }
        }
        if (at / 11).is_multiple_of(4) && asked.state.is_none() && asked.from.is_empty() {
            settings.world_time = Some(WorldTime::Time(moment::parse("2041-01-01").unwrap()));
        }
        hits += compare(&memory, &file, &world, &settings, &asked)?;
        if at.is_multiple_of(4) {
            settings.scopes = vec![None];
            for only in [None, Some(vec![world.people[1]])] {
                settings.only = only;
                compare_aliases(&memory, &file, &settings, pick(&["nurse", "ada", "Éclair"], at / 4))?;
            }
        }
    }
    if std::env::var("SHOW").is_ok() {
        eprintln!("SHOW hits={hits}");
    }
    Ok(())
}

/// R1064: of those that were merged, a search with the history gives the one that it gives without it. When that is none, it
/// gives the first recorded.
#[test]
fn a_removed_one_of_the_merged_is_not_given_for_one_that_is_there() {
    let folder = tempfile::tempdir().unwrap();
    let mut stores: [Box<dyn Store>; 2] = [
        Box::new(Memory::default()),
        Box::new(Sqlite::open(&folder.path().join("a.dna")).unwrap()),
    ];
    for store in &mut stores {
        let world = new_world(store.as_mut());
        let (me, stranger) = (world.people[0], world.people[2]);
        let mut put = |by: Id, datum: NewDatum| {
            let capture = Capture {
                datums: vec![datum],
                by: Some(by.into()),
                view: Some(world.view),
                ..Default::default()
            };
            store.capture(&capture, NOW).unwrap().datums[0].id
        };
        // The view does not trust who recorded the first one.
        let first = put(stranger, NewDatum::saying("Ben Ott"));
        let mine = put(me, NewDatum::saying("Ben"));
        put(me, NewDatum::fact(mine, world.fields[0]).with("plumber"));
        put(me, NewDatum::new().link(v::REMOVES, mine));
        put(me, NewDatum::new().link(v::DUPLICATE, mine).link(v::OF, first));
        // The same, where the removed one was recorded first.
        let dan = put(me, NewDatum::saying("Dan"));
        let there = put(stranger, NewDatum::saying("Dan Ott"));
        put(me, NewDatum::fact(dan, world.fields[0]).with("baker"));
        put(me, NewDatum::new().link(v::REMOVES, dan));
        put(me, NewDatum::new().link(v::DUPLICATE, dan).link(v::OF, there));
        // Both of these count, and both are removed. The first was merged into the other.
        let old = put(me, NewDatum::saying("Cleo Ott"));
        let new = put(me, NewDatum::saying("Cleo"));
        put(me, NewDatum::fact(new, world.fields[0]).with("cook"));
        put(me, NewDatum::new().link(v::DUPLICATE, old).link(v::OF, new));
        put(me, NewDatum::new().link(v::REMOVES, old).link(v::REMOVES, new));
        let settings = Settings::of(world.view, NOW);
        for (words, history_too, given) in [
            ("plumber", false, vec![first]),
            ("plumber", true, vec![first]),
            ("baker", false, vec![there]),
            ("baker", true, vec![there]),
            ("cook", false, vec![]),
            ("cook", true, vec![old]),
        ] {
            let asked = Asked {
                words: Some(words),
                history_too,
                ..Default::default()
            };
            let (found, ..) = searched(store.as_ref(), &settings, &asked, Limits::default());
            let found: Vec<Id> = found[0].found.iter().map(|one| one.datum).collect();
            assert_eq!(found, given, "R1064: {asked:?}");
        }
    }
}

/// R1064: those that were merged and that only the history shows are given by the first recorded of them, because without the
/// history the search gives none.
#[test]
fn what_only_the_history_shows_of_the_merged_gives_the_first_recorded() {
    let folder = tempfile::tempdir().unwrap();
    let mut stores: [Box<dyn Store>; 2] = [
        Box::new(Memory::default()),
        Box::new(Sqlite::open(&folder.path().join("a.dna")).unwrap()),
    ];
    for store in &mut stores {
        // Ada and the nurse are in the first view. The second one is about them only by what is recorded here.
        let world = new_world(store.as_mut());
        let (ada, nurse) = (world.things[0], world.things[1]);
        let put = |store: &mut dyn Store, datum: NewDatum| {
            let capture = Capture {
                datums: vec![datum],
                by: Some(world.people[0].into()),
                view: Some(world.view),
                ..Default::default()
            };
            store.capture(&capture, NOW).unwrap().datums[0].id
        };
        let merge = put(
            store.as_mut(),
            NewDatum::new().link(v::DUPLICATE, ada).link(v::OF, nurse),
        );
        let found = |store: &dyn Store, words, history_too| -> Vec<Id> {
            let asked = Asked {
                words: Some(words),
                history_too,
                ..Default::default()
            };
            let (found, ..) = searched(store, &Settings::of(world.view, NOW), &asked, Limits::default());
            found[0].found.iter().map(|one| one.datum).collect()
        };
        put(store.as_mut(), NewDatum::new().link(v::REMOVES, merge));
        // A removed merge still makes them one (store#R1203), and brings neither into the view (store#K64).
        assert_eq!(found(store.as_ref(), "nurse", false), []);
        assert_eq!(found(store.as_ref(), "nurse", true), [ada], "R1064");
        // Once something else brings one in, the search gives the same with the history as without it.
        put(store.as_mut(), NewDatum::fact(nurse, world.fields[0]).with("cook"));
        assert_eq!(found(store.as_ref(), "nurse", false), [nurse]);
        assert_eq!(found(store.as_ref(), "nurse", true), [nurse], "R1064");
    }
}

/// The matches of a question for words, each with what it leads to.
type Leads = Vec<(Id, Option<Vec<Id>>)>;

/// What the search gives, and what the question for words gives.
fn search_and_words(store: &dyn Store, settings: &Settings, said: &'static str) -> (Vec<Id>, Leads) {
    let asked = Asked {
        words: Some(said),
        ..Default::default()
    };
    let (found, reader) = searched(store, settings, &asked, Limits::default());
    let things: Vec<Id> = found[0].found.iter().map(|one| one.datum).collect();
    let words = Words::of(said).unwrap();
    let part = reader
        .holding_part(&words, false, None, None, Toward::Start, 9999)
        .unwrap();
    let mut listing = Listing::default();
    let leads = part.matches.iter().map(|one| {
        let leads = reader.leads(&words, one.datum, None, &mut listing).unwrap();
        let leads = leads.map(|leads| leads.iter().map(|lead| lead.datum).collect::<Vec<Id>>());
        (one.datum, leads)
    });
    let leads = leads.collect();
    (things, leads)
}

/// Records some datums together, by the first person.
fn together(world: &World, store: &mut dyn Store, view: Id, datums: Vec<NewDatum>) -> Vec<Id> {
    let capture = Capture {
        datums,
        by: Some(world.people[0].into()),
        view: Some(view),
        ..Default::default()
    };
    store.capture(&capture, NOW).unwrap().ids()
}

/// R1005: what a text is was decided when it was recorded, and a view shows only what is seen in it. A text of its own is
/// found as itself, whoever makes it an alias and wherever. A text that was recorded for an alias stays that.
#[test]
fn a_text_stays_what_it_was_recorded_as() {
    let found = |store: &dyn Store, view: Id, said| search_and_words(store, &Settings::of(view, NOW), said);
    let alias = |text: Id, of: Id| NewDatum::new().link(v::ALIAS, text).link(v::OF, of);
    in_two_views(|world, other, store, put| {
        let view = world.view;
        // A text of its own, which another view makes an alias of something there.
        let text = put(store, view, NewDatum::saying("zeta"));
        let kim = put(store, other, NewDatum::saying("Kim"));
        let itself = (vec![text], vec![(text, None)]);
        assert_eq!(found(store, view, "zeta"), itself);
        let connection = put(store, other, alias(text, kim));
        assert_eq!(found(store, view, "zeta"), itself, "R1005");
        let as_alias = (vec![kim], vec![(text, Some(vec![kim]))]);
        assert_eq!(found(store, other, "zeta"), as_alias, "R1064");
        let here = put(store, view, alias(text, world.things[0]));
        put(
            store,
            view,
            NewDatum::fact(world.things[0], world.fields[0]).with("cook"),
        );
        let both = vec![(text, Some(vec![world.things[0], text]))];
        assert_eq!(found(store, view, "zeta"), (vec![text, world.things[0]], both), "R1005");
        for one in [connection, here] {
            put(store, view, NewDatum::new().link(v::WITHDRAWS, one));
        }
        assert_eq!(found(store, view, "zeta"), itself, "R1005");
        assert_eq!(found(store, other, "zeta"), (vec![], vec![]), "R1005");
        // It goes with none of those that it is an alias of.
        put(store, other, alias(text, kim));
        put(store, other, NewDatum::new().link(v::REMOVES, kim));
        assert_eq!(found(store, view, "zeta"), itself, "R1141");
        assert_eq!(found(store, other, "zeta"), (vec![], vec![]), "R1143");

        // A text that was recorded for an alias stays that, whatever connects it later.
        let capture = Capture {
            datums: vec![
                NewDatum::saying("Lee"),
                NewDatum::saying("omega"),
                NewDatum::new().link(v::ALIAS, Ref::New(1)).link(v::OF, Ref::New(0)),
            ],
            by: Some(world.people[0].into()),
            view: Some(view),
            ..Default::default()
        };
        let ids = store.capture(&capture, NOW).unwrap().ids();
        let as_alias = (vec![ids[0]], vec![(ids[1], Some(vec![ids[0]]))]);
        assert_eq!(found(store, view, "omega"), as_alias);
        put(store, view, NewDatum::saying("a note").link(v::DERIVED_FROM, ids[1]));
        assert_eq!(found(store, view, "omega"), as_alias, "R1005");
        put(store, view, NewDatum::new().link(v::WITHDRAWS, ids[2]));
        assert_eq!(
            found(store, view, "omega"),
            (vec![], vec![(ids[1], Some(vec![]))]),
            "R1005"
        );
    });
}

/// R1064: an alias is found by what connects it, also when its text is the value of a fact, was removed, or is of a story.
#[test]
fn an_alias_is_found_wherever_it_is_listed() {
    in_two_views(|world, _, store, put| {
        let (view, field) = (world.view, world.fields[0]);
        let fact = put(store, view, NewDatum::fact(world.things[1], field).with("alpha"));
        let gone = put(store, view, NewDatum::saying("beta"));
        let note = NewDatum::saying("gamma").link(v::CLAIMED_IN, world.stories[0]);
        let note = put(store, view, note);
        let kim = put(store, view, NewDatum::saying("Kim"));
        for text in [fact, gone, note] {
            put(store, view, NewDatum::new().link(v::ALIAS, text).link(v::OF, kim));
        }
        put(store, view, NewDatum::new().link(v::REMOVES, gone));
        let settings = Settings::of(view, NOW);
        let listed = Reader::new(store, &settings).unwrap().aliased(None, Some(kim), false);
        assert_eq!(listed.unwrap().len(), 3);
        let found = |words: Option<&'static str>, facts: Vec<(Id, Is)>| -> Vec<Id> {
            let asked = Asked {
                words,
                facts,
                ..Default::default()
            };
            let (found, ..) = searched(store, &settings, &asked, Limits::default());
            found[0].found.iter().map(|one| one.datum).collect()
        };
        assert_eq!(found(Some("alpha"), vec![]), [kim, world.things[1]], "R1064");
        assert_eq!(found(Some("beta"), vec![]), [kim], "R1064");
        assert_eq!(found(Some("gamma"), vec![]), [kim], "R1064");
        // Who is called as a value of somebody else does not have that value.
        let alpha = Is::Content(Content::Text("alpha".into()));
        assert_eq!(found(None, vec![(field, alpha)]), [world.things[1]], "R1063");
    });
}

/// R1069: a note of a story counts outside of it too, because it withdraws something. There another datum ended it.
#[test]
fn a_story_is_named_where_a_note_that_was_ended_here_still_holds() {
    let folder = tempfile::tempdir().unwrap();
    let mut stores: [Box<dyn Store>; 2] = [
        Box::new(Memory::default()),
        Box::new(Sqlite::open(&folder.path().join("a.dna")).unwrap()),
    ];
    for store in &mut stores {
        let world = new_world(store.as_mut());
        let (ada, every, story) = (world.things[0], world.fields[1], world.stories[0]);
        let mut put = |datum: NewDatum| {
            let capture = Capture {
                datums: vec![datum],
                by: Some(world.people[0].into()),
                view: Some(world.view),
                ..Default::default()
            };
            store.capture(&capture, NOW).unwrap().ids()[0]
        };
        put(NewDatum::fact(ada, every).with("kept"));
        let old = put(NewDatum::fact(ada, every).with("old"));
        let note = NewDatum::saying("nurse").link(v::CLAIMED_IN, story);
        let note = put(note.link(v::WITHDRAWS, old));
        put(NewDatum::saying("other").link(v::FOLLOWS, note));
        for (scope, given, also_in) in [(None, vec![], vec![story]), (Some(story), vec![note], vec![])] {
            let mut settings = Settings::of(world.view, NOW);
            settings.scopes = vec![scope];
            let asked = Asked {
                words: Some("nurse"),
                ..Default::default()
            };
            let (found, ..) = searched(store.as_ref(), &settings, &asked, Limits::default());
            let things: Vec<Id> = found[0].found.iter().map(|one| one.datum).collect();
            assert_eq!((things, &found[0].also_in), (given, &also_in), "R1069: {scope:?}");
        }
    }
}

/// R1064: of the merged, the one is given that the newest things and notes would give. That question names nothing, so one
/// that is seen only because the search names it is not given for one that is there.
#[test]
fn one_of_the_merged_that_is_seen_only_as_it_is_named_is_not_given() {
    let folder = tempfile::tempdir().unwrap();
    let mut stores: [Box<dyn Store>; 2] = [
        Box::new(Memory::default()),
        Box::new(Sqlite::open(&folder.path().join("a.dna")).unwrap()),
    ];
    for store in &mut stores {
        let world = new_world(store.as_mut());
        let me = world.people[0];
        let other = NewView {
            name: "other".into(),
            by: Some(Who::Held(me)),
            ..Default::default()
        };
        let other = store.capture(&other.capture(&**store).unwrap(), NOW).unwrap().ids()[0];
        let mut put = |view: Id, datum: NewDatum| {
            let capture = Capture {
                datums: vec![datum],
                by: Some(me.into()),
                view: Some(view),
                ..Default::default()
            };
            store.capture(&capture, NOW).unwrap().ids()[0]
        };
        let ours = put(world.view, NewDatum::saying("ours"));
        // It says something of a thing that the view does not have, so it is not seen there.
        let theirs = put(other, NewDatum::saying("theirs").link(v::MEMBER, world.things[1]));
        put(other, NewDatum::new().link(v::DUPLICATE, ours).link(v::OF, theirs));
        let job = NewDatum::fact(ours, world.fields[0]).with("cook");
        put(world.view, job.link(v::DERIVED_FROM, ours));
        let settings = Settings::of(world.view, NOW);
        let newest = Reader::new(store.as_ref(), &settings)
            .unwrap()
            .newest(None, Toward::Start, 99)
            .unwrap();
        assert!(newest.contains(&ours) && !newest.contains(&theirs), "{newest:?}");
        for named in [ours, theirs] {
            let asked = Asked {
                from: vec![named],
                ..Default::default()
            };
            let (found, ..) = searched(store.as_ref(), &settings, &asked, Limits::default());
            let found: Vec<Id> = found[0].found.iter().map(|one| one.datum).collect();
            assert_eq!(found, [ours], "R1064");
        }
    }
}

/// R1069: the text of an alias is given in the story in which something is said of it, and there it is found.
#[test]
fn a_story_is_named_in_which_something_is_said_of_the_text_of_an_alias() {
    let folder = tempfile::tempdir().unwrap();
    let mut stores: [Box<dyn Store>; 2] = [
        Box::new(Memory::default()),
        Box::new(Sqlite::open(&folder.path().join("a.dna")).unwrap()),
    ];
    for store in &mut stores {
        let world = new_world(store.as_mut());
        let story = world.stories[0];
        let mut put = |datum: NewDatum| {
            let capture = Capture {
                datums: vec![datum],
                by: Some(world.people[0].into()),
                view: Some(world.view),
                ..Default::default()
            };
            store.capture(&capture, NOW).unwrap().ids()[0]
        };
        let zeta = put(NewDatum::saying("zeta"));
        put(NewDatum::new().link(v::ALIAS, zeta).link(v::OF, world.things[0]));
        put(NewDatum::new().link(v::REMOVES, world.things[0]));
        // The search begins with the rarest word, which is then zeta. Nothing outside of the story fits it.
        for thing in [world.things[1], world.things[2]] {
            put(NewDatum::fact(thing, world.fields[0]).with("cook"));
        }
        put(NewDatum::fact(zeta, world.fields[0])
            .with("cook")
            .link(v::CLAIMED_IN, story));
        for (scope, given, also_in) in [(None, vec![], vec![story]), (Some(story), vec![zeta], vec![])] {
            let mut settings = Settings::of(world.view, NOW);
            settings.scopes = vec![scope];
            let asked = Asked {
                words: Some("zeta cook"),
                ..Default::default()
            };
            let (found, ..) = searched(store.as_ref(), &settings, &asked, Limits::default());
            let things: Vec<Id> = found[0].found.iter().map(|one| one.datum).collect();
            assert_eq!((things, &found[0].also_in), (given, &also_in), "R1069: {scope:?}");
        }
    }
}

/// store#R12: only what a question names counts as in the view for it. A search by `stale` judges the kept answers that it
/// finds and names none of them, so what one of them was merged with stays out of the view.
#[test]
fn an_answer_that_a_search_judges_brings_nothing_into_the_view() {
    let folder = tempfile::tempdir().unwrap();
    let mut stores: [Box<dyn Store>; 2] = [
        Box::new(Memory::default()),
        Box::new(Sqlite::open(&folder.path().join("a.dna")).unwrap()),
    ];
    for store in &mut stores {
        let world = new_world(store.as_mut());
        let me = world.people[0];
        let other = NewView {
            name: "other".into(),
            by: Some(Who::Held(me)),
            ..Default::default()
        };
        let other = store.capture(&other.capture(&**store).unwrap(), NOW).unwrap().ids()[0];
        let mut put = |view: Id, datum: NewDatum| {
            let capture = Capture {
                datums: vec![datum],
                by: Some(me.into()),
                view: Some(view),
                ..Default::default()
            };
            store.capture(&capture, NOW).unwrap().ids()[0]
        };
        let (thing, job) = (world.things[1], world.fields[0]);
        let source = put(world.view, NewDatum::fact(thing, job).with("cook"));
        let answer = NewDatum::fact(world.things[0], job).with("cook");
        let answer = put(world.view, answer.link(v::DERIVED_FROM, source));
        put(
            world.view,
            NewDatum::fact(thing, job).with("nurse").link(v::REPLACES, source),
        );
        let theirs = put(other, NewDatum::saying("theirs"));
        put(other, NewDatum::new().link(v::DUPLICATE, theirs).link(v::OF, answer));
        let asked = Asked {
            state: Some(State::Stale),
            ..Default::default()
        };
        let settings = Settings::of(world.view, NOW);
        let is_shown = |reader: &Reader<'_, dyn Store + '_>| reader.is_shown(theirs).unwrap();
        assert!(!is_shown(&Reader::new(store.as_ref(), &settings).unwrap()));
        let (found, reader) = searched(store.as_ref(), &settings, &asked, Limits::default());
        assert_eq!(found[0].found[0].fits[0].datum, answer);
        assert!(!is_shown(&reader), "R12");
    }
}

/// R1063, R1064: a name of no scope counts in every scope, so the text of an alias that has one is given in each story too.
#[test]
fn a_name_of_no_scope_gives_the_text_of_an_alias_in_a_story() {
    in_two_views(|world, _, store, put| {
        let ada = world.things[0];
        let capture = Capture {
            datums: vec![
                NewDatum::saying("zeta"),
                NewDatum::new().link(v::ALIAS, Ref::New(0)).link(v::OF, ada),
            ],
            by: Some(world.people[0].into()),
            view: Some(world.view),
            ..Default::default()
        };
        let zeta = store.capture(&capture, NOW).unwrap().ids()[0];
        put(store, world.view, NewDatum::fact(zeta, v::NAME).with("Zoe"));
        for scope in [None, Some(world.stories[0])] {
            for (words, given) in [("zeta", vec![zeta, ada]), ("zoe", vec![zeta])] {
                let mut settings = Settings::of(world.view, NOW);
                settings.scopes = vec![scope];
                let asked = Asked {
                    words: Some(words),
                    ..Default::default()
                };
                let (found, ..) = searched(store, &settings, &asked, Limits::default());
                let things: Vec<Id> = found[0].found.iter().map(|one| one.datum).collect();
                assert_eq!(things, given, "R1064: {words} {scope:?}");
            }
        }
    });
}

/// A world in each kind of store, a second view beside its own, and what puts a datum into one of them.
fn in_two_views(check: impl Fn(&World, Id, &mut dyn Store, &dyn Fn(&mut dyn Store, Id, NewDatum) -> Id)) {
    let folder = tempfile::tempdir().unwrap();
    let mut stores: [Box<dyn Store>; 2] = [
        Box::new(Memory::default()),
        Box::new(Sqlite::open(&folder.path().join("a.dna")).unwrap()),
    ];
    for store in &mut stores {
        let world = new_world(store.as_mut());
        let me = world.people[0];
        let other = NewView {
            name: "other".into(),
            by: Some(Who::Held(me)),
            ..Default::default()
        };
        let other = store.capture(&other.capture(&**store).unwrap(), NOW).unwrap().ids()[0];
        let put = |store: &mut dyn Store, view: Id, datum: NewDatum| {
            let capture = Capture {
                datums: vec![datum],
                by: Some(me.into()),
                view: Some(view),
                ..Default::default()
            };
            store.capture(&capture, NOW).unwrap().ids()[0]
        };
        check(&world, other, store.as_mut(), &put);
    }
}

/// R1064: a search gives the one of the merged that the newest things have, also in a story that was removed (R1142).
#[test]
fn a_search_in_a_removed_story_gives_what_the_newest_things_have() {
    in_two_views(|world, other, store, put| {
        let story = put(store, other, NewDatum::saying("story"));
        let gone = put(
            store,
            world.view,
            NewDatum::fact(world.things[1], world.fields[0]).with("cook"),
        );
        // Only a question for history has this one in the view, since it is of what was removed there.
        let theirs = put(store, other, NewDatum::saying("zeta").link(v::MEMBER, world.things[1]));
        let ours = put(store, world.view, NewDatum::saying("zeta"));
        put(store, world.view, NewDatum::new().link(v::REMOVES, gone));
        put(
            store,
            other,
            NewDatum::new().link(v::DUPLICATE, ours).link(v::OF, theirs),
        );
        put(store, other, NewDatum::new().link(v::REMOVES, story));
        let mut settings = Settings::of(world.view, NOW);
        settings.scopes = vec![Some(story)];
        let newest = Reader::new(store, &settings)
            .unwrap()
            .newest(None, Toward::Start, 99)
            .unwrap();
        let newest: Vec<Id> = newest.into_iter().filter(|id| [ours, theirs].contains(id)).collect();
        let asked = Asked {
            words: Some("zeta"),
            ..Default::default()
        };
        let (found, ..) = searched(store, &settings, &asked, Limits::default());
        let found: Vec<Id> = found[0].found.iter().map(|one| one.datum).collect();
        assert_eq!((newest.len(), found), (1, newest.clone()), "R1064");
    });
}

/// R1069: a story is named also when more than a thousand datums of other stories were recorded after its own.
#[test]
fn a_story_is_named_whose_datum_is_older_than_very_many_of_others() {
    in_two_views(|world, _, store, _| {
        let mut say = |story: Id, thing: Id, many: usize| {
            let fact = NewDatum::fact(thing, world.fields[0]).with("zebra");
            let capture = Capture {
                datums: vec![fact.link(v::CLAIMED_IN, story); many],
                by: Some(world.people[0].into()),
                view: Some(world.view),
                ..Default::default()
            };
            store.capture(&capture, NOW).unwrap();
        };
        say(world.stories[0], world.things[0], 1);
        say(world.stories[1], world.things[1], 1_100);
        let asked = Asked {
            words: Some("zebra"),
            ..Default::default()
        };
        let (found, ..) = searched(store, &Settings::of(world.view, NOW), &asked, Limits::default());
        assert_eq!(
            (found[0].count, &found[0].also_in),
            (0, &world.stories[..2].to_vec()),
            "R1069"
        );
    });
}

/// R1069, R1330: who recorded a thing says so in every scope, so a story is named in which the other parts fit. Whoever
/// recorded only the fact there did not record the thing.
#[test]
fn a_story_is_named_in_a_search_for_what_somebody_recorded() {
    in_two_views(|world, _, store, _| {
        let [me, them] = [world.people[0], world.people[1]];
        let zeta = NewDatum::fact(world.things[0], world.fields[0]).with("zeta");
        let capture = Capture {
            datums: vec![zeta.link(v::CLAIMED_IN, world.stories[0])],
            by: Some(them.into()),
            view: Some(world.view),
            ..Default::default()
        };
        store.capture(&capture, NOW).unwrap();
        for (by, also_in) in [(me, vec![world.stories[0]]), (them, vec![])] {
            let asked = Asked {
                words: Some("zeta"),
                facts: vec![(v::BY, Is::Datum(by))],
                ..Default::default()
            };
            let (found, ..) = searched(store, &Settings::of(world.view, NOW), &asked, Limits::default());
            assert_eq!((found[0].count, &found[0].also_in), (0, &also_in), "{by:?}");
        }
    });
}

/// R1344: a search passes over what was taken back, also where it asks whether a story has more, and what a text is
/// an alias of. What it had ended holds again.
#[test]
fn a_search_passes_over_what_was_taken_back() {
    in_two_views(|world, _, store, put| {
        let (view, story, field) = (world.view, world.stories[0], world.fields[0]);
        let me = world.people[0];
        let take_back = |store: &mut dyn Store, what: Id| {
            put(
                store,
                view,
                NewDatum::new().link(v::WITHDRAWS, what).link(v::REMOVES, what),
            );
        };
        let found = |store: &dyn Store, words: &'static str, facts: &[(Id, Is)]| {
            let asked = Asked {
                words: Some(words),
                facts: facts.to_vec(),
                ..Default::default()
            };
            let (found, ..) = searched(store, &Settings::of(view, NOW), &asked, Limits::default());
            let things: Vec<Id> = found[0].found.iter().map(|one| one.datum).collect();
            (things, found[0].also_in.clone())
        };
        let by_me = [(v::BY, Is::Datum(me))];
        let of_story = |saying: &str| {
            NewDatum::fact(world.things[0], field)
                .with(saying)
                .link(v::CLAIMED_IN, story)
        };
        let first = put(store, view, of_story("zebra"));
        let next = put(store, view, of_story("lion").link(v::FOLLOWS, first));
        for facts in [&[][..], &by_me] {
            assert_eq!(found(store, "zebra", facts), (vec![], vec![]));
            assert_eq!(found(store, "lion", facts), (vec![], vec![story]));
        }
        take_back(store, next);
        for facts in [&[][..], &by_me] {
            assert_eq!(found(store, "zebra", facts), (vec![], vec![story]), "R1069");
            assert_eq!(found(store, "lion", facts), (vec![], vec![]), "R1069");
        }

        // A text that was recorded for itself stays that, and finds a thing for as long as it is an alias of that.
        let kim = put(store, view, NewDatum::saying("Kim"));
        let text = put(store, view, NewDatum::saying("omega"));
        let alias = NewDatum::new().link(v::ALIAS, text).link(v::OF, kim);
        let alias = put(store, view, alias);
        assert_eq!(found(store, "omega", &by_me).0, [text, kim], "R1005");
        take_back(store, alias);
        assert_eq!(found(store, "omega", &by_me).0, [text], "R1005");

        // A thing that was taken back is in no story.
        take_back(store, world.things[0]);
        assert_eq!(found(store, "zebra", &by_me), (vec![], vec![]));
    });
}

/// Nothing in a search may need more room for each step of a chain, or a service would stop.
#[test]
fn a_remark_at_the_end_of_a_long_chain_tells_of_its_thing() {
    let mut store = Memory::default();
    let world = new_world(&mut store);
    let thing = world.things[0];
    let mut capture = Capture {
        by: Some(world.people[0].into()),
        view: Some(world.view),
        ..Default::default()
    };
    let field = world.fields[0];
    let mut about = Ref::Held(thing);
    for at in 0..100_000 {
        let says = if at == 99_999 { "zebra" } else { "remark" };
        capture.datums.push(NewDatum::fact(about, field).with(says));
        about = Ref::New(at);
    }
    let last = store.capture(&capture, NOW).unwrap().datums[99_999].id;
    let asked = Asked {
        words: Some("zebra"),
        facts: vec![],
        from: vec![],
        state: None,
        history_too: false,
    };
    let settings = Settings::of(world.view, NOW);
    let (found, ..) = searched(&store, &settings, &asked, Limits::default());
    let one = &found[0].found[0];
    assert_eq!((one.datum, one.fits[0].datum), (thing, last), "R1063");
}

/// Corrections and removals can be a chain of any length, and a search over it still ends.
#[test]
fn a_search_over_a_long_chain_of_changes_ends() {
    let mut store = Memory::default();
    let world = new_world(&mut store);
    let (thing, field) = (world.things[0], world.fields[0]);
    let mut put = |datum: NewDatum| {
        let capture = Capture {
            datums: vec![datum],
            by: Some(world.people[0].into()),
            view: Some(world.view),
            ..Default::default()
        };
        store.capture(&capture, NOW).unwrap().datums[0].id
    };
    let text = || NewDatum::fact(thing, field).with("remark").link(v::DERIVED_FROM, thing);
    let (mut edited, mut taken_back) = (put(text()), put(text()));
    // Fewer than are looked at one by one (R1068).
    for _ in 0..200 {
        edited = put(text().link(v::REPLACES, edited));
    }
    for _ in 0..1000 {
        taken_back = put(NewDatum::saying("gone").link(v::REMOVES, taken_back));
    }
    let settings = Settings::of(world.view, NOW);
    for history_too in [false, true] {
        for (words, from, stale) in [
            (Some("remark"), vec![], false),
            (None, vec![thing], false),
            (None, vec![], true),
        ] {
            let asked = Asked {
                words,
                facts: vec![],
                from,
                state: stale.then_some(State::Stale),
                history_too,
            };
            let found = searched(&store, &settings, &asked, Limits::default()).0.remove(0);
            assert!(
                stale || found.found.iter().any(|one| one.datum == thing),
                "R1063: {asked:?}"
            );
        }
    }
}

/// The index holds only the beginning of a long text, and a limit is of those that are equal (R1068).
#[test]
fn long_texts_that_begin_alike_are_told_apart_before_they_are_counted() {
    let folder = tempfile::tempdir().unwrap();
    let mut file = Sqlite::open(&folder.path().join("a.dna")).unwrap();
    let world = new_world(&mut file);
    let long = |end: &str| format!("{} {end}", "word ".repeat(30));
    let mut capture = Capture {
        by: Some(world.people[0].into()),
        view: Some(world.view),
        ..Default::default()
    };
    for at in 0..40 {
        let thing = capture.datums.len();
        let end = if at < 2 { "same" } else { "other" };
        capture.datums.push(NewDatum::new());
        capture
            .datums
            .push(NewDatum::fact(Ref::New(thing), world.fields[0]).with(long(end).as_str()));
    }
    file.capture(&capture, NOW).unwrap();
    let asked = Asked {
        facts: vec![(world.fields[0], Is::Content(Content::Text(long("same"))))],
        ..Default::default()
    };
    let settings = Settings::of(world.view, NOW);
    for (proposed, count, is_all) in [(1, 1, false), (2, 2, true)] {
        let limits = Limits {
            proposed,
            ..Limits::default()
        };
        let found = searched(&file, &settings, &asked, limits).0.remove(0);
        assert_eq!((found.count, found.counted_all), (count, is_all), "R1068: {proposed}");
    }
}

/// The limits as they are, on more things than they allow (R1068).
#[test]
fn more_than_a_search_looks_at_is_told_and_an_exact_name_is_found() {
    let folder = tempfile::tempdir().unwrap();
    let mut file = Sqlite::open(&folder.path().join("a.dna")).unwrap();
    let world = new_world(&mut file);
    let (job, summary) = (world.fields[0], world.fields[1]);
    let mut captures = vec![];
    for at in 0..10_200 {
        let name = if at == 0 { "Ward" } else { "Person" };
        let note = if at == 5000 {
            "in the ward with a zebra"
        } else {
            "in the ward"
        };
        let mut datums = vec![
            NewDatum::new(),
            NewDatum::fact(Ref::New(0), v::NAME).with(name),
            NewDatum::fact(Ref::New(0), job).with("nurse"),
            NewDatum::fact(Ref::New(0), summary).with(note),
        ];
        if at < 600 {
            datums[3] = datums[3].clone().link(v::DERIVED_FROM, Ref::New(2));
        }
        captures.push(Capture {
            datums,
            by: Some(world.people[0].into()),
            view: Some(world.view),
            ..Default::default()
        });
    }
    let first = file.capture_all(&captures, NOW)[0].as_ref().unwrap().datums[0].id;
    let zebra = first.later(5000 * 5);
    // What the 600 rest on is another now.
    let wrong: Vec<NewDatum> = (0..600)
        .map(|at| {
            NewDatum::fact(first.later(at * 5), job)
                .with("cook")
                .link(v::REPLACES, first.later(at * 5 + 2))
        })
        .collect();
    let wrong = Capture {
        datums: wrong,
        by: Some(world.people[0].into()),
        view: Some(world.view),
        ..Default::default()
    };
    file.capture(&wrong, NOW).unwrap();
    let settings = Settings::of(world.view, NOW);
    let nurse = || vec![(job, Is::Content(Content::Text("nurse".into())))];
    let ask = |words, facts, stale: bool| {
        let asked = Asked {
            words,
            facts,
            from: vec![],
            state: stale.then_some(State::Stale),
            history_too: false,
        };
        searched(&file, &settings, &asked, Limits::default()).0.remove(0)
    };
    let ward = ask(Some("ward"), vec![], false);
    assert!(
        !ward.counted_all && (10_000..=10_200).contains(&ward.count),
        "R1068: {}",
        ward.count
    );
    assert_eq!((ward.found[0].datum, ward.found[0].by_name), (first, true), "R1068");
    let rare = ask(Some("zebra ward"), nurse(), false);
    assert!(
        rare.counted_all && rare.count == 1 && rare.found[0].datum == zebra,
        "R1068: {rare:?}"
    );
    let both = ask(Some("ward"), nurse(), false);
    assert!(!both.counted_all && both.count > 0, "R1068: {}", both.count);
    let stale = ask(None, vec![], true);
    assert!(!stale.counted_all && stale.count == 500, "R1068: {}", stale.count);
    let none = ask(Some("quokka"), nurse(), false);
    assert!(none.counted_all && none.count == 0, "R1070");
}

fn cases() -> u32 {
    let asked = std::env::var("HISTORIES").ok().and_then(|cases| cases.parse().ok());
    asked.unwrap_or(40)
}

proptest! {
    #![proptest_config(ProptestConfig { cases: cases(), ..Default::default() })]
    #[test]
    fn a_search_finds_what_a_look_at_everything_finds_1(steps in prop::collection::vec(step(), 1..40), seed in 0..9999usize) {
        check(&steps, seed)?;
    }
    #[test]
    fn a_search_finds_what_a_look_at_everything_finds_2(steps in prop::collection::vec(step(), 1..40), seed in 0..9999usize) {
        check(&steps, seed)?;
    }
}

/// R1141, R1005: a label goes with what it is an alias of, whatever it connects itself, unless something is said of it.
#[test]
fn a_label_goes_along_unless_something_is_said_of_it() {
    in_two_views(|world, _, store, put| {
        let (view, settings) = (world.view, Settings::of(world.view, NOW));
        let of = |text: usize| NewDatum::new().link(v::ALIAS, Ref::New(text)).link(v::OF, Ref::New(0));
        let source = put(store, view, NewDatum::saying("a source"));
        let text = NewDatum::saying("sigma").link(v::DERIVED_FROM, source);
        let made = together(world, store, view, vec![NewDatum::saying("Lee"), text, of(1)]);
        let found = search_and_words(store, &settings, "sigma");
        assert_eq!(found, (vec![made[0]], vec![(made[1], Some(vec![made[0]]))]), "R1005");
        put(store, view, NewDatum::new().link(v::REMOVES, made[0]));
        assert_eq!(search_and_words(store, &settings, "sigma"), (vec![], vec![]), "R1141");

        // Something is said of this one from the start.
        let said = NewDatum::fact(Ref::New(1), world.fields[0]).with("cook");
        let datums = vec![NewDatum::saying("Kim"), NewDatum::saying("omega"), of(1), said];
        let made = together(world, store, view, datums);
        let (things, leads) = search_and_words(store, &settings, "omega");
        assert_eq!(BTreeSet::from_iter(things), BTreeSet::from([made[0], made[1]]), "R1063");
        assert_eq!(leads, [(made[1], Some(vec![made[0], made[1]]))], "R1005");
        put(store, view, NewDatum::new().link(v::REMOVES, made[0]));
        let itself = (vec![made[1]], vec![(made[1], None)]);
        assert_eq!(search_and_words(store, &settings, "omega"), itself, "R1141");
        put(store, view, NewDatum::new().link(v::REMOVES, made[3]));
        assert_eq!(search_and_words(store, &settings, "omega"), (vec![], vec![]), "R1141");
    });
}

/// R1005, R1064: a question for what some persons recorded goes by who recorded what connects an alias.
#[test]
fn an_alias_counts_as_the_word_of_who_connected_it() {
    in_two_views(|world, _, store, put| {
        let (view, homer) = (world.view, world.things[0]);
        let text = put(store, view, NewDatum::saying("sigma"));
        let alias = NewDatum::new().link(v::ALIAS, text).link(v::OF, homer);
        let by_other = Capture {
            datums: vec![alias],
            by: Some(world.people[1].into()),
            view: Some(view),
            ..Default::default()
        };
        store.capture(&by_other, NOW).unwrap();
        for (person, thing) in [(0, text), (1, homer), (2, view)] {
            let settings = Settings {
                only: Some(vec![world.people[person]]),
                ..Settings::of(view, NOW)
            };
            let (things, leads) = search_and_words(store, &settings, "sigma");
            let told: Vec<Id> = leads
                .iter()
                .flat_map(|(id, leads)| leads.clone().unwrap_or(vec![*id]))
                .collect();
            let expected = if person == 2 { vec![] } else { vec![thing] };
            assert_eq!((&things, &told), (&expected, &expected), "R1064: {person}");
        }
    });
}

/// R1005: not one is left out of very many texts that are given only as aliases.
#[test]
fn very_many_texts_that_only_an_alias_gives_are_all_given() {
    in_two_views(|world, other, store, _| {
        let texts = (0..2100).map(|at| NewDatum::saying(&*format!("sigma {at}"))).collect();
        let texts = together(world, store, other, texts);
        let homer = world.things[0];
        let of = |text: &Id| NewDatum::new().link(v::ALIAS, *text).link(v::OF, homer);
        together(world, store, world.view, texts.iter().map(of).collect());
        let mut settings = Settings::of(world.view, NOW);
        for only in [None, Some(vec![world.people[0]])] {
            settings.only = only;
            let (_, leads) = search_and_words(store, &settings, "sigma");
            assert_eq!(leads.len(), 2100, "R1005");
        }
    });
}

/// R1005: a name of two is of none of them, so it lists neither, and the alias does.
#[test]
fn a_name_of_two_does_not_take_the_place_of_an_alias() {
    in_two_views(|world, _, store, put| {
        let (view, homer) = (world.view, world.things[0]);
        let alias = NewDatum::new().link(v::ALIAS, Ref::New(0)).link(v::OF, homer);
        let text = together(world, store, view, vec![NewDatum::saying("sigma"), alias])[0];
        let name = NewDatum::fact(homer, v::NAME).with("sigma of two");
        let name = put(store, view, name.link(v::SUBJECT, world.things[1]));
        let settings = Settings::of(view, NOW);
        let reader = Reader::new(store as &dyn Store, &settings).unwrap();
        let (words, mut listing) = (Words::of("sigma").unwrap(), Listing::default());
        let mut listed = vec![];
        for one in [name, text] {
            let leads = reader.leads(&words, one, None, &mut listing).unwrap();
            let leads = leads.map(|all| all.iter().map(|lead| (lead.datum, lead.listed)).collect::<Vec<_>>());
            listed.push(leads.unwrap_or(vec![(one, true)]));
        }
        assert_eq!(listed, [vec![(name, true)], vec![(homer, true)]], "R1005");
    });
}

/// R1068, R1390: at a chapter of a story too, a thing is found by an alias that is exactly the words, when more datums fit them
/// than are looked at, and also when somebody else has the same text as a name.
#[test]
fn an_exact_alias_is_found_at_a_chapter_among_very_many() {
    in_two_views(|world, _, store, put| {
        let (view, story) = (world.view, world.stories[0]);
        let [line, chapter] = ["chapters", "chapter 1"].map(|text| put(store, view, NewDatum::saying(text)));
        let timeline = NewDatum::new().link(v::SUBJECT, story).link(v::TIMELINE, line);
        let place = NewDatum::saying(1).link(v::MEMBER, chapter).link(v::SET, line);
        let alias = NewDatum::new().link(v::ALIAS, Ref::New(0)).link(v::OF, world.things[0]);
        together(world, store, view, vec![NewDatum::saying("sigma"), alias]);
        together(world, store, view, vec![timeline, place]);
        put(store, view, NewDatum::fact(world.things[1], v::NAME).with("sigma"));
        put(store, view, NewDatum::saying("sigma of another"));
        let settings = Settings {
            scopes: vec![Some(story)],
            world_time: Some(WorldTime::Point(chapter)),
            ..Settings::of(view, NOW)
        };
        let asked = Asked {
            words: Some("sigma"),
            ..Default::default()
        };
        let few = Limits {
            proposed: 1,
            ..Limits::default()
        };
        let (found, ..) = searched(store, &settings, &asked, few);
        assert!(found[0].found.iter().any(|one| one.datum == world.things[0]), "R1068");
    });
}
