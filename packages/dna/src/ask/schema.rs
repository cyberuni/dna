//! What a view says of how it reads. Each part is a datum attached to the view.

use super::{Network, Reader, Refusal};
use crate::datum::{vocabulary as v, Content, Datum, Id};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Schema {
    rules: HashMap<Id, HashSet<Id>>,
    edits: HashMap<Id, HashSet<Id>>,
    pub may_drop: HashSet<Id>,
}

/// The rule of a field for which the schema names none that can be used (R216). A message mentions several people,
/// and waits for them, each by a fact of its own. So none of these ends another or disagrees with it (D119, D120).
fn default_rule(field: Id) -> Id {
    match field {
        v::MENTIONS | v::AWAITS => v::EVERY,
        _ => v::CURRENT,
    }
}

impl Schema {
    /// What holds of what was said of the view, whoever said it (R18). `reader` takes in the whole store.
    pub(super) fn read<N: Network + ?Sized>(reader: &Reader<'_, N>, view: Id) -> Result<Schema, Refusal> {
        let mut schema = Schema::default();
        for part in reader.attached(view, v::VIEW)? {
            let part = reader.held(part)?;
            // Of a view that includes thousands, only these parts are asked whether they still hold.
            let is_of_schema = [v::READS, v::EDITS_AS, v::MAY_DROP]
                .iter()
                .any(|role| part.one(*role).is_some());
            if !is_of_schema || part.one(v::VIEW) != Some(view) || !reader.stands(part.id)? {
                continue;
            }
            schema.may_drop.extend(part.all(v::MAY_DROP));
            for field in part.all(v::READS) {
                schema.rules.entry(field).or_default().extend(part.all(v::BY_RULE));
            }
            for field in part.all(v::FIELD) {
                schema.edits.entry(field).or_default().extend(part.all(v::EDITS_AS));
            }
        }
        Ok(schema)
    }

    /// The rule a field is read by, and whether the schema gave one that could not be used (R220).
    pub fn rule(&self, field: Id) -> (Id, bool) {
        match self
            .rules
            .get(&field)
            .map(|rules| rules.iter().copied().collect::<Vec<_>>())
            .as_deref()
        {
            None | Some([]) => (default_rule(field), false),
            Some([rule @ (v::CURRENT | v::EVERY | v::SUM)]) => (*rule, false),
            Some(_) => (default_rule(field), true),
        }
    }

    /// The fields with a rule of their own, each with all that are given for it. More than one cannot be used (R220).
    pub fn rules(&self) -> Vec<(Id, Vec<Id>)> {
        in_order(&self.rules)
    }

    /// What an edit of a field means, for each field of which the view says it.
    pub fn edits(&self) -> Vec<(Id, Vec<Id>)> {
        in_order(&self.edits)
    }

    /// Whether the view sets a rule for a field, also one that cannot be used.
    pub fn sets_rule(&self, field: Id) -> bool {
        self.rules.get(&field).is_some_and(|rules| !rules.is_empty())
    }

    /// What an ordinary edit of a field means, when the schema says one thing.
    pub fn edit_means(&self, field: Id) -> Option<Id> {
        let meanings = self.edits.get(&field)?;
        meanings.iter().copied().next().filter(|_| meanings.len() == 1)
    }
}

fn in_order(all: &HashMap<Id, HashSet<Id>>) -> Vec<(Id, Vec<Id>)> {
    let sorted = |all: &HashSet<Id>| {
        let mut all: Vec<Id> = all.iter().copied().collect();
        all.sort_unstable();
        all
    };
    let mut all: Vec<_> = all.iter().map(|(field, said)| (*field, sorted(said))).collect();
    all.sort_unstable();
    all
}

/// The view that a typing makes one, by the last recording of an older DNA. It does so in the capture that recorded the view
/// itself, or when an older DNA recorded it (R1275). It stays so whatever becomes of the typing.
pub fn view_made_by<N: Network + ?Sized>(network: &N, typing: &Datum) -> Result<Option<Id>, Refusal> {
    let Some(view) = typing.one(v::TYPED).filter(|_| typing.connects(Some(v::TYPE), v::VIEW)) else {
        return Ok(None);
    };
    let recorded_by = |id: Id| Ok::<_, Refusal>(network.recording(id)?.map(|recording| recording.id));
    let is_one = network.last_before_views()?.is_some_and(|last| typing.id <= last)
        || recorded_by(view)? == recorded_by(typing.id)?;
    Ok(is_one.then_some(view))
}

/// Whether a datum is a view, as recorded before `end`.
pub fn is_view<N: Network + ?Sized>(network: &N, id: Id, end: Id) -> Result<bool, Refusal> {
    if id == v::ERASURES {
        return Ok(true);
    }
    for (_, typing) in network.attached(id, Some(v::TYPED))? {
        if typing < end {
            if let Some(typing) = network.find(typing)? {
                if view_made_by(network, &typing)? == Some(id) {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

/// The text of a view.
pub fn name_of_view<N: Network + ?Sized>(network: &N, view: Id) -> Result<Option<String>, Refusal> {
    Ok(match network.find(view)?.and_then(|datum| datum.content().cloned()) {
        Some(Content::Text(text)) => Some(text),
        _ => None,
    })
}
