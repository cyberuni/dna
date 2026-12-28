//! A small and slow version of the new views, written from the words of the spec (store#K61 to K73), and from nothing else.
//! Later steps are compared with it. So it uses nothing of DNA, not even its words, and it decides by itself what holds.
//!
//! It keeps every datum in one list and goes round until nothing changes any more. A world of some fifty entries is enough.

use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};

/// The place of a datum in the list. What was recorded later comes later.
pub type At = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Role {
    Subject,
    Field,
    Set,
    Member,
    Alias,
    Duplicate,
    Of,
    Typed,
    Type,
    View,
    Includes,
    Excludes,
    Replaces,
    Withdraws,
    Confirms,
    Removes,
    Recorded,
    StartsAt,
    EndsAt,
    Follows,
    ClaimedIn,
    Timeline,
    /// Any role that the definition does not speak of.
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A word of DNA. It was there before everything.
    Word,
    /// The word that is the type of each view.
    WordView,
    /// The view of erasures, which is there before everything (R1277).
    WordErasures,
    /// What somebody recorded.
    Entry,
    /// The datum that says who recorded some entries, and when.
    Recording,
    /// An entry that is a date, as a number.
    Date(i64),
}

#[derive(Clone, Debug)]
pub struct Datum {
    pub kind: Kind,
    pub links: Vec<(Role, At)>,
    /// Which capture recorded it, and the view that the recording of it names.
    pub capture: usize,
    pub view: Option<At>,
}

/// The moment that is asked about, the scopes, and whether the question asks for history.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// The last capture that is part of it.
    pub capture: usize,
    /// The date that the question names, or the present when it names none, such as when it names a point of a story.
    pub date: i64,
    pub for_history: bool,
    /// The scopes of the question. `None` is no scope.
    pub scopes: [Option<At>; 2],
    /// A point of the one story that is asked about.
    pub chapter: Option<At>,
}

#[derive(Default)]
pub struct World {
    pub all: Vec<Datum>,
}

/// The next capture, by what R1200 asks of it.
#[derive(Clone, Default)]
pub struct Next {
    /// The record of a copy.
    pub is_copy: bool,
    pub named: Option<At>,
    pub sets_up: Vec<At>,
    pub changes: Option<At>,
    pub erases: bool,
    pub fixed: Option<At>,
}

/// A place on the timeline of a scope.
type Placed = (Option<At>, i64);

/// How a link names what it leads to. Of what is only named, nothing leads on. A list or a view on a list leads no further.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum How {
    Named,
    Listed,
    /// What a view includes, and the view whose links are told.
    Included,
}

/// The datums on a way back from a correction, from the newest on, each with the views that it says on this way.
type Back = Vec<(At, Vec<At>)>;

/// A link in a view, from something to something.
type Hangs = ((At, How), (At, How));

/// What is in each view and what is seen in it, at one moment.
pub struct Answers<'w> {
    world: &'w World,
    moment: Moment,
    corrected: Vec<bool>,
    /// By the timeline of dates.
    removed: Vec<bool>,
    /// What is removed at a place on the timeline of a scope, once it was worked out.
    removed_at: RefCell<BTreeMap<Placed, Vec<bool>>>,
    /// What each view said last of each datum.
    changes: Vec<Vec<Option<Role>>>,
    /// Those that are one, as the first of them.
    one: Vec<At>,
    /// K69. The same, where what replaced a datum is one with it too.
    now: Vec<At>,
    /// Whether it is a view, or one with a view now.
    pub is_view_now: Vec<bool>,
    /// Whether it, or what it is one with now, is neither corrected nor removed.
    pub is_there: Vec<bool>,
    /// What each is about in the end.
    pub about: Vec<BTreeSet<At>>,
    /// The same without what something on the way only withdraws or removes.
    upheld: Vec<BTreeSet<At>>,
    /// For each datum, as if it was a view: the things in it.
    pub within: Vec<BTreeSet<At>>,
}

impl World {
    fn named(&self, at: At, role: Role) -> Vec<At> {
        let links = self.all[at].links.iter();
        links.filter(|(one, _)| *one == role).map(|(_, to)| *to).collect()
    }

    fn has(&self, at: At, role: Role) -> bool {
        !self.named(at, role).is_empty()
    }

    fn is_word(&self, at: At) -> bool {
        matches!(self.all[at].kind, Kind::Word | Kind::WordView | Kind::WordErasures)
    }

    /// K62. The keys, and whether they are of the first kind.
    fn keys(&self, at: At) -> (Vec<At>, bool) {
        let (keys, is_first) = Self::keys_among(&self.all[at].links);
        (keys.into_iter().map(|(_, to)| to).collect(), is_first)
    }

    fn keys_among(links: &[(Role, At)]) -> (Vec<(Role, At)>, bool) {
        let is_first = |(role, _): &&(Role, At)| *role == Role::Member || Self::is_other_key(links, *role);
        let keys: Vec<_> = links.iter().filter(is_first).copied().collect();
        if !keys.is_empty() {
            return (keys, true);
        }
        let second = [Role::Replaces, Role::Withdraws, Role::Confirms, Role::Removes];
        let keys = links.iter().filter(|(role, _)| second.contains(role));
        (keys.copied().collect(), false)
    }

    /// Whether a saying has enough of its keys among these: each one, but for the members of a membership and for what a
    /// correction, a removal or a confirmation names, of which one is enough.
    fn has_enough(&self, at: At, those: &[bool]) -> bool {
        Self::are_enough(&self.all[at].links, those)
    }

    fn are_enough(links: &[(Role, At)], those: &[bool]) -> bool {
        let (keys, is_first) = Self::keys_among(links);
        if !is_first {
            return keys.iter().any(|(_, key)| those[*key]);
        }
        let (members, others): (Vec<_>, Vec<_>) = keys.iter().partition(|(role, _)| *role == Role::Member);
        (members.is_empty() || members.iter().any(|(_, to)| those[*to])) && others.iter().all(|(_, to)| those[*to])
    }

    /// A role of the first kind, but for `member`.
    fn is_other_key(links: &[(Role, At)], role: Role) -> bool {
        match role {
            Role::Subject | Role::Field | Role::Set | Role::Typed | Role::View => true,
            Role::Of => links
                .iter()
                .any(|(one, _)| [Role::Alias, Role::Duplicate].contains(one)),
            _ => false,
        }
    }

    /// K64. What a datum says, for each way back to something that replaced nothing: what the one before it said, but in
    /// each role that it names something in itself, that. In the role `replaces` it is only the thing at the beginning.
    fn says(&self, at: At) -> Vec<Vec<(Role, At)>> {
        let before = self.named(at, Role::Replaces);
        if before.is_empty() {
            let mut said = self.all[at].links.clone();
            said.extend(self.is_thing(at).then_some((Role::Replaces, at)));
            return vec![said];
        }
        self.says_after(at, before.into_iter().flat_map(|one| self.says(one)))
    }

    /// K72. What a datum says that a view includes or takes out: the view, which of the two, and the thing. A correction has
    /// the view from what it replaced when it names none, and what is said of it when it neither includes nor takes out.
    pub fn says_of_views(&self, at: At) -> Vec<(At, Role, At)> {
        self.says_on_ways(at).into_iter().map(|(_, said)| said).collect()
    }

    /// The same, each with the datums on its way back, and the views that each of these says on this way.
    fn says_on_ways(&self, at: At) -> Vec<(Back, (At, Role, At))> {
        let is_answer = |role: Role| [Role::Includes, Role::Excludes].contains(&role);
        let pick = |links: &[(Role, At)], fits: &dyn Fn(Role) -> bool| -> Vec<(Role, At)> {
            links.iter().filter(|(role, _)| fits(*role)).copied().collect()
        };
        // Every way back, each as the datums on it from the newest to the first.
        let mut ways = vec![vec![at]];
        while let Some(open) = ways.iter().position(|way| self.has(way[way.len() - 1], Role::Replaces)) {
            let way = ways.remove(open);
            for before in self.named(way[way.len() - 1], Role::Replaces) {
                ways.push([&way[..], &[before]].concat());
            }
        }
        let mut said = vec![];
        for way in ways {
            let newest = |fits: &dyn Fn(Role) -> bool| {
                let named = way.iter().map(|one| pick(&self.all[*one].links, fits));
                named.into_iter().find(|named| !named.is_empty()).unwrap_or_default()
            };
            let views = |from: usize| {
                let named = way[from..].iter().map(|one| self.named(*one, Role::View));
                named.into_iter().find(|named| !named.is_empty()).unwrap_or_default()
            };
            let back: Back = way.iter().enumerate().map(|(nth, one)| (*one, views(nth))).collect();
            for (_, view) in newest(&|role| role == Role::View) {
                said.extend(
                    newest(&is_answer)
                        .into_iter()
                        .map(|(role, what)| (back.clone(), (view, role, what))),
                );
            }
        }
        said
    }

    /// K64. The views that a datum says in the role `view`: those that it names, or else those of each that it replaced.
    pub fn views_said(&self, at: At) -> BTreeSet<At> {
        let own = self.named(at, Role::View);
        if !own.is_empty() {
            return own.into_iter().collect();
        }
        let before = self.named(at, Role::Replaces).into_iter();
        before.flat_map(|one| self.views_said(one)).collect()
    }

    /// The same, only for the ways that lead through this entry.
    fn says_for(&self, at: At, entry: At) -> Vec<Vec<(Role, At)>> {
        match at {
            _ if at < entry => vec![],
            _ if at == entry => self.says(at),
            _ => {
                let before = self.named(at, Role::Replaces).into_iter();
                self.says_after(at, before.flat_map(|one| self.says_for(one, entry)))
            }
        }
    }

    fn says_after(&self, at: At, before: impl Iterator<Item = Vec<(Role, At)>>) -> Vec<Vec<(Role, At)>> {
        let mut own = self.all[at].links.clone();
        own.retain(|(role, _)| *role != Role::Replaces);
        let is_named = |role: Role| own.iter().any(|(one, _)| *one == role);
        before
            .map(|mut said| {
                said.retain(|(role, _)| !is_named(*role));
                said.extend(&own);
                said
            })
            .collect()
    }

    pub fn is_thing(&self, at: At) -> bool {
        self.keys(at).0.is_empty()
    }

    /// All that it replaced, directly or through others.
    fn replaced(&self, at: At) -> BTreeSet<At> {
        let mut all = BTreeSet::new();
        for one in self.named(at, Role::Replaces) {
            all.insert(one);
            all.extend(self.replaced(one));
        }
        all
    }

    /// K24. All that it corrects: what it withdraws and replaces, and what those that it replaced corrected.
    fn corrects(&self, at: At) -> BTreeSet<At> {
        let mut all: BTreeSet<At> = self.named(at, Role::Withdraws).into_iter().collect();
        for one in self.named(at, Role::Replaces) {
            all.insert(one);
            all.extend(self.corrects(one));
        }
        all
    }

    /// What it names in a role. A replacement that names nothing there has it from what it replaced.
    fn taken(&self, at: At, role: Role) -> Vec<At> {
        let own = self.named(at, role);
        match self.named(at, Role::Replaces).first() {
            Some(before) if own.is_empty() => self.taken(*before, role),
            _ => own,
        }
    }

    /// What it removes. A replacement that names nothing to remove removes the same as each of those that it replaced.
    pub fn removes(&self, at: At) -> BTreeSet<At> {
        match self.has(at, Role::Removes) {
            true => self.named(at, Role::Removes).into_iter().collect(),
            false => {
                let replaced = self.named(at, Role::Replaces).into_iter();
                replaced.flat_map(|one| self.removes(one)).collect()
            }
        }
    }

    /// Where a removal stands among others: where the last recorded was that says what it removes.
    fn place_of_removal(&self, at: At) -> (At, At) {
        let mut all = self.replaced(at);
        match self.has(at, Role::Removes) {
            true => (at, at),
            false => {
                all.retain(|one| self.has(*one, Role::Removes));
                (all.last().copied().unwrap_or(at), at)
            }
        }
    }

    /// It, what it replaced, what that one did, and so on. Of several that one replaced, the one that it names first.
    fn chain(&self, at: At) -> Vec<At> {
        let mut chain = vec![at];
        while let Some(before) = self.named(chain[chain.len() - 1], Role::Replaces).first() {
            chain.push(*before);
        }
        chain
    }

    pub fn at(&self, moment: Moment) -> Answers<'_> {
        let count = self.all.len();
        let mut answers = Answers {
            world: self,
            moment,
            corrected: vec![false; count],
            removed: vec![false; count],
            removed_at: RefCell::default(),
            changes: vec![],
            one: (0..count).collect(),
            now: vec![],
            is_view_now: vec![],
            is_there: vec![],
            about: vec![BTreeSet::new(); count],
            upheld: vec![BTreeSet::new(); count],
            within: vec![BTreeSet::new(); count],
        };
        answers.decide_what_holds();
        answers.about = answers.what_each_leads_to(|_, _| true);
        answers.upheld = answers.what_each_leads_to(|at, key| {
            // A role of the first kind makes the others no keys.
            let (_, is_first) = answers.world.keys(at);
            let upholds = [Role::Replaces, Role::Confirms];
            is_first || upholds.iter().any(|role| answers.world.named(at, *role).contains(&key))
        });
        answers.changes = answers.all_changes();
        answers.is_view_now = answers.of_any(|one| answers.is_view(one));
        answers.is_there = answers.of_any(|one| answers.stands(one));
        answers.fill_the_views();
        answers
    }
}

impl Answers<'_> {
    pub fn is_recorded(&self, at: At) -> bool {
        self.world.is_word(at) || self.world.all[at].capture <= self.moment.capture
    }

    fn recorded(&self) -> impl Iterator<Item = At> + '_ {
        (0..self.world.all.len()).filter(|at| self.is_recorded(*at))
    }

    /// The date at which the timeline of dates is read, also when the question names a point of a story (K61).
    fn date(&self) -> i64 {
        self.moment.date
    }

    /// The points of the timeline that a story has of its own, in order.
    fn line(&self, scope: Option<At>) -> Option<Vec<At>> {
        let known = |at: &At| self.is_recorded(*at) && !self.corrected[*at];
        let says = |at: &At| self.world.named(*at, Role::Subject).contains(&scope.unwrap());
        scope?;
        let all = 0..self.world.all.len();
        let mut said = all.clone().filter(known).filter(says);
        let list = said.rfind(|at| self.world.has(*at, Role::Timeline))?;
        let list = self.world.named(list, Role::Timeline)[0];
        let mut points = vec![];
        for membership in all
            .filter(known)
            .filter(|at| self.world.named(*at, Role::Set).contains(&list))
        {
            for member in self.world.named(membership, Role::Member) {
                if !points.contains(&member) {
                    points.push(member);
                }
            }
        }
        Some(points)
    }

    fn place(&self, point: At, scope: Option<At>) -> Option<i64> {
        match (self.line(scope), self.world.all[point].kind) {
            (Some(line), _) => line.iter().position(|one| *one == point).map(|place| place as i64),
            (None, Kind::Date(date)) => Some(date),
            _ => None,
        }
    }

    /// The moment as a place on the timeline of a scope.
    fn now_in(&self, scope: Option<At>) -> i64 {
        match (self.line(scope), self.moment.chapter) {
            (None, _) => self.date(),
            (Some(line), None) => line.len() as i64 - 1,
            (Some(_), Some(chapter)) => self.place(chapter, scope).expect("a point of this story"),
        }
    }

    /// Where it starts, and whether it is then started and not at its own end. `None` when it has a start or an end that is
    /// not on this timeline.
    fn span(&self, at: At, scope: Option<At>, now: i64) -> Option<(i64, bool)> {
        let place = |role: Role| -> Option<Option<i64>> {
            match self.world.taken(at, role).first() {
                None => Some(None),
                Some(point) => self.place(*point, scope).map(Some),
            }
        };
        let (starts, ends) = (place(Role::StartsAt)?.unwrap_or(i64::MIN), place(Role::EndsAt)?);
        Some((starts, starts <= now && ends.is_none_or(|ends| now < ends)))
    }

    /// The removals in effect at a place on the timeline of a scope, each with what goes by it.
    fn removals_in(&self, scope: Option<At>, now: i64) -> BTreeMap<At, BTreeSet<At>> {
        let world = self.world;
        let is_on = |at: &At| !self.corrected[*at] && self.span(*at, scope, now).is_some_and(|(_, is_on)| is_on);
        let mut all = BTreeMap::new();
        for by in self.recorded().filter(is_on) {
            let names = world.removes(by);
            let goes = |one: &At| names.contains(one) || !world.replaced(*one).is_disjoint(&names);
            if !names.is_empty() {
                all.insert(by, self.recorded().filter(goes).collect());
            }
        }
        all
    }

    /// What each removal leads to: what it removes, what that removes, and so on.
    fn lead(removals: &BTreeMap<At, BTreeSet<At>>) -> BTreeMap<At, BTreeSet<At>> {
        let mut leads = removals.clone();
        loop {
            let before = leads.clone();
            for goes in leads.values_mut() {
                let more: Vec<At> = goes
                    .iter()
                    .filter_map(|one| before.get(one))
                    .flatten()
                    .copied()
                    .collect();
                goes.extend(more);
            }
            if leads == before {
                return leads;
            }
        }
    }

    /// How many removals lead back to themselves.
    pub fn removals_in_circles(&self) -> usize {
        let leads = Self::lead(&self.removals_in(None, self.date()));
        leads.iter().filter(|(by, goes)| goes.contains(by)).count()
    }

    /// How many memberships and parts of views something ended by following them.
    pub fn ended_by_followers(&self) -> usize {
        let is_one = |at: &At| self.world.has(*at, Role::Set) || self.world.has(*at, Role::View);
        let now = self.date();
        self.recorded()
            .filter(is_one)
            .filter(|at| self.is_followed(*at, None, now))
            .count()
    }

    /// ask#R1032. What is removed at a place on the timeline of a scope.
    fn removed_in(&self, scope: Option<At>, now: i64) -> Vec<bool> {
        if let Some(known) = self.removed_at.borrow().get(&(scope, now)) {
            return known.clone();
        }
        let world = self.world;
        let mut all = self.removals_in(scope, now);
        let leads = Self::lead(&all);
        // In a circle, only one whose place is later removes another.
        for (by, goes) in &mut all {
            let is_circle = |one: &At| leads.get(one).is_some_and(|back| back.contains(by));
            goes.retain(|one| !is_circle(one) || world.place_of_removal(*by) > world.place_of_removal(*one));
        }
        let mut removed = vec![false; world.all.len()];
        loop {
            let mut next = vec![false; world.all.len()];
            for (_, goes) in all.iter().filter(|(by, _)| !removed[**by]) {
                goes.iter().for_each(|one| next[*one] = true);
            }
            if next == removed {
                break;
            }
            removed = next;
        }
        self.removed_at.borrow_mut().insert((scope, now), removed.clone());
        removed
    }

    /// ask#R972. Whether something of the same scope that follows it has started.
    fn is_followed(&self, at: At, scope: Option<At>, now: i64) -> bool {
        let chain = self.world.chain(at);
        let mut others = self.recorded().filter(|by| *by != at && !self.corrected[*by]);
        others.any(|by| {
            self.world
                .taken(by, Role::Follows)
                .iter()
                .any(|one| chain.contains(one))
                && self.is_of(by, scope)
                && self
                    .span(by, scope, now)
                    // One that was removed by its start never held.
                    .is_some_and(|(starts, _)| starts <= now && !self.removed_in(scope, starts)[by])
        })
    }

    /// K33.
    fn is_of(&self, at: At, scope: Option<At>) -> bool {
        let scopes = self.world.taken(at, Role::ClaimedIn);
        scope.map_or(scopes.is_empty(), |scope| scopes.contains(&scope))
    }

    fn decide_what_holds(&mut self) {
        let world = self.world;
        // Who corrects something is recorded after it, so the newest is settled first.
        for by in self.recorded().collect::<Vec<_>>().into_iter().rev() {
            if !self.corrected[by] {
                for one in world.corrects(by) {
                    self.corrected[one] = true;
                }
            }
        }
        self.removed = self.removed_in(None, self.date());
        // Merged datums are one, whoever says so.
        for _ in 0..world.all.len() {
            for merge in self.recorded().filter(|one| !self.corrected[*one]).collect::<Vec<_>>() {
                for duplicate in world.named(merge, Role::Duplicate) {
                    for of in world.named(merge, Role::Of) {
                        let (one, other) = (self.one[duplicate], self.one[of]);
                        Self::join(&mut self.one, one, other);
                    }
                }
            }
        }
        // A replacement that was withdrawn corrects nothing, but what is itself replaced does by its newest one.
        self.now = self.one.clone();
        for newest in self.recorded().filter(|one| !self.corrected[*one]).collect::<Vec<_>>() {
            for old in world.replaced(newest) {
                let (one, other) = (self.now[newest], self.now[old]);
                Self::join(&mut self.now, one, other);
            }
        }
    }

    fn join(firsts: &mut [At], one: At, other: At) {
        for first in firsts {
            if *first == one.max(other) {
                *first = one.min(other);
            }
        }
    }

    /// It is recorded, and neither corrected nor removed.
    pub fn stands(&self, at: At) -> bool {
        self.is_recorded(at) && !self.corrected[at] && !self.removed[at]
    }

    /// On the timeline of a scope, whether it is of that scope or not.
    fn holds_on(&self, at: At, scope: Option<At>) -> bool {
        let now = self.now_in(scope);
        self.is_recorded(at)
            && !self.corrected[at]
            && self.span(at, scope, now).is_some_and(|(_, is_on)| is_on)
            && !self.removed_in(scope, now)[at]
            && !self.is_followed(at, scope, now)
    }

    /// K61. What a view says, whatever scope it names.
    pub fn holds(&self, at: At) -> bool {
        self.holds_on(at, None)
    }

    /// K61. A membership of no scope, or of one that is asked about.
    fn puts_on(&self, membership: At) -> bool {
        let asked = [None, self.moment.scopes[0], self.moment.scopes[1]];
        asked
            .iter()
            .any(|scope| self.is_of(membership, *scope) && self.holds_on(membership, *scope))
    }

    pub fn are_one(&self, one: At, other: At) -> bool {
        self.one[one] == self.one[other]
    }

    /// K63, as far as `follows` lets a datum lead to one of its keys.
    fn what_each_leads_to(&self, follows: impl Fn(At, At) -> bool) -> Vec<BTreeSet<At>> {
        let has_end = self.rest(|_| true);
        let mut all = vec![BTreeSet::new(); self.world.all.len()];
        loop {
            let before = all.clone();
            for at in self.recorded().filter(|at| has_end[*at]) {
                if self.world.is_thing(at) {
                    all[at].insert(at);
                }
                for key in self.world.keys(at).0.into_iter().filter(|key| follows(at, *key)) {
                    let of_key = all[key].clone();
                    all[at].extend(of_key);
                }
            }
            if all == before {
                return all;
            }
        }
    }

    /// The things that fit, and each saying of which every key does, or one where one is enough.
    fn rest(&self, fits: impl Fn(At) -> bool) -> Vec<bool> {
        let mut rests = vec![false; self.world.all.len()];
        loop {
            let before = rests.clone();
            for at in self.recorded() {
                rests[at] = match self.world.is_thing(at) {
                    true => fits(at),
                    false => self.world.has_enough(at, &rests),
                };
            }
            if rests == before {
                return rests;
            }
        }
    }

    /// K64. What an entry and each datum that took its place says, while that one stands, or for a question for history also
    /// after that. `also_gone` is for what is only withdrawn or removed.
    fn brings_in(&self, entry: At, also_gone: bool) -> BTreeSet<At> {
        let is_there = |by: &At| self.moment.for_history || self.stands(*by);
        let all = self
            .recorded()
            .filter(is_there)
            .flat_map(|by| self.world.says_for(by, entry));
        all.flat_map(|said| self.about_in_the_end(&said, also_gone)).collect()
    }

    /// K63, of what is said in place of something else.
    fn about_in_the_end(&self, said: &[(Role, At)], also_gone: bool) -> BTreeSet<At> {
        let has_end: Vec<bool> = self.about.iter().map(|about| !about.is_empty()).collect();
        if !World::are_enough(said, &has_end) {
            return BTreeSet::new();
        }
        let leads_to = if also_gone { &self.about } else { &self.upheld };
        let is_told = |role: Role| also_gone || ![Role::Withdraws, Role::Removes].contains(&role);
        let keys = World::keys_among(said).0.into_iter().filter(|(role, _)| is_told(*role));
        keys.flat_map(|(_, key)| leads_to[key].clone()).collect()
    }

    /// K69. Whether a view that speaks of one speaks of the other.
    pub fn are_one_now(&self, one: At, other: At) -> bool {
        self.now[one] == self.now[other]
    }

    /// K72. The place of what a datum says on one way back: that of the one before it, and of the one before that, as long as
    /// each of them says this view too.
    fn place_of_change(&self, back: &[(At, Vec<At>)], view: At) -> At {
        let is_of_it = |(_, views): &&(At, Vec<At>)| views.iter().any(|said| self.are_one_now(*said, view));
        back.iter().take_while(is_of_it).last().expect("the newest says it").0
    }

    /// For each view, what it said last of each datum: that it includes it, or that it takes it out.
    fn all_changes(&self) -> Vec<Vec<Option<Role>>> {
        let count = self.world.all.len();
        let mut last = vec![vec![None; count]; count];
        let mut places = vec![vec![(0, 0, false); count]; count];
        for entry in self.recorded().filter(|entry| self.holds(*entry)) {
            for (back, (named, role, what)) in self.world.says_on_ways(entry) {
                let is_same = |at: At| self.are_one_now(at, what);
                let is_word = (0..count).any(|at| self.world.is_word(at) && is_same(at));
                // It says nothing when a view takes out itself or a word.
                if role == Role::Excludes && (is_word || is_same(named)) {
                    continue;
                }
                // One that says both takes out.
                let place = (self.place_of_change(&back, named), entry, role == Role::Excludes);
                for view in (0..count).filter(|one| self.are_one_now(*one, named)) {
                    for of in (0..count).filter(|one| self.are_one_now(*one, what)) {
                        if place >= places[view][of] {
                            places[view][of] = place;
                            last[view][of] = Some(role);
                        }
                    }
                }
            }
        }
        last
    }

    fn says(&self, view: At, of: At) -> Option<Role> {
        self.changes[view][of]
    }

    /// R1275. It was typed so in the capture that recorded it, whatever became of that typing.
    fn is_view(&self, at: At) -> bool {
        self.recorded().any(|entry| {
            let types = self.world.named(entry, Role::Type);
            self.world.all[entry].capture == self.world.all[at].capture
                && self.world.named(entry, Role::Typed).contains(&at)
                && types.iter().any(|to| self.world.all[*to].kind == Kind::WordView)
        })
    }

    /// R1200, R1213, R1214. In which view the next capture is recorded. `Err` when it is refused. A view that was corrected or merged is
    /// one still, and only its own removal takes it away.
    pub fn view_of_next(&self, next: &Next) -> Result<Option<At>, ()> {
        // Lines 1 to 6.
        if next.is_copy {
            return Ok(None);
        }
        if next.erases {
            return Ok(self.world.all.iter().position(|one| one.kind == Kind::WordErasures));
        }
        if let Some(view) = next.named {
            return Ok(Some(view));
        }
        if !next.sets_up.is_empty() {
            return Ok(Some(next.sets_up[0]));
        }
        if let Some(view) = next.changes {
            return Ok(Some(view));
        }
        if let Some(view) = next.fixed {
            return Ok(Some(view));
        }
        let is_made_a_view = |view: At| {
            self.recorded().any(|entry| {
                let types = self.world.named(entry, Role::Type);
                let is_typing = types.iter().any(|to| self.world.all[*to].kind == Kind::WordView);
                is_typing && self.world.named(entry, Role::Typed).contains(&view)
            })
        };
        // Lines 7 and 8.
        let has_view = self.recorded().any(|at| is_made_a_view(at) && !self.removed[at]);
        if has_view {
            Err(())
        } else {
            Ok(None)
        }
    }

    /// K65 to K71. All views at once, because they can include each other, and for each thing apart. Most things are taken out
    /// by nobody, so the links are the same for many.
    fn fill_the_views(&mut self) {
        let world = self.world;
        let all: Vec<At> = self.recorded().collect();
        let is_one = |at: &At| world.is_thing(*at) || self.is_view_now[*at];
        let views: Vec<At> = all.iter().copied().filter(is_one).collect();
        let own: Vec<(At, BTreeSet<Hangs>)> = views.iter().map(|view| (*view, self.links_of(*view, &all))).collect();
        let mut known: BTreeMap<Vec<At>, BTreeMap<At, BTreeSet<Hangs>>> = BTreeMap::new();
        for thing in all.iter().copied().filter(|at| world.is_thing(*at)) {
            let takers: Vec<At> = views.iter().copied().filter(|view| self.is_out(*view, thing)).collect();
            let links = known
                .entry(takers.clone())
                .or_insert_with(|| self.joined(&own, &takers));
            let same = self.one[thing];
            let is_word = all.iter().any(|one| world.is_word(*one) && self.are_one(*one, thing));
            for view in &views {
                let is_led_to = links[view].iter().any(|(_, to)| *to == (same, How::Named));
                if is_word || self.are_one_now(*view, thing) || is_led_to {
                    self.within[*view].insert(thing);
                }
            }
        }
    }

    /// K67, K70. The links in each view, when these views have none: its own and those in each view that it includes, without
    /// those from or to what is out, and then without what the view does not lead to any more.
    fn joined(&self, own: &[(At, BTreeSet<Hangs>)], none: &[At]) -> BTreeMap<At, BTreeSet<Hangs>> {
        let mut now: BTreeMap<At, BTreeSet<Hangs>> = own.iter().map(|(view, _)| (*view, BTreeSet::new())).collect();
        loop {
            let before = now.clone();
            for (view, own) in own.iter().filter(|(view, _)| !none.contains(view)) {
                let mut links = own.clone();
                for (_, (to, how)) in own {
                    if *how == How::Included && self.is_there[*to] && self.is_view_now[*to] {
                        let same = before.iter().filter(|(one, _)| self.are_one_now(**one, *to));
                        same.for_each(|(_, more)| links.extend(more.iter().copied()));
                    }
                }
                links.retain(|((from, _), (to, _))| !self.is_out(*view, *from) && !self.is_out(*view, *to));
                let mut led_to = BTreeSet::from([(self.now[*view], How::Included)]);
                loop {
                    let more = links
                        .iter()
                        .filter(|(from, _)| led_to.contains(from))
                        .map(|(_, to)| *to);
                    let more: BTreeSet<_> = more.filter(|(_, how)| *how != How::Named).collect();
                    if more.is_subset(&led_to) {
                        break;
                    }
                    led_to.extend(more);
                }
                links.retain(|(from, _)| led_to.contains(from));
                now.insert(*view, links);
            }
            if now == before {
                return now;
            }
        }
    }

    /// Whether something puts somebody on it, or on one that it is one with now.
    pub fn is_a_list(&self, at: At) -> bool {
        self.recorded().filter(|one| self.puts_on(*one)).any(|one| {
            let lists = self.world.named(one, Role::Set);
            lists.iter().any(|list| self.are_one_now(*list, at))
        })
    }

    /// K69. For each datum, whether one of those that it is one with now is so.
    fn of_any(&self, is_so: impl Fn(At) -> bool) -> Vec<bool> {
        let those: Vec<At> = self.recorded().filter(|one| is_so(*one)).collect();
        let all = 0..self.world.all.len();
        all.map(|at| those.iter().any(|one| self.are_one_now(*one, at)))
            .collect()
    }

    /// K68. What a view has by including this: itself, while it is there, and what it would bring in as an entry. Of a view it is
    /// only that view.
    fn given_by(&self, at: At) -> BTreeSet<At> {
        if self.is_view_now[at] {
            let is_told = self.world.is_thing(at) && (self.is_there[at] || self.moment.for_history);
            return is_told.then_some(at).into_iter().collect();
        }
        let mut given = self.brings_in(at, true);
        if self.is_there[at] && self.world.is_thing(at) {
            given.insert(at);
        }
        given
    }

    /// K67, K68. The links of a view, without those in the views that it includes.
    fn links_of(&self, view: At, all: &[At]) -> BTreeSet<Hangs> {
        let mut links = BTreeSet::new();
        let me = (self.now[view], How::Included);
        for at in all {
            if self.are_one_now(*at, view) {
                links.extend(self.links_to_what_is_on(*at, me, all));
            }
            if self.world.all[*at]
                .view
                .is_some_and(|named| self.are_one_now(named, view))
            {
                let things = self.brings_in(*at, self.moment.for_history);
                links.extend(things.into_iter().map(|thing| (me, (self.one[thing], How::Named))));
            }
            if self.says(view, *at) != Some(Role::Includes) {
                continue;
            }
            let there = (self.now[*at], How::Included);
            links.insert((me, there));
            let given = self.given_by(*at).into_iter();
            links.extend(given.map(|thing| (there, (self.one[thing], How::Named))));
            if !self.is_there[*at] {
                continue;
            }
            // A view has those itself.
            if !self.is_view_now[*at] {
                links.extend(self.links_to_what_is_on(*at, there, all));
            }
        }
        links
    }

    /// K67, K68. From a list to each datum on it, and from that to what it gives.
    fn links_to_what_is_on(&self, list: At, from: (At, How), all: &[At]) -> BTreeSet<Hangs> {
        let mut links = BTreeSet::new();
        for membership in all.iter().filter(|one| self.puts_on(**one)) {
            if !self.world.named(*membership, Role::Set).contains(&list) {
                continue;
            }
            for member in self.world.named(*membership, Role::Member) {
                let on_it = (self.now[member], How::Listed);
                links.insert((from, on_it));
                for same in all.iter().filter(|same| self.are_one_now(**same, member)) {
                    let given = self.given_by(*same).into_iter();
                    links.extend(given.map(|thing| (on_it, (self.one[thing], How::Named))));
                }
            }
        }
        links
    }

    /// Whether the view took it out last.
    pub fn is_out(&self, view: At, at: At) -> bool {
        self.says(view, at) == Some(Role::Excludes)
    }

    /// Whether the view included it last.
    pub fn is_included(&self, view: At, at: At) -> bool {
        self.says(view, at) == Some(Role::Includes)
    }

    /// Whether it is in the view, which neither has an entry about it nor includes it by itself.
    pub fn is_through(&self, view: At, at: At) -> bool {
        let is_about = |entry: At| {
            let named = self.world.all[entry]
                .view
                .is_some_and(|named| self.are_one(named, view));
            named && self.about[entry].iter().any(|one| self.are_one(*one, at))
        };
        self.within[view].contains(&at)
            && !self.world.is_word(at)
            && !self.are_one(view, at)
            && self.says(view, at).is_none()
            && !self.recorded().any(is_about)
    }

    /// K66. The members of a membership that are shown.
    pub fn members_shown(&self, membership: At, seen: &[bool]) -> Vec<At> {
        let members = self.world.named(membership, Role::Member).into_iter();
        members
            .filter(|one| self.is_recorded(membership) && seen[*one])
            .collect()
    }

    /// K66. For each datum, whether it is seen in the view.
    pub fn seen(&self, view: At) -> Vec<bool> {
        self.rest(|thing| self.within[view].contains(&thing))
    }
}
