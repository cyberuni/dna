//! Laws that a person would expect of the new views, each tried on many random stores.
//!
//! A store is made from a story: a list of captures that name each other by a key. A law compares what two stories show, such
//! as one in which something was said and undone, and one in which it was never said. Where they differ, the story is made
//! smaller for as long as the law still breaks.
//!
//! `VIEW_WORLDS=5000` tries more stores of each law, as it does for the random worlds. `VIEW_LAW=3` tries only the third.

use crate::{
    model::{At, Moment},
    random::{Dice, Maker, DAY},
    world::{Entry, To, World},
};
use dna::{
    ask::inside::{is_in, is_seen},
    datum::{vocabulary as v, Id},
    memory::Memory,
};
use std::collections::{BTreeMap, BTreeSet, HashMap};

type Key = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rel {
    Subject,
    Field,
    Value,
    Set,
    Member,
    View,
    Includes,
    TakesOut,
    Replaces,
    Withdraws,
    Removes,
    Duplicate,
    Of,
}
use Rel::*;

#[derive(Clone, Debug, PartialEq)]
struct Op {
    key: Key,
    /// The view it is recorded in, or nowhere that anybody looks.
    place: Option<Key>,
    is_view: bool,
    links: Vec<(Rel, Key)>,
}

type Story = Vec<Op>;

const NAMES: [&str; 11] = [
    "mission", "crew", "night", "deep", "Ada", "Tom", "Ben", "job", "needs", "list1", "list2",
];
const VIEWS: [Key; 4] = [0, 1, 2, 3];
const PEOPLE: [Key; 3] = [4, 5, 6];
const FIELDS: [Key; 2] = [7, 8];
const LISTS: [Key; 2] = [9, 10];
/// The first key of what a law adds.
const NEW: Key = 1000;

fn name(key: Key) -> String {
    NAMES.get(key).map_or(format!("#{key}"), |name| name.to_string())
}

fn op(key: Key, place: Option<Key>, links: &[(Rel, Key)]) -> Op {
    Op {
        key,
        place,
        is_view: false,
        links: links.to_vec(),
    }
}

fn new_view(key: Key) -> Op {
    Op {
        is_view: true,
        ..op(key, None, &[])
    }
}

fn tell(story: &Story) -> String {
    let mut lines = vec![];
    for one in story.iter().filter(|one| one.key >= NAMES.len()) {
        let links: Vec<String> = one
            .links
            .iter()
            .map(|(rel, to)| format!("{rel:?} {}", name(*to)))
            .collect();
        let place = one.place.map_or("elsewhere".into(), name);
        let kind = if one.is_view { "a view" } else { "" };
        lines.push(format!("  #{} in {place}: {kind}{}", one.key, links.join(", ")));
    }
    lines.join("\n")
}

fn start() -> Story {
    let mut story: Story = VIEWS.iter().map(|key| new_view(*key)).collect();
    story.extend((VIEWS.len()..NAMES.len()).map(|key| op(key, None, &[])));
    story
}

struct Told {
    world: World,
    at: BTreeMap<Key, At>,
    /// The number of the capture of each.
    captures: HashMap<Key, usize>,
}

/// `None` when DNA refuses a capture.
fn play_by(story: &Story, author: Option<Key>) -> Option<Told> {
    let mut world = World::new(Box::new(Memory::default()));
    let main = world.view(None);
    let (mut at, mut captures) = (BTreeMap::new(), HashMap::new());
    for one in story {
        let made = if one.is_view {
            world.view(Some(main))
        } else {
            let mut links = vec![];
            for (rel, to) in &one.links {
                let role: Id = match rel {
                    Subject => v::SUBJECT,
                    Field => v::FIELD,
                    Value => v::VALUE,
                    Set => v::SET,
                    Member => v::MEMBER,
                    View => v::VIEW,
                    Includes => v::INCLUDES,
                    TakesOut => world.excludes,
                    Replaces => v::REPLACES,
                    Withdraws => v::WITHDRAWS,
                    Removes => v::REMOVES,
                    Duplicate => v::DUPLICATE,
                    Of => v::OF,
                };
                links.push((role, To::There(*at.get(to)?)));
            }
            let place = match one.place {
                Some(place) => Some(*at.get(&place)?),
                None => None,
            };
            let takes_back = one
                .links
                .iter()
                .any(|(rel, _)| [Replaces, Withdraws, Removes].contains(rel));
            let by = author.filter(|_| !takes_back).and_then(|key| at.get(&key).copied());
            let by = by.unwrap_or(world.ada);
            world.try_capture(place, by, &[Entry { date: None, links }])?[0]
        };
        captures.insert(one.key, world.captures - 1);
        at.insert(one.key, made);
    }
    Some(Told { world, at, captures })
}

fn play(story: &Story) -> Option<Told> {
    play_by(story, None)
}

/// What is in each view and what is seen there: for a view and a datum, both answers.
type Shown = BTreeMap<(Key, Key), (bool, bool)>;

impl Told {
    fn number(&self, key: Key) -> usize {
        let answers = self.world.model.at(self.world.now());
        let at = self.at[&key];
        (0..=at).find(|other| answers.are_one(*other, at)).unwrap()
    }

    fn shown(&self) -> Shown {
        self.shown_at(false, None)
    }

    fn shown_at(&self, for_history: bool, capture: Option<usize>) -> Shown {
        let mut moment = self.world.now();
        moment.for_history = for_history;
        moment.capture = capture.unwrap_or(moment.capture);
        let told = self.world.told(moment);
        let mut shown = Shown::new();
        for view in self.at.keys().filter(|key| self.is_a_view(**key)) {
            let look = self.world.look(self.at[view], moment);
            for (key, at) in &self.at {
                let id = self.world.ids[*at];
                let both = (is_in(&told, look, id).unwrap(), is_seen(&told, look, id).unwrap());
                shown.insert((*view, *key), both);
            }
        }
        shown
    }

    /// What the view took out last.
    fn taken_out(&self, view: Key) -> BTreeSet<Key> {
        let answers = self.world.model.at(self.world.now());
        let is_out = |key: &&Key| answers.is_out(self.at[&view], self.at[*key]);
        self.at.keys().filter(is_out).copied().collect()
    }

    fn is_there(&self, key: Key) -> bool {
        self.world.model.at(self.world.now()).is_there[self.at[&key]]
    }

    fn is_a_view(&self, key: Key) -> bool {
        let at = self.at[&key];
        self.world.model.all[at].links.is_empty() && VIEWS.contains(&key) || self.made_as_view(at)
    }

    fn made_as_view(&self, at: At) -> bool {
        let typed = self.world.model.all.get(at + 1);
        typed.is_some_and(|one| one.links.contains(&(crate::model::Role::Typed, at)))
    }

    /// This view, those that include it, and those that include one of these.
    fn reaching(&self, to: Key) -> BTreeSet<Key> {
        let answers = self.world.model.at(self.world.now());
        let views: Vec<Key> = self.at.keys().filter(|key| self.is_a_view(**key)).copied().collect();
        let to = self.at[&to];
        let mut all: BTreeSet<Key> = views
            .iter()
            .filter(|key| answers.are_one(self.at[*key], to))
            .copied()
            .collect();
        loop {
            let includes = |view: &&Key| all.iter().any(|one| answers.is_included(self.at[*view], self.at[one]));
            let more: Vec<Key> = views.iter().filter(includes).copied().collect();
            let before = all.len();
            all.extend(more);
            if all.len() == before {
                return all;
            }
        }
    }
}

/// Whether the law could be asked of this story, and what broke it.
enum Outcome {
    Holds,
    Skips,
    Breaks(String),
}
use Outcome::*;

fn same(left: &Shown, right: &Shown, but: &[Key]) -> Outcome {
    for ((view, key), was) in left {
        if but.contains(view) || but.contains(key) {
            continue;
        }
        let Some(is) = right.get(&(*view, *key)) else { continue };
        if was != is {
            let (view, key) = (name(*view), name(*key));
            return Breaks(format!(
                "{key} in {view}: (in, seen) is {was:?} on one side and {is:?} on the other"
            ));
        }
    }
    Holds
}

/// The story, and three keys and a number that were rolled for it.
type Law = fn(&Story, [Key; 3], usize) -> Outcome;

fn of(story: &Story, key: Key) -> Option<&Op> {
    story.iter().find(|one| one.key == key)
}

fn names(one: &Op, rel: Rel) -> Vec<Key> {
    one.links
        .iter()
        .filter(|(is, _)| *is == rel)
        .map(|(_, to)| *to)
        .collect()
}

fn is_named(story: &Story, key: Key) -> bool {
    story
        .iter()
        .any(|one| one.place == Some(key) || one.links.iter().any(|(_, to)| *to == key))
}

fn is_thing(story: &Story, key: Key) -> bool {
    of(story, key).is_some_and(|one| one.links.is_empty())
}

fn with(story: &Story, more: &[Op]) -> Story {
    [&story[..], more].concat()
}

fn without(story: &Story, key: Key) -> Story {
    story.iter().filter(|one| one.key != key).cloned().collect()
}

macro_rules! some {
    ($what:expr) => {
        match $what {
            Some(what) => what,
            None => return Skips,
        }
    };
}
macro_rules! only_if {
    ($what:expr) => {
        if !$what {
            return Skips;
        }
    };
}

fn say_of(rng: &mut Dice, story: &Story, key: Key) -> Op {
    let place = (!rng.chance(5)).then(|| rng.one(&VIEWS));
    let said: Vec<Key> = story
        .iter()
        .map(|one| one.key)
        .filter(|key| *key >= NAMES.len())
        .collect();
    let any = |rng: &mut Dice| match rng.roll(10) {
        0..=3 => rng.one(&VIEWS),
        4..=6 => rng.one(&LISTS),
        7 if !said.is_empty() => rng.one(&said),
        _ => rng.one(&PEOPLE),
    };
    let member = |rng: &mut Dice| match rng.roll(8) {
        0 => any(rng),
        1 => rng.one(&FIELDS),
        _ => rng.one(&PEOPLE),
    };
    let links = match rng.roll(22) {
        0 => vec![],
        20 | 21 => {
            let what = if rng.chance(2) {
                rng.one(&VIEWS)
            } else {
                rng.one(&LISTS)
            };
            vec![(rng.one(&[Replaces, Replaces, Removes, Withdraws]), what)]
        }
        1..=3 => vec![
            (Subject, rng.one(&PEOPLE)),
            (Field, rng.one(&FIELDS)),
            (Value, rng.one(&PEOPLE)),
        ],
        4 if !said.is_empty() => vec![(Subject, rng.one(&said)), (Field, rng.one(&FIELDS))],
        5..=7 => {
            // A view can be a list too.
            let list = if rng.chance(3) {
                rng.one(&VIEWS)
            } else {
                rng.one(&LISTS)
            };
            vec![(Set, list), (Member, member(rng))]
        }
        8..=11 => vec![(View, rng.one(&VIEWS)), (Includes, any(rng))],
        12..=14 => vec![(View, rng.one(&VIEWS)), (TakesOut, any(rng))],
        15 if !said.is_empty() => {
            let old = rng.one(&said);
            changed(rng, story, old).map_or(vec![], |links| [vec![(Replaces, old)], links].concat())
        }
        16 if !said.is_empty() => vec![(Withdraws, rng.one(&said))],
        17 if !said.is_empty() => vec![(Removes, rng.one(&said))],
        18 => {
            let sort: &[Key] = match rng.roll(3) {
                0 => &VIEWS,
                1 => &LISTS,
                _ => &PEOPLE,
            };
            let (one, other) = (rng.one(sort), rng.one(sort));
            if one == other {
                vec![]
            } else {
                vec![(Duplicate, one), (Of, other)]
            }
        }
        _ => vec![(View, rng.one(&VIEWS)), (Includes, rng.one(&VIEWS))],
    };
    op(key, place, &links)
}

/// The same said of something else.
fn changed(rng: &mut Dice, story: &Story, old: Key) -> Option<Vec<(Rel, Key)>> {
    let mut links = of(story, old)?.links.clone();
    let last = links.last_mut()?;
    if ![Value, Member, Includes, TakesOut].contains(&last.0) {
        return None;
    }
    let sort: &[Key] = match last.1 {
        0..=3 => &VIEWS,
        9 | 10 => &LISTS,
        _ => &PEOPLE,
    };
    last.1 = rng.one(sort);
    links.retain(|(rel, _)| *rel != Replaces);
    Some(links)
}

fn random_story(rng: &mut Dice, most: usize) -> Story {
    let mut story = start();
    let count = 2 + rng.roll(most);
    for key in NAMES.len()..NAMES.len() + count {
        story.push(say_of(rng, &story, key));
        // What DNA refuses is never said.
        if play(&story).is_none() {
            story.pop();
        }
    }
    story
}

/// Leaves out what is not needed for the law to break, with all that names it.
fn shrink(law: Law, mut story: Story, keys: [Key; 3], number: usize) -> (Story, String) {
    let breaks = |story: &Story| match law(story, keys, number) {
        Breaks(why) => Some(why),
        _ => None,
    };
    let mut why = breaks(&story).expect("it broke");
    'again: loop {
        for one in story.iter().rev() {
            let mut less = without(&story, one.key);
            while let Some(broken) = less.iter().position(|op| {
                let is_there = |key: &Key| less.iter().any(|other| other.key == *key);
                !op.links.iter().all(|(_, to)| is_there(to)) || !op.place.iter().all(is_there)
            }) {
                less.remove(broken);
            }
            if let Some(because) = breaks(&less) {
                (story, why) = (less, because);
                continue 'again;
            }
        }
        for (nth, one) in story.iter().enumerate() {
            if one.place.is_some() {
                let mut less = story.clone();
                less[nth].place = None;
                if let Some(because) = breaks(&less) {
                    (story, why) = (less, because);
                    continue 'again;
                }
            }
        }
        return (story, why);
    }
}

fn stores() -> usize {
    let asked = std::env::var("VIEW_WORLDS").ok().and_then(|number| number.parse().ok());
    asked.unwrap_or(25)
}

/// What broke it, told by the smallest story that was found.
fn try_law(title: &str, law: Law) -> Option<String> {
    let (most, mut tried, mut broke, mut skipped) = (stores(), 0, 0, 0);
    let mut smallest: Option<(Story, String, [Key; 3])> = None;
    for seed in 1..=(most as u64 * 40) {
        if tried == most {
            break;
        }
        let mut rng = Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let story = random_story(&mut rng, 14);
        let said: Vec<Key> = story.iter().map(|one| one.key).collect();
        let keys = [0; 3].map(|_| rng.one(&said));
        let number = rng.roll(1 << 20);
        // Most keys do not fit a law, so a few are tried for each store.
        let mut keys = keys;
        let mut outcome = Skips;
        for _ in 0..12 {
            outcome = law(&story, keys, number);
            if !matches!(outcome, Skips) {
                break;
            }
            keys = [0; 3].map(|_| rng.one(&said));
        }
        match outcome {
            Skips => skipped += 1,
            Holds => tried += 1,
            Breaks(_) => {
                tried += 1;
                broke += 1;
                if broke <= 25 {
                    let (story, why) = shrink(law, story, keys, number);
                    if smallest.as_ref().is_none_or(|(old, ..)| story.len() < old.len()) {
                        smallest = Some((story, why, keys));
                    }
                }
            }
        }
    }
    let mut said = format!("{title} | tried {tried} | broke {broke} | skipped {skipped}");
    if let Some((story, why, keys)) = smallest {
        said += &format!("\n  keys {:?}\n{}\n  => {why}", keys.map(name), tell(&story));
    }
    println!("{said}");
    assert!(tried * 4 >= most, "{title}: only {tried} stores fit");
    (broke > 0).then_some(said)
}

// ---- time and order

/// A question about the past gives the same answer for ever.
fn past(story: &Story, [cut, ..]: [Key; 3], _: usize) -> Outcome {
    let place = some!(story.iter().position(|one| one.key == cut));
    only_if!(place + 1 < story.len());
    let (then, now) = (some!(play(&story[..=place].to_vec())), some!(play(story)));
    for history in [false, true] {
        let was = then.shown_at(history, None);
        let is = now.shown_at(history, Some(now.captures[&cut]));
        if let Breaks(why) = same(&was, &is, &[]) {
            return Breaks(why);
        }
    }
    Holds
}

/// The order of two captures does not matter, but where a view says something of one thing in both, or one names the other.
fn order(story: &Story, [first, ..]: [Key; 3], _: usize) -> Outcome {
    let place = some!(story.iter().position(|one| one.key == first));
    only_if!(first >= NAMES.len() && place + 1 < story.len());
    let (one, other) = (&story[place], &story[place + 1]);
    only_if!(!other.links.iter().any(|(_, to)| *to == first));
    let is_out = |op: &Op| !names(op, TakesOut).is_empty() || !names(op, Includes).is_empty();
    // What each of them says of one thing is a last word, and so is a removal.
    only_if!(!(is_out(one) && is_out(other)) || story.iter().all(|one| names(one, TakesOut).is_empty()));
    let mut swapped = story.clone();
    swapped.swap(place, place + 1);
    let (left, right) = (some!(play(story)), some!(play(&swapped)));
    same(&left.shown(), &right.shown(), &[])
}

// ---- including

/// If A includes B, and B was neither removed nor withdrawn, A shows all that B shows, but for what came only through what A takes out.
fn has_all(story: &Story, [a, b, _]: [Key; 3], _: usize) -> Outcome {
    only_if!(VIEWS.contains(&a) && VIEWS.contains(&b) && a != b);
    let story = with(story, &[op(NEW, None, &[(View, a), (Includes, b)])]);
    let told = some!(play(&story));
    only_if!(told.is_there(b));
    let shown = told.shown();
    let out = told.taken_out(a);
    // What B has left when it takes out the same came in through something else.
    let too = out
        .iter()
        .enumerate()
        .map(|(nth, what)| op(NEW + 1 + nth, None, &[(View, b), (TakesOut, *what)]));
    let left = some!(play(&with(&story, &too.collect::<Vec<_>>()))).shown();
    for key in told.at.keys() {
        let (in_a, in_b) = (shown[&(a, *key)], left[&(b, *key)]);
        if in_b.0 && !in_a.0 || out.is_empty() && in_b.1 && !in_a.1 {
            return Breaks(format!("{} is in {} and not in {}", name(*key), name(b), name(a)));
        }
    }
    Holds
}

/// A view that only includes two others, which are there, has what is in one of them, and nothing else. Who is on one of them
/// as a list is in that one itself only when it is led back to, so here each includes itself.
fn union(story: &Story, [a, b, _]: [Key; 3], _: usize) -> Outcome {
    only_if!(VIEWS.contains(&a) && VIEWS.contains(&b));
    let both = [
        op(NEW + 3, None, &[(View, a), (Includes, a)]),
        op(NEW + 4, None, &[(View, b), (Includes, b)]),
        new_view(NEW),
        op(NEW + 1, None, &[(View, NEW), (Includes, a)]),
        op(NEW + 2, None, &[(View, NEW), (Includes, b)]),
    ];
    let told = some!(play(&with(story, &both)));
    only_if!(told.is_there(a) && told.is_there(b));
    // Who is on a list that is a view too, and that takes them out, is not in it, and is in what includes that list (R1198).
    let answers = told.world.model.at(told.world.now());
    let is_both = |view: Key| answers.is_a_list(told.at[&view]) && !told.taken_out(view).is_empty();
    only_if!(!is_both(a) && !is_both(b));
    let shown = told.shown();
    for key in told.at.keys().filter(|key| **key < NEW) {
        let is = shown[&(NEW, *key)].0;
        if is != (shown[&(a, *key)].0 || shown[&(b, *key)].0) {
            return Breaks(format!(
                "{} in the union of {} and {}: {is}",
                name(*key),
                name(a),
                name(b)
            ));
        }
    }
    Holds
}

/// Including what is included already changes nothing.
fn twice(story: &Story, [a, what, _]: [Key; 3], number: usize) -> Outcome {
    only_if!(VIEWS.contains(&a) && a != what);
    let rel = if number.is_multiple_of(2) { Includes } else { TakesOut };
    only_if!(rel == Includes || is_thing(story, what));
    let once = with(story, &[op(NEW, None, &[(View, a), (rel, what)])]);
    let again = with(&once, &[op(NEW + 1, None, &[(View, a), (rel, what)])]);
    same(&some!(play(&once)).shown(), &some!(play(&again)).shown(), &[])
}

/// Views that include each other have the same in them, while they are there and nothing is taken out.
fn circle(story: &Story, [a, b, c]: [Key; 3], _: usize) -> Outcome {
    only_if!([a, b, c].iter().all(|key| VIEWS.contains(key)));
    let story: Story = story
        .iter()
        .filter(|one| names(one, TakesOut).is_empty())
        .cloned()
        .collect();
    let ring = [(a, b), (b, c), (c, a)];
    let ring: Vec<Op> = ring
        .iter()
        .enumerate()
        .map(|(nth, (from, to))| op(NEW + nth, None, &[(View, *from), (Includes, *to)]))
        .collect();
    let told = some!(play(&with(&story, &ring)));
    only_if!([a, b, c].iter().all(|key| told.is_there(*key)));
    let shown = told.shown();
    for key in told.at.keys() {
        if shown[&(a, *key)] != shown[&(b, *key)] || shown[&(a, *key)] != shown[&(c, *key)] {
            return Breaks(format!(
                "{} is not alike in {}, {} and {}",
                name(*key),
                name(a),
                name(b),
                name(c)
            ));
        }
    }
    Holds
}

/// A view that nothing was recorded in, and that says nothing, has only itself.
fn nothing(story: &Story, [a, ..]: [Key; 3], _: usize) -> Outcome {
    only_if!(VIEWS.contains(&a));
    let is_mine = |one: &Op| {
        one.place == Some(a)
            || names(one, View).contains(&a)
            || names(one, Duplicate).contains(&a)
            || names(one, Of).contains(&a)
    };
    let mut less: Story = story.iter().filter(|one| !is_mine(one)).cloned().collect();
    let count = less.len();
    // What named one of those is gone too.
    for _ in 0..count {
        let there: Vec<Key> = less.iter().map(|one| one.key).collect();
        less.retain(|one| one.links.iter().all(|(_, to)| there.contains(to)));
    }
    let told = some!(play(&less));
    let shown = told.shown();
    match told.at.keys().find(|key| **key != a && shown[&(a, **key)].0) {
        Some(key) => Breaks(format!("{} is in {} for no reason", name(*key), name(a))),
        None => Holds,
    }
}

// ---- taking out

/// Taking out something that holds nothing itself takes out that, and nothing else, here and nowhere else but in the views
/// that have it from here.
fn takes_only(story: &Story, [a, what, _]: [Key; 3], _: usize) -> Outcome {
    only_if!(VIEWS.contains(&a) && (PEOPLE.contains(&what) || FIELDS.contains(&what)));
    let (before, after) = (
        some!(play(story)),
        some!(play(&with(story, &[op(NEW, None, &[(View, a), (TakesOut, what)])]))),
    );
    let (was, is) = (before.shown(), after.shown());
    let (gone, reach) = (before.number(what), before.reaching(a));
    for ((view, key), (inside, _)) in &was {
        let now = is[&(*view, *key)].0;
        let may_go = before.number(*key) == gone;
        let is_here = before.number(*view) == before.number(a);
        let fits = match (inside, now) {
            (false, true) => false,
            (true, false) => may_go && reach.contains(view),
            (true, true) => !(may_go && is_here),
            _ => true,
        };
        if !fits {
            return Breaks(format!("{} in {}: was {inside}, is {now}", name(*key), name(*view)));
        }
    }
    Holds
}

/// Taking something out has the same effect however it got in: included by the view, or by a view that it includes.
fn way_in(story: &Story, [entry, ..]: [Key; 3], _: usize) -> Outcome {
    let place = some!(story.iter().position(|one| one.key == entry));
    let one = &story[place];
    let (a, what) = (*some!(names(one, View).first()), *some!(names(one, Includes).first()));
    only_if!(a != what && names(one, Replaces).is_empty());
    only_if!(!story.iter().any(|one| names(one, Replaces).contains(&entry)));
    // Merging makes other things the same, and what was said of it here before is another matter (a later inclusion undoes it).
    only_if!(!story.iter().any(|one| !names(one, Duplicate).is_empty()));
    let is_said_before = |one: &Op| names(one, View).contains(&a) && names(one, TakesOut).contains(&what);
    only_if!(!story[..place].iter().any(is_said_before));
    // A correction has the place of what it corrects, so it can say so before this as well.
    let is_moved = |one: &Op| is_said_before(one) && !names(one, Replaces).is_empty();
    only_if!(!story.iter().any(is_moved));
    let mut around = story.clone();
    around[place].links = vec![(View, a), (Includes, NEW)];
    around.insert(place, op(NEW + 1, None, &[(View, NEW), (Includes, what)]));
    around.insert(place, new_view(NEW));
    let (left, right) = (some!(play(story)), some!(play(&around)));
    same(&left.shown(), &right.shown(), &[entry])
}

/// The same, only where the view takes out a view that it has through another.
fn way_in_of_a_view(story: &Story, keys: [Key; 3], number: usize) -> Outcome {
    let one = some!(of(story, keys[0]));
    let what = *some!(names(one, Includes).first());
    only_if!(VIEWS.contains(&what));
    let a = names(one, View)[0];
    let story = with(story, &[op(NEW + 5, None, &[(View, a), (TakesOut, what)])]);
    way_in(&story, keys, number)
}

fn way_in_of_a_list(story: &Story, keys: [Key; 3], number: usize) -> Outcome {
    let one = some!(of(story, keys[0]));
    let what = *some!(names(one, Includes).first());
    only_if!(LISTS.contains(&what));
    let a = names(one, View)[0];
    let story = with(story, &[op(NEW + 5, None, &[(View, a), (TakesOut, what)])]);
    way_in(&story, keys, number)
}

fn way_in_of_a_saying(story: &Story, keys: [Key; 3], number: usize) -> Outcome {
    let one = some!(of(story, keys[0]));
    let what = *some!(names(one, Includes).first());
    only_if!(!is_thing(story, what));
    let a = names(one, View)[0];
    let story = with(story, &[op(NEW + 5, None, &[(View, a), (TakesOut, what)])]);
    way_in(&story, keys, number)
}

/// What a view takes out is, for that view, as if nobody had ever included it.
fn never_included(story: &Story, [a, what, _]: [Key; 3], _: usize) -> Outcome {
    only_if!(VIEWS.contains(&a) && a != what && is_thing(story, what));
    only_if!(!story.iter().any(|one| !names(one, Duplicate).is_empty()));
    let out = with(story, &[op(NEW, None, &[(View, a), (TakesOut, what)])]);
    let includes = out.iter().filter(|one| names(one, Includes).contains(&what));
    let includes: Vec<&Op> = includes.collect();
    // Recorded in a view, it would also bring in there the view that it speaks of.
    only_if!(includes
        .iter()
        .all(|one| one.place.is_none() && names(one, Replaces).is_empty()));
    let includes: Vec<Key> = includes.iter().map(|one| one.key).collect();
    only_if!(!includes.is_empty() && !includes.iter().any(|key| is_named(story, *key)));
    let never: Story = out.iter().filter(|one| !includes.contains(&one.key)).cloned().collect();
    let (left, right) = (some!(play(&out)).shown(), some!(play(&never)).shown());
    let only_a = |shown: Shown| shown.into_iter().filter(|((view, _), _)| *view == a).collect::<Shown>();
    same(&only_a(left), &only_a(right), &includes)
}

/// Taken out and included again, it is as before.
fn back_again(story: &Story, [a, what, _]: [Key; 3], _: usize) -> Outcome {
    only_if!(VIEWS.contains(&a) && is_thing(story, what) && a != what);
    let before = some!(play(story));
    let was = before.shown();
    // A list or a view that is only spoken of gives nothing. Including it is new.
    let answers = before.world.model.at(before.world.now());
    let is_plain = PEOPLE.contains(&what) || FIELDS.contains(&what);
    only_if!(was[&(a, what)].0 && (is_plain || answers.is_included(before.at[&a], before.at[&what])));
    let again = [
        op(NEW, None, &[(View, a), (TakesOut, what)]),
        op(NEW + 1, None, &[(View, a), (Includes, what)]),
    ];
    same(&was, &some!(play(&with(story, &again))).shown(), &[])
}

// ---- undoing and correcting

fn undone(story: &Story, entry: Key, rel: Rel, place: Option<Key>) -> Outcome {
    only_if!(entry >= NAMES.len() && !is_named(story, entry));
    let after = with(story, &[op(NEW, place, &[(rel, entry)])]);
    let (left, right) = (some!(play(&after)), some!(play(&without(story, entry))));
    same(&left.shown(), &right.shown(), &[entry])
}

/// After something is withdrawn, it is as if it had never been said.
fn withdrawn(story: &Story, [entry, place, _]: [Key; 3], _: usize) -> Outcome {
    undone(story, entry, Withdraws, VIEWS.contains(&place).then_some(place))
}

/// The same for a removal, but of a merge and of a correction, which a removal does not touch (ask#R1032).
fn removed(story: &Story, [entry, place, _]: [Key; 3], _: usize) -> Outcome {
    let is_touched = |one: &Op| {
        one.links
            .iter()
            .all(|(rel, _)| ![Duplicate, Replaces, Withdraws].contains(rel))
    };
    only_if!(of(story, entry).is_some_and(is_touched));
    undone(story, entry, Removes, VIEWS.contains(&place).then_some(place))
}

/// When the undoing is undone, it is as before.
fn undone_twice(story: &Story, [entry, ..]: [Key; 3], number: usize) -> Outcome {
    let undo = [(Withdraws, Withdraws), (Removes, Removes), (Removes, Withdraws)][number % 3];
    undo_twice(story, entry, undo)
}

fn undo_twice(story: &Story, entry: Key, (first, then): (Rel, Rel)) -> Outcome {
    let more = [op(NEW, None, &[(first, entry)]), op(NEW + 1, None, &[(then, NEW)])];
    same(
        &some!(play(story)).shown(),
        &some!(play(&with(story, &more))).shown(),
        &[],
    )
}

fn corrected(story: &Story, entry: Key, number: usize, place: Option<Option<Key>>) -> Outcome {
    let nth = some!(story.iter().position(|one| one.key == entry));
    only_if!(!is_named(story, entry) && names(&story[nth], Replaces).is_empty());
    let mut rng = Dice(number as u64 | 1);
    rng.roll(2);
    let right = some!(changed(&mut rng, story, entry));
    let mut at_first = story.clone();
    at_first[nth].links = right.clone();
    let elsewhere = place.unwrap_or(story[nth].place);
    let later = with(story, &[op(NEW, elsewhere, &[vec![(Replaces, entry)], right].concat())]);
    let (left, right) = (some!(play(&later)), some!(play(&at_first)));
    let mut but = vec![entry];
    if elsewhere != story[nth].place {
        but.extend(elsewhere.iter().flat_map(|place| left.reaching(*place)));
    }
    same(&left.shown(), &right.shown(), &but)
}

/// A correction acts as if the right thing had been said at first.
fn right_at_first(story: &Story, [entry, ..]: [Key; 3], number: usize) -> Outcome {
    corrected(story, entry, number, None)
}

/// A correction of what a view said need not say again what stays the same.
fn corrected_in_part(story: &Story, [entry, ..]: [Key; 3], number: usize) -> Outcome {
    only_if!(of(story, entry).is_some_and(|one| !names(one, View).is_empty()));
    let mut rng = Dice(number as u64 | 1);
    rng.roll(2);
    let right = some!(changed(&mut rng, story, entry));
    let last = right[right.len() - 1..].to_vec();
    let [whole, part] =
        [right, last].map(|links| with(story, &[op(NEW, None, &[vec![(Replaces, entry)], links].concat())]));
    same(&some!(play(&whole)).shown(), &some!(play(&part)).shown(), &[])
}

/// Where the correction is recorded matters only in that place.
fn corrected_elsewhere(story: &Story, [entry, place, _]: [Key; 3], number: usize) -> Outcome {
    only_if!(VIEWS.contains(&place) && of(story, entry).is_some_and(|one| names(one, View).is_empty()));
    corrected(story, entry, number, Some(Some(place)))
}

/// A datum that replaces a list, a view or a thing itself changes nothing in any view.
fn rewritten(story: &Story, [what, ..]: [Key; 3], number: usize) -> Outcome {
    only_if!(what < NAMES.len());
    let told = some!(play(story));
    // What was removed or withdrawn is there again by a correction.
    only_if!(told.is_there(what));
    let twice = [
        op(NEW, None, &[(Replaces, what)]),
        op(NEW + 1, None, &[(Replaces, NEW)]),
    ];
    let after = with(story, &twice[..1 + number % 2]);
    same(&told.shown(), &some!(play(&after)).shown(), &[])
}

/// Whoever includes or takes out the correction of a list or a view does so with the list or the view itself.
fn under_the_new_name(story: &Story, [a, what, _]: [Key; 3], number: usize) -> Outcome {
    only_if!(VIEWS.contains(&a) && what < NAMES.len() && a != what);
    let story = with(story, &[op(NEW, None, &[(Replaces, what)])]);
    let rel = if number.is_multiple_of(2) { Includes } else { TakesOut };
    let [old, new] = [what, NEW].map(|to| with(&story, &[op(NEW + 1, None, &[(View, a), (rel, to)])]));
    same(&some!(play(&old)).shown(), &some!(play(&new)).shown(), &[])
}

/// A list or a view that is removed or withdrawn gives a view as little as if nobody had included it.
fn gone(story: &Story, [what, ..]: [Key; 3], number: usize) -> Outcome {
    only_if!(VIEWS.contains(&what) || LISTS.contains(&what));
    only_if!(!story
        .iter()
        .any(|one| !names(one, Duplicate).is_empty() || !names(one, Replaces).is_empty()));
    // To include it again would undo that it was taken out.
    only_if!(!story.iter().any(|one| names(one, TakesOut).contains(&what)));
    let includes = |one: &&Op| names(one, Includes).contains(&what);
    let includes: Vec<&Op> = story.iter().filter(includes).collect();
    only_if!(
        !includes.is_empty()
            && includes
                .iter()
                .all(|one| one.place.is_none() && !is_named(story, one.key))
    );
    let includes: Vec<Key> = includes.iter().map(|one| one.key).collect();
    let after = with(story, &[op(NEW, None, &[([Removes, Withdraws][number % 2], what)])]);
    let never: Story = after
        .iter()
        .filter(|one| !includes.contains(&one.key))
        .cloned()
        .collect();
    same(&some!(play(&after)).shown(), &some!(play(&never)).shown(), &includes)
}

// ---- what does not matter

/// Something recorded in one place changes nothing in a view that does not lead there.
fn elsewhere(story: &Story, [place, who, what]: [Key; 3], number: usize) -> Outcome {
    only_if!(VIEWS.contains(&place) && who != what);
    let links = match number % 3 {
        0 => vec![],
        1 => vec![(Subject, who), (Field, 7), (Value, what)],
        _ => vec![(View, place), ([Includes, TakesOut][number / 3 % 2], what)],
    };
    only_if!(links.is_empty() || of(story, 7).is_some());
    let (before, after) = (
        some!(play(story)),
        some!(play(&with(story, &[op(NEW, Some(place), &links)]))),
    );
    let but: Vec<Key> = after.reaching(place).into_iter().collect();
    same(&before.shown(), &after.shown(), &but)
}

/// What a fact has as its value does not matter for what is in a view.
fn value(story: &Story, [entry, other, _]: [Key; 3], _: usize) -> Outcome {
    let nth = some!(story.iter().position(|one| one.key == entry));
    only_if!(!names(&story[nth], Value).is_empty() && other < NAMES.len());
    let mut changed = story.clone();
    changed[nth].links.retain(|(rel, _)| *rel != Value);
    changed[nth].links.push((Value, other));
    same(&some!(play(story)).shown(), &some!(play(&changed)).shown(), &[])
}

/// Who recorded something does not matter.
fn author(story: &Story, [who, ..]: [Key; 3], _: usize) -> Outcome {
    only_if!(PEOPLE.contains(&who));
    same(
        &some!(play(story)).shown(),
        &some!(play_by(story, Some(who))).shown(),
        &[],
    )
}

/// Two datums that are merged act as if they had been one from the beginning.
fn merged(story: &Story, [one, other, _]: [Key; 3], _: usize) -> Outcome {
    let sorts: [&[Key]; 4] = [&VIEWS, &PEOPLE, &LISTS, &FIELDS];
    only_if!(one != other && sorts.iter().any(|sort| sort.contains(&one) && sort.contains(&other)));
    let swap = |key: Key| if key == other { one } else { key };
    let mut single = story.clone();
    for op in &mut single {
        op.place = op.place.map(swap);
        op.links.iter_mut().for_each(|(_, to)| *to = swap(*to));
    }
    // Of merged datums, each is removed by itself (K60).
    let goes = |op: &Op, key: Key| names(op, Removes).contains(&key) || names(op, Withdraws).contains(&key);
    let parts = |key: Key| {
        let new = story.iter().filter(move |op| names(op, Replaces).contains(&key));
        [key].into_iter().chain(new.map(|op| op.key))
    };
    let mut parts = parts(one).chain(parts(other));
    only_if!(!parts.any(|key| story.iter().any(|op| goes(op, key))));
    // A merge of the two that is there already would name one thing twice.
    only_if!(!single
        .iter()
        .any(|op| names(op, Duplicate) == names(op, Of) && !names(op, Of).is_empty()));
    let left = with(story, &[op(NEW, None, &[(Duplicate, other), (Of, one)])]);
    same(
        &some!(play(&left)).shown(),
        &some!(play(&single)).shown(),
        &[other, NEW],
    )
}

/// What a question for history finds includes all that is there now.
fn history(story: &Story, _: [Key; 3], _: usize) -> Outcome {
    let told = some!(play(story));
    let (now, past) = (told.shown(), told.shown_at(true, None));
    match now.iter().find(|(at, is)| is.0 && !past[at].0 || is.1 && !past[at].1) {
        Some(((view, key), _)) => Breaks(format!("{} in {}", name(*key), name(*view))),
        None => Holds,
    }
}

/// A list gives what a view would give that includes the same.
fn list_as_view(story: &Story, [list, ..]: [Key; 3], _: usize) -> Outcome {
    as_view(story, list)
}

fn as_view(story: &Story, list: Key) -> Outcome {
    let is_membership = |key: Key| of(story, key).is_some_and(|one| !names(one, Set).is_empty());
    only_if!(!story
        .iter()
        .flat_map(|one| &one.links)
        .any(|(_, to)| is_membership(*to)));
    only_if!(LISTS.contains(&list) && story.iter().any(|one| names(one, Includes).contains(&list)));
    only_if!(!story.iter().any(|one| !names(one, Duplicate).is_empty()));
    let mut as_view = story.clone();
    for one in &mut as_view {
        if one.key == list {
            *one = new_view(list);
        } else if names(one, Set).contains(&list) {
            let member = names(one, Member)[0];
            // Where the two are recorded is another law.
            only_if!(one.place.is_none());
            only_if!(PEOPLE.contains(&member) || FIELDS.contains(&member));
            one.links.retain(|(rel, _)| ![Set, Member].contains(rel));
            one.links.extend([(View, list), (Includes, member)]);
        }
    }
    let sets: Vec<Key> = story
        .iter()
        .filter(|one| !names(one, Set).is_empty())
        .map(|one| one.key)
        .collect();
    same(&some!(play(story)).shown(), &some!(play(&as_view)).shown(), &sets)
}

const LAWS: [(&str, Law); 31] = [
    (
        "A correction of what a view says can leave out what stays the same",
        corrected_in_part,
    ),
    ("Correcting a thing, a list or a view changes nothing", rewritten),
    ("The new one means what the old one means", under_the_new_name),
    ("A list or a view that is gone gives nothing", gone),
    ("The past stays as it was", past),
    ("The order of what does not name each other does not matter", order),
    (
        "A view shows all that an included one shows, but for what came only through what it takes out",
        has_all,
    ),
    ("A view that only includes two others has what is in one of them", union),
    ("Saying it twice is saying it once", twice),
    ("Views that include each other in a circle have the same", circle),
    ("Nothing is in a view for no reason", nothing),
    ("Taking out a plain thing takes out only that", takes_only),
    ("What is taken out goes, however it came in", way_in),
    ("That is so for a list", way_in_of_a_list),
    ("That is so for a view", way_in_of_a_view),
    ("That is so for a saying", way_in_of_a_saying),
    ("What is taken out is as if nobody had included it", never_included),
    ("What is taken out and included again is as before", back_again),
    ("What is withdrawn is as if it was never said", withdrawn),
    ("What is removed is as if it was never said", removed),
    ("When the undoing is undone, it is as before", undone_twice),
    (
        "A correction is as if the right thing was said at first",
        right_at_first,
    ),
    ("Where a correction is recorded matters only there", corrected_elsewhere),
    ("What is recorded elsewhere changes nothing here", elsewhere),
    ("A value is only a name", value),
    ("Who said it does not matter", author),
    ("Merged datums are one from the beginning", merged),
    ("History has all that is there now", history),
    ("A list gives what a view gives that includes the same", list_as_view),
    (
        "A correction of what a view says is as if the right thing was said at first",
        right_at_first_of_a_view,
    ),
    ("What a view takes out is not in it", out_is_out),
];

/// The same as `right_at_first`, asked only of the word of a view about a thing.
fn right_at_first_of_a_view(story: &Story, [entry, ..]: [Key; 3], number: usize) -> Outcome {
    only_if!(of(story, entry).is_some_and(|one| !names(one, View).is_empty()));
    corrected(story, entry, number, None)
}

fn out_is_out(story: &Story, [a, ..]: [Key; 3], _: usize) -> Outcome {
    only_if!(VIEWS.contains(&a));
    let told = some!(play(story));
    let (shown, out) = (told.shown(), told.taken_out(a));
    only_if!(!out.is_empty());
    match out
        .iter()
        .find(|key| told.number(**key) != told.number(a) && shown[&(a, **key)].0)
    {
        Some(key) => Breaks(format!("{} is in {}", name(*key), name(a))),
        None => Holds,
    }
}

#[test]
fn the_laws_hold() {
    // Each on a thread of its own, but only a few at once.
    let asked = std::env::var("VIEW_LAW")
        .ok()
        .and_then(|number| number.parse::<usize>().ok());
    let laws = asked.map_or(&LAWS[..], |nth| &LAWS[nth - 1..nth]);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let broken = std::sync::Mutex::new(vec![]);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some((title, law)) = laws.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    if let Some(why) = try_law(title, *law) {
                        broken.lock().unwrap().push(why);
                    }
                }
            });
        }
    });
    let broken = broken.into_inner().unwrap();
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

/// Q71. A removal of a withdrawal does not bring back what was withdrawn, and a withdrawal of it does.
#[test]
fn a_removed_withdrawal_still_withdraws() {
    let (mission, tom) = (0, 5);
    let includes = op(20, None, &[(View, mission), (Includes, tom)]);
    let story = with(&start(), &[includes, op(21, None, &[(Withdraws, 20)])]);
    for (undo, is_back) in [(Withdraws, true), (Removes, false)] {
        let told = play(&with(&story, &[op(22, None, &[(undo, 21)])])).unwrap();
        assert_eq!(told.shown()[&(mission, tom)].0, is_back);
    }
}

/// Q71, for a correction: a removal of it brings back nothing, and a withdrawal brings back what it corrected.
#[test]
fn a_removed_correction_leaves_neither() {
    let (mission, tom, ben) = (0, 5, 6);
    let includes = op(20, None, &[(View, mission), (Includes, tom)]);
    let wrong = op(21, None, &[(Replaces, 20), (View, mission), (Includes, ben)]);
    let story = with(&start(), &[includes, wrong]);
    for (undo, is_back) in [(Withdraws, true), (Removes, false)] {
        let shown = play(&with(&story, &[op(22, None, &[(undo, 21)])])).unwrap().shown();
        assert_eq!((shown[&(mission, tom)].0, shown[&(mission, ben)].0), (is_back, false));
    }
}

/// The same law of the past in the stores of `random.rs`, which have dates, stories, chapters and scopes as well.
#[test]
fn the_past_stays_with_dates_and_stories_too() {
    let mut compared = 0;
    for seed in 1..=stores() as u64 {
        let mut maker = Maker::new(seed, Box::new(Memory::default()));
        (0..11).for_each(|_| maker.step());
        let capture = maker.world.captures - 1;
        let count = maker.world.ids.len();
        // The second half can correct a view, and that gives one more.
        let (story, views) = (Some(maker.story), maker.views.clone());
        let asked = [
            (None, None, 150),
            (story, None, 250),
            (story, Some(maker.chapters[2]), 40_000),
        ];
        let answers = |maker: &Maker| {
            let mut all = vec![];
            for (scope, chapter, day) in asked {
                for for_history in [false, true] {
                    let moment = Moment {
                        capture,
                        date: day * DAY,
                        for_history,
                        scopes: [scope, None],
                        chapter,
                    };
                    let told = maker.world.told(moment);
                    for view in &views {
                        let look = maker.world.look(*view, moment);
                        for id in &maker.world.ids[..count] {
                            all.push((is_in(&told, look, *id).unwrap(), is_seen(&told, look, *id).unwrap()));
                        }
                    }
                }
            }
            all
        };
        let was = answers(&maker);
        (0..11).for_each(|_| maker.step());
        assert!(was == answers(&maker), "seed {seed}\n{}", maker.said.join("\n"));
        compared += was.len();
    }
    assert!(compared > 0);
}
