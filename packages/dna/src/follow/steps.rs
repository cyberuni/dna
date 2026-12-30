//! What was done to a store, step by step: each change taken apart into what somebody did to what (follow#R1375 to R1379).

use super::Change;
use crate::{
    ask::{
        newest::{is_for_itself, MADE_FOR_OTHERS},
        Made, Network, Reader, Reading, Refusal, Settings, Toward,
    },
    datum::{vocabulary as v, Content, Datum, Id, Link, Recording},
};
use std::{
    cell::RefCell,
    collections::{BTreeSet, HashMap, HashSet},
};

/// How many changes one part looks at before it ends with what it has.
pub const LOOKED_AT: usize = 10_000;
/// The most datums that are gathered as being about something. Of more, the changes are gone through one after the other.
const MOST_GATHERED: usize = 10_000;
/// More than any list has.
const EVERY: usize = 1 << 40;
/// Room for the steps that one named datum gives, so that a place in what a removal names can be told without them all.
const ROOM: u64 = 1 << 20;

/// What was done, in the order of the table in the specification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Did {
    Erased,
    Dropped,
    Copied,
    BroughtBack,
    Corrected,
    Changed,
    Placed,
    Included,
    Excluded,
    Removed,
    Parted,
    Merged,
    Added,
    Recorded,
}

impl Did {
    pub fn word(self) -> &'static str {
        match self {
            Did::Erased => "erased",
            Did::Dropped => "dropped",
            Did::Copied => "copied",
            Did::BroughtBack => "brought-back",
            Did::Corrected => "corrected",
            Did::Changed => "changed",
            Did::Placed => "placed",
            Did::Included => "included",
            Did::Excluded => "excluded",
            Did::Removed => "removed",
            Did::Parted => "parted",
            Did::Merged => "merged",
            Did::Added => "added",
            Did::Recorded => "recorded",
        }
    }
}

/// A datum by its identity, or anything else as it is.
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    Datum(Id),
    Content(Content),
}

/// Where a step is among all: the datum that says it, and which of its steps it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct At {
    pub datum: Id,
    pub nth: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub at: At,
    pub recording: Recording,
    pub did: Did,
    pub about: Option<Id>,
    pub field: Option<Id>,
    pub value: Option<Said>,
    pub was: Option<Said>,
    /// Whether no other step of its change follows that fits.
    pub ends_change: bool,
}

/// Where a part begins.
#[derive(Clone, Copy, Debug)]
pub enum From {
    /// The end that the direction begins at.
    TheEnd,
    /// Beyond this step, which was the last one looked at.
    Step(At),
    /// Beyond this whole change.
    Change(Id),
}

#[derive(Clone, Copy, Debug)]
pub enum About {
    Datum(Id),
    /// The steps of this one change.
    Change(Id),
}

pub struct Question<'a> {
    pub about: Option<About>,
    pub only: Option<&'a [Id]>,
    /// Only what was recorded after this point.
    pub since: Id,
    pub way: Toward,
    pub from: From,
    pub most: usize,
}

#[derive(Debug, Default)]
pub struct Part {
    pub steps: Vec<Step>,
    /// Steps that fit and are not seen in the view.
    pub not_in_view: usize,
    /// Where the next part begins, when there is more or may be.
    pub next: Option<At>,
    /// It ended because it had looked at so many changes, so nobody knows whether there is more.
    pub is_stopped: bool,
}

/// Reads the changes after one identity and before another, so many, from the end that the direction begins at.
pub type Feed<'f> = dyn Fn(Id, Id, Toward, usize) -> Result<Vec<Change>, Refusal> + 'f;

/// The steps that fit a question, as a reader sees them.
pub fn log<N: Network + ?Sized>(
    seen: &Reader<'_, N>,
    settings: &Settings,
    feed: &Feed<'_>,
    asked: &Question<'_>,
) -> Result<Part, Refusal> {
    // A view shows also what was corrected or removed since.
    seen.for_history();
    // What a step did is the same for everybody. Only how a field is read is said by the view.
    let whole = Reader::new(
        seen.network(),
        &Settings {
            is_whole: true,
            only: None,
            recorded_by: None,
            world_time: None,
            scopes: vec![None],
            ..settings.clone()
        },
    )?;
    let about = match asked.about {
        Some(About::Datum(id)) => Some(Leading::to(&whole, id)?),
        _ => None,
    };
    let mut source = Source::of(&whole, asked, about.as_ref(), seen.moment_cut())?;
    let mut part = Part::default();
    let (mut looked, mut hidden) = (0, 0);
    let mut last = None;
    // A change can hold thousands of datums, so a few are read first.
    let mut many = 4;
    loop {
        let changes = source.more(feed, seen.network(), asked, many)?;
        many = (many * 2).min(256);
        if changes.is_empty() {
            part.not_in_view += hidden;
            return Ok(part);
        }
        for change in &changes {
            let is_out = match asked.way {
                Toward::End => change.point() > seen.moment_cut(),
                Toward::Start => change.point() <= asked.since,
            };
            if is_out {
                part.not_in_view += hidden;
                return Ok(part);
            }
            if looked == LOOKED_AT {
                part.not_in_view += hidden;
                part.next = last;
                part.is_stopped = true;
                return Ok(part);
            }
            looked += 1;
            if asked.only.is_none_or(|only| only.contains(&change.recording.by)) {
                let first = part.steps.len();
                let taken = Taking::of(&whole, change);
                let mut acts = taken.acts()?;
                if asked.way == Toward::Start {
                    acts.reverse();
                }
                for (at, datum, act) in acts {
                    let is_beyond = match (asked.from, asked.way) {
                        (From::Step(from), Toward::End) => at > from,
                        (From::Step(from), Toward::Start) => at < from,
                        _ => true,
                    };
                    if !is_beyond {
                        continue;
                    }
                    if let Some(about) = &about {
                        if !about.is_met_by(&whole, datum, &act)? {
                            continue;
                        }
                    }
                    if seen.view().is_some() && !taken.is_seen(seen, datum, &act)? {
                        hidden += 1;
                        continue;
                    }
                    if part.steps.len() == asked.most {
                        part.next = part.steps.last().map(|step| step.at);
                        return Ok(part);
                    }
                    part.not_in_view += std::mem::take(&mut hidden);
                    part.steps.push(taken.told(seen, at, datum, &act)?);
                }
                if let Some(last) = part.steps[first..].last_mut() {
                    last.ends_change = true;
                }
            }
            last = Some(At {
                datum: match asked.way {
                    Toward::End => change.point(),
                    Toward::Start => change.datums.first().map_or(change.point(), |first| first.id),
                },
                nth: 0,
            });
        }
    }
}

/// Which changes are gone through.
enum Source {
    /// One after the other, from beyond this one.
    All(Option<Id>),
    /// Those of some people, the newest first.
    By(Option<Id>),
    /// Only these, in the direction that is asked for.
    These(std::vec::IntoIter<Id>),
}

impl Source {
    fn of<N: Network + ?Sized>(
        whole: &Reader<'_, N>,
        asked: &Question<'_>,
        about: Option<&Leading>,
        cut: Id,
    ) -> Result<Source, Refusal> {
        // The change of the step itself may have more steps.
        let beyond = match asked.from {
            From::TheEnd => None,
            From::Change(point) => Some(point),
            From::Step(at) => match (whole.recording(at.datum)?, asked.way) {
                (Some(recording), Toward::Start) => Some(recording.id.later(1)),
                (Some(_), Toward::End) => Some(at.datum.earlier()),
                (None, _) => return Err(Refusal::NotHeld(at.datum)),
            },
        };
        let end = match (beyond, asked.way) {
            (Some(beyond), Toward::End) => Some(beyond.max(asked.since)),
            (None, Toward::End) => Some(asked.since),
            (Some(beyond), Toward::Start) => Some(beyond.min(cut.later(1))),
            (None, Toward::Start) => Some(cut.later(1)),
        };
        let mut these = match (asked.about, about) {
            (Some(About::Change(point)), _) => vec![point],
            (_, Some(leading)) => match leading.gathered(whole)? {
                Some(all) => all,
                None => return Ok(Source::All(end)),
            },
            _ if asked.only.is_some() && asked.way == Toward::Start => return Ok(Source::By(end)),
            _ => return Ok(Source::All(end)),
        };
        these.retain(|one| match (end, asked.way) {
            (Some(end), Toward::End) => *one > end,
            (Some(end), Toward::Start) => *one < end,
            (None, _) => true,
        });
        if asked.way == Toward::Start {
            these.reverse();
        }
        Ok(Source::These(these.into_iter()))
    }

    /// Some more changes, or none when there are no more.
    fn more<N: Network + ?Sized>(
        &mut self,
        feed: &Feed<'_>,
        network: &N,
        asked: &Question<'_>,
        many: usize,
    ) -> Result<Vec<Change>, Refusal> {
        let one = |id: Id| feed(id.earlier(), id.later(1), Toward::Start, 1);
        match self {
            Source::All(beyond) => {
                let found = match asked.way {
                    Toward::End => feed(beyond.unwrap_or(asked.since), Id::AFTER_ALL, asked.way, many)?,
                    Toward::Start => feed(asked.since, beyond.unwrap_or(Id::AFTER_ALL), asked.way, many)?,
                };
                if let Some(last) = found.last() {
                    *beyond = Some(last.point());
                }
                Ok(found)
            }
            Source::By(beyond) => {
                let found = network.recordings_by(asked.only.unwrap_or_default(), *beyond, many)?;
                if let Some((last, _)) = found.last() {
                    *beyond = Some(last.id);
                }
                let mut changes = vec![];
                for (recording, _) in found {
                    changes.extend(one(recording.id)?);
                }
                Ok(changes)
            }
            Source::These(these) => {
                let mut changes = vec![];
                for id in these.take(many) {
                    changes.extend(one(id)?);
                }
                Ok(changes)
            }
        }
    }
}

/// The roles in which a datum names what it is about, and what it did something to.
const LEADING: [Id; 14] = [
    v::SUBJECT,
    v::FIELD,
    v::SET,
    v::MEMBER,
    v::TYPED,
    v::VIEW,
    v::OF,
    v::DUPLICATE,
    v::REPLACES,
    v::WITHDRAWS,
    v::CONFIRMS,
    v::REMOVES,
    v::ERASED,
    v::DROPPED,
];

fn names(datum: &Datum) -> impl Iterator<Item = Id> + '_ {
    let leads = datum.one(v::ALIAS).is_some() || datum.one(v::DUPLICATE).is_some();
    let links = datum.links.iter();
    links
        .filter(move |link| LEADING.contains(&link.role) && (link.role != v::OF || leads))
        .map(|link| link.to)
}

/// What is about a datum, or about one that it is merged with (follow#R1377).
struct Leading {
    to: Vec<Id>,
    known: RefCell<HashMap<Id, bool>>,
}

impl Leading {
    fn to<N: Network + ?Sized>(whole: &Reader<'_, N>, id: Id) -> Result<Self, Refusal> {
        let to = whole.merged(id)?;
        let known = to.iter().map(|one| (*one, true)).collect();
        Ok(Leading {
            to,
            known: RefCell::new(known),
        })
    }

    /// Whether a datum is one of those, or names one, directly or through others.
    fn has<N: Network + ?Sized>(&self, whole: &Reader<'_, N>, id: Id) -> Result<bool, Refusal> {
        let (mut open, mut seen, mut is_so) = (vec![id], HashSet::from([id]), false);
        while let Some(one) = open.pop() {
            let known = self.known.borrow().get(&one).copied();
            match known {
                Some(true) => {
                    is_so = true;
                    break;
                }
                Some(false) => {}
                None => {
                    if let Some(datum) = whole.datum(one)? {
                        open.extend(names(&datum).filter(|to| seen.insert(*to)));
                    }
                }
            }
        }
        let mut known = self.known.borrow_mut();
        match is_so {
            true => drop(known.insert(id, true)),
            // All that it leads to leads to none of them either.
            false => known.extend(seen.into_iter().map(|one| (one, false))),
        }
        Ok(is_so)
    }

    fn is_met_by<N: Network + ?Sized>(&self, whole: &Reader<'_, N>, datum: &Datum, act: &Act) -> Result<bool, Refusal> {
        let ids = match act {
            Act::Gone(_, id) | Act::Still(id) => vec![*id],
            Act::Taken(of) | Act::Back(_, of) => match of.pair {
                Some((list, item)) => vec![list, item],
                None => vec![of.id],
            },
            Act::Put(list, item) | Act::Off(list, item) | Act::Placed(list, item) => {
                if self.to.contains(&datum.id) {
                    return Ok(true);
                }
                vec![*list, *item]
            }
            Act::View(Did::Included | Did::Excluded, by, _) => vec![*by],
            _ => vec![datum.id],
        };
        for id in ids {
            if self.has(whole, id)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The points of all changes that can be about it, in order. `None` when these are too many to gather.
    fn gathered<N: Network + ?Sized>(&self, whole: &Reader<'_, N>) -> Result<Option<Vec<Id>>, Refusal> {
        let network = whole.network();
        let mut seen: HashSet<Id> = self.to.iter().copied().collect();
        let mut open = self.to.clone();
        let mut points = BTreeSet::new();
        while let Some(one) = open.pop() {
            points.extend(whole.recording(one)?.map(|recording| recording.id));
            for role in network.roles(one)? {
                if !LEADING.contains(&role) {
                    continue;
                }
                let most = MOST_GATHERED + 1;
                let found = network.together_part(&[(Some(role), one)], None, Toward::End, most, None)?;
                open.extend(found.into_iter().filter(|id| seen.insert(*id)));
                if seen.len() > MOST_GATHERED {
                    return Ok(None);
                }
            }
        }
        Ok(Some(points.into_iter().collect()))
    }
}

/// What a removal names: a datum, and of one that lists things, one of them on one list.
#[derive(Clone, Copy, Debug)]
struct Target {
    id: Id,
    pair: Option<(Id, Id)>,
}

/// One step, as far as that has to be known to tell whether it fits.
#[derive(Clone, Copy, Debug)]
enum Act {
    Gone(Did, Id),
    Copied,
    Fact,
    Alias,
    Thing,
    Merge,
    /// A list, and an item that came on it, left it, or got another place there.
    Put(Id, Id),
    Off(Id, Id),
    Placed(Id, Id),
    /// What a view was told, which view, and about what.
    View(Did, Id, Id),
    Taken(Target),
    /// Something is there again, or is gone again.
    Back(Did, Target),
    /// A removal was removed, and nothing became of that.
    Still(Id),
    Other,
}

/// A change that is taken apart.
struct Taking<'c, 'r, 'n, N: Network + ?Sized> {
    whole: &'r Reader<'n, N>,
    change: &'c Change,
    /// In which roles the datums of this change name each.
    named: HashMap<Id, Vec<Id>>,
    given_names: HashSet<Id>,
    own: HashSet<Id>,
}

impl<'c, 'r, 'n, N: Network + ?Sized> Taking<'c, 'r, 'n, N> {
    fn of(whole: &'r Reader<'n, N>, change: &'c Change) -> Self {
        let mut named: HashMap<Id, Vec<Id>> = HashMap::new();
        let mut given_names = HashSet::new();
        for datum in &change.datums {
            for link in &datum.links {
                named.entry(link.to).or_default().push(link.role);
            }
            if datum.one(v::FIELD) == Some(v::NAME) {
                given_names.extend(datum.all(v::SUBJECT));
            }
        }
        Taking {
            whole,
            change,
            named,
            given_names,
            own: change.datums.iter().map(|datum| datum.id).collect(),
        }
    }

    /// The store right before this change, and right after it.
    fn before(&self) -> Result<Reader<'n, N>, Refusal> {
        let first = self.change.datums.first().map_or(self.change.point(), |first| first.id);
        self.at(first.earlier())
    }

    fn after(&self) -> Result<Reader<'n, N>, Refusal> {
        self.at(self.change.point())
    }

    fn at(&self, cut: Id) -> Result<Reader<'n, N>, Refusal> {
        let present = self.change.recording.at;
        self.whole.at_moment(crate::ask::Moment { cut, present }, &[], None)
    }

    /// Each step in the order of the datums.
    fn acts(&self) -> Result<Vec<(At, &'c Datum, Act)>, Refusal> {
        let mut all = vec![];
        let datums = || {
            self.change
                .datums
                .iter()
                .filter(|datum| datum.one(v::RECORDED).is_none())
        };
        // Each fact that gives a new thing its name goes with that, but a second name is said beside it.
        let mut with_a_name = HashSet::new();
        for datum in datums() {
            for (nth, act) in self.acts_of(datum, &mut with_a_name)? {
                all.push((At { datum: datum.id, nth }, datum, act));
            }
        }
        if all.is_empty() {
            // Something was placed where it is. Others that only got a number come before it.
            let is_again = |datum: &Datum| -> Result<bool, Refusal> {
                match datum.one(v::REPLACES) {
                    Some(old) if Made::of_datum(datum) == Made::Membership => {
                        Ok(says_the_same(&*self.whole.held(old)?, datum))
                    }
                    _ => Ok(false),
                }
            };
            for datum in datums() {
                if is_again(datum)? {
                    let acts = pairs_of(datum).into_iter().map(|(list, item)| Act::Placed(list, item));
                    all = acts
                        .take(1)
                        .map(|act| {
                            (
                                At {
                                    datum: datum.id,
                                    nth: 0,
                                },
                                datum,
                                act,
                            )
                        })
                        .collect();
                }
            }
        }
        if all.is_empty() {
            all.extend(datums().next().map(|datum| {
                let at = At {
                    datum: datum.id,
                    nth: 0,
                };
                (at, datum, Act::Other)
            }));
        }
        Ok(all)
    }

    fn acts_of(&self, datum: &Datum, with_a_name: &mut HashSet<Id>) -> Result<Vec<(u64, Act)>, Refusal> {
        let gone = |did, role| {
            let all = datum.all(role).enumerate();
            all.map(|(nth, id)| (nth as u64 * ROOM, Act::Gone(did, id))).collect()
        };
        if datum.one(v::ERASED).is_some() {
            return Ok(gone(Did::Erased, v::ERASED));
        }
        if datum.one(v::DROPPED).is_some() {
            return Ok(gone(Did::Dropped, v::DROPPED));
        }
        // What a new one takes the place of is told with that.
        let mut takes = vec![];
        let mut seen: HashSet<Id> = datum.all(v::REPLACES).collect();
        for role in [v::REMOVES, v::WITHDRAWS] {
            takes.extend(datum.all(role).filter(|id| seen.insert(*id)));
        }
        let mut acts: Vec<(u64, Act)> = self
            .own_acts(datum, !takes.is_empty(), with_a_name)?
            .into_iter()
            .enumerate()
            .map(|(nth, act)| (nth as u64, act))
            .collect();
        for (nth, id) in takes.into_iter().enumerate() {
            let first = (nth as u64 + 1) * ROOM;
            let of_it = self.taken(id)?.into_iter().enumerate();
            acts.extend(of_it.map(|(nth, act)| (first + nth as u64, act)));
        }
        Ok(acts)
    }

    /// What a datum says itself, apart from what it takes back.
    fn own_acts(&self, datum: &Datum, takes: bool, with_a_name: &mut HashSet<Id>) -> Result<Vec<Act>, Refusal> {
        if datum.one(v::COPIED).is_some() {
            return Ok(if takes { vec![] } else { vec![Act::Copied] });
        }
        let one = |act| Ok(vec![act]);
        match Made::of_datum(datum) {
            Made::Fact => {
                let is_name = datum.one(v::FIELD) == Some(v::NAME);
                let of_new = datum.one(v::SUBJECT).filter(|id| is_name && self.is_given(*id));
                match of_new.is_some_and(|id| with_a_name.insert(id)) {
                    true => Ok(vec![]),
                    false => one(Act::Fact),
                }
            }
            Made::Membership => self.of_membership(datum),
            _ if datum.one(v::ALIAS).is_some() && datum.one(v::OF).is_some() => {
                match datum.all(v::OF).any(|id| self.own.contains(&id)) && self.is_name_of_field(datum)? {
                    true => Ok(vec![]),
                    false => {
                        let mut acts = vec![];
                        for old in datum.all(v::REPLACES) {
                            acts.push(Act::Taken(Target { id: old, pair: None }));
                        }
                        acts.push(Act::Alias);
                        Ok(acts)
                    }
                }
            }
            _ if datum.one(v::DUPLICATE).is_some() && datum.one(v::OF).is_some() => one(Act::Merge),
            _ if datum.one(v::TYPED).is_some() && datum.one(v::TYPE).is_some() => Ok(if self.is_type_beside(datum) {
                vec![]
            } else {
                vec![Act::Other]
            }),
            _ if datum.one(v::VIEW).is_some() => {
                let view = datum.one(v::VIEW).unwrap_or(datum.id);
                let told = |role, did| datum.all(role).map(move |id| Act::View(did, view, id));
                let mut acts: Vec<Act> = told(v::INCLUDES, Did::Included).collect();
                acts.extend(told(v::EXCLUDES, Did::Excluded));
                match acts.is_empty() {
                    true => one(Act::Other),
                    false => Ok(acts),
                }
            }
            _ if is_for_itself(datum) || datum.is_gone() && datum.links.is_empty() => Ok(if self.is_part(datum.id) {
                vec![]
            } else {
                vec![Act::Thing]
            }),
            _ if takes => Ok(vec![]),
            _ => one(Act::Other),
        }
    }

    /// Whether a new thing or note is a step of its own.
    fn is_given(&self, id: Id) -> bool {
        self.own.contains(&id) && !self.is_part(id)
    }

    /// Whether it was captured only for another one (ask#R1039).
    fn is_part(&self, id: Id) -> bool {
        if self.change.recording.why == Some(id) {
            return true;
        }
        let roles = self.named.get(&id).map(Vec::as_slice).unwrap_or_default();
        let is_view = roles.contains(&v::VIEW) && roles.contains(&v::TYPED);
        roles.iter().any(|role| MADE_FOR_OTHERS.contains(role))
            && !is_view
            && !roles.contains(&v::MEMBER)
            && !self.given_names.contains(&id)
    }

    fn is_name_of_field(&self, alias: &Datum) -> Result<bool, Refusal> {
        for text in alias.all(v::ALIAS) {
            if let Some(Content::Text(text)) = self.whole.held(text)?.content() {
                if text.starts_with("field:") {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Whether the change says that something is a list, a view, or a copy only beside what it does.
    fn is_type_beside(&self, typing: &Datum) -> bool {
        let is_new = typing.all(v::TYPED).any(|id| self.own.contains(&id));
        let is_type = |types: &[Id]| typing.all(v::TYPE).all(|id| types.contains(&id));
        let is_on_a_list = |datum: &Datum| Made::of_datum(datum) == Made::Membership || datum.is_removal();
        is_new && is_type(&[v::SET, v::VIEW, v::COPIED])
            || is_type(&[v::SET]) && self.change.datums.iter().any(is_on_a_list)
    }

    /// What became of the items that a membership lists, against the memberships that it takes the place of.
    fn of_membership(&self, datum: &Datum) -> Result<Vec<Act>, Refusal> {
        let pairs = pairs_of(datum);
        let olds: Vec<Id> = datum.all(v::REPLACES).collect();
        if olds.is_empty() {
            return Ok(pairs.into_iter().map(|(list, item)| Act::Put(list, item)).collect());
        }
        let mut old_pairs = vec![];
        let mut has_same_number = false;
        for old in &olds {
            let old = self.whole.held(*old)?;
            old_pairs.extend(pairs_of(&old));
            has_same_number |= old.content().is_some() && old.content() == datum.content();
        }
        // All that this change puts in the place of the same ones. The first of these tells what is on no list any more.
        let mut all_new = vec![];
        let mut is_first = true;
        for one in &self.change.datums {
            if one.all(v::REPLACES).any(|old| olds.contains(&old)) {
                is_first &= one.id >= datum.id;
                all_new.extend(pairs_of(one));
            }
        }
        let mut acts = vec![];
        if is_first {
            let lost = old_pairs.iter().filter(|pair| !all_new.contains(pair));
            acts.extend(lost.map(|(list, item)| Act::Off(*list, *item)));
        }
        for pair in pairs {
            let (list, item) = pair;
            if !old_pairs.contains(&pair) {
                // It may have been listed by one that it is merged with.
                let ones = self.whole.merged(item)?;
                let is_there = old_pairs.iter().any(|(on, one)| *on == list && ones.contains(one));
                if !is_there {
                    acts.push(Act::Put(list, item));
                    continue;
                }
                acts.retain(|act| !matches!(act, Act::Off(on, one) if *on == list && ones.contains(one)));
            }
            let is_only_placed = old_pairs.len() == 1 && all_new.len() == 1;
            if !has_same_number && self.is_placed(list, item, is_only_placed)? {
                acts.push(Act::Placed(list, item));
            }
        }
        Ok(acts)
    }

    /// Whether an item that has a new place on its list was meant to, and did not only get a number because something else
    /// was placed (lists#R1365).
    fn is_placed(&self, list: Id, item: Id, is_only_placed: bool) -> Result<bool, Refusal> {
        let on_it =
            |datum: &&Datum| Made::of_datum(datum) == Made::Membership && datum.all(v::SET).any(|set| set == list);
        let listing: Vec<&Datum> = self.change.datums.iter().filter(on_it).collect();
        if is_only_placed && listing.len() < 2 {
            return Ok(true);
        }
        let order = |reader: Reader<'n, N>| -> Result<Vec<Id>, Refusal> {
            let part = reader.members_part(list, None, None, Toward::End, EVERY)?;
            part.members
                .iter()
                .map(|(_, member)| reader.merged_into(member.datum))
                .collect()
        };
        let (before, after) = (order(self.before()?)?, order(self.after()?)?);
        let mut again = vec![];
        for datum in &listing {
            if datum.one(v::REPLACES).is_some() {
                for one in datum.all(v::MEMBER) {
                    again.push(self.whole.merged_into(one)?);
                }
            }
        }
        let moved = moved(&before, &after, &again);
        // To place something where it is changes no order, and was done all the same.
        let is_none =
            is_only_placed && moved.is_empty() && listing.iter().all(|datum| datum.one(v::REPLACES).is_some());
        let item = self.whole.merged_into(item)?;
        Ok(moved.contains(&item) || is_none && again.last() == Some(&item))
    }

    /// What it means that something was removed or withdrawn.
    fn taken(&self, id: Id) -> Result<Vec<Act>, Refusal> {
        let datum = self.whole.held(id)?;
        if let Some(view) = datum.one(v::VIEW) {
            let is_said_too = |role: Id, thing: Id| {
                let says = |one: &Datum| one.connects(Some(v::VIEW), view) && one.connects(Some(role), thing);
                self.change.datums.iter().any(says)
            };
            let mut acts = vec![];
            for (role, against, did) in [
                (v::INCLUDES, v::EXCLUDES, Did::Excluded),
                (v::EXCLUDES, v::INCLUDES, Did::Included),
            ] {
                let new = datum.all(role).filter(|thing| !is_said_too(against, *thing));
                acts.extend(new.map(|thing| Act::View(did, view, thing)));
            }
            if datum.one(v::INCLUDES).is_some() || datum.one(v::EXCLUDES).is_some() {
                return Ok(acts);
            }
        }
        let takes = datum.one(v::REMOVES).is_some() || datum.one(v::WITHDRAWS).is_some();
        if !takes || datum.one(v::ERASED).is_some() || datum.is_fact() {
            return Ok(targets(&datum).into_iter().map(Act::Taken).collect());
        }
        // Something is there again, or is gone again when that had brought it back.
        let mut ends: BTreeSet<Id> = datum.all(v::WITHDRAWS).collect();
        ends.extend(self.whole.removes_in_the_end(id)?);
        let (before, after) = (self.before()?, self.after()?);
        let mut acts = vec![];
        for end in ends {
            let did = match (is_away(&before, end)?, is_away(&after, end)?) {
                (true, false) => Did::BroughtBack,
                (false, true) => Did::Removed,
                _ => continue,
            };
            let targets = targets(&*self.whole.held(end)?);
            acts.extend(targets.into_iter().map(|target| Act::Back(did, target)));
        }
        if acts.is_empty() {
            acts.push(Act::Still(id));
        }
        Ok(acts)
    }

    /// Whether the view shows a step. What was done to what was erased or dropped since is shown in no view (follow#R1378).
    /// One datum that names several is several steps, and is seen when one of these is, so each step is judged by what it
    /// names itself (store#K66). A value, and what a view includes or takes out, is shown wherever what says it is.
    fn is_seen(&self, seen: &Reader<'_, N>, datum: &Datum, act: &Act) -> Result<bool, Refusal> {
        if datum.is_gone() || !seen.is_shown(datum.id)? {
            return Ok(false);
        }
        let (keys, beside) = match act {
            // Only the view of erasures shows these, and it tells of all of them.
            Act::Gone(..) => return Ok(true),
            Act::Taken(of) | Act::Back(_, of) => match of.pair {
                Some((list, item)) => (vec![list, item], vec![of.id]),
                None => {
                    let gone = self.whole.held(of.id)?;
                    // A merge names two, and one alone is enough for it to be seen.
                    let both = [v::OF, v::DUPLICATE].iter().filter_map(|role| gone.one(*role));
                    let keys = match gone.one(v::DUPLICATE).is_some() {
                        true => [vec![of.id], both.collect()].concat(),
                        false => vec![of.id],
                    };
                    (keys, names(&gone).collect())
                }
            },
            Act::Put(list, item) | Act::Off(list, item) | Act::Placed(list, item) => (vec![*list, *item], vec![]),
            Act::View(_, view, thing) => (vec![*view], vec![*thing]),
            Act::Still(id) => (vec![*id], vec![]),
            Act::Merge => (
                [v::OF, v::DUPLICATE]
                    .iter()
                    .filter_map(|role| datum.one(*role))
                    .collect(),
                vec![],
            ),
            Act::Other => (self.told_first(datum).into_iter().collect(), vec![]),
            Act::Copied | Act::Fact | Act::Alias | Act::Thing => (
                vec![],
                [v::SUBJECT, v::OF].iter().flat_map(|role| datum.all(*role)).collect(),
            ),
        };
        for id in keys.iter().chain(&beside) {
            if self.whole.held(*id)?.is_gone() {
                return Ok(false);
            }
        }
        for id in keys {
            if !seen.is_shown(id)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// What a step without a word of its own is about, when what was recorded names something.
    fn told_first(&self, datum: &Datum) -> Option<Id> {
        let mut keys = names(datum).filter(|id| Some(*id) != datum.one(v::FIELD));
        keys.next().or(datum.one(v::FIELD))
    }

    fn told(&self, seen: &Reader<'_, N>, at: At, datum: &Datum, act: &Act) -> Result<Step, Refusal> {
        let mut step = Step {
            at,
            recording: self.change.recording.clone(),
            did: Did::Recorded,
            about: Some(datum.id),
            field: None,
            value: None,
            was: None,
            ends_change: false,
        };
        let mut say = |did, about: Id, value: Option<Id>| {
            (step.did, step.about, step.value) = (did, Some(about), value.map(Said::Datum));
        };
        match act {
            Act::Gone(did, id) => say(*did, *id, None),
            Act::Copied => say(Did::Copied, datum.id, None),
            Act::Thing => say(Did::Added, datum.id, None),
            Act::Still(id) => say(Did::Removed, *id, None),
            Act::Put(list, item) => say(Did::Added, *list, Some(*item)),
            Act::Off(list, item) => say(Did::Removed, *list, Some(*item)),
            Act::Placed(list, item) => say(Did::Placed, *list, Some(*item)),
            Act::View(did, view, thing) => say(*did, *view, Some(*thing)),
            Act::Merge => say(
                Did::Merged,
                datum.one(v::OF).unwrap_or(datum.id),
                datum.one(v::DUPLICATE),
            ),
            Act::Alias => self.tell_of(datum, Did::Added, &mut step)?,
            Act::Taken(of) | Act::Back(_, of) => {
                let did = match act {
                    Act::Back(did, _) => *did,
                    _ => Did::Removed,
                };
                match of.pair {
                    Some((list, item)) => say(did, list, Some(item)),
                    None => self.tell_of(&*self.whole.held(of.id)?, did, &mut step)?,
                }
            }
            Act::Fact => {
                self.tell_of(datum, Did::Added, &mut step)?;
                if let Some((did, old)) = self.took_the_place(datum)? {
                    step.did = did;
                    // A correction can say of one thing what was said of another, which the view need not have.
                    if seen.is_shown(old)? {
                        step.was = value_of(&*self.whole.held(old)?);
                    }
                }
            }
            Act::Other => {
                step.about = self.told_first(datum).or(step.about);
                let field = datum.one(v::FIELD).or(datum.one(v::READS));
                step.field = field.filter(|field| step.about != Some(*field));
                let is_said = |link: &&Link| link.role != v::READS && !LEADING.contains(&link.role);
                let linked = datum.links.iter().find(is_said).map(|link| Said::Datum(link.to));
                step.value = datum.content().cloned().map(Said::Content).or(linked);
            }
        }
        Ok(step)
    }

    /// What became of a datum, by what that one is.
    fn tell_of(&self, datum: &Datum, did: Did, step: &mut Step) -> Result<(), Refusal> {
        (step.did, step.about) = (did, Some(datum.id));
        if datum.is_fact() {
            (step.about, step.field) = (datum.one(v::SUBJECT), datum.one(v::FIELD));
            match did {
                Did::Removed => step.was = value_of(datum),
                _ => step.value = value_of(datum),
            }
        } else if let (Some(text), Some(of)) = (datum.one(v::ALIAS), datum.one(v::OF)) {
            (step.about, step.field) = (Some(of), Some(v::ALIAS));
            step.value = self.whole.held(text)?.content().cloned().map(Said::Content);
        } else if let (Some(other), Some(of)) = (datum.one(v::DUPLICATE), datum.one(v::OF)) {
            (step.about, step.value) = (Some(of), Some(Said::Datum(other)));
            step.did = if did == Did::Removed { Did::Parted } else { did };
        } else if let (Some(thing), Some(is)) = (datum.one(v::TYPED), datum.one(v::TYPE)) {
            step.about = Some(thing);
            match did {
                Did::Removed => step.was = Some(Said::Datum(is)),
                _ => step.value = Some(Said::Datum(is)),
            }
        }
        Ok(())
    }

    /// The fact in whose place a new one stands, and how.
    fn took_the_place(&self, fact: &Datum) -> Result<Option<(Did, Id)>, Refusal> {
        for (role, did) in [(v::REPLACES, Did::Corrected), (v::FOLLOWS, Did::Changed)] {
            for old in fact.all(role) {
                if self.whole.held(old)?.is_fact() {
                    return Ok(Some((did, old)));
                }
            }
        }
        let (Some(thing), Some(field)) = (fact.one(v::SUBJECT), fact.one(v::FIELD)) else {
            return Ok(None);
        };
        if self.whole.schema().rule(field).0 != v::CURRENT || !self.whole.has_fact_before(thing, field, fact.id)? {
            return Ok(None);
        }
        let scope = fact.one(v::CLAIMED_IN);
        let held = |reader: &Reader<'n, N>| match reader.field_in(thing, field, scope) {
            Err(Refusal::NotOnTimeline { .. }) => Ok(None),
            state => state.map(Some),
        };
        let (before, after) = (self.before()?, self.after()?);
        let (Some(old), Some(new)) = (held(&before)?, held(&after)?) else {
            return Ok(None);
        };
        let Reading::Facts(old) = old.reading else {
            return Ok(None);
        };
        let ids: Vec<Id> = old.iter().map(|one| one.fact.id).collect();
        let others = after.others_of(thing, &new, &ids)?;
        let ended = others.facts.iter().filter(|one| one.ended_by.contains(&fact.id));
        Ok(ended.map(|one| one.fact.id).max().map(|old| (Did::Changed, old)))
    }
}

fn is_away<N: Network + ?Sized>(reader: &Reader<'_, N>, id: Id) -> Result<bool, Refusal> {
    Ok(!reader.stands(id)? || !reader.removals(id)?.is_empty())
}

/// Whether a datum says just what the one said that it takes the place of.
fn says_the_same(old: &Datum, new: &Datum) -> bool {
    let links = |datum: &Datum| -> BTreeSet<(Id, Id)> {
        let links = datum.links.iter().filter(|link| link.role != v::REPLACES);
        links.map(|link| (link.role, link.to)).collect()
    };
    old.content() == new.content() && links(old) == links(new)
}

fn pairs_of(membership: &Datum) -> Vec<(Id, Id)> {
    let of_list = |list: Id| membership.all(v::MEMBER).map(move |item| (list, item));
    membership.all(v::SET).flat_map(of_list).collect()
}

fn targets(datum: &Datum) -> Vec<Target> {
    let pairs = match Made::of_datum(datum) {
        Made::Membership => pairs_of(datum),
        _ => vec![],
    };
    if pairs.is_empty() {
        return vec![Target {
            id: datum.id,
            pair: None,
        }];
    }
    let of = |pair| Target {
        id: datum.id,
        pair: Some(pair),
    };
    pairs.into_iter().map(of).collect()
}

fn value_of(fact: &Datum) -> Option<Said> {
    let linked = fact.one(v::VALUE).map(Said::Datum);
    linked.or_else(|| fact.content().cloned().map(Said::Content))
}

/// Which of the items that a change listed again went to another place among all, in as few moves as there can be. Of
/// two that only changed places with each other, that is the one that was listed again last.
fn moved(before: &[Id], after: &[Id], again: &[Id]) -> HashSet<Id> {
    let listed: HashSet<Id> = again.iter().copied().collect();
    let place = |order: &[Id]| {
        let mut places = HashMap::new();
        let (mut stayed, mut at) = (0_usize, 0_usize);
        for id in order {
            match listed.contains(id) {
                true => {
                    places.entry(*id).or_insert((stayed, at));
                }
                // One that came or went is no mark for the others.
                false if before.contains(id) && after.contains(id) => stayed += 1,
                false => {}
            }
            at += 1;
        }
        places
    };
    let (old, new) = (place(before), place(after));
    let mut found = HashSet::new();
    let mut same: Vec<(usize, usize, Id)> = vec![];
    for id in &listed {
        if let (Some(old), Some(new)) = (old.get(id), new.get(id)) {
            match old.0 == new.0 {
                true => same.push((new.1, old.1, *id)),
                false => drop(found.insert(*id)),
            }
        }
    }
    same.sort_unstable();
    // The longest run that kept its order. Of two as long, the one with what was listed again first.
    let weight = |id: Id| {
        let nth = again.iter().position(|one| *one == id).unwrap_or_default();
        (1_u64 << 32) + (again.len() - nth) as u64
    };
    let mut best: Vec<(u64, Option<usize>)> = vec![];
    for (at, (_, was, id)) in same.iter().enumerate() {
        let run = (0..at).filter(|earlier| same[*earlier].1 < *was);
        let run = run.max_by_key(|earlier| best[*earlier].0);
        best.push((weight(*id) + run.map_or(0, |run| best[run].0), run));
    }
    let mut kept = HashSet::new();
    let mut at = (0..best.len()).max_by_key(|at| best[*at].0);
    while let Some(one) = at {
        kept.insert(same[one].2);
        at = best[one].1;
    }
    found.extend(same.into_iter().map(|(.., id)| id).filter(|id| !kept.contains(id)));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_few_as_can_be_were_moved() {
        let ids = |all: &[u64]| all.iter().filter_map(|one| Id::minted(*one)).collect::<Vec<_>>();
        let of = |before: &[u64], after: &[u64], again: &[u64]| {
            let mut found: Vec<Id> = moved(&ids(before), &ids(after), &ids(again)).into_iter().collect();
            found.sort_unstable();
            found
        };
        // The first got a number, so that the second could go before it.
        assert_eq!(of(&[1, 2], &[2, 1], &[1, 2]), ids(&[2]));
        assert_eq!(of(&[1, 2, 3, 4], &[1, 4, 2, 3], &[1, 2, 4]), ids(&[4]));
        // Those that only got numbers, because something new came between them.
        assert_eq!(of(&[1, 2, 3], &[1, 9, 2, 3], &[2, 3]), ids(&[]));
        assert_eq!(of(&[1, 2, 3, 4], &[3, 4, 1, 2], &[1, 2, 3, 4]).len(), 2);
        assert_eq!(of(&[1, 2, 3], &[3, 2, 1], &[1, 3]), ids(&[1, 3]));
    }
}
