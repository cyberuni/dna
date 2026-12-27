//! A small and slow version of the new views, written from the words of the spec (store#K61 to K66), and from nothing else.
//! Later steps are compared with it. So it uses nothing of DNA, not even its words, and it decides by itself what holds.
//!
//! It keeps every datum in one list and goes round until nothing changes any more. A world of some fifty entries is enough.

use std::collections::BTreeSet;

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
    /// Any role that the definition does not speak of.
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A word of DNA. It was there before everything.
    Word,
    /// The word that is the type of each view.
    WordView,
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

/// The moment that is asked about, and whether the question asks for history.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// The last capture that is part of it.
    pub capture: usize,
    pub date: i64,
    pub for_history: bool,
}

#[derive(Default)]
pub struct World {
    pub all: Vec<Datum>,
}

/// What is in each view and what is seen in it, at one moment.
pub struct Answers<'w> {
    world: &'w World,
    moment: Moment,
    corrected: Vec<bool>,
    removed: Vec<bool>,
    /// What each view said last of each datum.
    changes: Vec<Vec<Option<Role>>>,
    /// Those that are one, as the first of them.
    one: Vec<At>,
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
        matches!(self.all[at].kind, Kind::Word | Kind::WordView)
    }

    /// K62. The keys, and whether each of them is needed.
    fn keys(&self, at: At) -> (Vec<At>, bool) {
        let mut keys = vec![];
        for (role, to) in &self.all[at].links {
            let is_key = match role {
                Role::Subject | Role::Field | Role::Set | Role::Member | Role::Typed | Role::View => true,
                Role::Of => self.has(at, Role::Alias) || self.has(at, Role::Duplicate),
                _ => false,
            };
            if is_key {
                keys.push(*to);
            }
        }
        if !keys.is_empty() {
            return (keys, true);
        }
        for role in [
            Role::Replaces,
            Role::Withdraws,
            Role::Confirms,
            Role::Removes,
            Role::Recorded,
        ] {
            keys.extend(self.named(at, role));
        }
        (keys, false)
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

    /// What it removes. A replacement that names nothing to remove has it from the last recorded of all that it replaced,
    /// directly or through others, that does.
    pub fn removes(&self, at: At) -> Vec<At> {
        let mut all = self.replaced(at);
        all.insert(at);
        let own = self.named(at, Role::Removes);
        match all.into_iter().rfind(|one| self.has(*one, Role::Removes)) {
            Some(last) if own.is_empty() => self.named(last, Role::Removes),
            _ => own,
        }
    }

    fn date(&self, at: At, role: Role) -> Option<i64> {
        self.taken(at, role).first().map(|date| match self.all[*date].kind {
            Kind::Date(date) => date,
            _ => panic!("{date} is no date"),
        })
    }

    pub fn at(&self, moment: Moment) -> Answers<'_> {
        let count = self.all.len();
        let mut answers = Answers {
            world: self,
            moment,
            corrected: vec![false; count],
            removed: vec![false; count],
            changes: vec![],
            one: (0..count).collect(),
            about: vec![BTreeSet::new(); count],
            upheld: vec![BTreeSet::new(); count],
            within: vec![BTreeSet::new(); count],
        };
        answers.decide_what_holds();
        answers.about = answers.what_each_leads_to(|_, _| true);
        answers.upheld = answers.what_each_leads_to(|at, key| {
            // A role of the first kind makes the others no keys.
            let (_, needs_each) = answers.world.keys(at);
            let upholds = [Role::Replaces, Role::Confirms, Role::Recorded];
            needs_each || upholds.iter().any(|role| answers.world.named(at, *role).contains(&key))
        });
        answers.changes = answers.all_changes();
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

    /// It started, and is not at its own end.
    fn is_on(&self, at: At) -> bool {
        let date = self.moment.date;
        self.world.date(at, Role::StartsAt).is_none_or(|starts| starts <= date)
            && self.world.date(at, Role::EndsAt).is_none_or(|ends| date < ends)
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
        // K60. A removal can be removed too. A replacement of one removes at the place of the first, so go round.
        loop {
            let mut removed = vec![false; world.all.len()];
            for by in self.recorded().filter(|by| !self.corrected[*by] && self.is_on(*by)) {
                let removes = world.removes(by);
                if !removes.is_empty() && !self.removed[by] {
                    for one in self.recorded() {
                        let replaced = world.replaced(one);
                        removed[one] |= removes.iter().any(|gone| *gone == one || replaced.contains(gone));
                    }
                }
            }
            if removed == self.removed {
                break;
            }
            self.removed = removed;
        }
        // Merged datums are one, whoever says so.
        for _ in 0..world.all.len() {
            for merge in self.recorded().filter(|one| !self.corrected[*one]).collect::<Vec<_>>() {
                for duplicate in world.named(merge, Role::Duplicate) {
                    for of in world.named(merge, Role::Of) {
                        let (one, other) = (self.one[duplicate], self.one[of]);
                        for first in &mut self.one {
                            if *first == one.max(other) {
                                *first = one.min(other);
                            }
                        }
                    }
                }
            }
        }
    }

    /// It is recorded, and neither corrected nor removed.
    fn stands(&self, at: At) -> bool {
        self.is_recorded(at) && !self.corrected[at] && !self.removed[at]
    }

    fn holds(&self, at: At) -> bool {
        self.stands(at) && self.is_on(at)
    }

    fn are_one(&self, one: At, other: At) -> bool {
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
                let (keys, needs_each) = self.world.keys(at);
                rests[at] = match (keys.is_empty(), needs_each) {
                    (true, _) => fits(at),
                    (_, true) => keys.iter().all(|key| rests[*key]),
                    (_, false) => keys.iter().any(|key| rests[*key]),
                };
            }
            if rests == before {
                return rests;
            }
        }
    }

    /// K64. Something while it stands, or something that took its place does.
    fn brings_in(&self, entry: At) -> BTreeSet<At> {
        let took_place = |by: At| self.world.replaced(by).contains(&entry) && self.stands(by);
        if self.moment.for_history {
            self.about[entry].clone()
        } else if self.stands(entry) || self.recorded().any(took_place) {
            self.upheld[entry].clone()
        } else {
            BTreeSet::new()
        }
    }

    /// For each view, what it said last of each datum: that it includes it, or that it takes it out.
    fn all_changes(&self) -> Vec<Vec<Option<Role>>> {
        let count = self.world.all.len();
        let mut last = vec![vec![None; count]; count];
        for entry in self.recorded().filter(|entry| self.holds(*entry)) {
            for role in [Role::Includes, Role::Excludes] {
                for named in self.world.named(entry, Role::View) {
                    for what in self.world.named(entry, role) {
                        for view in (0..count).filter(|one| self.are_one(*one, named)) {
                            for of in (0..count).filter(|one| self.are_one(*one, what)) {
                                last[view][of] = Some(role);
                            }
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

    fn is_view(&self, at: At) -> bool {
        self.recorded().filter(|entry| self.holds(*entry)).any(|entry| {
            let types = self.world.named(entry, Role::Type);
            self.world.named(entry, Role::Typed).contains(&at)
                && types.iter().any(|to| self.world.all[*to].kind == Kind::WordView)
        })
    }

    /// K65. All views at once, because they can include each other.
    fn fill_the_views(&mut self) {
        let world = self.world;
        let all: Vec<At> = self.recorded().collect();
        loop {
            let before = self.within.clone();
            for view in &all {
                let mut more = BTreeSet::new();
                for entry in &all {
                    let datum = &world.all[*entry];
                    let is_here = datum.view.is_some_and(|named| self.are_one(named, *view));
                    if is_here && datum.kind != Kind::Recording {
                        more.extend(self.brings_in(*entry));
                    }
                    if self.says(*view, *entry) != Some(Role::Includes) {
                        continue;
                    }
                    more.extend(&self.about[*entry]);
                    if !all.iter().any(|one| self.are_one(*one, *entry) && self.stands(*one)) {
                        continue;
                    }
                    for membership in all.iter().filter(|one| self.holds(**one)) {
                        if world.named(*membership, Role::Set).contains(entry) {
                            for member in world.named(*membership, Role::Member) {
                                more.extend(&self.about[member]);
                            }
                        }
                    }
                    if self.is_view(*entry) {
                        more.extend(&before[*entry]);
                    }
                }
                more.retain(|one| self.says(*view, *one) != Some(Role::Excludes));
                more.extend(all.iter().filter(|one| world.is_word(**one)));
                let is_one = |at: &At| more.iter().any(|one| self.are_one(*one, *at));
                more = all
                    .iter()
                    .copied()
                    .filter(|at| world.is_thing(*at) && is_one(at))
                    .collect();
                self.within[*view].extend(more);
            }
            if self.within == before {
                return;
            }
        }
    }

    /// Whether the view took it out last.
    pub fn is_out(&self, view: At, at: At) -> bool {
        self.says(view, at) == Some(Role::Excludes)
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
            && self.says(view, at).is_none()
            && !self.recorded().any(is_about)
    }

    /// K66. For each datum, whether it is seen in the view.
    pub fn seen(&self, view: At) -> Vec<bool> {
        self.rest(|thing| self.within[view].contains(&thing))
    }
}
