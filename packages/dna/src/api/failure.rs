//! Why a request was refused, by a cause that stays the same from one release to the next (R23).

use crate::{ask::Refusal, capture::CaptureRefusal, datum::Id, forget::DropRefusal, forget::EraseRefusal};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Failure {
    pub cause: &'static str,
    pub message: String,
}

impl Failure {
    pub fn new(cause: &'static str, message: impl Into<String>) -> Self {
        Failure {
            cause,
            message: message.into(),
        }
    }

    pub fn no_author() -> Self {
        Failure::new("no-author", "nobody is named as the author")
    }

    pub fn not_held(id: &str) -> Self {
        Failure::new("not-held", format!("the store does not hold {id}"))
    }
}

fn number(id: Id) -> String {
    use crate::datum::vocabulary::ALL;
    ALL.iter()
        .find(|(known, _)| *known == id)
        .map_or_else(|| format!("datum {}", id.0), |(_, name)| (*name).into())
}

impl From<Refusal> for Failure {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::NotHeld(id) => Failure::not_held(&number(id)),
            Refusal::Dropped(id) => Failure::new("dropped", format!("{} was dropped", number(id))),
            Refusal::LaterThanNow => Failure::new("later-than-now", "nothing is recorded yet at that time"),
            Refusal::NotOnTimeline(None) => Failure::new(
                "not-on-timeline",
                "the scope has a timeline of its own, and a date is not on it",
            ),
            Refusal::NotOnTimeline(Some(id)) => {
                Failure::new("not-on-timeline", format!("{} is not on the timeline", number(id)))
            }
            Refusal::NoInstance => Failure::new("no-instance", "no instance is named"),
            Refusal::NotAnInstance(id) => Failure::new("not-an-instance", format!("{} is not an instance", number(id))),
            Refusal::Full => Failure::new("full", "the disk is full, and nothing was kept"),
            Refusal::Damaged(why) => Failure::new("damaged", format!("the store is damaged: {why}")),
            Refusal::Trouble(why) => Failure::new("trouble", why),
        }
    }
}

impl From<CaptureRefusal> for Failure {
    fn from(refusal: CaptureRefusal) -> Self {
        match refusal {
            CaptureRefusal::NoDatum => Failure::new("no-datum", "the capture has no datum"),
            CaptureRefusal::NoAuthor => Failure::no_author(),
            CaptureRefusal::Missing { datum, role, to } => {
                let at = datum.map_or("the recording".into(), |at| format!("datum {at} of the capture"));
                Failure::new(
                    "missing",
                    format!("{at} connects {to:?} as {role:?}, and the store does not hold it"),
                )
            }
            CaptureRefusal::CorrectsItsOwnCapture(at) => Failure::new(
                "corrects-its-own-capture",
                format!("datum {at} corrects a datum of the same capture"),
            ),
            CaptureRefusal::OnlyDnaWrites(at) => Failure::new(
                "only-dna-writes",
                format!("datum {at} is a record that only DNA may write"),
            ),
            CaptureRefusal::WhichMeaning => Failure::new(
                "which-meaning",
                "say whether something happened or was recorded wrongly",
            ),
            CaptureRefusal::When => Failure::new("when", "something happened in a story, so say when"),
            CaptureRefusal::NotAFact(id) => Failure::new("not-a-fact", format!("{} is not a fact here", number(id))),
            CaptureRefusal::NoVoice => Failure::new("no-voice", "an instance needs at least one voice"),
            CaptureRefusal::NameInUse(_) => Failure::new("name-in-use", "another instance has this name"),
            CaptureRefusal::Asking(refusal) => refusal.into(),
        }
    }
}

impl From<EraseRefusal> for Failure {
    fn from(refusal: EraseRefusal) -> Self {
        match refusal {
            EraseRefusal::NotAllowed(id) => {
                Failure::new("not-allowed", format!("this person may not erase {}", number(id)))
            }
            EraseRefusal::NotHeld(id) => Failure::not_held(&number(id)),
            EraseRefusal::NoDatum => Failure::new("no-datum", "no datum to erase is named"),
            EraseRefusal::Asking(refusal) => refusal.into(),
        }
    }
}

impl From<DropRefusal> for Failure {
    fn from(refusal: DropRefusal) -> Self {
        match refusal {
            DropRefusal::NotTheRunner => {
                Failure::new("not-allowed", "only the person who runs the store may drop facts")
            }
            DropRefusal::NotAllowed(_) => Failure::new("nothing-may-drop", "the schema of the instance allows no drop"),
            DropRefusal::Asking(refusal) => refusal.into(),
        }
    }
}
