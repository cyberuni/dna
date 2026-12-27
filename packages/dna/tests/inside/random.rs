//! Random small worlds, in which the functions and the model have to agree on every datum, in every view, at any moment.

use crate::{
    model::{Answers, At, Kind, Moment, Role},
    world::{entry, Entry, To, World},
};
use dna::{
    datum::{vocabulary as v, Id},
    memory::Memory,
    sqlite::Sqlite,
    store::Store,
};
use std::collections::{BTreeMap, BTreeSet};

pub const DAY: i64 = 86_400_000_000;

/// A small generator, so that a failure can be repeated by its seed.
pub struct Dice(pub u64);

impl Dice {
    pub fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % sides
    }

    pub fn one<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.roll(of.len())]
    }

    pub fn chance(&mut self, one_in: usize) -> bool {
        self.roll(one_in) == 0
    }
}

pub struct Maker {
    dice: Dice,
    pub world: World,
    pub views: Vec<At>,
    dates: Vec<At>,
    /// What says of each view that it includes Ada. DNA asks of these today whether a view is removed, so they stay.
    kept: Vec<At>,
    /// A story with a timeline, its chapters, and one that has none.
    pub story: At,
    pub chapters: Vec<At>,
    other: At,
    /// How many captures there were when all of this was there.
    begins: usize,
    pub said: Vec<String>,
}

impl Maker {
    pub fn new(seed: u64, store: Box<dyn Store>) -> Self {
        let mut world = World::new(store);
        let first = world.view(None);
        let dates = [100, 200, 300].map(|day| Entry {
            date: Some(day * DAY),
            links: vec![],
        });
        let dates = world.capture(None, &dates)[..3].to_vec();
        let mut views = vec![first];
        for _ in 0..3 {
            views.push(world.view(Some(first)));
        }
        let mut kept: Vec<At> = views.iter().map(|view| view + 2).collect();
        let (story, chapters, said) = world.story(Some(first), 4);
        kept.extend(said);
        let other = world.thing(Some(first));
        let begins = world.captures;
        Maker {
            dice: Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1),
            world,
            views,
            dates,
            kept,
            story,
            chapters,
            other,
            begins,
            said: vec![],
        }
    }

    fn has(&self, at: At, role: Role) -> Vec<At> {
        let links = self.world.model.all[at].links.iter();
        links.filter(|(one, _)| *one == role).map(|(_, to)| *to).collect()
    }

    /// The entries that can be corrected, removed or included.
    fn entries(&self) -> Vec<At> {
        let is_one = |at: &At| self.world.model.all[*at].kind == Kind::Entry && !self.kept.contains(at);
        (0..self.world.ids.len()).filter(is_one).collect()
    }

    fn things(&self) -> Vec<At> {
        let mut things = self.entries();
        things.retain(|at| self.world.model.is_thing(*at));
        things
    }

    /// Mostly a thing, often a thing that was named lately, and at times anything else, also of the same capture.
    fn anything(&mut self, count: usize) -> To {
        match self.dice.roll(10) {
            0 => To::New(self.dice.roll(count)),
            1 => To::There(self.dice.roll(self.world.ids.len())),
            2 => {
                let entries = self.entries();
                To::There(self.dice.one(&entries))
            }
            _ => self.some_thing(),
        }
    }

    /// Few things, so that much is said of the same ones.
    fn some_thing(&mut self) -> To {
        let things = self.things();
        let near = things.len().min(12);
        To::There(things[things.len() - 1 - self.dice.roll(near)])
    }

    fn entry_to_correct(&mut self) -> To {
        let entries = self.entries();
        let near = entries.len().min(20);
        To::There(entries[entries.len() - 1 - self.dice.roll(near)])
    }

    /// Whether it takes back something that a view rests on, however far.
    fn is_of_a_view(&self, at: At) -> bool {
        let of = [Role::Removes, Role::Withdraws, Role::Replaces];
        self.views.contains(&at)
            || of
                .iter()
                .any(|role| self.has(at, *role).iter().any(|one| self.is_of_a_view(*one)))
    }

    /// On how many ways it replaced something. The model goes each of them, so there are only a few.
    fn ways_back(&self, at: At) -> usize {
        let before = self.has(at, Role::Replaces);
        before.iter().map(|one| self.ways_back(*one)).sum::<usize>().max(1)
    }

    fn are_few(&self, one: At, other: At) -> bool {
        self.ways_back(one) + self.ways_back(other) <= 4
    }

    fn replacement(&mut self, count: usize) -> Vec<(Id, To)> {
        let To::There(old) = self.entry_to_correct() else {
            return vec![];
        };
        let mut links = vec![(v::REPLACES, To::There(old))];
        let again = |maker: &Self, role: Role, id: Id| -> Vec<(Id, To)> {
            let named = maker.has(old, role).into_iter();
            named.map(|to| (id, To::There(to))).collect()
        };
        let is_removal = !self.world.model.removes(old).is_empty();
        if is_removal {
            let To::There(other) = self.entry_to_correct() else {
                return links;
            };
            // Today the views say who may remove them, so these go no such ways.
            let is_free = !self.is_of_a_view(old) && !self.is_of_a_view(other);
            match self.dice.roll(4) {
                0 => {}
                1 => links.extend(again(self, Role::Removes, v::REMOVES)),
                // Something else, also a removal that removes this one, which makes a circle.
                2 if is_free => links.push((v::REMOVES, To::There(other))),
                3 if is_free && self.are_few(old, other) && !self.world.model.removes(other).is_empty() => {
                    links.push((v::REPLACES, To::There(other)));
                }
                _ => {}
            }
            return links;
        }
        let is_fact = !self.has(old, Role::Subject).is_empty() && !self.has(old, Role::Field).is_empty();
        if is_fact {
            // DNA refuses a replacement that is about something else.
            links.extend(again(self, Role::Subject, v::SUBJECT));
            links.extend(again(self, Role::Field, v::FIELD));
            return links;
        }
        let views = self.has(old, Role::View);
        if !views.is_empty() && !self.dice.chance(4) {
            // Mostly it says the same again, of the same things and of a new one, or the other way round.
            links.push((v::VIEW, To::There(views[0])));
            let (included, out) = match self.dice.chance(4) {
                true => (self.world.excludes, v::INCLUDES),
                false => (v::INCLUDES, self.world.excludes),
            };
            links.extend(again(self, Role::Includes, included));
            links.extend(again(self, Role::Excludes, out));
            if self.dice.chance(3) {
                links.push((v::INCLUDES, self.some_thing()));
            }
            return links;
        }
        match self.dice.roll(4) {
            0 => {}
            // Moved to another list.
            1 => links.extend([(v::SET, self.anything(count)), (v::MEMBER, self.anything(count))]),
            2 => links.extend([(v::VIEW, self.some_view()), (v::INCLUDES, self.some_thing())]),
            _ => {
                let other = self.entry_to_correct();
                let To::There(at) = other else { return links };
                let is_other = self.world.model.removes(at).is_empty() && self.has(at, Role::Subject).is_empty();
                if is_other && self.are_few(old, at) {
                    links.push((v::REPLACES, other));
                }
            }
        }
        links
    }

    fn some_view(&mut self) -> To {
        let views = self.views.clone();
        To::There(self.dice.one(&views))
    }

    fn links(&mut self, count: usize) -> Vec<(Id, To)> {
        let words = [v::NAME, v::TEXT].map(|word| To::There(self.world.word(word)));
        let field = if self.dice.chance(3) {
            self.dice.one(&words)
        } else {
            self.some_thing()
        };
        let mut links = match self.dice.roll(19) {
            0 | 1 => vec![],
            2..=4 => vec![
                (v::SUBJECT, self.anything(count)),
                (v::FIELD, field),
                (v::VALUE, self.some_thing()),
            ],
            5..=7 => {
                let members = (0..=self.dice.roll(2)).map(|_| (v::MEMBER, self.anything(count)));
                let members: Vec<_> = members.collect();
                [vec![(v::SET, self.anything(count))], members].concat()
            }
            8 => vec![(v::ALIAS, self.some_thing()), (v::OF, self.anything(count))],
            9 => vec![(v::DUPLICATE, self.some_thing()), (v::OF, field)],
            10 => match self.dice.roll(3) {
                0 => vec![(v::TYPED, self.anything(count)), (v::TYPE, self.some_thing())],
                1 => vec![(v::OF, self.some_thing()), (v::PART, field)],
                _ => vec![(v::ANSWERS, self.anything(count)), (v::BECAUSE, self.anything(count))],
            },
            11..=13 => {
                let what = match self.dice.roll(3) {
                    0 => self.some_view(),
                    _ => self.anything(count),
                };
                let role = if self.dice.chance(3) {
                    self.world.excludes
                } else {
                    v::INCLUDES
                };
                vec![(v::VIEW, self.some_view()), (role, what)]
            }
            14 | 15 => self.replacement(count),
            16 => (0..=self.dice.roll(2))
                .map(|_| (v::WITHDRAWS, self.entry_to_correct()))
                .collect(),
            17 => (0..=self.dice.roll(3))
                .map(|_| (v::REMOVES, self.entry_to_correct()))
                .collect(),
            _ => (0..=self.dice.roll(2))
                .map(|_| (v::CONFIRMS, self.anything(count)))
                .collect(),
        };
        // Any entry can withdraw something as well.
        if self.dice.chance(20) && links.iter().all(|(role, _)| *role != v::REMOVES) {
            links.push((v::WITHDRAWS, self.entry_to_correct()));
        }
        let is_scoped = |(role, _): &(Id, To)| [v::SET, v::VIEW].contains(role);
        if links.iter().any(is_scoped) && self.dice.chance(4) {
            let scope = match self.dice.roll(5) {
                0..=2 => To::There(self.story),
                3 => To::There(self.other),
                _ => self.some_thing(),
            };
            links.push((v::CLAIMED_IN, scope));
        }
        if links.iter().any(is_scoped) && self.dice.chance(4) {
            let mut before = self.entries();
            before.retain(|at| !self.has(*at, Role::Set).is_empty() || !self.has(*at, Role::View).is_empty());
            if !before.is_empty() {
                links.push((v::FOLLOWS, To::There(self.dice.one(&before))));
            }
        }
        let is_dated = |(role, _): &(Id, To)| [v::SET, v::VIEW, v::REMOVES].contains(role);
        if links.iter().any(is_dated) && self.dice.chance(2) {
            let is_told = links.contains(&(v::CLAIMED_IN, To::There(self.story))) && !self.dice.chance(6);
            let points = if is_told { &self.chapters } else { &self.dates };
            let from = self.dice.roll(2);
            links.push((v::STARTS_AT, To::There(points[from])));
            if self.dice.chance(2) {
                links.push((v::ENDS_AT, To::There(points[from + 1])));
            }
        }
        links
    }

    /// Something is removed and brought back, and the one that brings it back is removed by a correction of the first removal.
    fn circle(&mut self) {
        let To::There(gone) = self.entry_to_correct() else {
            return;
        };
        if self.is_of_a_view(gone) {
            return;
        }
        let views = self.views.clone();
        let say = |maker: &mut Self, links: &[(Id, At)]| {
            let view = maker.dice.one(&views);
            let made = maker.world.try_capture(Some(view), maker.world.ada, &[entry(links)]);
            maker.said.push(format!("{view} {made:?} {links:?}"));
            made.map(|made| made[0])
        };
        let Some(first) = say(self, &[(v::REMOVES, gone)]) else {
            return;
        };
        let Some(back) = say(self, &[(v::REMOVES, first)]) else {
            return;
        };
        let again = [(v::REPLACES, first), (v::REMOVES, back), (v::REMOVES, gone)];
        let is_same = self.dice.chance(2);
        say(self, &again[..if is_same { 3 } else { 2 }]);
    }

    /// Somebody joins a list in the story, and a view includes the list.
    fn joins_in_the_story(&mut self) {
        let (view, list, who) = (self.some_view(), self.some_thing(), self.some_thing());
        let from = self.dice.roll(3);
        let from = To::There(self.chapters[from]);
        let joins = vec![
            (v::SET, list),
            (v::MEMBER, who),
            (v::CLAIMED_IN, To::There(self.story)),
            (v::STARTS_AT, from),
        ];
        let entries = [vec![(v::VIEW, view), (v::INCLUDES, list)], joins].map(|links| Entry { date: None, links });
        let made = self.world.try_capture(None, self.world.ada, &entries);
        self.said.push(format!("None {made:?} {entries:?}"));
    }

    /// Something is rewritten again and again, and something else is withdrawn, confirmed or removed along with it.
    fn rewritten_with_another(&mut self) {
        let mut old = self.some_thing();
        if self.dice.chance(3) {
            old = self.entry_to_correct();
        }
        for _ in 0..2 + self.dice.roll(2) {
            let To::There(at) = old else { return };
            // A fact is only replaced by one about the same, and today the views say who may take back what is theirs.
            if !self.has(at, Role::Subject).is_empty() || self.is_of_a_view(at) {
                return;
            }
            let mut links = vec![(v::REPLACES, old)];
            if !self.dice.chance(4) {
                let role = self.dice.one(&[v::WITHDRAWS, v::CONFIRMS, v::CONFIRMS, v::REMOVES]);
                let other = self.some_thing();
                let To::There(one) = other else { return };
                if !self.is_of_a_view(one) {
                    links.push((role, other));
                }
            }
            let view = self.views[self.dice.roll(self.views.len())];
            let entries = [Entry { date: None, links }];
            let made = self.world.try_capture(Some(view), self.world.ada, &entries);
            self.said.push(format!("{view} {made:?} {entries:?}"));
            let Some(made) = made else { return };
            old = To::There(made[0]);
            if self.dice.chance(4) {
                let links = vec![(v::VIEW, self.some_view()), (v::INCLUDES, old)];
                let entries = [Entry { date: None, links }];
                let made = self.world.try_capture(None, self.world.ada, &entries);
                self.said.push(format!("None {made:?} {entries:?}"));
            }
        }
    }

    /// A list with somebody on it, or a view, is included or taken out, and is then corrected, removed or withdrawn.
    fn changed_after_it_was_spoken_of(&mut self) {
        let say = |maker: &mut Self, view: Option<At>, links: &[(Id, At)]| {
            let made = maker.world.try_capture(view, maker.world.ada, &[entry(links)]);
            maker.said.push(format!("{view:?} {made:?} {links:?}"));
            made.map(|made| made[0])
        };
        let is_view = self.dice.chance(2);
        let (To::There(view), To::There(who)) = (self.some_view(), self.some_thing()) else {
            return;
        };
        let picked = if is_view { self.some_view() } else { self.some_thing() };
        let To::There(what) = picked else { return };
        let role = if self.dice.chance(4) {
            self.world.excludes
        } else {
            v::INCLUDES
        };
        say(self, None, &[(v::VIEW, view), (role, what)]);
        let joins = |to: At| match is_view {
            true => [(v::VIEW, to), (v::INCLUDES, who)],
            false => [(v::SET, to), (v::MEMBER, who)],
        };
        say(self, None, &joins(what));
        if self.dice.chance(3) {
            say(self, None, &[(v::VIEW, what), (v::INCLUDES, view)]);
        }
        let change = self.dice.one(&[v::REPLACES, v::REPLACES, v::REMOVES, v::WITHDRAWS]);
        let mut links = vec![(change, what)];
        if change == v::REPLACES && self.dice.chance(4) {
            // Two are put together.
            let other = if is_view { self.some_view() } else { self.some_thing() };
            if let To::There(other) = other {
                if other != what && self.are_few(what, other) {
                    links.push((v::REPLACES, other));
                }
            }
        }
        let Some(changed) = say(self, None, &links) else { return };
        if change == v::REPLACES {
            if is_view && self.views.len() < 7 {
                self.views.push(changed);
            }
            match self.dice.roll(4) {
                0 => drop(say(self, None, &joins(changed))),
                1 => drop(say(self, None, &[(v::VIEW, view), (role, changed)])),
                _ => {}
            }
        }
        if self.dice.chance(3) {
            let again = self.dice.one(&[v::REPLACES, v::REMOVES, v::WITHDRAWS]);
            say(self, None, &[(again, changed)]);
        }
    }

    /// What a view said is corrected by one that says only a part of it anew: the start, the view, or whom it is about.
    fn corrected_in_part(&mut self) {
        let mut said = self.entries();
        said.retain(|at| !self.world.model.says_of_views(*at).is_empty());
        for _ in 0..1 + self.dice.roll(3) {
            let near = said.len().min(8);
            if near == 0 {
                return;
            }
            let old = said[said.len() - 1 - self.dice.roll(near)];
            let mut links = vec![(v::REPLACES, To::There(old))];
            match self.dice.roll(8) {
                0 | 1 => links.push((v::STARTS_AT, To::There(self.dates[self.dice.roll(3)]))),
                2 => links.push((v::VIEW, self.some_view())),
                3 => links.push((v::INCLUDES, self.some_thing())),
                4 => links.push((self.world.excludes, self.some_thing())),
                _ => {
                    // One that the same view said, or another one.
                    let is_same = self.dice.chance(2);
                    let model = &self.world.model;
                    let views = model.views_said(old);
                    let fits = |at: &At| *at != old && model.views_said(*at).is_disjoint(&views) != is_same;
                    let mut others: Vec<At> = said.iter().copied().filter(fits).collect();
                    others.push(old);
                    let other = self.dice.one(&others);
                    let third = self.dice.one(&said);
                    if other != old && self.are_few(old, other) {
                        links.push((v::REPLACES, To::There(other)));
                        let ways: usize = [old, other, third].iter().map(|one| self.ways_back(*one)).sum();
                        if ![old, other].contains(&third) && ways <= 4 && self.dice.chance(3) {
                            links.push((v::REPLACES, To::There(third)));
                        }
                        // All of it is put into the view of one of them, or into another one.
                        if !self.dice.chance(3) {
                            let views = self.world.model.views_said(old).into_iter().next().map(To::There);
                            let view = if self.dice.chance(4) { None } else { views };
                            links.push((v::VIEW, view.unwrap_or_else(|| self.some_view())));
                        }
                    }
                }
            }
            let entries = [Entry { date: None, links }];
            let made = self.world.try_capture(None, self.world.ada, &entries);
            self.said.push(format!("None {made:?} {entries:?}"));
            said.extend(made.map(|made| made[0]));
        }
    }

    /// Three views include each other in a circle. One of them was often replaced by a datum that also withdraws, confirms or
    /// removes something, and one often takes out another.
    fn three_in_a_circle(&mut self) {
        let say = |maker: &mut Self, links: &[(Id, At)]| {
            let made = maker.world.try_capture(None, maker.world.ada, &[entry(links)]);
            maker.said.push(format!("None {made:?} {links:?}"));
            made.map(|made| made[0])
        };
        let first = self.dice.roll(self.views.len());
        let three = [0, 1, 2].map(|nth| self.views[(first + nth) % self.views.len()]);
        let giver = self.dice.roll(3);
        if !self.dice.chance(4) {
            let role = self.dice.one(&[v::WITHDRAWS, v::CONFIRMS, v::REMOVES]);
            // Often one that nothing else brings in.
            let new = if self.dice.chance(3) { None } else { say(self, &[]) };
            let To::There(other) = new.map_or_else(|| self.some_thing(), To::There) else {
                return;
            };
            let old = three[giver];
            // Today the views say who may take back what is theirs.
            if !self.is_of_a_view(other) && self.ways_back(old) <= 2 {
                let made = say(self, &[(v::REPLACES, old), (role, other)]);
                if self.views.len() < 7 {
                    self.views.extend(made);
                }
            }
        }
        for nth in 0..3 {
            say(self, &[(v::VIEW, three[nth]), (v::INCLUDES, three[(nth + 1) % 3])]);
        }
        if !self.dice.chance(4) {
            // Mostly the one that it includes takes it out, because to take out what it includes itself ends the circle.
            let by = if self.dice.chance(4) {
                self.dice.roll(3)
            } else {
                giver + 1
            };
            let out = if self.dice.chance(4) { by + 2 } else { giver };
            say(self, &[(v::VIEW, three[by % 3]), (self.world.excludes, three[out % 3])]);
        }
    }

    pub fn step(&mut self) {
        match self.dice.roll(26) {
            24 | 25 => return self.three_in_a_circle(),
            7 | 8 => return self.corrected_in_part(),
            4..=6 => return self.changed_after_it_was_spoken_of(),
            2 | 3 => return self.rewritten_with_another(),
            0 => return self.circle(),
            1 => return self.joins_in_the_story(),
            _ => {}
        }
        let count = 1 + self.dice.roll(3);
        let entries: Vec<Entry> = (0..count)
            .map(|_| Entry {
                date: None,
                links: self.links(count),
            })
            .collect();
        let takes_back = [v::REMOVES, v::WITHDRAWS, v::REPLACES];
        let mut touched = entries.iter().flat_map(|entry| &entry.links);
        let is_of_a_view = touched
            .any(|(role, to)| takes_back.contains(role) && matches!(to, To::There(at) if self.is_of_a_view(*at)));
        // DNA still lets only those remove a view whom it includes, and that is Ada.
        let things = self.things();
        let by = match is_of_a_view {
            true => self.world.ada,
            false => self.dice.one(&things),
        };
        let views = self.views.clone();
        let view = (!self.dice.chance(12)).then(|| self.dice.one(&views));
        let made = self.world.try_capture(view, by, &entries);
        self.said.push(format!("{view:?} {made:?} {entries:?}"));
    }
}

/// Asks of the views that each corrected datum said, and of those that its correction says.
type Fits<'f> = dyn Fn(&[BTreeSet<At>], &BTreeSet<At>) -> bool + 'f;

/// What the worlds had in them, so that a test that agrees about nothing is noticed.
#[derive(Default, Debug)]
struct Met {
    seen: usize,
    hidden: usize,
    /// Things that a view has only because it includes another.
    through: usize,
    out: usize,
    circles: usize,
    only_in_history: usize,
    /// Things that a view has only for a question about the story.
    only_in_story: usize,
    ended_by_followers: usize,
    removals_in_circles: usize,
    /// Worlds in which a view includes or takes out a list or a view that was corrected, removed or withdrawn.
    worlds: usize,
    /// Worlds in which something that holds names no view, or nothing that it includes or takes out, and still says so.
    in_part: usize,
    /// Worlds in which a correction that holds replaced several things that one view said, or that two did, three or more
    /// things, or moved one to another view, or put together what this view and another one said.
    of_one_view: usize,
    of_two_views: usize,
    of_three: usize,
    moved: usize,
    put_together: usize,
    /// Worlds with three views that include each other in a circle, of which one takes out another, those with a view that was
    /// replaced by a datum that also withdraws, confirms or removes something, and those where such a view is in such a circle.
    of_circles_cut: usize,
    of_views_that_give: usize,
    of_both: usize,
    /// Worlds in which a date decides about something in a question about a chapter: a part of a view, a removal, and a
    /// membership of no scope that holds at the present and not after every date, or the other way round. And those in which
    /// that changes what a view has.
    dated_words: usize,
    dated_removals: usize,
    dated_members: usize,
    dated_things: usize,
    changed: BTreeMap<&'static str, BTreeMap<&'static str, usize>>,
}

impl Met {
    /// Which of these happened to a list or a view that the views speak of.
    fn note_changes(&mut self, maker: &Maker, answers: &Answers) {
        let mut met = BTreeSet::new();
        for (view, at) in maker
            .views
            .iter()
            .flat_map(|view| (0..maker.world.ids.len()).map(|at| (*view, at)))
        {
            let what = match (answers.is_view_now[at], answers.is_a_list(at)) {
                (true, _) => 0,
                (_, true) => 1,
                _ => continue,
            };
            // Whoever says so of the whole says so of each part. The thing that was changed is told once.
            if !maker.world.model.is_thing(at) || answers.stands(at) {
                continue;
            }
            let names = match answers.is_there[at] {
                true => ["view corrected", "list corrected"],
                false => ["view gone", "list gone"],
            };
            let is_included = answers.is_included(view, at);
            if is_included {
                met.insert((names[what], "included"));
                if what == 0 && answers.is_included(at, view) {
                    met.insert((names[what], "in a circle"));
                }
            }
            if answers.is_out(view, at) {
                met.insert((names[what], "taken out"));
            }
        }
        self.in_part += usize::from((0..maker.world.ids.len()).any(|at| {
            let answers_itself = maker.has(at, Role::Includes).len() + maker.has(at, Role::Excludes).len() > 0;
            let is_whole = !maker.has(at, Role::View).is_empty() && answers_itself;
            !is_whole && answers.holds(at) && !maker.world.model.says_of_views(at).is_empty()
        }));
        let model = &maker.world.model;
        let corrects_words = |at: &usize| answers.holds(*at) && !model.says_of_views(*at).is_empty();
        let before = |at: usize| -> Vec<BTreeSet<At>> {
            let views = maker
                .has(at, Role::Replaces)
                .into_iter()
                .map(|one| model.views_said(one));
            views.filter(|views| !views.is_empty()).collect()
        };
        let holding: Vec<At> = (0..maker.world.ids.len()).filter(corrects_words).collect();
        let some = |fits: &Fits| {
            let is_so = |at: &At| fits(&before(*at), &model.views_said(*at));
            usize::from(holding.iter().any(is_so))
        };
        self.of_one_view += some(&|before, _| before.len() > 1 && before.iter().all(|one| *one == before[0]));
        self.of_two_views += some(&|before, _| before.iter().any(|one| one.is_disjoint(&before[0])));
        self.of_three += some(&|before, _| before.len() > 2);
        self.moved += some(&|before, now| !before.is_empty() && before.iter().all(|one| one.is_disjoint(now)));
        self.put_together += some(&|before, now| {
            let moved = before.iter().filter(|one| one.is_disjoint(now)).count();
            now.len() == 1 && moved > 0 && moved < before.len()
        });
        let views: Vec<At> = maker.views.iter().copied().filter(|at| answers.is_there[*at]).collect();
        let takes_back = [Role::Withdraws, Role::Confirms, Role::Removes];
        let giving = |at: &At| {
            answers.stands(*at)
                && maker
                    .has(*at, Role::Replaces)
                    .iter()
                    .any(|old| answers.is_view_now[*old])
                && takes_back.iter().any(|role| !maker.has(*at, *role).is_empty())
        };
        let giving: Vec<At> = (0..maker.world.ids.len()).filter(giving).collect();
        let gives = |view: At| giving.iter().any(|at| answers.are_one_now(*at, view));
        let includes = |one: At, other: At| !answers.are_one_now(one, other) && answers.is_included(one, other);
        let (mut is_cut, mut is_both) = (false, false);
        for one in &views {
            for other in views.iter().filter(|other| includes(*one, **other)) {
                let last = |last: &&At| includes(*other, **last) && includes(**last, *one);
                for last in views.iter().filter(last) {
                    let three = [*one, *other, *last];
                    let is_out = three.iter().any(|by| three.iter().any(|out| answers.is_out(*by, *out)));
                    is_cut |= is_out;
                    is_both |= is_out && three.iter().any(|view| gives(*view));
                }
            }
        }
        self.of_circles_cut += usize::from(is_cut);
        self.of_views_that_give += usize::from(!giving.is_empty());
        self.of_both += usize::from(is_both);
        self.worlds += usize::from(!met.is_empty());
        for (name, how) in met {
            *self.changed.entry(name).or_default().entry(how).or_default() += 1;
        }
    }
}

impl Met {
    fn note_dates(&mut self, maker: &Maker, in_chapter: Moment) {
        let model = &maker.world.model;
        let now = model.at(in_chapter);
        let end = model.at(Moment {
            date: i64::MAX,
            ..in_chapter
        });
        let differs = |fits: &dyn Fn(At) -> bool| {
            let all = 0..maker.world.ids.len();
            usize::from(all.into_iter().any(|at| fits(at) && now.holds(at) != end.holds(at)))
        };
        self.dated_words += differs(&|at| !model.says_of_views(at).is_empty());
        self.dated_removals += differs(&|at| !model.removes(at).is_empty());
        let is_member = |at: At| !maker.has(at, Role::Set).is_empty() && maker.has(at, Role::ClaimedIn).is_empty();
        self.dated_members += differs(&is_member);
        self.dated_things += usize::from(maker.views.iter().any(|view| now.within[*view] != end.within[*view]));
    }
}

fn check_world(seed: u64, store: Box<dyn Store>, met: &mut Met) {
    let mut maker = Maker::new(seed, store);
    for _ in 0..22 {
        maker.step();
    }
    let context = format!("seed {seed}\n{}", maker.said.join("\n"));
    let last = maker.world.captures - 1;
    let early = maker.begins + maker.dice.roll(last - maker.begins);
    let (story, other) = (Some(maker.story), Some(maker.other));
    let chapter = maker.dice.one(&maker.chapters);
    let mut moment = |capture: usize, scopes: [Option<At>; 2]| Moment {
        capture,
        date: maker.dice.one(&[50, 150, 250, 40_000]) * DAY,
        for_history: false,
        scopes,
        chapter: None,
    };
    let asked = [
        moment(early, [None; 2]),
        moment(early, [story, other]),
        moment(last, [None, other]),
        Moment {
            for_history: true,
            ..moment(last, [None; 2])
        },
        Moment {
            chapter: Some(chapter),
            for_history: seed.is_multiple_of(4),
            ..moment(last, [story, None])
        },
    ];
    for moment in asked {
        maker.world.check(moment, &maker.views, &context);
    }
    let moment = maker.world.now();
    let answers = maker.world.model.at(moment);
    let past = maker.world.model.at(Moment {
        for_history: true,
        ..moment
    });
    let told = maker.world.model.at(Moment {
        scopes: [story, None],
        ..moment
    });
    met.note_changes(&maker, &answers);
    met.note_dates(&maker, asked[4]);
    met.ended_by_followers += answers.ended_by_followers();
    met.removals_in_circles += answers.removals_in_circles();
    for view in &maker.views {
        let in_story = told.seen(*view);
        let (seen, before) = (answers.seen(*view), past.seen(*view));
        for at in 0..seen.len() {
            let is_saying = !maker.world.model.is_thing(at);
            met.seen += usize::from(is_saying && seen[at]);
            met.hidden += usize::from(is_saying && !seen[at]);
            met.only_in_history += usize::from(!seen[at] && before[at]);
            met.only_in_story += usize::from(!seen[at] && in_story[at]);
            met.circles += usize::from(answers.about[at].is_empty());
            met.out += usize::from(answers.is_out(*view, at));
            met.through += usize::from(answers.is_through(*view, at));
        }
    }
}

#[test]
fn the_functions_and_the_model_agree_on_random_worlds() {
    let asked = |name: &str| std::env::var(name).ok().and_then(|number| number.parse::<u64>().ok());
    let (first, most) = (asked("VIEW_FIRST").unwrap_or(1), asked("VIEW_WORLDS").unwrap_or(60));
    let mut met = Met::default();
    for seed in first..first + most {
        check_world(seed, Box::new(Memory::default()), &mut met);
    }
    println!("{most} worlds: {met:?}");
    let each = [
        met.seen,
        met.hidden,
        met.through,
        met.out,
        met.circles,
        met.only_in_history,
        met.only_in_story,
        met.ended_by_followers,
        met.removals_in_circles,
        met.worlds,
        met.in_part,
    ];
    assert!(each.iter().all(|count| *count as u64 > most / 4), "{met:?}");
    let rare = [
        met.of_one_view,
        met.of_two_views,
        met.of_three,
        met.moved,
        met.put_together,
        met.of_circles_cut,
        met.of_views_that_give,
        met.of_both,
        met.dated_words,
        met.dated_removals,
        met.dated_members,
        met.dated_things,
    ];
    assert!(rare.iter().all(|count| *count as u64 > most / 20), "{met:?}");
    let ways: usize = met.changed.values().map(|how| how.len()).sum();
    assert_eq!(
        ways, 10,
        "a view in three ways and a list in two, corrected and gone: {met:?}"
    );
}

#[test]
fn they_agree_on_a_store_in_a_file_too() {
    for seed in 1..=5 {
        let folder = tempfile::tempdir().unwrap();
        let store = Sqlite::open(&folder.path().join("a.dna")).unwrap();
        check_world(seed, Box::new(store), &mut Met::default());
    }
}
