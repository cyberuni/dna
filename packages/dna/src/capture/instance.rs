//! Setting up an instance: a way of using DNA, with a schema made of datums.

use super::{Capture, CaptureRefusal, Meaning, NewDatum, Ref};
use crate::{
    ask::{person, Network, Refusal},
    datum::{vocabulary as v, Content, Id},
};

/// A person or program that the store holds, or a new one with this name.
#[derive(Clone, Debug, PartialEq)]
pub enum Who {
    Held(Id),
    Named(String),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct NewInstance {
    pub name: String,
    pub by: Option<Who>,
    pub voices: Vec<Who>,
    pub reads: Vec<(Id, Id)>,
    pub edits: Vec<(Id, Meaning)>,
    pub may_drop: Vec<Id>,
    pub may_erase: Vec<Who>,
}

impl NewInstance {
    /// The capture that sets the instance up. The instance is its first datum.
    pub fn capture<N: Network + ?Sized>(&self, network: &N) -> Result<Capture, CaptureRefusal> {
        let by = self.by.as_ref().ok_or(CaptureRefusal::NoAuthor)?;
        if self.voices.is_empty() {
            return Err(CaptureRefusal::NoVoice);
        }
        for who in [by].into_iter().chain(&self.voices).chain(&self.may_erase) {
            if let Who::Held(id) = who {
                person(*id)?;
            }
        }
        for instance in instances(network)? {
            let datum = network.find(instance)?;
            if datum.is_some_and(|datum| datum.content() == Some(&Content::Text(self.name.clone()))) {
                return Err(CaptureRefusal::NameInUse(instance));
            }
        }
        let mut datums = vec![NewDatum::saying(self.name.as_str())];
        datums.push(NewDatum::new().link(v::TYPED, Ref::New(0)).link(v::TYPE, v::INSTANCE));
        let mut named: Vec<(String, Ref)> = vec![];
        let mut who = |who: &Who, datums: &mut Vec<NewDatum>| match who {
            Who::Held(id) => Ref::Held(*id),
            Who::Named(name) => match named.iter().find(|(known, _)| known == name) {
                Some((_, known)) => *known,
                None => {
                    let new = Ref::New(datums.len());
                    datums.push(NewDatum::saying(name.as_str()));
                    named.push((name.clone(), new));
                    new
                }
            },
        };
        let by = who(by, &mut datums);
        let part = || NewDatum::new().link(v::INSTANCE, Ref::New(0));
        for voice in &self.voices {
            let voice = who(voice, &mut datums);
            datums.push(part().link(v::VOICE, voice));
        }
        for eraser in &self.may_erase {
            let eraser = who(eraser, &mut datums);
            datums.push(part().link(v::MAY_ERASE, eraser));
        }
        for (field, rule) in &self.reads {
            datums.push(part().link(v::READS, *field).link(v::BY_RULE, *rule));
        }
        for (field, meaning) in &self.edits {
            let meaning = match meaning {
                Meaning::Happened => v::HAPPENED,
                Meaning::RecordedWrongly => v::RECORDED_WRONGLY,
            };
            datums.push(part().link(v::FIELD, *field).link(v::EDITS_AS, meaning));
        }
        for field in &self.may_drop {
            datums.push(part().link(v::MAY_DROP, *field));
        }
        Ok(Capture {
            datums,
            by: Some(by),
            from: None,
            why: None,
            unless: vec![],
        })
    }
}

/// Every instance of the store, the first one set up first.
pub fn instances<N: Network + ?Sized>(network: &N) -> Result<Vec<Id>, Refusal> {
    let mut found = vec![];
    for (_, id) in network.attached(v::INSTANCE, Some(v::TYPE))? {
        found.extend(network.find(id)?.and_then(|datum| datum.one(v::TYPED)));
    }
    Ok(found)
}

/// The person who runs the store: the author of the first instance (R20).
pub fn runner<N: Network + ?Sized>(network: &N) -> Result<Option<Id>, Refusal> {
    match instances(network)?.first() {
        Some(first) => Ok(network.recording(*first)?.map(|recording| recording.by)),
        None => Ok(None),
    }
}
