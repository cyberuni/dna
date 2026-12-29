//! The network as it would be with one more removal, which nobody recorded. So what a removal would change is read as
//! everything else is, and what is told before is what is so afterwards (capture#R1342).

use crate::{
    ask::{inside::EntriesOf, Is, Linking, Network, Place, Proposed, Refusal, Telling, Toward, Which, Words},
    capture::as_datum,
    datum::{vocabulary as v, Body, Content, Datum, Id, Link, Recording},
};
use std::collections::{BTreeSet, HashSet};

/// A removal that names each of these in the roles `removes` and `withdraws`, as the newest that was recorded.
pub struct AsIf<'n, N: Network + ?Sized> {
    network: &'n N,
    removal: Id,
    recording: Recording,
    named: HashSet<Id>,
}

impl<'n, N: Network + ?Sized> AsIf<'n, N> {
    pub fn removed(network: &'n N, by: Id, now: i64, named: HashSet<Id>) -> Result<Self, Refusal> {
        let last = network.last()?;
        let removal = last.as_ref().map_or(Id::FIRST_MINTED, |last| last.id.later(1));
        Ok(AsIf {
            network,
            removal,
            recording: Recording {
                id: removal.later(1),
                at: last.map_or(now, |last| now.max(last.at + 1)),
                by,
                from: None,
                why: None,
                view: None,
            },
            named,
        })
    }

    pub fn removal(&self) -> Id {
        self.removal
    }

    pub fn names(&self, id: Id) -> bool {
        self.named.contains(&id)
    }

    /// In which of the asked roles the removal connects something, in the order of the roles.
    fn roles_to(&self, to: Id, role: Option<Id>) -> Vec<Id> {
        let is_start = |role: Id| role == v::STARTS_AT && to == self.recording.id;
        let names = |role: Id| [v::REMOVES, v::WITHDRAWS].contains(&role) && self.named.contains(&to);
        let mut roles = [v::REMOVES, v::WITHDRAWS, v::STARTS_AT];
        roles.sort_unstable();
        let asked = roles.into_iter().filter(|one| role.is_none_or(|role| role == *one));
        asked.filter(|role| names(*role) || is_start(*role)).collect()
    }

    fn connects_all(&self, named: &[(Option<Id>, Id)]) -> bool {
        !named.is_empty() && named.iter().all(|(role, to)| !self.roles_to(*to, *role).is_empty())
    }

    fn as_datum(&self) -> Datum {
        let mut named: Vec<Id> = self.named.iter().copied().collect();
        named.sort_unstable();
        let both = |to: Id| [v::REMOVES, v::WITHDRAWS].map(|role| Link { role, to });
        let mut links: Vec<Link> = named.into_iter().flat_map(both).collect();
        links.push(Link {
            role: v::STARTS_AT,
            to: self.recording.id,
        });
        Datum {
            id: self.removal,
            body: Body::Held(None),
            links,
        }
    }
}

impl<N: Network + ?Sized> Network for AsIf<'_, N> {
    fn find(&self, id: Id) -> Result<Option<Datum>, Refusal> {
        if id == self.removal {
            return Ok(Some(self.as_datum()));
        }
        if id == self.recording.id {
            return Ok(Some(as_datum(&self.recording, [self.removal].into_iter())));
        }
        self.network.find(id)
    }

    fn attached(&self, to: Id, role: Option<Id>) -> Result<Vec<(Id, Id)>, Refusal> {
        let mut found = match to >= self.removal {
            true => vec![],
            false => self.network.attached(to, role)?,
        };
        found.extend(self.roles_to(to, role).into_iter().map(|role| (role, self.removal)));
        if to == self.removal && role.is_none_or(|role| role == v::RECORDED) {
            found.push((v::RECORDED, self.recording.id));
        }
        Ok(found)
    }

    fn go_through_views(&self, is_enough: &mut dyn FnMut(Id) -> Result<bool, Refusal>) -> Result<(), Refusal> {
        self.network.go_through_views(is_enough)
    }

    fn view_called(&self, text: &str) -> Result<Option<Id>, Refusal> {
        self.network.view_called(text)
    }

    fn roles(&self, to: Id) -> Result<Vec<Id>, Refusal> {
        let mut roles = match to >= self.removal {
            true => vec![],
            false => self.network.roles(to)?,
        };
        roles.extend(self.roles_to(to, None));
        roles.sort_unstable();
        roles.dedup();
        Ok(roles)
    }

    fn fields_about(&self, thing: Id) -> Result<Vec<Id>, Refusal> {
        self.network.fields_about(thing)
    }

    fn together(&self, named: &[(Option<Id>, Id)]) -> Result<Vec<Id>, Refusal> {
        let mut found = self.network.together(named)?;
        found.extend(self.connects_all(named).then_some(self.removal));
        Ok(found)
    }

    fn together_part(
        &self,
        named: &[(Option<Id>, Id)],
        after: Option<Id>,
        way: Toward,
        most: usize,
        which: Option<Which>,
    ) -> Result<Vec<Id>, Refusal> {
        let mut found = self.network.together_part(named, after, way, most, which)?;
        found.extend(self.connects_all(named).then_some(self.removal));
        found.sort_unstable();
        way.part(found, after, most, Id::cmp)
    }

    fn placed(&self, set: Id, after: Option<Place>, way: Toward, most: usize) -> Result<Vec<Place>, Refusal> {
        self.network.placed(set, after, way, most)
    }

    fn derivations(&self, after: Option<Id>, way: Toward, most: usize) -> Result<Vec<Id>, Refusal> {
        self.network.derivations(after, way, most)
    }

    fn removals(&self, before: Option<Id>, most: usize) -> Result<Vec<Id>, Refusal> {
        let mut found = self.network.removals(before, most)?;
        if before.is_none_or(|before| self.removal < before) {
            found.insert(0, self.removal);
            found.truncate(most);
        }
        Ok(found)
    }

    fn sets(&self) -> Result<Vec<Id>, Refusal> {
        self.network.sets()
    }

    fn newest_memberships(&self, after: Option<(Id, Id)>, most: usize) -> Result<Vec<(Id, Id)>, Refusal> {
        self.network.newest_memberships(after, most)
    }

    fn recording(&self, id: Id) -> Result<Option<Recording>, Refusal> {
        match id == self.removal || id == self.recording.id {
            true => Ok(Some(self.recording.clone())),
            false => self.network.recording(id),
        }
    }

    fn recordings_by(&self, by: &[Id], before: Option<Id>, most: usize) -> Result<Vec<(Recording, Id)>, Refusal> {
        self.network.recordings_by(by, before, most)
    }

    fn last(&self) -> Result<Option<Recording>, Refusal> {
        Ok(Some(self.recording.clone()))
    }

    fn last_until(&self, at: i64) -> Result<Option<Recording>, Refusal> {
        match at >= self.recording.at {
            true => self.last(),
            false => self.network.last_until(at),
        }
    }

    fn saying(&self, field: Id, text: &str) -> Result<Vec<Id>, Refusal> {
        self.network.saying(field, text)
    }

    fn all_aliases(&self) -> Result<Vec<Id>, Refusal> {
        self.network.all_aliases()
    }

    fn aliases(&self, text: &str) -> Result<Vec<Id>, Refusal> {
        self.network.aliases(text)
    }

    fn aliases_in_any_case(&self, text: &str) -> Result<Vec<Id>, Refusal> {
        self.network.aliases_in_any_case(text)
    }

    fn saying_in_any_case(&self, field: Id, text: &str) -> Result<Vec<Id>, Refusal> {
        self.network.saying_in_any_case(field, text)
    }

    fn holding(&self, words: &Words, after: Option<Id>, way: Toward, most: usize) -> Result<Vec<Proposed>, Refusal> {
        self.network.holding(words, after, way, most)
    }

    fn amounting(&self, number: &Content, before: Id, most: usize) -> Result<Vec<Id>, Refusal> {
        self.network.amounting(number, before, most)
    }

    /// What the removal names is plain no more, and neither is what such a one followed or replaced.
    fn linking(&self, to: Id, role: Id, most: usize, which: Option<Which>) -> Result<(Vec<Linking>, bool), Refusal> {
        let (mut found, is_all) = self.network.linking(to, role, most, which)?;
        for one in &mut found {
            one.is_plain = false;
        }
        Ok((found, is_all))
    }

    fn stating(&self, field: Id, is: &Is, before: Id, most: usize) -> Result<Vec<Proposed>, Refusal> {
        self.network.stating(field, is, before, most)
    }

    fn recorded_by(&self, by: &[Id], before: Id, most: usize) -> Result<Vec<Id>, Refusal> {
        self.network.recorded_by(by, before, most)
    }

    fn telling(&self, datums: &[Proposed]) -> Result<Vec<Telling>, Refusal> {
        Ok(vec![Telling::default(); datums.len()])
    }

    fn newest_for_themselves(&self, from: Option<Id>, way: Toward, most: usize) -> Result<Vec<Id>, Refusal> {
        self.network.newest_for_themselves(from, way, most)
    }

    fn newest_apart(&self, from: Id, way: Toward, most: usize) -> Result<Vec<Id>, Refusal> {
        self.network.newest_apart(from, way, most)
    }

    fn fields(&self) -> Result<Vec<Id>, Refusal> {
        self.network.fields()
    }

    fn last_before_views(&self) -> Result<Option<Id>, Refusal> {
        self.network.last_before_views()
    }

    fn included_before(&self, view: Id, at: Id) -> Result<Vec<Id>, Refusal> {
        self.network.included_before(view, at)
    }

    fn without_effect(&self, view: Id) -> Result<Vec<Id>, Refusal> {
        self.network.without_effect(view)
    }

    fn entries_of(&self, recording: &Recording) -> Result<Option<EntriesOf>, Refusal> {
        self.network.entries_of(recording)
    }

    fn sources(
        &self,
        of: EntriesOf,
        thing: Id,
        for_history: bool,
        before: Id,
        most: usize,
    ) -> Result<Vec<Id>, Refusal> {
        self.network.sources(of, thing, for_history, before, most)
    }

    fn brought_into(&self, thing: Id, most: usize) -> Result<Vec<EntriesOf>, Refusal> {
        self.network.brought_into(thing, most)
    }

    fn newest_in(
        &self,
        of: EntriesOf,
        for_history: bool,
        from: Id,
        way: Toward,
        most: usize,
    ) -> Result<Vec<Id>, Refusal> {
        self.network.newest_in(of, for_history, from, way, most)
    }

    fn ever_on(&self, list: Id) -> Result<Vec<(Id, Id)>, Refusal> {
        self.network.ever_on(list)
    }

    fn which_stand_alone(&self, ids: &BTreeSet<Id>) -> Result<HashSet<Id>, Refusal> {
        self.network.which_stand_alone(ids)
    }

    fn dropped(&self, after: Option<Id>, most: usize) -> Result<Vec<Id>, Refusal> {
        self.network.dropped(after, most)
    }
}
