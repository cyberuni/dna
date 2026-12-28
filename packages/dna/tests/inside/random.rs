//! Random small worlds, in which the functions and the model have to agree on every datum, in every view, at any moment.

use crate::{
    kinds::{kinds, Met},
    model::{At, Kind, Moment, Role},
    world::{entry, Entry, To, World},
};
use dna::{
    datum::{vocabulary as v, Id},
    memory::Memory,
    sqlite::Sqlite,
    store::Store,
};
use std::{
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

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

    /// Whether this is what made something a view at first.
    pub fn is_made_as_view(&self, at: At) -> bool {
        self.has(at, Role::Type)
            .iter()
            .any(|to| self.world.model.all[*to].kind == Kind::WordView)
    }

    pub fn has(&self, at: At, role: Role) -> Vec<At> {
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
        if !self.has(old, Role::Set).is_empty() && self.dice.chance(2) {
            // A correction of a membership that names no list, or nobody.
            links.push(match self.dice.roll(3) {
                0 => (v::SET, self.anything(count)),
                1 => (v::MEMBER, self.anything(count)),
                _ => (v::STARTS_AT, To::There(self.dates[self.dice.roll(3)])),
            });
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
                // A view can be a list too.
                let list = if self.dice.chance(4) {
                    self.some_view()
                } else {
                    self.anything(count)
                };
                [vec![(v::SET, list)], members].concat()
            }
            8 => vec![(v::ALIAS, self.some_thing()), (v::OF, self.anything(count))],
            9 => {
                let (one, other) = (self.some_view(), self.some_view());
                match one != other && self.dice.chance(3) {
                    true => vec![(v::DUPLICATE, one), (v::OF, other)],
                    false => vec![(v::DUPLICATE, self.some_thing()), (v::OF, field)],
                }
            }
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
                let mut said = vec![(v::VIEW, self.some_view()), (role, what)];
                if self.dice.chance(5) {
                    said.push((v::VIEW, self.some_view()));
                }
                said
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
        match self.dice.roll(27) {
            26 => return self.joins_in_the_story(),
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
    met.compared += maker.world.compared.get();
    met.note(&kinds(&maker, asked[4]));
}

/// Checks so many worlds, some at once. The environment can ask for others.
fn check_worlds(most: u64, store: impl Fn(&Path) -> Box<dyn Store> + Sync) -> Met {
    let asked = |name: &str| std::env::var(name).ok().and_then(|number| number.parse::<u64>().ok());
    let (first, most) = (asked("VIEW_FIRST").unwrap_or(1), asked("VIEW_WORLDS").unwrap_or(most));
    let next = AtomicU64::new(first);
    let mut met = Met::default();
    std::thread::scope(|scope| {
        let one = || {
            let mut met = Met::default();
            loop {
                let seed = next.fetch_add(1, Ordering::Relaxed);
                if seed >= first + most {
                    return met;
                }
                let folder = tempfile::tempdir().unwrap();
                check_world(seed, store(folder.path()), &mut met);
            }
        };
        let threads: Vec<_> = (0..asked("VIEW_THREADS").unwrap_or(4))
            .map(|_| scope.spawn(one))
            .collect();
        for thread in threads {
            met.add(thread.join().expect("the functions and the model agree"));
        }
    });
    met
}

/// `VIEW_WORLDS=3000` tries as many as a change of the definition needs. Two kinds that never met in so many fail too.
#[test]
fn the_functions_and_the_model_agree_on_random_worlds() {
    check_worlds(60, |_| Box::new(Memory::default())).check();
}

#[test]
fn they_agree_on_a_store_in_a_file_too() {
    let met = check_worlds(60, |folder| Box::new(Sqlite::open(&folder.join("a.dna")).unwrap()));
    println!("{} worlds in files, {} answers", met.worlds, met.compared);
}
