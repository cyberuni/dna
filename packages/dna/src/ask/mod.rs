//! Learn what holds, of any moment. Every answer is a pure function of the network and the question.

mod about_views;
pub mod before;
mod connect;
pub mod fields;
mod holding;
pub mod inside;
mod left;
mod line;
pub mod moment;
pub mod newest;
mod passed_over;
mod reader;
mod removed;
mod replaced;
mod says;
mod schema;
pub mod search;
mod sets;
mod state;
pub mod within;
pub mod words;

pub use about_views::{Including, KindInView};
pub use before::{Before, Inclusion};
pub use connect::{Match, Matches, MatchesPart, Reached, Steps, Way};
pub use fields::Used;
pub use holding::{Lead, Listing, Old, Proposed, Said, SaidPart};
pub use left::{Condition, Only};
pub use newest::{Made, Which};
pub use reader::{Moment, Reader};
pub use removed::{Removal, TELLS_OF};
pub use replaced::TAKEN_OVER;
pub use says::{said_by_view, Said as SaidByView, Turn};
pub use schema::{is_view, name_of_view, view_made_by, Schema};
pub use search::{Found, FoundIn, Is, Kept, Search, MOST_SCOPES};
pub use sets::Aliased;
pub use sets::{Member, Members, MembersPart, Thread};
pub use state::{FieldState, Other, Others, Reading, Standing};
pub(crate) use state::{Starts, TakenOver, Taking};
pub use within::{AsOf, Inside, Newest};
pub use words::Words;

use crate::datum::{vocabulary as v, Content, Datum, Id, Recording};
use inside::EntriesOf;
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashSet};

/// The direction in which a part of a long list is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Toward {
    /// From the first one on.
    End,
    /// From the last one back.
    Start,
}

impl Toward {
    pub(crate) fn part<T>(
        self,
        mut sorted: Vec<T>,
        after: Option<T>,
        most: usize,
        order: fn(&T, &T) -> Ordering,
    ) -> Result<Vec<T>, Refusal> {
        if self == Toward::Start {
            sorted.reverse();
        }
        let ahead = if self == Toward::End {
            Ordering::Greater
        } else {
            Ordering::Less
        };
        if let Some(after) = after {
            sorted.retain(|one| order(one, &after) == ahead);
        }
        sorted.truncate(most);
        Ok(sorted)
    }
}

/// Where a membership puts its members in a set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// `None` when it says no number. Those come last.
    pub position: Option<f64>,
    pub membership: Id,
}

impl Place {
    pub fn of(membership: &Datum) -> Self {
        let position = match membership.content() {
            Some(Content::Whole(number)) => Some(*number as f64),
            Some(Content::Fraction(number)) if !number.is_nan() => Some(*number),
            _ => None,
        };
        // Both zeros are one place.
        let position = position.map(|position| position + 0.0);
        Place {
            position,
            membership: membership.id,
        }
    }

    /// By position, lowest first, and then in recorded order.
    pub fn order(&self, other: &Self) -> Ordering {
        let by_position = match (self.position, other.position) {
            (Some(one), Some(other)) => one.total_cmp(&other),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        };
        by_position.then(self.membership.cmp(&other.membership))
    }
}

/// A datum that connects another, with what a store can tell of it at once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Linking {
    pub datum: Id,
    /// Who recorded it, when that is at hand.
    pub by: Option<Id>,
    /// Nothing in the store bears on whether it holds, but who recorded it and when. It says no scope, start or end. It
    /// replaces nothing, and nothing replaces, withdraws, removes or follows it. It was not dropped. When it is a fact, no
    /// other datum of its thing and field can end it, and its thing was merged with no other.
    pub is_plain: bool,
}

/// What a store can tell at once of a datum and of what it tells of.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Telling {
    /// The one thing that the datum tells of, and whether it says what that is called. It is given only when nothing in the
    /// store bears on whether either of them holds, but who recorded the datum and when. Either the datum is a plain fact
    /// (`Linking::is_plain`) about a datum that connects nothing, or it connects nothing itself, and nothing connects it as
    /// an alias or as a part of something.
    pub plain: Option<(Id, bool)>,
}

/// What asking needs from a store. A store only finds datums. It never decides whether one counts.
pub trait Network {
    /// The datum, also when its content was erased or dropped. `None` means the store never held it.
    fn find(&self, id: Id) -> Result<Option<Datum>, Refusal>;
    /// Each datum that connects `to`, with the role it does so in, by datum and then by role.
    fn attached(&self, to: Id, role: Option<Id>) -> Result<Vec<(Id, Id)>, Refusal>;
    /// Looks at the views one after the other, in no order, until `is_enough` says so. A view that was typed twice comes twice.
    fn go_through_views(&self, is_enough: &mut dyn FnMut(Id) -> Result<bool, Refusal>) -> Result<(), Refusal> {
        for (_, typing) in self.attached(v::VIEW, Some(v::TYPE))? {
            let view = self.find(typing)?.and_then(|datum| datum.one(v::TYPED));
            if view.map(&mut *is_enough).transpose()? == Some(true) {
                break;
            }
        }
        Ok(())
    }
    /// The first view whose content is this text, also one that was removed.
    fn view_called(&self, text: &str) -> Result<Option<Id>, Refusal> {
        for (_, typing) in self.attached(v::VIEW, Some(v::TYPE))? {
            let Some(view) = self.find(typing)?.and_then(|datum| datum.one(v::TYPED)) else {
                continue;
            };
            let datum = self.find(view)?;
            if datum.is_some_and(|datum| matches!(datum.content(), Some(Content::Text(name)) if name == text)) {
                return Ok(Some(view));
            }
        }
        Ok(None)
    }
    /// Every role in which some datum connects `to`. It leaves out `recorded`, which the recording itself tells.
    /// Most datums are connected by nothing else, so this one question saves asking for each role.
    fn roles(&self, to: Id) -> Result<Vec<Id>, Refusal> {
        let mut roles: Vec<Id> = self.attached(to, None)?.into_iter().map(|(role, _)| role).collect();
        roles.retain(|role| *role != v::RECORDED);
        roles.sort_unstable();
        roles.dedup();
        Ok(roles)
    }
    /// The fields that the datums about a thing name, each datum by its first. A datum about it need not count.
    fn fields_about(&self, thing: Id) -> Result<Vec<Id>, Refusal> {
        let mut fields = vec![];
        for (_, id) in self.attached(thing, Some(v::SUBJECT))? {
            fields.extend(self.find(id)?.and_then(|datum| datum.one(v::FIELD)));
        }
        fields.sort_unstable();
        fields.dedup();
        Ok(fields)
    }
    /// Each datum that connects all the named ones, in the role given or in any, by datum. A store can begin
    /// with whichever of them the fewest datums connect.
    fn together(&self, named: &[(Option<Id>, Id)]) -> Result<Vec<Id>, Refusal> {
        let Some(((role, to), others)) = named.split_first() else {
            return Ok(vec![]);
        };
        let mut found = vec![];
        for (_, id) in self.attached(*to, *role)? {
            let fits = |datum: Datum| others.iter().all(|(role, to)| datum.connects(*role, *to));
            if found.last() != Some(&id) && self.find(id)?.is_some_and(fits) {
                found.push(id);
            }
        }
        Ok(found)
    }
    /// A part of what `together` gives, in the order of `way`, beginning after a datum. With `which` a store may leave out
    /// what is of another kind.
    fn together_part(
        &self,
        named: &[(Option<Id>, Id)],
        after: Option<Id>,
        way: Toward,
        most: usize,
        _which: Option<Which>,
    ) -> Result<Vec<Id>, Refusal> {
        let mut found = self.together(named)?;
        found.sort_unstable();
        way.part(found, after, most, Id::cmp)
    }
    /// A part of the memberships of a set, in the order of the set or in reverse, beginning after a place.
    fn placed(&self, set: Id, after: Option<Place>, way: Toward, most: usize) -> Result<Vec<Place>, Refusal> {
        let mut found = vec![];
        for (_, id) in self.attached(set, Some(v::SET))? {
            found.extend(self.find(id)?.map(|datum| Place::of(&datum)));
        }
        found.sort_by(Place::order);
        way.part(found, after, most, Place::order)
    }
    /// Datums that connect something in the role `derived_from`, in recorded order in the direction of `way`, beginning
    /// after a datum.
    fn derivations(&self, after: Option<Id>, way: Toward, most: usize) -> Result<Vec<Id>, Refusal>;
    /// Datums that connect something in the role `removes`, the newest first, before one.
    fn removals(&self, before: Option<Id>, most: usize) -> Result<Vec<Id>, Refusal>;
    /// Each set that some datum connects as `set`, once, in no order to rely on. Words are among them.
    fn sets(&self) -> Result<Vec<Id>, Refusal>;
    /// Sets on which something says a text, with their newest membership, the newest first, beginning after one that was
    /// given before.
    fn newest_memberships(&self, after: Option<(Id, Id)>, most: usize) -> Result<Vec<(Id, Id)>, Refusal>;
    /// The recording of a datum. A recording is its own. The starting vocabulary has none.
    fn recording(&self, id: Id) -> Result<Option<Recording>, Refusal>;
    /// The recordings by one of these, the newest first, before one, each with the first datum that it recorded. Gives fewer
    /// than `most` only when there are no more.
    fn recordings_by(&self, by: &[Id], before: Option<Id>, most: usize) -> Result<Vec<(Recording, Id)>, Refusal>;
    /// The newest recording, or `None` in a new store.
    fn last(&self) -> Result<Option<Recording>, Refusal>;
    /// The newest recording made at or before a time.
    fn last_until(&self, at: i64) -> Result<Option<Recording>, Refusal>;
    /// The datums that connect something as their field and have exactly this text as their content: the facts of one
    /// field that say this, whether or not they hold.
    fn saying(&self, field: Id, text: &str) -> Result<Vec<Id>, Refusal> {
        let mut found = vec![];
        for (_, id) in self.attached(field, Some(v::FIELD))? {
            let says = |datum: Datum| matches!(datum.content(), Some(Content::Text(said)) if said == text);
            if self.find(id)?.is_some_and(says) {
                found.push(id);
            }
        }
        Ok(found)
    }
    /// The datums that some datum connects as an alias, whatever their text.
    fn all_aliases(&self) -> Result<Vec<Id>, Refusal>;
    /// The datums with exactly this text that some datum connects as an alias.
    fn aliases(&self, text: &str) -> Result<Vec<Id>, Refusal>;
    /// The datums that some datum connects as an alias and whose text is this one without regard to letter case
    /// (R1003).
    fn aliases_in_any_case(&self, text: &str) -> Result<Vec<Id>, Refusal>;
    /// As `saying`, without regard to letter case.
    fn saying_in_any_case(&self, field: Id, text: &str) -> Result<Vec<Id>, Refusal>;
    /// Datums whose text may hold all the words, in recorded order in the direction of `way`, beginning after a datum.
    /// None that holds them is left out. Gives fewer than `most` only when there are no more. Recordings and the words
    /// of the vocabulary are never among them.
    fn holding(&self, words: &Words, after: Option<Id>, way: Toward, most: usize) -> Result<Vec<Proposed>, Refusal>;
    /// Datums whose content is a number of this amount, the newest first, before one. None is left out but one that puts
    /// something into a set, whose number is a place.
    fn amounting(&self, number: &Content, before: Id, most: usize) -> Result<Vec<Id>, Refusal>;
    /// The datums that connect `to` in a role, each once, in any order, and whether that is all. It looks at no more than so
    /// many. With `which` it gives only those kinds. A store that cannot tell quickly which are plain says of none
    /// that it is.
    fn linking(&self, to: Id, role: Id, most: usize, which: Option<Which>) -> Result<(Vec<Linking>, bool), Refusal> {
        let mut found = vec![];
        let all = self.attached(to, Some(role))?;
        let is_all = all.len() <= most;
        for (_, datum) in all.into_iter().take(most) {
            if let Some(which) = which {
                if !self.find(datum)?.is_some_and(|one| which.takes(Made::of_datum(&one))) {
                    continue;
                }
            }
            found.push(Linking {
                datum,
                by: None,
                is_plain: false,
            });
        }
        Ok((found, is_all))
    }
    /// Datums that name a field and may have this value, the newest first, before one. None that has it is left out, and
    /// texts are compared without regard to letter case.
    fn stating(&self, field: Id, is: &Is, before: Id, most: usize) -> Result<Vec<Proposed>, Refusal> {
        let mut found = vec![];
        for (_, datum) in self.attached(field, Some(v::FIELD))?.into_iter().rev() {
            if datum >= before || found.len() == most {
                continue;
            }
            let fits = self.find(datum)?.is_some_and(|one| match is {
                Is::Content(content) => one.content().is_some_and(|held| search::is_equal(held, content)),
                Is::Datum(to) => one.connects(Some(v::VALUE), *to),
            });
            if fits {
                found.push(Proposed { datum, certain: false });
            }
        }
        Ok(found)
    }
    /// The things and notes (`newest::is_for_itself`) that one of these recorded, the newest first, before one.
    fn recorded_by(&self, by: &[Id], before: Id, most: usize) -> Result<Vec<Id>, Refusal> {
        let (mut found, mut before) = (vec![], Some(before));
        while found.len() < most {
            let part = self.newest_for_themselves(before, Toward::Start, 1000)?;
            let Some(last) = part.last() else { break };
            before = Some(*last);
            for id in part {
                if found.len() < most && self.recording(id)?.is_some_and(|recording| by.contains(&recording.by)) {
                    found.push(id);
                }
            }
        }
        Ok(found)
    }
    /// Those of these datums that some datum connects as an alias.
    fn aliases_among(&self, datums: &[Proposed]) -> Result<HashSet<Id>, Refusal> {
        let mut found = HashSet::new();
        for one in datums {
            if !self.attached(one.datum, Some(v::ALIAS))?.is_empty() {
                found.insert(one.datum);
            }
        }
        Ok(found)
    }
    /// What a store can tell at once of each of these datums, in their order.
    fn telling(&self, datums: &[Proposed]) -> Result<Vec<Telling>, Refusal> {
        Ok(vec![Telling::default(); datums.len()])
    }
    /// The datums that are for themselves by their own words (`newest::is_for_itself`), in the direction of `way`, beginning
    /// after one. Gives none only when there are no more.
    fn newest_for_themselves(&self, from: Option<Id>, way: Toward, most: usize) -> Result<Vec<Id>, Refusal>;
    /// What a list of the newest can give though no entry brings it into a view by itself (`newest::listed_apart`), in
    /// the direction of `way`, beginning after one. Gives fewer than `most` only when there are no more.
    fn newest_apart(&self, from: Id, way: Toward, most: usize) -> Result<Vec<Id>, Refusal>;
    /// Every datum that some datum names as a field or reads by a rule, or to which an alias that begins with `field:` was ever
    /// attached, by identity. It may give others too. Whether one is a field is for `fields` to say.
    fn fields(&self) -> Result<Vec<Id>, Refusal>;
    /// The last recording of an older DNA, for which a view was a list of authors (R1255). `None` when there is none.
    fn last_before_views(&self) -> Result<Option<Id>, Refusal> {
        Ok(None)
    }
    /// Whose old entries a view has, as recorded up to this recording: those whom it included at that point.
    fn included_before(&self, _view: Id, _at: Id) -> Result<Vec<Id>, Refusal> {
        Ok(vec![])
    }
    /// What an older DNA recorded about a view and has no effect there, because of who recorded it (R1273).
    fn without_effect(&self, _view: Id) -> Result<Vec<Id>, Refusal> {
        Ok(vec![])
    }
    /// Under what the entries of a recording are found. `None` for one that is in no view.
    fn entries_of(&self, recording: &Recording) -> Result<Option<EntriesOf>, Refusal> {
        Ok(recording.view.map(EntriesOf::View))
    }
    /// Those of some entries by which a thing can be in a view (K64), the newest first, before one. One that only withdraws or removes on
    /// the way to the thing has it there only `for_history` (R1202), so it is given only then. Gives fewer than `most` only
    /// when there are no more. That a recording is in its own view is told by the recording, and a word is in every view, so
    /// nothing is told of these.
    fn sources(&self, of: EntriesOf, thing: Id, for_history: bool, before: Id, most: usize)
        -> Result<Vec<Id>, Refusal>;
    /// Under what the entries are found that can bring a thing into a view, in any order. Gives fewer than `most` only when there are no more.
    fn brought_into(&self, thing: Id, most: usize) -> Result<Vec<EntriesOf>, Refusal>;
    /// The things that can be in a view by these entries, each once, in the direction of `way`, beginning after one, by the
    /// same rules.
    fn newest_in(
        &self,
        of: EntriesOf,
        for_history: bool,
        from: Id,
        way: Toward,
        most: usize,
    ) -> Result<Vec<Id>, Refusal>;
    /// Each member that some membership ever put on a list, with that membership, in recorded order.
    fn ever_on(&self, list: Id) -> Result<Vec<(Id, Id)>, Refusal> {
        let mut found = vec![];
        for (_, membership) in self.attached(list, Some(v::SET))? {
            let datum = self.find(membership)?;
            found.extend(
                datum
                    .iter()
                    .flat_map(|datum| datum.all(v::MEMBER))
                    .map(|member| (member, membership)),
            );
        }
        Ok(found)
    }
    /// Those of these that connect nothing, and that nothing replaces or merges with another. Most things are so. A store can
    /// leave out some, or all. It is asked of ten thousand at once.
    fn which_stand_alone(&self, _ids: &BTreeSet<Id>) -> Result<HashSet<Id>, Refusal> {
        Ok(HashSet::new())
    }
    /// The datums that were dropped, in recorded order, beginning after one.
    fn dropped(&self, after: Option<Id>, most: usize) -> Result<Vec<Id>, Refusal>;
}

/// Why nothing was done. Nothing in the store changed (K16).
#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    /// Another process reads the store, and until it is done nothing can be confirmed. 0 when it is not known which.
    Read(u32),
    /// The store never held this datum, or did not hold it yet at the chosen point.
    NotHeld(Id),
    Dropped(Id),
    /// A person has to be named here, and this is a word of the vocabulary.
    NotAPerson(Id),
    LaterThanNow,
    /// The world time is not on the timeline of a scope that the question is about. Without a point it is a date, and
    /// without a scope the timeline is the real one.
    NotOnTimeline {
        point: Option<Id>,
        scope: Option<Id>,
    },
    NoView,
    NotAView(Id),
    /// It was set up later than the moment that is asked about.
    NotYetAView(Id),
    /// The question begins after a datum that has no place in the set.
    NotAMember(Id),
    /// The disk is full.
    Full,
    /// Part of the store is lost or unreadable.
    Damaged(String),
    /// The store itself failed.
    Trouble(String),
}

/// Somebody may think that they give a name, and give a word of the vocabulary. DNA itself records nothing as said by a
/// word (D118).
pub fn person(id: Id) -> Result<Id, Refusal> {
    if id.is_vocabulary() {
        return Err(Refusal::NotAPerson(id));
    }
    Ok(id)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RecordedBy {
    /// Everything up to and including the capture that holds this datum.
    Datum(Id),
    /// Everything recorded at or before this time.
    Time(i64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WorldTime {
    Time(i64),
    /// A point: a date, or a member of a story's timeline.
    Point(Id),
}

/// The view in use and the four settings, each with its default.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub view: Option<Id>,
    pub recorded_by: Option<RecordedBy>,
    pub world_time: Option<WorldTime>,
    /// Each scope is answered apart. `None` stands for the facts that belong to no scope.
    pub scopes: Vec<Option<Id>>,
    /// Everything that was recorded is seen (R240). The view then says only how each field is read.
    pub is_whole: bool,
    /// Gives only what these recorded (R239).
    pub only: Option<Vec<Id>>,
    /// The clock of the machine. It is part of the question, so the answer depends on nothing hidden.
    pub now: i64,
}

impl Settings {
    pub fn of(view: Id, now: i64) -> Self {
        Settings {
            view: Some(view),
            recorded_by: None,
            world_time: None,
            scopes: vec![None],
            is_whole: false,
            only: None,
            now,
        }
    }

    /// Asks the whole store.
    pub fn of_all(now: i64) -> Self {
        Settings {
            view: None,
            is_whole: true,
            ..Settings::of(Id::BEFORE_MINTED, now)
        }
    }
}
