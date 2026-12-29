//! What a view includes, seen from the other side: of what kind it is, and which views include it.

use super::{
    inside::{as_it_is_now, reached_from, Keys, Whole},
    is_view,
    within::{AsOf, Inside},
    Network, Reader, Refusal, Settings,
};
use crate::datum::{vocabulary as v, Id};
use std::collections::{BTreeSet, HashMap};

/// What something is that a view includes or takes out (views#R1180).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KindInView {
    View,
    /// Something is on it.
    List,
    /// It says something of something else, such as a fact (K63).
    Saying,
    Thing,
}

impl KindInView {
    pub fn text(self) -> &'static str {
        match self {
            KindInView::View => "view",
            KindInView::List => "list",
            KindInView::Saying => "saying",
            KindInView::Thing => "thing",
        }
    }
}

impl<N: Network + ?Sized> Reader<'_, N> {
    /// All that is one with a datum at this moment (K69).
    pub fn one_with(&self, id: Id) -> Result<BTreeSet<Id>, Refusal> {
        as_it_is_now(&AsOf::new(self.of_everybody()?, vec![]), id)
    }
}

/// The views that include something, for questions about many things at the present. It reads each view once.
pub struct Including<'n, N: Network + ?Sized> {
    network: &'n N,
    now: i64,
    whole: AsOf<'n, N>,
    /// What each view includes by its last word.
    of_view: HashMap<Id, BTreeSet<Id>>,
}

impl<'n, N: Network + ?Sized> Including<'n, N> {
    pub fn new(network: &'n N, now: i64) -> Result<Self, Refusal> {
        let whole = AsOf::new(Reader::new(network, &Settings::of_all(now))?, vec![]);
        Ok(Including {
            network,
            now,
            whole,
            of_view: HashMap::new(),
        })
    }

    pub fn kind(&self, id: Id) -> Result<KindInView, Refusal> {
        let parts = as_it_is_now(&self.whole, id)?;
        for part in &parts {
            if is_view(self.network, *part, Id::AFTER_ALL)? {
                return Ok(KindInView::View);
            }
        }
        for part in &parts {
            if !self.whole.members(*part)?.is_empty() || self.whole.is_said_to_be_a_list(*part)? {
                return Ok(KindInView::List);
            }
        }
        let is_saying = self.whole.find(id)?.is_some_and(|datum| Keys::of(&datum).is_saying());
        Ok(if is_saying {
            KindInView::Saying
        } else {
            KindInView::Thing
        })
    }

    /// Each view, also a removed one, that includes this by its last word (K72).
    pub fn views_with(&mut self, id: Id) -> Result<BTreeSet<Id>, Refusal> {
        let (mut naming, mut found) = (BTreeSet::new(), BTreeSet::new());
        for part in as_it_is_now(&self.whole, id)? {
            naming.extend(
                self.network
                    .attached(part, Some(v::INCLUDES))?
                    .into_iter()
                    .map(|(_, id)| id),
            );
        }
        for view in self.named_by(&naming)? {
            if !self.of_view.contains_key(&view) {
                let reader = Reader::new(self.network, &Settings::of(view, self.now))?;
                let words = reader.sees()?.map(Inside::last_words).transpose()?.unwrap_or_default();
                let mut all = BTreeSet::new();
                for (one, _) in words.into_iter().filter(|(_, includes)| *includes) {
                    all.extend(as_it_is_now(&self.whole, one)?);
                }
                self.of_view.insert(view, all);
            }
            if self.of_view[&view].contains(&id) {
                found.insert(view);
            }
        }
        Ok(found)
    }

    /// The views that these, or what took their place, say something of.
    fn named_by(&self, naming: &BTreeSet<Id>) -> Result<BTreeSet<Id>, Refusal> {
        let mut views = BTreeSet::new();
        for entry in reached_from(naming, |id| self.whole.replaced_by(id))? {
            // What a correction does not say itself, it says as the one before it does.
            for id in reached_from(&BTreeSet::from([entry]), |id| {
                Ok(self
                    .whole
                    .find(id)?
                    .iter()
                    .flat_map(|datum| datum.all(v::REPLACES))
                    .collect())
            })? {
                for view in self.whole.find(id)?.iter().flat_map(|datum| datum.all(v::VIEW)) {
                    views.extend(as_it_is_now(&self.whole, view)?);
                }
            }
        }
        let mut found = BTreeSet::new();
        for view in views {
            if view != v::ERASURES && is_view(self.network, view, Id::AFTER_ALL)? {
                found.insert(view);
            }
        }
        Ok(found)
    }
}
