//! What is in a view at a moment, and what is seen there (K65, K66, D165). It is found from both sides: from a thing, by the
//! entries that can bring it in, and from a view, by its newest things on.
//!
//! A store says where to look, and this decides. What a view includes and takes out is gathered once for a question, with that
//! of each view that it includes. All else is looked for when somebody asks for it.
//!
//! DNA does not use it yet: no answer, request or command changes by it.

use super::{
    inside::{about, rests_on, Keys},
    Holder, Network, Reader, Refusal, Toward,
};
use crate::datum::{vocabulary as v, Datum, Id};
use std::{
    cell::{OnceCell, RefCell},
    collections::{BTreeSet, BinaryHeap, HashMap, HashSet},
    rc::Rc,
};

/// As `Inside::few` is at first.
const FEW: usize = 4;
/// How many are read at once in the end.
const AT_ONCE: usize = 1024;

/// A view, as a question looks at it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Looked {
    pub view: Id,
    /// The question asks for history, so what was corrected or removed brings in too (R1202).
    pub for_history: bool,
    /// The role in which a view takes something out. DNA has no word for that yet.
    pub excludes: Option<Id>,
}

/// Some of the things in a view, the newest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Newest {
    pub found: Vec<Id>,
    /// Where to go on, when it looked at as many as it may before it found as many as were asked for.
    pub on_from: Option<Id>,
}

/// A view that a question looks at, or one that it reaches through others. Views that were merged are one.
struct Node {
    views: Rc<Vec<Id>>,
    /// The places of the views that it includes.
    includes: Vec<usize>,
}

/// For each datum, the places of some views.
type Places = HashMap<Id, Vec<usize>>;

/// What one question sees of a view. It remembers what it worked out, and is thrown away with the question.
pub struct Inside<'n, N: Network + ?Sized> {
    /// What holds in the whole store, by the timeline of dates.
    dates: Reader<'n, N>,
    /// The same for each scope that the question names, by the timeline of that one.
    scopes: Vec<(Id, Reader<'n, N>)>,
    at: Looked,
    /// The view itself first, and then each view that it reaches.
    nodes: Vec<Node>,
    node_of: HashMap<Id, usize>,
    /// What a view took out last.
    out: Places,
    /// What a view includes itself, or has by a saying that it includes.
    given: Places,
    /// The lists that a view includes.
    lists: Places,
    /// What a view has by a saying on a list that it includes.
    by_sayings: OnceCell<Places>,
    /// What the view itself includes, sayings too.
    included: HashSet<Id>,
    /// Up to so many holders are each asked for a thing. With more, the thing is asked first what can hold it. So many entries
    /// are read first too, because mostly the newest one holds. It changes no answer, and a test makes it small, so that small
    /// stores go both ways.
    pub few: usize,
    /// Whether a thing is in the view, by the first of those that it was merged with.
    known: RefCell<HashMap<Id, bool>>,
    /// Whether a saying is seen.
    seen: RefCell<HashMap<Id, bool>>,
}

/// What was merged with each other, and whether a view said last that it takes them out.
type Said = (Rc<Vec<Id>>, bool);

/// One entry in which a view includes something or takes it out.
struct Change {
    entry: Rc<Datum>,
    what: Id,
    is_out: bool,
}

fn add(places: &mut Places, id: Id, at: usize) {
    let all = places.entry(id).or_default();
    if !all.contains(&at) {
        all.push(at);
    }
}

impl<'n, N: Network + ?Sized> Inside<'n, N> {
    /// Each reader has to take in what everybody recorded, by the same moment. `dates` reads the timeline of dates, and each of
    /// the others that of its scope. `Reader::inside` makes them.
    pub fn new(dates: Reader<'n, N>, scopes: Vec<(Id, Reader<'n, N>)>, at: Looked) -> Result<Self, Refusal> {
        let mut inside = Inside {
            dates,
            scopes,
            at,
            nodes: vec![],
            node_of: HashMap::new(),
            out: Places::new(),
            given: Places::new(),
            lists: Places::new(),
            by_sayings: OnceCell::new(),
            included: HashSet::new(),
            few: FEW,
            known: RefCell::default(),
            seen: RefCell::default(),
        };
        inside.reach()?;
        Ok(inside)
    }

    /// Goes from the view to each one that it includes, and to those that these include, and gathers what they say.
    fn reach(&mut self) -> Result<(), Refusal> {
        self.node(self.at.view)?;
        let mut at = 0;
        while at < self.nodes.len() {
            let views = self.nodes[at].views.clone();
            for (what, is_out) in self.last_said(&views)? {
                if is_out {
                    what.iter().for_each(|one| add(&mut self.out, *one, at));
                    continue;
                }
                if at == 0 {
                    self.included.extend(what.iter());
                }
                self.include(at, &what)?;
            }
            at += 1;
        }
        Ok(())
    }

    /// The place of a view among those that are reached.
    fn node(&mut self, view: Id) -> Result<usize, Refusal> {
        if let Some(at) = self.node_of.get(&view) {
            return Ok(*at);
        }
        let views = self.dates.all_merged(view)?;
        let at = self.nodes.len();
        self.node_of.extend(views.iter().map(|view| (*view, at)));
        self.nodes.push(Node {
            views,
            includes: vec![],
        });
        Ok(at)
    }

    fn include(&mut self, at: usize, what: &[Id]) -> Result<(), Refusal> {
        let mut is_there = false;
        for one in what {
            match self.keys(*one)?.is_some_and(|keys| keys.is_saying()) {
                true => {
                    for thing in self.brings_in(*one)? {
                        add(&mut self.given, thing, at);
                    }
                }
                false => add(&mut self.given, *one, at),
            }
            is_there = is_there || self.stands(*one)?;
        }
        // A list or a view that is gone has nothing to give.
        for one in what.iter().filter(|_| is_there) {
            if self.dates.has_role(*one, v::SET)? {
                add(&mut self.lists, *one, at);
            }
            if self.dates.types(*one, None)?.contains(&v::VIEW) {
                let to = self.node(*one)?;
                if !self.nodes[at].includes.contains(&to) {
                    self.nodes[at].includes.push(to);
                }
            }
        }
        Ok(())
    }

    /// What some views, which are one, said last of each datum: whether they take it out. Merged datums come together. Of two
    /// with one place the one recorded last counts, and one entry that says both takes it out.
    fn last_said(&self, views: &[Id]) -> Result<Vec<Said>, Refusal> {
        let mut last: HashMap<Id, (Id, Id, bool)> = HashMap::new();
        let mut order = vec![];
        for view in views {
            for entry in self.dates.attached(*view, v::VIEW)? {
                let entry = self.dates.held(entry)?;
                let changes = self.changes(&entry);
                // What a view says ends with what follows it, and is of any scope (K61).
                if changes.is_empty() || !self.dates.stands(entry.id)? || !self.dates.holds_in_time(entry.id, None)? {
                    continue;
                }
                for change in changes {
                    let one = self.dates.all_merged(change.what)?;
                    let said = (self.place(&change, views, &one)?, change.entry.id, change.is_out);
                    match last.get_mut(&one[0]) {
                        Some(known) => *known = said.max(*known),
                        None => {
                            last.insert(one[0], said);
                            order.push(one);
                        }
                    }
                }
            }
        }
        let said = order.into_iter().map(|one| {
            let (_, _, is_out) = last[&one[0]];
            (one, is_out)
        });
        Ok(said.collect())
    }

    fn changes(&self, entry: &Rc<Datum>) -> Vec<Change> {
        let mut changes = vec![];
        for link in &entry.links {
            let is_out = self.at.excludes == Some(link.role);
            if is_out || link.role == v::INCLUDES {
                changes.push(Change {
                    entry: entry.clone(),
                    what: link.to,
                    is_out,
                });
            }
        }
        changes
    }

    /// Where something that a view said of a thing has its place (K65): where it was recorded, or, for a correction of what
    /// the view said of that thing before, the place of that. Of several that it corrects, the last place counts.
    fn place(&self, change: &Change, views: &[Id], one: &[Id]) -> Result<Id, Refusal> {
        let (mut open, mut seen, mut last) = (vec![change.entry.clone()], HashSet::new(), None);
        while let Some(entry) = open.pop() {
            if !seen.insert(entry.id) {
                continue;
            }
            let mut is_first = true;
            for before in entry.all(v::REPLACES) {
                let before = self.dates.held(before)?;
                let is_of_it = before.all(v::VIEW).any(|view| views.contains(&view));
                if is_of_it && self.changes(&before).iter().any(|said| one.contains(&said.what)) {
                    is_first = false;
                    open.push(before);
                }
            }
            if is_first {
                last = last.max(Some(entry.id));
            }
        }
        Ok(last.unwrap_or(change.entry.id))
    }

    /// What a datum names in key roles, or `None` when it was not recorded by the moment.
    fn keys(&self, id: Id) -> Result<Option<Keys>, Refusal> {
        if id.is_vocabulary() {
            return Ok(Some(Keys::None));
        }
        if !self.dates.is_recorded(id)? {
            return Ok(None);
        }
        Ok(self.dates.datum(id)?.map(|datum| Keys::of(&datum)))
    }

    /// It was recorded by the moment, and is then neither corrected (K24) nor removed (K60).
    fn stands(&self, id: Id) -> Result<bool, Refusal> {
        Ok(self.dates.stands(id)? && self.dates.what_removed(id, None)?.is_empty())
    }

    /// Whether a membership puts its members on its list then (K61). One of no scope is read by dates, and one of a scope only
    /// for a question about that scope, on the timeline of that one.
    fn puts(&self, membership: Id) -> Result<bool, Refusal> {
        if !self.dates.stands(membership)? {
            return Ok(false);
        }
        let of = self.dates.scopes_of(membership)?;
        if of.is_empty() {
            return self.dates.holds_in_time(membership, None);
        }
        for (scope, reader) in self.scopes.iter().filter(|(scope, _)| of.contains(scope)) {
            if reader.holds_in_time(membership, Some(*scope))? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The things that an entry brings into the view that it was recorded in (K64): those that it is about while it stands, or
    /// those that a datum which took its place is about while that one does. A question for history leaves out nothing.
    fn brings_in(&self, entry: Id) -> Result<BTreeSet<Id>, Refusal> {
        // A replacement with keys of the first kind says itself what it is about. Any other one says it of what was said before.
        let mut open = vec![(entry, entry)];
        let (mut seen, mut things) = (HashSet::from([(entry, entry)]), BTreeSet::new());
        while let Some((one, said)) = open.pop() {
            if self.at.for_history || self.stands(one)? {
                things.extend(about(said, self.at.for_history, &mut |id| self.keys(id))?);
            }
            for by in self.dates.attached(one, v::REPLACES)? {
                let Some(keys) = self.keys(by)? else { continue };
                let next = (by, if keys.is_own() { by } else { said });
                if seen.insert(next) {
                    open.push(next);
                }
            }
        }
        Ok(things)
    }

    /// Whether a thing is in the view (K65). A saying is never in it. It is seen there or not.
    pub fn is_in(&self, thing: Id) -> Result<bool, Refusal> {
        if thing.is_vocabulary() {
            return Ok(true);
        }
        Ok(self.is_thing(thing)? && self.has(thing)?)
    }

    fn is_thing(&self, id: Id) -> Result<bool, Refusal> {
        Ok(self.keys(id)? == Some(Keys::None))
    }

    /// The same of what is known to be a thing.
    fn has(&self, thing: Id) -> Result<bool, Refusal> {
        let one = self.dates.all_merged(thing)?;
        if let Some(known) = self.known.borrow().get(&one[0]) {
            return Ok(*known);
        }
        let is_in = one.iter().any(|one| one.is_vocabulary()) || self.is_given(&one, &self.open_to(&one))?;
        self.known.borrow_mut().insert(one[0], is_in);
        Ok(is_in)
    }

    /// The views from which something comes into this one, or `None` when all do. A view that took it out lets it in neither from
    /// itself nor from what it includes, and another way may still lead there. A view is in itself, whatever it says.
    fn open_to(&self, one: &[Id]) -> Option<Vec<bool>> {
        let mut out: Vec<usize> = vec![];
        for one in one {
            out.extend(self.out.get(one).into_iter().flatten());
        }
        if out.is_empty() {
            return None;
        }
        let itself = one.iter().find_map(|one| self.node_of.get(one)).copied();
        let mut is_open = vec![false; self.nodes.len()];
        let mut open = vec![0];
        while let Some(at) = open.pop() {
            if !is_open[at] && (itself == Some(at) || !out.contains(&at)) {
                is_open[at] = true;
                open.extend(&self.nodes[at].includes);
            }
        }
        Some(is_open)
    }

    /// Whether some of these datums themselves are in a view that is open, and not only by what they were merged with.
    fn is_given(&self, those: &[Id], open: &Option<Vec<bool>>) -> Result<bool, Refusal> {
        let is_open = |at: &usize| open.as_ref().is_none_or(|open| open[*at]);
        for id in those {
            let is_told = self.node_of.get(id).is_some_and(is_open)
                || self.given.get(id).is_some_and(|places| places.iter().any(is_open));
            if is_told || self.is_brought(*id, &is_open)? || self.is_listed(*id, &is_open)? {
                return Ok(true);
            }
        }
        if self.lists.is_empty() {
            return Ok(false);
        }
        let by_sayings = self.by_sayings()?;
        Ok(those.iter().filter_map(|id| by_sayings.get(id)).flatten().any(is_open))
    }

    /// Whether some entry of an open view brings it in (K64).
    fn is_brought(&self, thing: Id, is_open: &impl Fn(&usize) -> bool) -> Result<bool, Refusal> {
        let holds = |entry: Id| match self.at.for_history {
            true => self.dates.is_recorded(entry),
            false => self.stands(entry),
        };
        let brings = |view: Id| self.is_held(Holder::View(view), thing, &holds);
        if self.node_of.len() > self.few {
            let into = self.dates.network().brought_into(thing, self.node_of.len())?;
            // A thing can be known in more views than this one reaches.
            if into.len() < self.node_of.len() {
                for view in into {
                    if self.node_of.get(&view).is_some_and(is_open) && brings(view)? {
                        return Ok(true);
                    }
                }
                return Ok(false);
            }
        }
        for (view, at) in &self.node_of {
            if is_open(at) && brings(*view)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether some membership puts it on a list that an open view includes.
    fn is_listed(&self, id: Id, is_open: &impl Fn(&usize) -> bool) -> Result<bool, Refusal> {
        let gives = |list: &Id| self.lists.get(list).is_some_and(|places| places.iter().any(is_open));
        if self.lists.is_empty() || !self.dates.has_role(id, v::MEMBER)? {
            return Ok(false);
        }
        if self.lists.len() > self.few {
            let named = [(Some(v::MEMBER), id)];
            let most = self.lists.len();
            let network = self.dates.network();
            let on = network.together_part(&named, Some(self.dates.end()), Toward::Start, most, None)?;
            if on.len() < most {
                for membership in on {
                    let is_there = self.dates.held(membership)?.all(v::SET).any(|list| gives(&list));
                    if is_there && self.puts(membership)? {
                        return Ok(true);
                    }
                }
                return Ok(false);
            }
        }
        for list in self.lists.keys().filter(|list| gives(list)) {
            if self.is_held(Holder::List(*list), id, &|entry| self.puts(entry))? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether some entry by which it can be in a holder does hold. The newest is the likeliest, so it is asked first.
    fn is_held(&self, holder: Holder, id: Id, holds: &impl Fn(Id) -> Result<bool, Refusal>) -> Result<bool, Refusal> {
        let (mut before, mut most) = (self.dates.end(), self.few.max(1));
        loop {
            let network = self.dates.network();
            let part = network.sources(holder, id, self.at.for_history, before, most)?;
            for entry in &part {
                if holds(*entry)? {
                    return Ok(true);
                }
            }
            match part.last() {
                Some(last) if part.len() == most => before = *last,
                _ => return Ok(false),
            }
            most = (most * 8).min(AT_ONCE);
        }
    }

    /// What the sayings on the lists bring in. There are hardly ever any, so they are all looked at once.
    fn by_sayings(&self) -> Result<&Places, Refusal> {
        if let Some(known) = self.by_sayings.get() {
            return Ok(known);
        }
        let mut found = Places::new();
        for (list, places) in &self.lists {
            for membership in self.dates.network().sayings_on(*list)? {
                if !self.puts(membership)? {
                    continue;
                }
                for member in self.dates.held(membership)?.all(v::MEMBER) {
                    if !self.keys(member)?.is_some_and(|keys| keys.is_saying()) {
                        continue;
                    }
                    for thing in self.brings_in(member)? {
                        places.iter().for_each(|at| add(&mut found, thing, *at));
                    }
                }
            }
        }
        Ok(self.by_sayings.get_or_init(|| found))
    }

    /// Whether somebody who looks at the view is shown this datum (K66). Whether it still holds is another question.
    pub fn is_seen(&self, id: Id) -> Result<bool, Refusal> {
        if let Some(known) = self.seen.borrow().get(&id) {
            return Ok(*known);
        }
        let is_seen = match self.is_seen_near(id, 3)? {
            Some(is_seen) => is_seen,
            None => rests_on(id, |thing| self.is_in(thing), &mut |id| self.keys(id))?,
        };
        self.seen.borrow_mut().insert(id, is_seen);
        Ok(is_seen)
    }

    /// The same when a few steps from saying to saying show it, and else `None`. So of all that was recorded together, one that
    /// is seen is enough to show the recording, and a circle has no answer here.
    fn is_seen_near(&self, id: Id, steps: usize) -> Result<Option<bool>, Refusal> {
        let Some(keys) = self.keys(id)? else {
            return Ok(Some(false));
        };
        if keys == Keys::None {
            return self.is_in(id).map(Some);
        }
        if steps == 0 {
            return Ok(None);
        }
        // `None` when no step is wanted from a key that shows it, and one of them could not be told.
        let first = |keys: &[Id], wanted: bool| -> Result<Option<bool>, Refusal> {
            let mut is_told = true;
            for key in keys {
                match self.is_seen_near(*key, steps - 1)? {
                    Some(is_seen) if is_seen == wanted => return Ok(Some(wanted)),
                    Some(_) => {}
                    None => is_told = false,
                }
            }
            Ok(is_told.then_some(!wanted))
        };
        match keys {
            Keys::None => Ok(None),
            Keys::Each { all, members } => {
                let all = first(&all, false)?;
                if all == Some(false) || members.is_empty() {
                    return Ok(all);
                }
                Ok(match first(&members, true)? {
                    Some(true) => all,
                    other => other,
                })
            }
            Keys::Any { mut upheld, taken_back } => {
                upheld.extend(taken_back);
                first(&upheld, true)
            }
        }
    }

    /// The members of a membership that somebody who looks at the view is shown (K66). The others are not told.
    pub fn members_seen(&self, membership: Id) -> Result<Vec<Id>, Refusal> {
        let mut seen = vec![];
        if self.keys(membership)?.is_some() {
            for member in self.dates.held(membership)?.all(v::MEMBER) {
                if self.is_seen(member)? {
                    seen.push(member);
                }
            }
        }
        Ok(seen)
    }

    /// What a datum is about in the end, as far as it was recorded by the moment (K63).
    pub fn about(&self, id: Id) -> Result<BTreeSet<Id>, Refusal> {
        about(id, true, &mut |id| self.keys(id))
    }

    /// Whether the view can take this out (R1199). A word stays, and so does the view itself, and what is merged with one of
    /// them. A single saying can only be taken out where the view includes that saying itself. Else it goes with what it is
    /// about, or it is removed.
    pub fn can_take_out(&self, id: Id) -> Result<bool, Refusal> {
        let keys = self.keys(id)?.ok_or(Refusal::NotHeld(id))?;
        let one = self.dates.all_merged(id)?;
        if one.contains(&self.at.view) || one.iter().any(|one| one.is_vocabulary()) {
            return Ok(false);
        }
        Ok(!keys.is_saying() || self.included.contains(&id))
    }

    /// The things in the view, the newest first, before one. It gives each thing that is there by something that a view, a list
    /// or an entry says of that thing itself. Of several that were merged it gives the newest of these, so they come once, and
    /// a word of DNA never comes. It looks at no more than so many that could be there.
    pub fn newest(&self, before: Option<Id>, most: usize, looking_at: usize) -> Result<Newest, Refusal> {
        let end = before.map_or(self.dates.end(), |before| before.min(self.dates.end()));
        let mut walk = Walk::new(self, end, most)?;
        let mut newest = Newest::default();
        let (mut looked_at, mut last) = (0, None);
        while newest.found.len() < most {
            if looked_at == looking_at {
                newest.on_from = last.or(before);
                break;
            }
            let Some(id) = walk.next()? else { break };
            looked_at += 1;
            last = Some(id);
            if self.is_the_one_given(id)? {
                newest.found.push(id);
            }
        }
        Ok(newest)
    }

    /// Whether something says of this thing itself that it is in the view, and of no newer one that it was merged with.
    fn is_the_one_given(&self, id: Id) -> Result<bool, Refusal> {
        if !self.dates.is_recorded(id)? {
            return Ok(false);
        }
        let one = self.dates.all_merged(id)?;
        if one.len() == 1 {
            return self.has(id);
        }
        let open = self.open_to(&one);
        if !self.is_given(&[id], &open)? {
            return Ok(false);
        }
        for newer in one.iter().filter(|one| **one > id) {
            if self.is_thing(*newer)? && self.is_given(&[*newer], &open)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

/// Goes through all that can be in a view, the newest first, each once: what each view and each list has by its entries, and
/// what the views say themselves.
struct Walk<'i, 'n, N: Network + ?Sized> {
    inside: &'i Inside<'n, N>,
    streams: Vec<Stream>,
    /// The next one of each stream.
    next: BinaryHeap<(Id, usize)>,
    last: Option<Id>,
}

/// The things of one holder, read in parts.
struct Stream {
    /// `None` for what is all read.
    holder: Option<Holder>,
    /// The newest last.
    read: Vec<Id>,
    before: Id,
    at_once: usize,
}

impl<'i, 'n, N: Network + ?Sized> Walk<'i, 'n, N> {
    fn new(inside: &'i Inside<'n, N>, end: Id, most: usize) -> Result<Self, Refusal> {
        let mut told: BTreeSet<Id> = inside.node_of.keys().copied().collect();
        told.extend(inside.given.keys());
        if !inside.lists.is_empty() {
            told.extend(inside.by_sayings()?.keys());
        }
        let mut read = vec![];
        for id in told.into_iter().filter(|id| !id.is_vocabulary() && *id < end) {
            if inside.is_thing(id)? {
                read.push(id);
            }
        }
        let holders = inside.node_of.keys().map(|view| Holder::View(*view));
        let holders = holders.chain(inside.lists.keys().map(|list| Holder::List(*list)));
        // Few of the first ones of many holders are among the newest of all.
        let at_once = (most / (inside.node_of.len() + inside.lists.len())).clamp(1, 32);
        let mut streams = vec![Stream {
            holder: None,
            read,
            before: end,
            at_once,
        }];
        streams.extend(holders.map(|holder| Stream {
            holder: Some(holder),
            read: vec![],
            before: end,
            at_once,
        }));
        let mut walk = Walk {
            inside,
            streams,
            next: BinaryHeap::new(),
            last: None,
        };
        for at in 0..walk.streams.len() {
            walk.go_on(at)?;
        }
        Ok(walk)
    }

    /// Takes the next one of a stream, if there is one.
    fn go_on(&mut self, at: usize) -> Result<(), Refusal> {
        let stream = &mut self.streams[at];
        if let (true, Some(holder)) = (stream.read.is_empty(), stream.holder) {
            let network = self.inside.dates.network();
            stream.read = network.newest_in(holder, self.inside.at.for_history, stream.before, stream.at_once)?;
            stream.read.reverse();
            match stream.read.first() {
                Some(last) if stream.read.len() == stream.at_once => stream.before = *last,
                _ => stream.holder = None,
            }
            stream.at_once = (stream.at_once * 4).min(AT_ONCE);
        }
        if let Some(next) = stream.read.pop() {
            self.next.push((next, at));
        }
        Ok(())
    }

    fn next(&mut self) -> Result<Option<Id>, Refusal> {
        while let Some((id, at)) = self.next.pop() {
            self.go_on(at)?;
            if self.last != Some(id) {
                self.last = Some(id);
                return Ok(Some(id));
            }
        }
        Ok(None)
    }
}
