//! What is in a view at a moment, and what is seen there (K65, K66), found fast. It is found from both sides: from a thing, by
//! the entries that can bring it in, and from a view, by its newest things on. `inside` says the same as a definition, and has
//! the parts of it that this uses.
//!
//! A store says where to look, and this decides. What a view includes and takes out, and each view that it reaches, is gathered
//! once for a question. All else is looked for when somebody asks for it.

use super::{
    before::judge_of_views,
    inside::{any, as_it_is_now, brings_in, changes_by, is_seen_by, key, reached_from, EntriesOf, Keys, Looked, Whole},
    schema::is_view,
    Network, Reader, Refusal, Toward,
};
use crate::datum::{vocabulary as v, Datum, Id, Kind};
use std::{
    cell::{OnceCell, RefCell},
    cmp::Reverse,
    collections::{BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque},
    hash::Hash,
    rc::Rc,
};

/// As `Inside::few` is at first.
const FEW: usize = 4;
/// How many are read at once in the end.
const AT_ONCE: usize = 1024;

/// Some of the things in a view, the newest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Newest {
    pub found: Vec<Id>,
    /// Where to go on, when it looked at as many as it may before it found as many as were asked for.
    pub on_from: Option<Id>,
}

/// What holds in the whole store at the moment of a question.
pub struct AsOf<'n, N: Network + ?Sized> {
    /// Reads the timeline of dates.
    dates: Reader<'n, N>,
    /// The same for each scope that the question names, by the timeline of that one.
    scopes: Vec<(Id, Reader<'n, N>)>,
    /// What an older DNA recorded and has no effect in some views, which are one (R1273), by the first of them. There is
    /// none for nearly every view.
    of_views: RefCell<HashMap<Id, Option<Rc<Reader<'n, N>>>>>,
}

impl<'n, N: Network + ?Sized> AsOf<'n, N> {
    /// Each reader has to take in what everybody recorded, by the same moment. `Reader::as_of` makes them.
    pub fn new(dates: Reader<'n, N>, scopes: Vec<(Id, Reader<'n, N>)>) -> Self {
        AsOf {
            dates,
            scopes,
            of_views: RefCell::default(),
        }
    }

    /// Whether a datum says of this one that it is a list.
    pub(super) fn is_said_to_be_a_list(&self, id: Id) -> Result<bool, Refusal> {
        self.dates.is_said_to_be_a_list(id)
    }

    fn attached(&self, to: Id, role: Id) -> Result<Vec<Id>, Refusal> {
        let mut found = vec![];
        if self.dates.has_role(to, role)? {
            for id in self.dates.attached(to, role)? {
                if self.dates.is_recorded(id)? {
                    found.push(id);
                }
            }
        }
        Ok(found)
    }

    /// The dates at which it starts and ends, where it says so.
    pub(super) fn dates_of(&self, id: Id) -> Result<(Option<i64>, Option<i64>), Refusal> {
        let span = self.dates.span(id, None)?;
        let starts = span.map(|span| span.starts).filter(|starts| *starts != i64::MIN);
        Ok((starts, span.and_then(|span| span.ends)))
    }

    fn keys(&self, id: Id) -> Result<Option<Keys>, Refusal> {
        if id.is_vocabulary() {
            return Ok(Some(Keys::None));
        }
        if !self.dates.is_recorded(id)? {
            return Ok(None);
        }
        Ok(self.dates.datum(id)?.map(|datum| Keys::of(&datum)))
    }

    fn is_thing(&self, id: Id) -> Result<bool, Refusal> {
        Ok(self.keys(id)? == Some(Keys::None))
    }

    /// Whether a membership puts its members on its list then (K61). One of no scope is read by dates, and one of a scope only
    /// for a question about that scope, on the timeline of that one.
    fn puts(&self, membership: Id) -> Result<bool, Refusal> {
        if !self.dates.is_recorded(membership)? {
            return Ok(false);
        }
        let of = self.dates.scopes_of(membership)?;
        if of.is_empty() {
            return Ok(self.dates.stands(membership)? && self.dates.holds_in_time(membership, None)?);
        }
        for (scope, reader) in self.scopes.iter().filter(|(scope, _)| of.contains(scope)) {
            if reader.stands(membership)? && reader.holds_in_time(membership, Some(*scope))? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl<N: Network + ?Sized> Whole for AsOf<'_, N> {
    fn find(&self, id: Id) -> Result<Option<Datum>, Refusal> {
        if !self.dates.is_recorded(id)? {
            return Ok(None);
        }
        Ok(self.dates.datum(id)?.map(|datum| Datum::clone(&datum)))
    }

    fn stands(&self, id: Id) -> Result<bool, Refusal> {
        Ok(self.dates.is_recorded(id)? && self.dates.stands(id)? && self.dates.what_removed(id, None)?.is_empty())
    }

    fn is_corrected(&self, id: Id) -> Result<bool, Refusal> {
        Ok(!self.dates.stands(id)?)
    }

    fn replaced_by(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        self.attached(id, v::REPLACES)
    }

    fn merged(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        Ok(self.dates.all_merged(id)?.to_vec())
    }

    /// Goes through all recordings. Only the definition asks this, and `Inside` never does.
    fn recorded_in(&self, view: Id) -> Result<Vec<Id>, Refusal> {
        let (network, cut) = (self.dates.network(), self.dates.moment_cut());
        let authors = network.included_before(view, cut)?;
        let mut found = vec![];
        let mut next = self.dates.recording(cut)?;
        while let Some(recording) = next {
            let made = self.dates.held(recording.id)?;
            let recorded: Vec<Id> = made.all(v::RECORDED).collect();
            let before = match recorded.iter().min().unwrap_or(&recording.id).kind() {
                Kind::Minted(first) => Id::minted(first - 1),
                Kind::Word(_) => None,
            };
            let is_there = match network.entries_of(&recording)? {
                Some(EntriesOf::View(of)) => of == view,
                Some(EntriesOf::Author(by)) => authors.contains(&by),
                None => false,
            };
            if is_there {
                found.push(recording.id);
                found.extend(recorded);
            }
            next = before.map(|before| self.dates.recording(before)).transpose()?.flatten();
        }
        Ok(found)
    }

    fn naming_view(&self, view: Id) -> Result<Vec<Id>, Refusal> {
        self.attached(view, v::VIEW)
    }

    fn holds(&self, id: Id, views: &BTreeSet<Id>) -> Result<bool, Refusal> {
        let name = key(views);
        let known = self.of_views.borrow().get(&name).cloned();
        let of_views = match known {
            Some(known) => known,
            None => {
                let judge = judge_of_views(&self.dates, views)?.map(Rc::new);
                self.of_views.borrow_mut().insert(name, judge.clone());
                judge
            }
        };
        let judge = of_views.as_deref().unwrap_or(&self.dates);
        Ok(judge.stands(id)? && judge.holds_in_time(id, None)?)
    }

    fn members(&self, list: Id) -> Result<Vec<Id>, Refusal> {
        let mut members = vec![];
        for membership in self.attached(list, v::SET)? {
            if self.puts(membership)? {
                members.extend(self.dates.held(membership)?.all(v::MEMBER));
            }
        }
        Ok(members)
    }

    fn is_view(&self, id: Id) -> Result<bool, Refusal> {
        is_view(self.dates.network(), id, self.dates.end())
    }
}

/// What leads on to other things (K67, K68): the view itself, or what it or a view that it reaches includes, with all that is
/// one with that.
#[derive(Default)]
struct Lead {
    /// Those that are one (K69).
    parts: BTreeSet<Id>,
    /// Some of them is still there. A list or a view that is gone leads nowhere.
    is_there: bool,
    /// What it brings in as something that is included is gathered.
    is_included: bool,
    /// What it says as a view is gathered.
    is_reached: bool,
    /// The places of what it includes, and of those among them that are views.
    includes: Vec<usize>,
    inner: Vec<usize>,
}

/// For each datum, the places of some of what leads on.
type Places = HashMap<Id, Vec<usize>>;

/// To which leads the view still leads (K70), and whether to somebody on a list who was asked about.
struct Hanging {
    leads: Vec<bool>,
    /// Some view that it includes, or itself, includes what is asked about as a view. Only then is anything there that this
    /// one gives as something that is included. A view gives only itself, but it can be asked of what is no view.
    comes_back: bool,
    member: bool,
}

/// What is on the included lists.
#[derive(Default)]
struct OnLists {
    /// The lists that somebody was ever put on, each with the membership.
    ever: HashMap<Id, Vec<(usize, Id)>>,
    /// The things that come by another one on a list: by a saying, or by what they are one with. With the list, and the one
    /// that stands for that one in `out_of`.
    by_others: HashMap<Id, Vec<(usize, Id)>>,
    /// The lists that such another one is on.
    lists_of: Places,
}

/// Which views take a thing out, and which member of a list is asked about.
type Asked = (Vec<usize>, Option<Id>);

/// What one question sees of a view. It remembers what it worked out, and is thrown away with the question.
pub struct Inside<'n, N: Network + ?Sized> {
    whole: AsOf<'n, N>,
    at: Looked,
    /// The view itself first, and then all that it leads to, before anything is taken out.
    leads: Vec<Lead>,
    /// By the key of the parts.
    lead_of: HashMap<Id, usize>,
    /// The views that are reached, each datum that is one with one, by what the entries of each are found under: the view
    /// itself, and each author whose old entries it has (R1255).
    views: HashMap<EntriesOf, Vec<usize>>,
    /// The views that take something out. What a view says last is said here for all that is one with it.
    out_of: Places,
    /// Some view takes out something that leads on.
    is_cut: bool,
    /// What is given by something that is included.
    given: Places,
    /// The lists among the leads. A view can be one.
    lists: Vec<usize>,
    on_lists: OnceCell<OnLists>,
    /// Up to so many views are each asked for a thing. With more, the thing is asked first which views can hold it. So many
    /// entries are read first too, because mostly the newest one holds. It changes no answer, and a test makes it small, so
    /// that small stores go both ways.
    pub few: usize,
    /// What was worked out for things that are taken out in the same way.
    hanging: RefCell<HashMap<Asked, Rc<Hanging>>>,
    /// Whether a thing is in the view, by the first of those that it was merged with.
    known: RefCell<HashMap<Id, bool>>,
    /// Whether a saying is seen.
    seen: RefCell<HashMap<Id, bool>>,
    /// What the question names. It counts as in the view, and a saying as seen there (R12).
    named: RefCell<HashSet<Id>>,
}

fn add<K: Eq + Hash, T: PartialEq>(places: &mut HashMap<K, Vec<T>>, id: K, at: T) {
    let all = places.entry(id).or_default();
    if !all.contains(&at) {
        all.push(at);
    }
}

impl<'n, N: Network + ?Sized> Inside<'n, N> {
    pub fn new(whole: AsOf<'n, N>, at: Looked) -> Result<Self, Refusal> {
        let mut inside = Inside {
            whole,
            at,
            leads: vec![],
            lead_of: HashMap::new(),
            views: HashMap::new(),
            out_of: Places::new(),
            is_cut: false,
            given: Places::new(),
            lists: vec![],
            on_lists: OnceCell::new(),
            few: FEW,
            hanging: RefCell::default(),
            known: RefCell::default(),
            seen: RefCell::default(),
            named: RefCell::default(),
        };
        inside.reach()?;
        Ok(inside)
    }

    /// What holds in the whole store at the moment of the question.
    pub fn whole(&self) -> &AsOf<'n, N> {
        &self.whole
    }

    /// Whether this is the view itself, or one with it (K69).
    pub fn is_itself(&self, id: Id) -> bool {
        self.leads[0].parts.contains(&id)
    }

    /// Whether the view itself includes this or takes it out by its last word (K72). `None` when it says nothing of it.
    pub fn last_word(&self, id: Id) -> Result<Option<bool>, Refusal> {
        let said = self.last_said(&self.leads[0].parts)?;
        Ok(said
            .into_iter()
            .find(|(parts, _)| parts.contains(&id))
            .map(|(_, includes)| includes))
    }

    /// Whether two datums are one (K69).
    pub fn are_one(&self, one: Id, other: Id) -> Result<bool, Refusal> {
        Ok(as_it_is_now(&self.whole, one)?.contains(&other))
    }

    /// Whether the view surely has all that is on a list now, because it leads to the list and nothing is taken out.
    pub fn has_all_on(&self, list: Id) -> bool {
        let is_it = |at: &usize| self.leads[*at].parts.contains(&list);
        self.out_of.is_empty() && self.lists.iter().any(is_it)
    }

    /// What the view itself includes and takes out by its last word, each by the first of those that are one, in that order.
    pub fn last_words(&self) -> Result<Vec<(Id, bool)>, Refusal> {
        let said = self.last_said(&self.leads[0].parts)?;
        let mut said: Vec<_> = said.iter().map(|(parts, includes)| (key(parts), *includes)).collect();
        said.sort_unstable();
        Ok(said)
    }

    /// Each entry by which the view itself includes this now.
    pub fn included_by(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        let (views, mut naming, mut found) = (&self.leads[0].parts, BTreeSet::new(), vec![]);
        for view in views {
            naming.extend(self.whole.naming_view(*view)?);
        }
        for entry in reached_from(&naming, |id| self.whole.replaced_by(id))? {
            let says = |(_, what, includes): &(Id, Id, bool)| *includes && *what == id;
            if self.whole.holds(entry, views)? && changes_by(&self.whole, entry, views)?.iter().any(says) {
                found.push(entry);
            }
        }
        Ok(found)
    }

    /// For this question, this counts as in the view (R12).
    pub fn count_as_in(&self, id: Id) {
        if self.named.borrow_mut().insert(id) {
            self.known.borrow_mut().clear();
            self.seen.borrow_mut().clear();
        }
    }

    /// Whether it is in the view, or seen there, also without the question that names it.
    pub fn is_seen_unnamed(&self, id: Id) -> Result<bool, Refusal> {
        self.is_seen_naming(HashSet::new(), id)
    }

    /// Whether it is in the view, or seen there, for a question that names only these.
    pub fn is_seen_naming(&self, these: HashSet<Id>, id: Id) -> Result<bool, Refusal> {
        if *self.named.borrow() == these {
            return self.is_seen(id);
        }
        let named = self.named.replace(these);
        self.known.borrow_mut().clear();
        self.seen.borrow_mut().clear();
        let is_seen = self.is_seen(id);
        self.known.borrow_mut().clear();
        self.seen.borrow_mut().clear();
        self.named.replace(named);
        is_seen
    }

    /// Goes from the view to each one that it includes, and to those that these include, and gathers what they say.
    fn reach(&mut self) -> Result<(), Refusal> {
        let first = self.lead(as_it_is_now(&self.whole, self.at.view)?)?;
        // What is on the view itself is in it also when the view is removed, as what was recorded in it.
        self.note_list(first)?;
        let mut open = VecDeque::from([first]);
        while let Some(at) = open.pop_front() {
            if std::mem::replace(&mut self.leads[at].is_reached, true) {
                continue;
            }
            let parts = self.leads[at].parts.clone();
            for view in &parts {
                add(&mut self.views, EntriesOf::View(*view), at);
                let network = self.whole.dates.network();
                for author in network.included_before(*view, self.whole.dates.moment_cut())? {
                    add(&mut self.views, EntriesOf::Author(author), at);
                }
            }
            for (what, includes) in self.last_said(&parts)? {
                if !includes {
                    what.iter().for_each(|one| add(&mut self.out_of, *one, at));
                    continue;
                }
                let to = self.lead(what)?;
                self.include(to)?;
                self.leads[at].includes.push(to);
                if self.leads[to].is_there && any(&self.leads[to].parts, |part| self.whole.is_view(part))? {
                    self.leads[at].inner.push(to);
                    open.push_back(to);
                }
            }
        }
        self.is_cut = self.lead_of.keys().any(|lead| self.out_of.contains_key(lead));
        Ok(())
    }

    fn lead(&mut self, parts: BTreeSet<Id>) -> Result<usize, Refusal> {
        let name = key(&parts);
        if let Some(at) = self.lead_of.get(&name) {
            return Ok(*at);
        }
        let is_there = any(&parts, |part| self.whole.stands(part))?;
        self.leads.push(Lead {
            parts,
            is_there,
            ..Lead::default()
        });
        self.lead_of.insert(name, self.leads.len() - 1);
        Ok(self.leads.len() - 1)
    }

    /// Gathers what something that is included gives (K68).
    fn include(&mut self, at: usize) -> Result<(), Refusal> {
        if std::mem::replace(&mut self.leads[at].is_included, true) {
            return Ok(());
        }
        for thing in self.gives(&self.leads[at].parts, self.leads[at].is_there)? {
            add(&mut self.given, thing, at);
        }
        if self.leads[at].is_there {
            self.note_list(at)?;
        }
        Ok(())
    }

    fn note_list(&mut self, at: usize) -> Result<(), Refusal> {
        if !self.lists.contains(&at) && any(&self.leads[at].parts, |part| self.whole.dates.has_role(part, v::SET))? {
            self.lists.push(at);
        }
        Ok(())
    }

    /// What some that are one give when they are included, or are on an included list: what they would bring in as entries,
    /// and themselves while one of them is there. A view gives only itself, and to a question for history also when it is gone.
    fn gives(&self, parts: &BTreeSet<Id>, is_there: bool) -> Result<BTreeSet<Id>, Refusal> {
        if any(parts, |part| self.whole.is_view(part))? {
            let is_given = is_there || self.at.for_history;
            return Ok(parts.iter().filter(|_| is_given).copied().collect());
        }
        let mut things = brings_in(&self.whole, parts, self.at.for_history, true)?;
        things.extend(parts.iter().filter(|_| is_there));
        Ok(things)
    }

    /// Each datum of which some views, which are one, say something, with all that it is one with, and whether they include it
    /// or take it out (K72). It is what `inside::said_by` gives, for a view that includes a thousand others too.
    fn last_said(&self, views: &BTreeSet<Id>) -> Result<Vec<(BTreeSet<Id>, bool)>, Refusal> {
        let mut naming = BTreeSet::new();
        for view in views {
            naming.extend(self.whole.naming_view(*view)?);
        }
        let mut place_of: HashMap<Id, usize> = HashMap::new();
        // What is said last of one, with its place, its entry, and whether that takes it out.
        type Last = Option<(Id, Id, bool)>;
        // To take out the view itself or a word says nothing.
        let mut said: Vec<(BTreeSet<Id>, bool, Last)> = vec![];
        for entry in reached_from(&naming, |id| self.whole.replaced_by(id))? {
            if !self.whole.holds(entry, views)? {
                continue;
            }
            for (place, what, includes) in changes_by(&self.whole, entry, views)? {
                let at = match place_of.get(&what) {
                    Some(at) => *at,
                    None => {
                        let parts = as_it_is_now(&self.whole, what)?;
                        let stays = !parts.is_disjoint(views) || parts.iter().any(|part| part.is_vocabulary());
                        place_of.extend(parts.iter().map(|part| (*part, said.len())));
                        said.push((parts, stays, None));
                        said.len() - 1
                    }
                };
                let (_, stays, last) = &mut said[at];
                if includes || !*stays {
                    *last = (*last).max(Some((place, entry, !includes)));
                }
            }
        }
        let said = said.into_iter();
        Ok(said
            .filter_map(|(parts, _, last)| last.map(|(_, _, is_out)| (parts, !is_out)))
            .collect())
    }

    /// The views that take out one of these, which are one.
    fn out_by(&self, one: &[Id]) -> Vec<usize> {
        let views: BTreeSet<usize> = one
            .iter()
            .filter_map(|id| self.out_of.get(id))
            .flatten()
            .copied()
            .collect();
        views.into_iter().collect()
    }

    /// What the view still leads to, for a thing that these views take out. `None` when it leads to all that was gathered.
    /// With a member of lists, it tells also whether the view leads to that one over one of these lists.
    fn hanging(&self, out_by: &[usize], member: Option<(Id, &[usize])>) -> Option<Rc<Hanging>> {
        if !self.is_cut && out_by.is_empty() && member.is_none() {
            return None;
        }
        let asked = (out_by.to_vec(), member.map(|(member, _)| member));
        if let Some(known) = self.hanging.borrow().get(&asked) {
            return Some(known.clone());
        }
        let hanging = Rc::new(self.work_out(out_by, member));
        self.hanging.borrow_mut().insert(asked, hanging.clone());
        Some(hanging)
    }

    /// The links of each view are its own and those of the views that it includes, without those from or to what it takes out,
    /// and of these the ones that it still leads to (K67, K70). Views can include each other. The links only get more, so this
    /// ends. A link has the number of its place among the links of all views, and the ones to a member come after these.
    fn work_out(&self, out_by: &[usize], member: Option<(Id, &[usize])>) -> Hanging {
        let count = self.leads.len();
        let mut starts = vec![0];
        for lead in &self.leads {
            starts.push(starts[starts.len() - 1] + lead.includes.len());
        }
        let to_members = starts[count];
        let words = (to_members + count).div_ceil(64);
        let has = |links: &[u64], link: usize| links.get(link / 64).is_some_and(|word| word >> (link % 64) & 1 == 1);
        let over = member.map_or(&[][..], |(_, over)| over);
        let is_out = |id: Id, view: usize| self.out_of.get(&id).is_some_and(|views| views.contains(&view));
        // What each view takes out of all that leads on.
        let mut out: Vec<Vec<usize>> = vec![vec![]; count];
        for (name, lead) in self.lead_of.iter().filter(|_| self.is_cut) {
            for view in self.out_of.get(name).into_iter().flatten() {
                out[*view].push(*lead);
            }
        }
        let mut within: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); count];
        for (at, lead) in self.leads.iter().enumerate() {
            for inner in &lead.inner {
                within[*inner].insert(at);
            }
        }
        let mut links: Vec<Vec<u64>> = vec![vec![]; count];
        // Mostly what is included was gathered later, so the last ones come first.
        let mut open: BTreeSet<usize> = (0..count).filter(|at| self.leads[*at].is_reached).collect();
        while let Some(view) = open.pop_last() {
            // A view that takes the thing out has no links for it.
            if out_by.contains(&view) {
                continue;
            }
            let mut all = vec![0; words];
            for inner in &self.leads[view].inner {
                all.iter_mut().zip(&links[*inner]).for_each(|(all, one)| *all |= one);
            }
            // What is on a view is among the links of that view, and what is on another list among those of who includes it.
            if over.contains(&view) {
                let link = to_members + view;
                all[link / 64] |= 1 << (link % 64);
            }
            for (nth, to) in self.leads[view].includes.iter().enumerate() {
                let link = starts[view] + nth;
                all[link / 64] |= 1 << (link % 64);
                if over.contains(to) && !self.leads[*to].is_reached {
                    let link = to_members + to;
                    all[link / 64] |= 1 << (link % 64);
                }
            }
            let mut is_there = vec![true; count];
            out[view].iter().for_each(|lead| is_there[*lead] = false);
            let leads_to_member = member.is_some_and(|(member, _)| !is_out(member, view));
            let (mut kept, mut met, mut from) = (vec![0; words], vec![false; count], vec![view]);
            met[view] = true;
            while let Some(one) = from.pop() {
                for (nth, to) in self.leads[one].includes.iter().enumerate() {
                    let link = starts[one] + nth;
                    if has(&all, link) && is_there[*to] {
                        kept[link / 64] |= 1 << (link % 64);
                        if !std::mem::replace(&mut met[*to], true) {
                            from.push(*to);
                        }
                    }
                }
                let link = to_members + one;
                if leads_to_member && has(&all, link) {
                    kept[link / 64] |= 1 << (link % 64);
                }
            }
            if kept != links[view] {
                links[view] = kept;
                open.extend(&within[view]);
            }
        }
        let first = &links[0];
        // It counts also when the view takes out the one that includes it, because what it gives does not hang on that one.
        let is_back = |view: usize| {
            let mut to = self.leads[view].includes.iter().enumerate();
            let comes = |link: usize| view == 0 || self.leads[0].inner.iter().any(|inner| has(&links[*inner], link));
            to.any(|(nth, to)| *to == 0 && comes(starts[view] + nth))
        };
        let mut hanging = Hanging {
            leads: vec![false; count],
            comes_back: (0..count).any(is_back),
            member: !first.is_empty() && (0..count).any(|lead| has(first, to_members + lead)),
        };
        hanging.leads[0] = true;
        for (at, lead) in self.leads.iter().enumerate().filter(|_| !first.is_empty()) {
            for (nth, to) in lead.includes.iter().enumerate() {
                hanging.leads[*to] |= has(first, starts[at] + nth);
            }
        }
        hanging
    }

    /// Whether a thing is in the view (K65). A saying is never in it. It is seen there or not.
    pub fn is_in(&self, thing: Id) -> Result<bool, Refusal> {
        if thing.is_vocabulary() {
            return Ok(true);
        }
        Ok(self.whole.is_thing(thing)? && self.has(thing)?)
    }

    /// The same of what is known to be a thing.
    fn has(&self, thing: Id) -> Result<bool, Refusal> {
        if self.leads[0].parts.contains(&thing) {
            return Ok(true);
        }
        let one = self.whole.dates.all_merged(thing)?;
        if let Some(known) = self.known.borrow().get(&one[0]) {
            return Ok(*known);
        }
        let is_named = |one: &Id| one.is_vocabulary() || self.named.borrow().contains(one);
        let is_in = one.iter().any(is_named) || self.is_given(&one, &self.out_by(&one), true)?;
        self.known.borrow_mut().insert(one[0], is_in);
        Ok(is_in)
    }

    /// Whether the view leads to some of these datums themselves, and not only to what they were merged with. A recording can be
    /// left out that is there only because it was recorded there.
    fn is_given(&self, those: &[Id], out_by: &[usize], also_by_itself: bool) -> Result<bool, Refusal> {
        // The view takes it out.
        if out_by.contains(&0) {
            return Ok(false);
        }
        let hanging = self.hanging(out_by, None);
        let is_open = |lead: usize| hanging.as_ref().is_none_or(|hanging| hanging.leads[lead]);
        let is_included_open = |list: usize| match (&hanging, list) {
            (Some(hanging), 0) => hanging.comes_back,
            _ => is_open(list),
        };
        // A view that takes the thing out has no links to it over what is on that view.
        let is_list_open = |list: usize| is_open(list) && !out_by.contains(&list);
        for id in those {
            if self
                .given
                .get(id)
                .is_some_and(|leads| leads.iter().any(|lead| is_included_open(*lead)))
            {
                return Ok(true);
            }
            let is_view_open = |of: EntriesOf| {
                let at = self.views.get(&of).into_iter().flatten();
                at.into_iter().any(|at| is_open(*at) && !out_by.contains(at))
            };
            if self.is_brought(*id, &is_view_open)?
                || (also_by_itself && self.is_recorded_there(*id, &is_view_open)?)
                || self.is_on_a_list(*id, &is_list_open)?
            {
                return Ok(true);
            }
        }
        self.is_by_others(those, out_by, &is_list_open)
    }

    fn holds_for(&self, entry: Id) -> Result<bool, Refusal> {
        match self.at.for_history {
            true => self.whole.dates.is_recorded(entry),
            false => self.whole.stands(entry),
        }
    }

    /// Whether it is a recording that is an entry of an open view.
    fn is_recorded_there(&self, id: Id, is_open: &impl Fn(EntriesOf) -> bool) -> Result<bool, Refusal> {
        // A recording names at least who made it.
        if self.whole.dates.held(id)?.links.is_empty() {
            return Ok(false);
        }
        let recording = self.whole.dates.recording(id)?.filter(|recording| recording.id == id);
        let of = recording.map(|recording| self.whole.dates.network().entries_of(&recording));
        Ok(of.transpose()?.flatten().is_some_and(is_open) && self.holds_for(id)?)
    }

    /// Whether some entry of an open view brings it in (K64).
    fn is_brought(&self, thing: Id, is_open: &impl Fn(EntriesOf) -> bool) -> Result<bool, Refusal> {
        if self.views.len() > self.few {
            let into = self.whole.dates.network().brought_into(thing, self.views.len())?;
            // A thing can be known in more views than this one reaches.
            if into.len() < self.views.len() {
                for view in into {
                    if is_open(view) && self.is_brought_into(view, thing)? {
                        return Ok(true);
                    }
                }
                return Ok(false);
            }
        }
        for view in self.views.keys() {
            if is_open(*view) && self.is_brought_into(*view, thing)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether some of these entries that can bring it in does. The newest is the likeliest, so it is asked first.
    fn is_brought_into(&self, view: EntriesOf, thing: Id) -> Result<bool, Refusal> {
        let (mut before, mut most) = (self.whole.dates.end(), self.few.max(1));
        loop {
            let network = self.whole.dates.network();
            let part = network.sources(view, thing, self.at.for_history, before, most)?;
            for entry in &part {
                if self.holds_for(*entry)? {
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

    /// Whether a membership puts it on a list that the view leads to. What a view takes out on a list is taken out as a thing
    /// too, so this regards nothing else.
    fn is_on_a_list(&self, id: Id, is_open: &impl Fn(usize) -> bool) -> Result<bool, Refusal> {
        for (list, membership) in self.on_lists()?.ever.get(&id).into_iter().flatten() {
            if is_open(*list) && self.whole.puts(*membership)? {
                return self.holds_for(id);
            }
        }
        Ok(false)
    }

    fn is_by_others(&self, those: &[Id], out_by: &[usize], is_open: &impl Fn(usize) -> bool) -> Result<bool, Refusal> {
        let OnLists {
            by_others, lists_of, ..
        } = self.on_lists()?;
        for (list, member) in those.iter().filter_map(|id| by_others.get(id)).flatten() {
            let is_led_to = match self.out_of.contains_key(member) {
                false => is_open(*list),
                true => {
                    let over = lists_of.get(member).map_or(&[][..], Vec::as_slice);
                    let hanging = self.hanging(out_by, Some((*member, over)));
                    hanging.is_some_and(|hanging| hanging.member)
                }
            };
            if is_led_to {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Reads the included lists. Nearly everybody on one stands for nothing else, and is looked at only when asked about.
    fn on_lists(&self) -> Result<&OnLists, Refusal> {
        if let Some(known) = self.on_lists.get() {
            return Ok(known);
        }
        let (mut on, dates) = (OnLists::default(), &self.whole.dates);
        let mut put = vec![];
        for at in &self.lists {
            for list in &self.leads[*at].parts {
                for (member, membership) in dates.network().ever_on(*list)? {
                    if dates.is_recorded(membership)? {
                        put.push((member, *at, membership));
                    }
                }
            }
        }
        let alone = dates
            .network()
            .which_stand_alone(&put.iter().map(|(member, ..)| *member).collect())?;
        let mut one_with: HashMap<Id, BTreeSet<Id>> = HashMap::new();
        for (member, at, membership) in put {
            let is_known = alone.contains(&member) || one_with.contains_key(&member);
            if !is_known {
                one_with.insert(member, as_it_is_now(&self.whole, member)?);
            }
            let parts = match one_with.get(&member) {
                // One that was replaced tells a question for history what that says, also when it was withdrawn.
                Some(parts)
                    if parts.len() > 1 || !self.whole.is_thing(member)? || dates.has_role(member, v::REPLACES)? =>
                {
                    parts
                }
                _ => {
                    on.ever.entry(member).or_default().push((at, membership));
                    continue;
                }
            };
            if self.whole.puts(membership)? {
                add(&mut on.lists_of, key(parts), at);
                let is_there = any(parts, |part| self.whole.stands(part))?;
                for thing in self.gives(parts, is_there)? {
                    add(&mut on.by_others, thing, (at, key(parts)));
                }
            }
        }
        Ok(self.on_lists.get_or_init(|| on))
    }

    /// Whether somebody who looks at the view is shown this datum (K66). Whether it still holds is another question.
    pub fn is_seen(&self, id: Id) -> Result<bool, Refusal> {
        if let Some(known) = self.seen.borrow().get(&id) {
            return Ok(*known);
        }
        let is_seen = match self.is_seen_near(id, 3)? {
            Some(is_seen) => is_seen,
            None => is_seen_by(&self.whole, id, |thing| self.is_in(thing))?,
        };
        self.seen.borrow_mut().insert(id, is_seen);
        Ok(is_seen)
    }

    /// The same when a few steps from saying to saying show it, and else `None`. So of all that was recorded together, one that
    /// is seen is enough to show the recording, and a circle has no answer here.
    fn is_seen_near(&self, id: Id, steps: usize) -> Result<Option<bool>, Refusal> {
        let Some(keys) = self.whole.keys(id)? else {
            return Ok(Some(false));
        };
        if self.named.borrow().contains(&id) {
            return Ok(Some(true));
        }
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
        for member in self
            .whole
            .find(membership)?
            .iter()
            .flat_map(|datum| datum.all(v::MEMBER))
        {
            if self.is_seen(member)? {
                seen.push(member);
            }
        }
        Ok(seen)
    }

    /// The things in the view, the newest first, before one. It gives each thing that the view leads to itself. Of several that
    /// were merged it gives the newest of these, so they come once. It leaves out the words of DNA, which are in every view,
    /// and each recording that is there only because it was recorded there (R1272). It looks at no more than so many that could be
    /// there.
    pub fn newest(&self, before: Option<Id>, most: usize, looking_at: usize) -> Result<Newest, Refusal> {
        let end = self.whole.dates.end();
        let end = before.map_or(end, |before| before.min(end));
        let mut walk = Walk::new(self, (end, end), Toward::Start, most, false)?;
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

    /// The first of the things that this fits, the newest first, or toward the end, beginning after one. It is asked of each thing that the view leads to
    /// itself, and of each one that can be seen in it though the view does not lead to it. Each is asked once.
    pub(super) fn newest_that(
        &self,
        from: Option<Id>,
        way: Toward,
        most: usize,
        fits: impl Fn(Id) -> Result<bool, Refusal>,
    ) -> Result<Vec<Id>, Refusal> {
        let end = self.whole.dates.end();
        let from = match way {
            Toward::Start => from.map_or(end, |from| from.min(end)),
            Toward::End => from.unwrap_or(Id::BEFORE_MINTED),
        };
        let mut walk = Walk::new(self, (from, end), way, most, true)?;
        let mut found = vec![];
        while found.len() < most {
            let Some(id) = walk.next()? else { break };
            if fits(id)? {
                found.push(id);
            }
        }
        Ok(found)
    }

    /// Whether the view leads to this thing itself, and to no newer one that it was merged with.
    fn is_the_one_given(&self, id: Id) -> Result<bool, Refusal> {
        let one = self.whole.dates.all_merged(id)?;
        let out_by = self.out_by(&one);
        let is_led_to = |id: Id| -> Result<bool, Refusal> {
            Ok(self.leads[0].parts.contains(&id) || self.is_given(&[id], &out_by, false)?)
        };
        if !is_led_to(id)? {
            return Ok(false);
        }
        for newer in one.iter().filter(|one| **one > id) {
            if self.whole.is_thing(*newer)? && is_led_to(*newer)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

/// Goes through all that can be in a view, in one direction, each once: what each view has by its entries, and what the views
/// include, also over lists.
struct Walk<'i, 'n, N: Network + ?Sized> {
    inside: &'i Inside<'n, N>,
    way: Toward,
    /// Comes right after all that is given.
    end: Id,
    streams: Vec<Stream>,
    /// The next one of each stream.
    next: BinaryHeap<Next>,
    last: Option<Id>,
}

/// The one of these that is given first is the greatest.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Next {
    Newest(Id, usize),
    Oldest(Reverse<Id>, usize),
}

/// Where the things of a stream are read.
#[derive(Clone, Copy)]
enum Origin {
    Entries(EntriesOf),
    /// What no entry brings in by itself.
    Apart,
}

/// The things of one view, or of another place, read in parts.
struct Stream {
    /// `None` for what is all read.
    from: Option<Origin>,
    /// The one that comes first last.
    read: Vec<Id>,
    after: Id,
    at_once: usize,
}

impl<'i, 'n, N: Network + ?Sized> Walk<'i, 'n, N> {
    /// Begins after `from`, and gives nothing from `end` on. `with_apart` takes in what no entry brings in by itself.
    fn new(
        inside: &'i Inside<'n, N>,
        (from, end): (Id, Id),
        way: Toward,
        most: usize,
        with_apart: bool,
    ) -> Result<Self, Refusal> {
        let on_lists = inside.on_lists()?;
        let told = inside.leads[0].parts.iter().chain(inside.given.keys());
        let told = told.chain(on_lists.ever.keys()).chain(on_lists.by_others.keys());
        let is_ahead =
            |id: &&Id| **id < end && (way == Toward::Start || **id > from) && (way == Toward::End || **id < from);
        let mut told: Vec<Id> = told.filter(|id| !id.is_vocabulary() && is_ahead(id)).copied().collect();
        told.sort_unstable();
        if way == Toward::End {
            told.reverse();
        }
        // Few of the first ones of many views are among the newest of all.
        let at_once = (most / inside.views.len()).clamp(1, 32);
        let mut streams = vec![Stream {
            from: None,
            read: told,
            after: from,
            at_once,
        }];
        let origins = inside.views.keys().map(|view| Origin::Entries(*view));
        streams.extend(origins.chain(with_apart.then_some(Origin::Apart)).map(|origin| Stream {
            from: Some(origin),
            read: vec![],
            after: from,
            at_once,
        }));
        let mut walk = Walk {
            inside,
            way,
            end,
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
        if let (true, Some(from)) = (stream.read.is_empty(), stream.from) {
            let network = self.inside.whole.dates.network();
            stream.read = match from {
                Origin::Entries(of) => {
                    network.newest_in(of, self.inside.at.for_history, stream.after, self.way, stream.at_once)?
                }
                Origin::Apart => network.newest_apart(stream.after, self.way, stream.at_once)?,
            };
            stream.read.reverse();
            match stream.read.first() {
                Some(last) if stream.read.len() == stream.at_once => stream.after = *last,
                _ => stream.from = None,
            }
            stream.at_once = (stream.at_once * 4).min(AT_ONCE);
        }
        if let Some(next) = stream.read.pop() {
            self.next.push(match self.way {
                Toward::Start => Next::Newest(next, at),
                Toward::End => Next::Oldest(Reverse(next), at),
            });
        }
        Ok(())
    }

    fn next(&mut self) -> Result<Option<Id>, Refusal> {
        while let Some(Next::Newest(id, at) | Next::Oldest(Reverse(id), at)) = self.next.pop() {
            if id >= self.end {
                return Ok(None);
            }
            self.go_on(at)?;
            // What a view speaks of can be a saying, and that is in no view.
            if self.last != Some(id) && (at > 0 || self.inside.whole.is_thing(id)?) {
                self.last = Some(id);
                return Ok(Some(id));
            }
        }
        Ok(None)
    }
}
