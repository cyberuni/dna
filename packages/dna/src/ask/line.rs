//! Which fact of a line of values ends which (R213). A line can hold any number of facts, so what ends one is looked up
//! and not looked for among all the others.

use super::{reader::Span, Network, Reader, Refusal};
use crate::datum::{vocabulary as v, Id};
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
    rc::Rc,
};

/// The facts that some were added beside, by the first fact of the chain that each of them stands in.
pub(super) type Beside = HashMap<Id, Vec<Id>>;

/// Where a fact stands among those of its line, which says what ends what by R213.
#[derive(Clone, Debug)]
pub(super) struct Place {
    pub id: Id,
    /// The fact that stands in the chain of what was replaced which this place has, or `None` when it replaced nothing
    /// and is not recorded yet.
    pub of: Option<Id>,
    /// The first fact of that chain. Two chains that share a fact share the first one too, as each fact is read as one
    /// that replaced one other.
    pub first: Id,
    /// What it, or what it replaced, was added beside.
    pub beside: Rc<Beside>,
    pub captures: [Id; 2],
    pub order: (i64, Id),
    /// The first one recorded that took its place from no later than its own start, though it would have ended that one.
    pub overtaken_by: Option<Id>,
}

impl Place {
    /// Whether it never held, as what was recorded after that knows.
    fn is_overtaken_for(&self, earlier: &Place) -> bool {
        self.overtaken_by.is_some_and(|by| earlier.order.1 >= by)
    }

    /// One capture gives no order in time to facts that start together.
    fn is_together_with(&self, other: &Place, nth: usize) -> bool {
        self.order.0 == other.order.0 && self.captures[nth] == other.captures[nth]
    }
}

/// What a run of neighbors has in common, so that all of them end a fact or none does.
#[derive(Clone, Copy)]
enum Alike {
    First,
    /// They start together, and the first or the second of their captures is one.
    Capture(usize),
}

const RUNS: [Alike; 3] = [Alike::First, Alike::Capture(0), Alike::Capture(1)];

impl Alike {
    fn is_so(self, one: &Place, other: &Place) -> bool {
        match self {
            Alike::First => one.first == other.first,
            Alike::Capture(nth) => one.is_together_with(other, nth),
        }
    }
}

/// The facts of one line in their order, with what lets a search pass over many at once.
struct Line {
    places: Vec<Place>,
    /// For each place, the run of neighbors that are alike in each of the ways of `RUNS`.
    runs: [Vec<Range<usize>>; 3],
    /// A tree over `overtaken_by`, where each part holds the last one of its half. Empty when nothing was overtaken.
    until: Vec<Id>,
}

/// The lines of a field, and where each fact stands in them. Those that were removed before they started are in none.
#[derive(Default)]
pub(super) struct Lines {
    lines: Vec<Line>,
    at: HashMap<Id, (usize, usize)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Which {
    Nearest,
    Last,
}

impl Line {
    fn of(mut places: Vec<Place>) -> Line {
        // Of two that are alike in all of this, the first one recorded counts as the later one.
        places.sort_by_key(|place| (place.order, std::cmp::Reverse(place.id)));
        let runs = RUNS.map(|alike| {
            let mut runs = Vec::with_capacity(places.len());
            for run in places.chunk_by(|one, other| alike.is_so(one, other)) {
                let from = runs.len();
                runs.extend(std::iter::repeat_n(from..from + run.len(), run.len()));
            }
            runs
        });
        let mut until = vec![];
        if places.iter().any(|place| place.overtaken_by.is_some()) {
            let leaves = places.len().next_power_of_two();
            until = vec![Id::BEFORE_MINTED; 2 * leaves];
            for (at, place) in places.iter().enumerate() {
                until[leaves + at] = place.overtaken_by.unwrap_or(Id::AFTER_ALL);
            }
            for at in (1..leaves).rev() {
                until[at] = until[2 * at].max(until[2 * at + 1]);
            }
        }
        Line { places, runs, until }
    }

    /// The first place in this part, from the side that is asked for, that was not overtaken before `first` was recorded.
    fn not_overtaken(&self, part: Range<usize>, first: Id, which: Which) -> Option<usize> {
        if part.is_empty() || self.until.is_empty() {
            return match which {
                Which::Nearest => part.clone().next(),
                Which::Last => part.clone().next_back(),
            };
        }
        let leaves = self.until.len() / 2;
        // The nodes that are still to be looked at, the next one last, each with how many places it covers.
        let mut open = vec![(1, 0..leaves)];
        while let Some((node, covers)) = open.pop() {
            if covers.end <= part.start || covers.start >= part.end || self.until[node] <= first {
                continue;
            }
            if covers.len() == 1 {
                return Some(covers.start);
            }
            let middle = covers.start + covers.len() / 2;
            let halves = [(2 * node, covers.start..middle), (2 * node + 1, middle..covers.end)];
            match which {
                Which::Nearest => open.extend(halves.into_iter().rev()),
                Which::Last => open.extend(halves),
            }
        }
        None
    }
}

impl<N: Network + ?Sized> Reader<'_, N> {
    /// The lines of these facts of one field.
    pub(super) fn lines_of(&self, placed: &[(Id, Span)], scope: Option<Id>) -> Result<Lines, Refusal> {
        let mut lines = Lines::default();
        if placed.len() < 2 {
            return Ok(lines);
        }
        let mut places: HashMap<(Option<Id>, Option<Id>), Vec<Place>> = HashMap::new();
        for (id, span) in placed {
            // What was cancelled before it started ends nothing, and is not there to be ended.
            if !self.never_started(*id, scope, *span)? {
                let line = (self.taken(*id)?.source, self.line_of_values(*id)?);
                places
                    .entry(line)
                    .or_default()
                    .push(self.place_in_line(*id, scope, *span)?);
            }
        }
        for places in places.into_values().filter(|places| places.len() > 1) {
            let line = Line::of(places);
            let nth = lines.lines.len();
            lines
                .at
                .extend(line.places.iter().enumerate().map(|(at, place)| (place.id, (nth, at))));
            lines.lines.push(line);
        }
        Ok(lines)
    }

    /// A later fact of the same source and the same line that has ended this one by then, with its start.
    pub(super) fn ended_in(&self, lines: &Lines, id: Id, at: i64, which: Which) -> Result<Option<(Id, i64)>, Refusal> {
        let Some((nth, place)) = lines.at.get(&id) else {
            return Ok(None);
        };
        let line = &lines.lines[*nth];
        let earlier = &line.places[*place];
        let mut part = line.places.partition_point(|one| one.order <= earlier.order)
            ..line.places.partition_point(|one| one.order.0 <= at);
        while let Some(next) = line.not_overtaken(part.clone(), earlier.order.1, which) {
            let later = &line.places[next];
            if self.comes_after(later, earlier)? {
                return Ok(Some((later.id, later.order.0)));
            }
            let alike = (0..RUNS.len()).filter(|run| RUNS[*run].is_so(later, earlier));
            let runs = alike.map(|run| line.runs[run][next].clone());
            match which {
                Which::Nearest => part.start = runs.map(|run| run.end).max().unwrap_or(next + 1),
                Which::Last => part.end = runs.map(|run| run.start).min().unwrap_or(next),
            }
        }
        Ok(None)
    }

    pub(super) fn ends(&self, later: &Place, earlier: &Place) -> Result<bool, Refusal> {
        Ok(!later.is_overtaken_for(earlier) && self.comes_after(later, earlier)?)
    }

    /// Whether it ends that one, unless something overtook it.
    pub(super) fn comes_after(&self, later: &Place, earlier: &Place) -> Result<bool, Refusal> {
        Ok(later.order > earlier.order
            && !later.is_together_with(earlier, 0)
            && !later.is_together_with(earlier, 1)
            && later.first != earlier.first
            && !self.is_beside(later, earlier)?
            && !self.is_beside(earlier, later)?)
    }

    /// Whether one, or what it replaced, was added beside the other, or beside what that one replaced.
    fn is_beside(&self, one: &Place, other: &Place) -> Result<bool, Refusal> {
        if let (Some(of), Some(beside)) = (other.of, one.beside.get(&other.first)) {
            for beside in beside {
                if self.has_replaced(of, *beside)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    pub(super) fn place_in_line(&self, id: Id, scope: Option<Id>, span: Span) -> Result<Place, Refusal> {
        let capture = |id| Ok::<_, Refusal>(self.recording(id)?.map_or(id, |recording| recording.id));
        let first = self.taken(id)?.first;
        let mut overtaken_by: Option<Id> = None;
        for (by, _) in self.followers(id, scope, span.starts, usize::MAX)? {
            for one in self.chain_where(by, |taken| taken.beside)? {
                let mut is_so = false;
                let beside: Vec<Id> = self.held(one)?.all(v::ADDED_BESIDE).collect();
                for beside in self.with_passed_over(&beside)? {
                    is_so = is_so || self.has_replaced(id, beside)?;
                }
                if is_so {
                    overtaken_by = Some(overtaken_by.map_or(one, |known| known.min(one)));
                }
            }
        }
        Ok(Place {
            id,
            of: Some(id),
            first,
            overtaken_by,
            beside: self.added_beside(id)?,
            captures: [capture(id)?, capture(first)?],
            order: (span.starts, first),
        })
    }

    fn added_beside(&self, id: Id) -> Result<Rc<Beside>, Refusal> {
        // Those that replaced one fact without a word of this share what that one has.
        let Some(from) = self.taken(id)?.beside else {
            return Ok(Rc::default());
        };
        if let Some(known) = self.beside.borrow().get(&from) {
            return Ok(known.clone());
        }
        let (mut beside, mut seen) = (Beside::new(), HashSet::new());
        for one in self.chain_where(from, |taken| taken.beside)? {
            let all: Vec<Id> = self.held(one)?.all(v::ADDED_BESIDE).collect();
            for to in self.with_passed_over(&all)? {
                if seen.insert(to) {
                    beside.entry(self.taken(to)?.first).or_default().push(to);
                }
            }
        }
        let beside = Rc::new(beside);
        self.beside.borrow_mut().insert(from, beside.clone());
        Ok(beside)
    }
}
