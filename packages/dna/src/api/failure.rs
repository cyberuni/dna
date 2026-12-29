//! Why a request was refused, by a cause that stays the same from one release to the next (R23).

use super::names::Names;
use crate::{
    ask::Refusal,
    capture::{CaptureRefusal, ChangeRefusal, Ref, RemoveRefusal},
    copy::CopyRefusal,
    datum::{vocabulary as v, Content, Id},
    derive::FreshRefusal,
    forget::{DropRefusal, EraseRefusal},
    store::Store,
};
use serde::Serialize;

const ALREADY_THERE: &str = "already-there";

/// What a view was to include or to take out, and does not exist.
#[derive(Clone, Debug, PartialEq, Serialize)]
struct Missing {
    /// Each text that leads to nothing.
    missing: Vec<String>,
    /// Whether the same request without these texts would be done.
    done_without: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Failure {
    pub cause: &'static str,
    pub message: String,
    /// Which question of the request it is about, counted from 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    question: Option<usize>,
    /// What was found, where nothing may be.
    #[serde(skip_serializing_if = "Option::is_none")]
    found: Option<Vec<String>>,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    missing: Option<Box<Missing>>,
    /// The datums that stand for each `{}` in the message, or that were found, until they are named.
    #[serde(skip)]
    about: Vec<Id>,
    /// Whether those after the first are given as found too.
    #[serde(skip)]
    is_in_the_way: bool,
}

impl Failure {
    pub fn new(cause: &'static str, message: impl Into<String>) -> Self {
        Failure {
            cause,
            message: message.into(),
            about: vec![],
            is_in_the_way: false,
            question: None,
            found: None,
            missing: None,
        }
    }

    fn about(cause: &'static str, message: &str, about: &[Id]) -> Self {
        Failure {
            about: about.into(),
            ..Failure::new(cause, message)
        }
    }

    /// What is there where nothing may be, with the datums that are.
    pub(super) fn already(message: String, there: Vec<Id>) -> Self {
        Failure {
            about: there,
            ..Failure::new(ALREADY_THERE, message)
        }
    }

    /// Names the datums as the store does.
    pub(super) fn named(mut self, names: &Names<'_>) -> Self {
        let about = std::mem::take(&mut self.about);
        if self.cause == ALREADY_THERE {
            self.found = Some(names.texts(&about));
            return self;
        }
        if self.is_in_the_way {
            // The first is what the request names.
            self.found = Some(names.texts(about.get(1..).unwrap_or_default()));
        }
        for id in about {
            self.message = self.message.replacen("{}", &names.text(id), 1);
        }
        self
    }

    /// The same, with the view that always stays called by its name too. Its identity alone says little to a person.
    pub(super) fn called(mut self, store: &dyn Store, names: &Names<'_>) -> Self {
        if let ("view-stays", Some(view)) = (self.cause, self.about.first().copied()) {
            let found = store.find(view).ok().flatten();
            if let Some(Content::Text(name)) = found.as_ref().and_then(|view| view.content()) {
                self.message = self
                    .message
                    .replacen("{}", &format!("{name} ({})", names.text(view)), 1);
                self.about.clear();
            }
        }
        self
    }

    /// About one of the questions that must find nothing.
    fn question(cause: &'static str, at: usize, why: &str) -> Self {
        Failure {
            question: Some(at),
            ..Failure::new(
                cause,
                format!("question {at} of `unless` {why}, so nothing was captured"),
            )
        }
    }

    /// With what stands in the way.
    pub(super) fn found(cause: &'static str, message: String, found: Vec<String>) -> Self {
        Failure {
            found: Some(found),
            ..Failure::new(cause, message)
        }
    }

    /// Refuses to include or to take out what does not exist (reach#R1316).
    pub(super) fn missing(texts: Vec<String>, done_without: bool) -> Self {
        let message = do_not_exist(&texts);
        let missing = Missing {
            missing: texts,
            done_without,
        };
        Failure {
            missing: Some(Box::new(missing)),
            ..Failure::new("not-found", message)
        }
    }

    /// Refuses to give anything a name in the form that only the names of DNA have (store#R1279).
    pub(super) fn unless_free(text: &str) -> Result<(), Self> {
        match v::is_reserved(text) {
            true => Err(Failure::new("not-a-name", reserved(text))),
            false => Ok(()),
        }
    }

    pub fn no_author() -> Self {
        Failure::new("no-author", "nobody is named as the author")
    }

    pub fn too_large(most: usize) -> Self {
        let most = most / 1024 / 1024;
        Failure::new("too-large", format!("a request may have at most {most} MiB"))
    }

    pub fn not_held(id: Id) -> Self {
        Failure::about("not-held", "\"{}\" does not exist", &[id])
    }

    /// The view that nobody can remove or erase (capture#R1141), and which of the two was asked.
    fn stays(view: Id, asked: &str) -> Self {
        let message = format!("{{}} is a built-in view and cannot be {asked}");
        Failure::about("view-stays", &message, &[view])
    }
}

/// Says of each text that it leads to nothing.
pub fn do_not_exist(texts: &[String]) -> String {
    let each: Vec<String> = texts.iter().map(|text| format!("{text:?}")).collect();
    match each.split_last() {
        Some((last, before)) if !before.is_empty() => format!("{} and {last} do not exist", before.join(", ")),
        _ => format!("{} does not exist", each.concat()),
    }
}

/// Why nothing new is said in a field of DNA (store#R1294). `None` for any other field.
pub fn why_no_fact(field: &str) -> Option<&'static str> {
    match field {
        "dna:type" => Some(
            "the field `dna:type` takes no new fact, because a later DNA settles what is said there. Say what a \
             thing is in a field of your own, such as `type`",
        ),
        "dna:by" => Some(
            "the field `dna:by` takes no new fact, because DNA fills it in. Say it in a field of your own, such as `by`",
        ),
        _ => None,
    }
}

/// Why nobody allows an erasure (store#R1294).
const MAY_ERASE: &str = "the role `may_erase` takes nothing new, because it has no effect any more. Anybody can erase";

/// Why nobody gives this text to anything.
pub fn reserved(text: &str) -> String {
    format!("{text:?} begins as only the names of DNA itself do. Use a name without that beginning")
}

impl From<Refusal> for Failure {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::NotHeld(id) => Failure::not_held(id),
            Refusal::NotAPerson(id) => Failure::about(
                "not-a-person",
                "{} is a word of DNA itself. Use another name, or the identity of the one you mean",
                &[id],
            ),
            Refusal::Dropped(id) => Failure::about("dropped", "{} was dropped", &[id]),
            Refusal::LaterThanNow => Failure::new("later-than-now", "nothing is recorded yet at that time"),
            Refusal::NotOnTimeline { point: None, scope } => Failure::about(
                "not-on-timeline",
                "the scope {} has a timeline of its own, and a date is not on it",
                scope.as_slice(),
            ),
            Refusal::NotOnTimeline {
                point: Some(point),
                scope: Some(scope),
            } => Failure::about(
                "not-on-timeline",
                "{} is not on the timeline of the scope {}",
                &[point, scope],
            ),
            Refusal::NotOnTimeline {
                point: Some(point),
                scope: None,
            } => Failure::about(
                "not-on-timeline",
                "{} is no date, so it is not on the timeline of what is in no scope",
                &[point],
            ),
            Refusal::NoView => Failure::new(
                "no-view",
                "no view is named: give `view`, or on the command line --view or DNA_VIEW",
            ),
            Refusal::NotAView(view) if view == v::ERASURES => Failure::about(
                "built-in-view",
                "the view of erasures, {}, is built in and only read. DNA records each erasure there, and nothing else is",
                &[view],
            ),
            Refusal::NotAView(id) => Failure::about("not-a-view", "\"{}\" is no view", &[id]),
            Refusal::NotYetAView(id) => Failure::about("not-a-view-yet", "{} was not set up yet at that moment", &[id]),
            Refusal::NotAMember(id) => Failure::about("not-a-member", "{} never was a member of this set", &[id]),
            Refusal::Read(process) => {
                let who = match process {
                    0 => "another program".into(),
                    process => format!("process {process}"),
                };
                Failure::new(
                    "in-use",
                    format!(
                        "{who} is in the middle of reading the store. Until it is done, DNA cannot keep a capture safely, so \
                         nothing was kept. End that program or what it reads, and try again"
                    ),
                )
            }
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
                let part = |part| match part {
                    Ref::Held(id) => ("{}".into(), Some(id)),
                    Ref::New(at) => (format!("datum {at} of the capture"), None),
                    Ref::Recording => ("the recording".into(), None),
                };
                let ((to, first), (role, second)): ((String, _), (String, _)) = (part(to), part(role));
                let message = format!("{at} connects {to} in the role {role}, and the store does not hold it");
                Failure::about(
                    "missing",
                    &message,
                    &[first, second].into_iter().flatten().collect::<Vec<_>>(),
                )
            }
            CaptureRefusal::CorrectsItsOwnCapture(at) => Failure::new(
                "corrects-its-own-capture",
                format!("datum {at} corrects or removes a datum of the same capture"),
            ),
            CaptureRefusal::ReplacesAnother {
                datum,
                fact,
                lacks,
                adds,
            } => {
                let mut about = vec![fact];
                let mut told = |what: &str, named: &[(Id, Id)]| {
                    let each = named.iter().map(|(role, to)| {
                        about.push(*to);
                        let role = if *role == v::SUBJECT { "subject" } else { "field" };
                        format!("{{}} as {role}")
                    });
                    let each: Vec<_> = each.collect();
                    (!each.is_empty()).then(|| format!("{what} {}", each.join(" and ")))
                };
                let differs = [told("lacks", &lacks), told("also names", &adds)];
                let differs: Vec<_> = differs.into_iter().flatten().collect();
                let message = format!(
                    "datum {datum} of the capture replaces {{}}, and does not name the same thing and field: it {}",
                    differs.join(", and ")
                );
                Failure::about("replaces-another-fact", &message, &about)
            }
            CaptureRefusal::NoFieldName(why) => Failure::new("not-a-name", why),
            CaptureRefusal::TakesNoFact(_, field) => {
                let why = why_no_fact(crate::datum::vocabulary::named_as(field)).unwrap_or("the field takes no new fact");
                Failure::new("takes-no-fact", why)
            }
            CaptureRefusal::MayErase(_) => Failure::new("takes-no-fact", MAY_ERASE),
            CaptureRefusal::OnlyDnaWrites(at) => Failure::new(
                "only-dna-writes",
                format!("datum {at} is a record that only DNA may write"),
            ),
            CaptureRefusal::WhichMeaning => Failure::new(
                "which-meaning",
                "say whether something happened or was recorded wrongly",
            ),
            CaptureRefusal::When => Failure::new("when", "something happened in a story, so say when"),
            CaptureRefusal::NotAFact(id) => Failure::about("not-a-fact", "{} is not a fact here", &[id]),
            CaptureRefusal::Removed(id) => Failure::about(
                "removed",
                "{} was removed, so there is nothing to change. Capture a new fact",
                &[id],
            ),
            CaptureRefusal::SourceEnded { source, now } => {
                let instead = match now.is_empty() {
                    true => "Nothing holds in its place".to_owned(),
                    false => format!("In its place holds {}", vec!["{}"; now.len()].join(" and ")),
                };
                let message = format!("{{}} does not hold, or ends with this edit, so it is no source. {instead}");
                Failure::about("source-ended", &message, &[vec![source], now].concat())
            }
            CaptureRefusal::ViewAndNew(id) => Failure::about(
                "new-view-and-view",
                "a new view is recorded in itself, so this cannot be recorded in {} too. Create the view first",
                &[id],
            ),
            CaptureRefusal::SeveralViews => Failure::new(
                "several-views",
                "this sets up several views, and what is captured is recorded in one view at most. Create each view by itself",
            ),
            CaptureRefusal::TypedAsView(id) => Failure::about(
                "typed-as-view",
                "{} was recorded before, so it cannot become a view. A new view is made with its name",
                &[id],
            ),
            CaptureRefusal::NameInUse(_) => Failure::new("name-in-use", "another view has this name"),
            CaptureRefusal::Stays(view) => Failure::stays(view, "removed"),
            CaptureRefusal::AlreadyThere { question, found } => Failure {
                about: found,
                ..Failure::question(ALREADY_THERE, question, "found something")
            },
            CaptureRefusal::CannotTell { question } => Failure::question(
                "cannot-tell",
                question,
                "found nothing, and its answer may leave something out",
            ),
            CaptureRefusal::AboutThePast { question } => {
                Failure::question("about-the-past", question, "asks about an earlier moment")
            }
            CaptureRefusal::Asking(refusal) => refusal.into(),
        }
    }
}

impl From<RemoveRefusal> for Failure {
    fn from(refusal: RemoveRefusal) -> Self {
        let list = |ids: &[Id]| vec!["{}"; ids.len()].join(" and ");
        match refusal {
            RemoveRefusal::OfDna(id) => {
                Failure::about("of-dna", "{} is part of DNA itself, so it cannot be removed", &[id])
            }
            RemoveRefusal::NothingToEnd(id) => Failure::about(
                "nothing-to-remove",
                "{} is a merge, a withdrawal, or a part of a view. That is withdrawn, and not removed",
                &[id],
            ),
            RemoveRefusal::FieldInUse(id) => Failure::about(
                "field-in-use",
                "{} is a field, and facts or views use it. Remove those facts first",
                &[id],
            ),
            RemoveRefusal::Already(id, by) => {
                let message = format!("{{}} is removed already, by {}", list(&by));
                Failure::about("already-removed", &message, &[vec![id], by].concat())
            }
            RemoveRefusal::Corrected(id, by) => {
                let now = match by.is_empty() {
                    true => "It was withdrawn".to_owned(),
                    false => format!("In its place is {}", list(&by)),
                };
                let message = format!("{{}} was corrected, so there is nothing to remove. {now}");
                Failure {
                    is_in_the_way: true,
                    ..Failure::about("corrected", &message, &[vec![id], by].concat())
                }
            }
            RemoveRefusal::Erased(id) => {
                Failure::about("erased", "{} was erased for good, so it cannot be brought back", &[id])
            }
            RemoveRefusal::ViewInUse(id) => Failure::about(
                "view-in-use",
                "{} is the view in use. Name another view to remove it from",
                &[id],
            ),
            RemoveRefusal::NoEnd(id) => Failure::about(
                "no-end",
                "{} is in a scope that counts time by points of its own, so it cannot end now",
                &[id],
            ),
            RemoveRefusal::Capturing(refusal) => refusal.into(),
        }
    }
}

impl From<ChangeRefusal> for Failure {
    fn from(refusal: ChangeRefusal) -> Self {
        match refusal {
            ChangeRefusal::NothingNamed => Failure::new(
                "not-understood",
                "a change of a view names something to include or to take out",
            ),
            ChangeRefusal::NotInside(id) => Failure::about("not-in-view", "{} is not in the view", &[id]),
            ChangeRefusal::Saying(id) => Failure::about(
                "only-says",
                "{} only says something of what is in the view, so it is not taken out. Remove it, or take out what it is about",
                &[id],
            ),
            ChangeRefusal::Itself { id, includes: false } => {
                Failure::about("not-understood", "{} is the view, and is not taken out of itself", &[id])
            }
            ChangeRefusal::Itself { id, includes: true } => {
                Failure::about("not-understood", "{} is the view, and does not include itself", &[id])
            }
            ChangeRefusal::Included(id) => Failure::about(ALREADY_THERE, "the view includes {} already", &[id]),
            ChangeRefusal::Both(id) => {
                Failure::about("not-understood", "{} is named both to include and to exclude", &[id])
            }
            ChangeRefusal::Capturing(refusal) => refusal.into(),
        }
    }
}

impl From<FreshRefusal> for Failure {
    fn from(refusal: FreshRefusal) -> Self {
        match refusal {
            FreshRefusal::NotDerived(id) => Failure::about(
                "not-derived",
                "{} names nothing that it was derived from, so nothing can make it stale",
                &[id],
            ),
            FreshRefusal::Asking(refusal) => refusal.into(),
        }
    }
}

impl From<EraseRefusal> for Failure {
    fn from(refusal: EraseRefusal) -> Self {
        match refusal {
            EraseRefusal::NotAllowed(id) => {
                Failure::about("not-allowed", "nobody may erase {}, because DNA wrote it", &[id])
            }
            EraseRefusal::NotHeld(id) => Failure::not_held(id),
            EraseRefusal::Stays(view) => Failure::stays(view, "erased"),
            EraseRefusal::ViewInUse(id) => Failure::about(
                "view-in-use",
                "{} is the view in use, so it is not erased. Name another view to erase it from",
                &[id],
            ),
            EraseRefusal::NoDatum => Failure::new("no-datum", "no datum to erase is named"),
            EraseRefusal::Asking(refusal) => refusal.into(),
        }
    }
}

impl From<CopyRefusal> for Failure {
    fn from(refusal: CopyRefusal) -> Self {
        match refusal {
            CopyRefusal::Taken(what) => Failure::new(
                "place-taken",
                format!("{} is there already, so no copy is made", what.display()),
            ),
            CopyRefusal::BadPlace(why) => Failure::new("bad-location", why),
            CopyRefusal::NotFinished(why) => {
                Failure::new("copy-not-finished", format!("the copy was not finished: {why}"))
            }
            CopyRefusal::Asking(refusal) => refusal.into(),
        }
    }
}

impl From<DropRefusal> for Failure {
    fn from(refusal: DropRefusal) -> Self {
        match refusal {
            DropRefusal::NotAllowed(_) => Failure::new("nothing-may-drop", "the schema of the view allows no drop"),
            DropRefusal::Asking(refusal) => refusal.into(),
        }
    }
}
