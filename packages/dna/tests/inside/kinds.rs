//! The kinds of things that K61 to K73 speak of, and which of them a random world holds. The functions and the model can only
//! agree on what the worlds have, so a kind that is never there, or two that never meet, have to be noticed.

use crate::{
    model::{At, Kind, Moment, Role},
    random::Maker,
};
use std::collections::{BTreeMap, BTreeSet};

/// How many worlds hold each kind, and how many hold two together.
#[derive(Default, Debug)]
pub struct Met {
    pub worlds: usize,
    /// Answers of the fast functions that were compared.
    pub compared: usize,
    kinds: BTreeMap<&'static str, usize>,
    pairs: BTreeMap<(&'static str, &'static str), usize>,
}

impl Met {
    pub fn note(&mut self, kinds: &[(&'static str, bool)]) {
        self.worlds += 1;
        for (nth, (kind, is_met)) in kinds.iter().enumerate() {
            *self.kinds.entry(kind).or_default() += usize::from(*is_met);
            for (other, too) in &kinds[..nth] {
                *self.pairs.entry((other, kind)).or_default() += usize::from(*is_met && *too);
            }
        }
    }

    pub fn add(&mut self, more: Met) {
        self.worlds += more.worlds;
        self.compared += more.compared;
        more.kinds
            .into_iter()
            .for_each(|(kind, count)| *self.kinds.entry(kind).or_default() += count);
        more.pairs
            .into_iter()
            .for_each(|(pair, count)| *self.pairs.entry(pair).or_default() += count);
    }

    /// Fails when a kind is in fewer than one world of a hundred, or when two of them never met in enough worlds.
    pub fn check(&self) {
        println!("{} worlds, {} answers", self.worlds, self.compared);
        println!("{} pairs: {:?}", self.pairs.len(), self.kinds);
        let mut pairs: Vec<_> = self.pairs.iter().map(|(pair, count)| (count, pair)).collect();
        pairs.sort();
        println!("the rarest pairs: {:?}", &pairs[..30.min(pairs.len())]);
        let rare = self.kinds.iter().filter(|(_, count)| **count * 100 < self.worlds);
        assert_eq!(rare.collect::<Vec<_>>(), vec![], "too rare in {} worlds", self.worlds);
        if self.worlds >= 3_000 {
            let never: Vec<_> = pairs.iter().filter(|(count, _)| **count == 0).collect();
            assert!(never.is_empty(), "never met: {never:?}");
        }
    }
}

/// Asks of the views that each corrected word said, and of those that its correction says.
type Fits<'f> = dyn Fn(&[BTreeSet<At>], &BTreeSet<At>) -> bool + 'f;

/// Every kind, and whether this world holds it. `in_chapter` is a moment at which it is asked about a point of a story.
pub fn kinds(maker: &Maker, in_chapter: Moment) -> Vec<(&'static str, bool)> {
    let (world, model) = (&maker.world, &maker.world.model);
    let now = world.now();
    let answers = model.at(now);
    let past = model.at(Moment {
        for_history: true,
        ..now
    });
    let scopes = [Some(maker.story), None];
    let told = model.at(Moment { scopes, ..now });
    let chapter = model.at(in_chapter);
    let end = model.at(Moment {
        date: i64::MAX,
        ..in_chapter
    });

    let all: Vec<At> = (0..world.ids.len()).collect();
    let any = |fits: &dyn Fn(At) -> bool| all.iter().any(|at| fits(*at));
    let named = |at: At, role: Role| maker.has(at, role);
    let has = |at: At, role: Role| !named(at, role).is_empty();
    let several = |at: At, role: Role| named(at, role).len() > 1;
    let holds: Vec<bool> = all.iter().map(|at| answers.holds(*at)).collect();
    let is_list: Vec<bool> = all.iter().map(|at| answers.is_a_list(*at)).collect();
    let is_thing: Vec<bool> = all.iter().map(|at| model.is_thing(*at)).collect();
    let is_dated = |at: At| has(at, Role::StartsAt) || has(at, Role::EndsAt);

    // What the views say.
    let words: Vec<Vec<(At, Role, At)>> = all.iter().map(|at| model.says_of_views(*at)).collect();
    let is_word = |at: At| holds[at] && !words[at].is_empty();
    let says = |at: At, role: Role| holds[at] && words[at].iter().any(|(_, said, _)| *said == role);
    // The views that each word said that this one replaced.
    let before = |at: At| -> Vec<BTreeSet<At>> {
        let replaced = named(at, Role::Replaces)
            .into_iter()
            .filter(|one| !words[*one].is_empty());
        replaced.map(|one| model.views_said(one)).collect()
    };
    let corrects_words =
        |fits: &Fits| any(&|at| is_word(at) && !before(at).is_empty() && fits(&before(at), &model.views_said(at)));

    // What the views include and take out now.
    let views: Vec<At> = maker
        .views
        .iter()
        .copied()
        .filter(|at| answers.is_there[*at] && answers.is_view_now[*at])
        .collect();
    let is_included: Vec<bool> = all
        .iter()
        .map(|at| views.iter().any(|view| answers.is_included(*view, *at)))
        .collect();
    let is_out: Vec<bool> = all
        .iter()
        .map(|at| views.iter().any(|view| answers.is_out(*view, *at)))
        .collect();
    let are_one = |one: At, other: At| answers.are_one_now(one, other);
    let leads = |one: At, other: At| !are_one(one, other) && answers.is_included(one, other);
    let mut circles: Vec<Vec<At>> = vec![];
    for one in &views {
        for other in views.iter().filter(|other| leads(*one, **other)) {
            if leads(*other, *one) {
                circles.push(vec![*one, *other]);
            }
            let last = |last: &&At| leads(*other, **last) && leads(**last, *one);
            circles.extend(views.iter().filter(last).map(|last| vec![*one, *other, *last]));
        }
    }
    // A view gives by its new form what that one withdraws, confirms or removes.
    let takes_back = [Role::Withdraws, Role::Confirms, Role::Removes];
    let gives = |at: At| {
        answers.stands(at)
            && takes_back.iter().any(|role| has(at, *role))
            && named(at, Role::Replaces).iter().any(|old| answers.is_view_now[*old])
    };
    let giving: Vec<At> = all.iter().copied().filter(|at| gives(*at)).collect();
    let is_giving = |view: At| giving.iter().any(|at| are_one(*at, view));
    let was_replaced = |view: At| any(&|at| answers.stands(at) && has(at, Role::Replaces) && are_one(at, view));
    let is_cut = |circle: &[At]| {
        circle
            .iter()
            .any(|by| circle.iter().any(|out| answers.is_out(*by, *out)))
    };

    let is_membership = |at: At| holds[at] && has(at, Role::Set) && has(at, Role::Member);
    let is_put_on = |fits: &dyn Fn(At) -> bool| {
        any(&|at| {
            is_membership(at)
                && !has(at, Role::ClaimedIn)
                && named(at, Role::Set).iter().any(|list| is_included[*list])
                && named(at, Role::Member).iter().any(|one| fits(*one))
        })
    };
    let withdrawn = |by: Role, fits: &dyn Fn(At) -> bool| {
        any(&|at| answers.stands(at) && named(at, by).iter().any(|one| fits(*one)))
    };
    let is_correction = |at: At| has(at, Role::Replaces);
    let differs = |at: At| chapter.holds(at) != end.holds(at);
    let in_a_view = |fits: &dyn Fn(At, At) -> bool| views.iter().any(|view| any(&|at| fits(*view, at)));
    let (seen, seen_past, seen_told): (Vec<_>, Vec<_>, Vec<_>) = (
        maker.views.iter().map(|view| answers.seen(*view)).collect(),
        maker.views.iter().map(|view| past.seen(*view)).collect(),
        maker.views.iter().map(|view| told.seen(*view)).collect(),
    );
    let sees = |fits: &dyn Fn(usize, At) -> bool| (0..seen.len()).any(|nth| any(&|at| fits(nth, at)));

    vec![
        // Sayings and things.
        (
            "fact",
            any(&|at| holds[at] && has(at, Role::Subject) && has(at, Role::Field)),
        ),
        (
            "fact about a saying",
            any(&|at| holds[at] && named(at, Role::Subject).iter().any(|one| !is_thing[*one])),
        ),
        (
            "fact about a recording",
            any(&|at| {
                named(at, Role::Subject)
                    .iter()
                    .any(|one| model.all[*one].kind == Kind::Recording)
            }),
        ),
        ("alias", any(&|at| has(at, Role::Alias) && has(at, Role::Of))),
        ("typing", any(&|at| has(at, Role::Typed) && !maker.is_made_as_view(at))),
        (
            "`of` that is no key",
            any(&|at| has(at, Role::Of) && !has(at, Role::Alias) && !has(at, Role::Duplicate)),
        ),
        ("sayings in a circle", any(&|at| answers.about[at].is_empty())),
        ("confirmation", any(&|at| holds[at] && has(at, Role::Confirms))),
        (
            "entry of a view",
            any(&|at| answers.stands(at) && model.all[at].view.is_some()),
        ),
        // Lists.
        ("membership", any(&is_membership)),
        (
            "membership of several",
            any(&|at| is_membership(at) && several(at, Role::Member)),
        ),
        (
            "membership in a story",
            any(&|at| is_membership(at) && has(at, Role::ClaimedIn)),
        ),
        (
            "membership with dates",
            any(&|at| has(at, Role::Set) && !has(at, Role::ClaimedIn) && is_dated(at)),
        ),
        (
            "membership that a date decides",
            any(&|at| has(at, Role::Set) && !has(at, Role::ClaimedIn) && differs(at)),
        ),
        (
            "membership corrected in part",
            any(&|at| {
                answers.stands(at)
                    && !(has(at, Role::Set) && has(at, Role::Member))
                    && named(at, Role::Replaces).iter().any(|one| has(*one, Role::Set))
            }),
        ),
        ("saying on an included list", is_put_on(&|one| !is_thing[one])),
        (
            "list on an included list",
            is_put_on(&|one| is_list[one] && !answers.is_view_now[one]),
        ),
        ("view on an included list", is_put_on(&|one| answers.is_view_now[one])),
        // Merges.
        (
            "merged things",
            any(&|at| any(&|one| one < at && answers.are_one(one, at) && !answers.is_view_now[at])),
        ),
        (
            "merged views",
            views
                .iter()
                .any(|one| views.iter().any(|other| one != other && answers.are_one(*one, *other))),
        ),
        // Corrections, withdrawals and removals.
        ("correction", any(&|at| answers.stands(at) && is_correction(at))),
        (
            "correction of a correction",
            any(&|at| answers.stands(at) && named(at, Role::Replaces).iter().any(|one| is_correction(*one))),
        ),
        (
            "correction of several",
            any(&|at| answers.stands(at) && several(at, Role::Replaces)),
        ),
        (
            "several corrections of one",
            any(&|at| {
                let by = |one: &&At| answers.stands(**one) && named(**one, Role::Replaces).contains(&at);
                all.iter().filter(by).count() > 1
            }),
        ),
        (
            "correction of a removal",
            any(&|at| answers.stands(at) && named(at, Role::Replaces).iter().any(|one| has(*one, Role::Removes))),
        ),
        (
            "correction with something taken back",
            any(&|at| answers.stands(at) && is_correction(at) && takes_back.iter().any(|role| has(at, *role))),
        ),
        ("withdrawn correction", withdrawn(Role::Withdraws, &is_correction)),
        ("removed correction", withdrawn(Role::Removes, &is_correction)),
        (
            "withdrawn withdrawal",
            withdrawn(Role::Withdraws, &|one| has(one, Role::Withdraws)),
        ),
        ("removal", any(&|at| holds[at] && has(at, Role::Removes))),
        (
            "removed removal",
            withdrawn(Role::Removes, &|one| has(one, Role::Removes)),
        ),
        ("removals in a circle", answers.removals_in_circles() > 0),
        (
            "removal that a date decides",
            any(&|at| !model.removes(at).is_empty() && differs(at)),
        ),
        // What the views say.
        ("word that includes", any(&|at| says(at, Role::Includes))),
        ("word that takes out", any(&|at| says(at, Role::Excludes))),
        (
            "word that says both",
            any(&|at| says(at, Role::Includes) && says(at, Role::Excludes)),
        ),
        ("word of two views", any(&|at| is_word(at) && several(at, Role::View))),
        (
            "word in part",
            any(&|at| {
                let is_whole = has(at, Role::View) && (has(at, Role::Includes) || has(at, Role::Excludes));
                is_word(at) && !is_whole
            }),
        ),
        ("word of a scope", any(&|at| is_word(at) && has(at, Role::ClaimedIn))),
        ("word with dates", any(&|at| !words[at].is_empty() && is_dated(at))),
        (
            "word that a date decides",
            any(&|at| !words[at].is_empty() && differs(at)),
        ),
        ("ended by a follower", answers.ended_by_followers() > 0),
        (
            "correction of words of one view",
            corrects_words(&|before, _| before.len() > 1 && before.iter().all(|one| *one == before[0])),
        ),
        (
            "correction of words of two views",
            corrects_words(&|before, _| before.iter().any(|one| one.is_disjoint(&before[0]))),
        ),
        (
            "correction of three words",
            corrects_words(&|before, _| before.len() > 2),
        ),
        (
            "word moved to another view",
            corrects_words(&|before, now| before.iter().all(|one| one.is_disjoint(now))),
        ),
        (
            "words of two views put into one",
            corrects_words(&|before, now| {
                let moved = before.iter().filter(|one| one.is_disjoint(now)).count();
                now.len() == 1 && moved > 0 && moved < before.len()
            }),
        ),
        // What a view includes and takes out.
        (
            "included thing",
            any(&|at| {
                is_included[at] && is_thing[at] && !is_list[at] && !answers.is_view_now[at] && answers.is_there[at]
            }),
        ),
        (
            "included saying",
            any(&|at| is_included[at] && !is_thing[at] && !has(at, Role::Removes)),
        ),
        ("included removal", any(&|at| is_included[at] && has(at, Role::Removes))),
        (
            "included list",
            any(&|at| is_included[at] && is_list[at] && !answers.is_view_now[at] && answers.is_there[at]),
        ),
        (
            "included view",
            views.iter().any(|one| views.iter().any(|other| leads(*one, *other))),
        ),
        (
            "included list corrected",
            any(&|at| is_included[at] && is_list[at] && is_thing[at] && answers.is_there[at] && !answers.stands(at)),
        ),
        (
            "included view corrected",
            any(&|at| {
                is_included[at]
                    && answers.is_view_now[at]
                    && is_thing[at]
                    && answers.is_there[at]
                    && !answers.stands(at)
            }),
        ),
        (
            "included list gone",
            any(&|at| is_included[at] && is_list[at] && !answers.is_there[at]),
        ),
        (
            "included view gone",
            any(&|at| is_included[at] && answers.is_view_now[at] && !answers.is_there[at]),
        ),
        (
            "thing taken out",
            any(&|at| is_out[at] && is_thing[at] && !is_list[at] && !answers.is_view_now[at]),
        ),
        ("saying taken out", any(&|at| is_out[at] && !is_thing[at])),
        ("list taken out", any(&|at| is_out[at] && is_list[at])),
        ("view taken out", any(&|at| is_out[at] && answers.is_view_now[at])),
        // Views that lead back.
        (
            "view that includes itself",
            views.iter().any(|view| answers.is_included(*view, *view)),
        ),
        ("circle of two", circles.iter().any(|circle| circle.len() == 2)),
        ("circle of three", circles.iter().any(|circle| circle.len() == 3)),
        ("circle with one taken out", circles.iter().any(|circle| is_cut(circle))),
        (
            "circle with a view replaced",
            circles
                .iter()
                .any(|circle| circle.iter().any(|view| was_replaced(*view))),
        ),
        ("view that gives", !giving.is_empty()),
        (
            "view that gives in a circle that is cut",
            circles
                .iter()
                .any(|circle| is_cut(circle) && circle.iter().any(|view| is_giving(*view))),
        ),
        ("view that is a list", views.iter().any(|view| is_list[*view])),
        (
            "view that is a list in a circle",
            circles.iter().any(|circle| circle.iter().any(|view| is_list[*view])),
        ),
        (
            "view that is a list in a circle that is cut",
            circles
                .iter()
                .any(|circle| is_cut(circle) && circle.iter().any(|view| is_list[*view])),
        ),
        // What comes out.
        (
            "only through another",
            in_a_view(&|view, at| answers.is_through(view, at)),
        ),
        (
            "saying that is hidden",
            sees(&|nth, at| !is_thing[at] && !seen[nth][at]),
        ),
        ("only in history", sees(&|nth, at| !seen[nth][at] && seen_past[nth][at])),
        ("only in a story", sees(&|nth, at| !seen[nth][at] && seen_told[nth][at])),
        (
            "thing that a date decides",
            maker
                .views
                .iter()
                .any(|view| chapter.within[*view] != end.within[*view]),
        ),
    ]
}
