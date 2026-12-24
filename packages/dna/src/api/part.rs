//! Where the next part of a long list goes on, as a text that only its own question can use again (R274).

use super::{
    names::{word, Names},
    request::AskedPart,
    Failure,
};
use crate::{
    ask::{Place, Settings, Toward},
    datum::{vocabulary as v, Id, Kind},
};
use std::fmt::Debug;
use std::num::NonZeroUsize;

/// How many are given at once when the request does not say.
const MOST: usize = 100;

pub struct Part {
    pub toward: Toward,
    pub most: usize,
    /// The scope and the last one given, when this goes on from an earlier part.
    pub after: Option<After>,
    question: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct After {
    pub scope: Option<Id>,
    pub place: Place,
    pub datum: Id,
}

impl Part {
    /// `question` is what the list is of. It is part of what a continuation is checked against.
    pub fn of(
        names: &Names<'_>,
        settings: &Settings,
        question: impl Debug,
        asked: &AskedPart,
    ) -> Result<Self, Failure> {
        // The present moves on between two parts, and is no setting.
        let settings = Settings {
            now: 0,
            ..settings.clone()
        };
        let question = format!("{} {question:?} {settings:?}", names.mark());
        let mut part = Part {
            toward: Toward::End,
            most: asked.most.map_or(MOST, NonZeroUsize::get),
            after: None,
            question,
        };
        match asked.from.as_deref() {
            None | Some("first") => {}
            Some("last") => part.toward = Toward::Start,
            Some(text) => {
                let (toward, after) = read(text)
                    .filter(|(toward, after)| part.text(*toward, after) == text)
                    .ok_or_else(|| Failure::new("another-question", "the part does not go on from this question"))?;
                (part.toward, part.after) = (toward, Some(after));
            }
        }
        Ok(part)
    }

    /// Whether this part is of the list for a scope. One that goes on is of a single scope.
    pub fn is_of(&self, scope: Option<Id>) -> bool {
        self.after.is_none_or(|after| after.scope == scope)
    }

    pub fn next(&self, after: &After) -> String {
        self.text(self.toward, after)
    }

    fn text(&self, toward: Toward, after: &After) -> String {
        let After { scope, place, datum } = after;
        let toward = if toward == Toward::End { 'e' } else { 's' };
        let scope = scope.map_or(String::new(), written);
        let position = place
            .position
            .map_or(String::new(), |position| format!("{:x}", position.to_bits()));
        let plain = format!(
            "{toward}.{scope}.{position}.{}.{}",
            written(place.membership),
            written(*datum)
        );
        let check = hash(&[self.question.as_bytes(), plain.as_bytes()].concat());
        format!("{plain}.{check:x}")
    }
}

/// A word by its name, after a sign that no number has.
fn written(id: Id) -> String {
    match id.kind() {
        Kind::Word(_) => format!("-{}", v::named_as(id).replace(' ', "-")),
        Kind::Minted(number) => format!("{number:x}"),
    }
}

fn given(text: &str) -> Option<Id> {
    match text.strip_prefix('-') {
        Some(name) => word(name),
        None => u64::from_str_radix(text, 16).ok().and_then(Id::minted),
    }
}

fn read(text: &str) -> Option<(Toward, After)> {
    let mut parts = text.split('.');
    let toward = match parts.next()? {
        "e" => Toward::End,
        "s" => Toward::Start,
        _ => return None,
    };
    let scope = match parts.next()? {
        "" => None,
        text => Some(given(text)?),
    };
    let position = match parts.next()? {
        "" => None,
        text => Some(f64::from_bits(u64::from_str_radix(text, 16).ok()?)),
    };
    let place = Place {
        position,
        membership: given(parts.next()?)?,
    };
    let datum = given(parts.next()?)?;
    Some((toward, After { scope, place, datum }))
}

/// FNV-1a. It guards against mistakes, and stays the same from one release to the next.
fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}
