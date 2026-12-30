//! How much of a list is shown, and where the next part goes on (commands#R581, R582).

use super::{
    names::{is_identity, Names},
    run::{Out, Stop, Told, SHOWN},
};
use crate::service::{date_time, date_time_text, is_named_so};
use clap::Args;
use serde_json::{json, Value};
use std::{
    cell::Cell,
    num::NonZeroUsize,
    time::{SystemTime, UNIX_EPOCH},
};

/// The most of a text that is shown without `--no-truncate`.
const LONGEST: usize = 500;
/// More than any list has.
pub const EVERY: usize = 1 << 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    All,
    Most(usize),
}

pub fn limit(text: &str) -> Result<Limit, String> {
    if text == "all" {
        return Ok(Limit::All);
    }
    let most = text.parse::<NonZeroUsize>();
    most.map(|most| Limit::Most(most.get().min(EVERY)))
        .map_err(|_| "write a whole number above 0, or `all`".into())
}

/// For a command that shows tables.
#[derive(Args)]
pub struct Limited {
    /// Show at most this many rows of each list, or `all`. Without it, 30 are shown
    #[arg(long, value_name = "N", value_parser = limit)]
    pub limit: Option<Limit>,
}

/// For a command whose answer is one list.
#[derive(Args)]
pub struct Paged {
    /// Show at most this many, or `all`. Without it, 30 are shown
    #[arg(long, value_name = "N", value_parser = limit)]
    pub limit: Option<Limit>,
    /// Go on where an answer ended, by the cursor that it offered
    #[arg(long, value_name = "NEXT")]
    pub cursor: Option<String>,
    /// Begin at the other end
    #[arg(long)]
    pub reverse: bool,
}

/// Cuts long texts, and knows whether it did.
#[derive(Default)]
pub struct Texts {
    pub whole: bool,
    pub was_cut: Cell<bool>,
}

impl Texts {
    pub fn cut(&self, value: Value) -> Value {
        match value.as_str() {
            Some(said) if !self.whole && said.chars().count() > LONGEST => {
                self.was_cut.set(true);
                let first: String = said.chars().take(LONGEST).collect();
                let all = said.chars().count();
                format!("{first}… ({all} characters)").into()
            }
            _ => value,
        }
    }
}

/// Where a list goes on, as a cursor says it.
#[derive(Clone, Debug, PartialEq)]
enum Place {
    /// The `next` of the service for a list that it gives in parts. It guards itself that its question is the same.
    Part { next: String, is_from_the_end: bool },
    /// The last datum of a page of `datum`, with the view, empty for none, and the direction, because the `next` of the
    /// service is only a datum there.
    Datum {
        from: String,
        view: String,
        oldest_first: bool,
    },
}

/// What a text that was typed as `--cursor` is. Nothing else in the command line says so (commands#R581).
#[derive(Clone, Debug, PartialEq)]
enum Cursor {
    /// The place, and what the pages of that list are read as of: the last that was recorded, and the time in the world,
    /// when the first page was read. Each is left out when the question itself says it.
    Of {
        point: Option<String>,
        at: Option<String>,
        place: Place,
    },
    /// In no form that DNA gives.
    None,
}

impl Cursor {
    fn read(text: &str) -> Self {
        // The `next` that a request got stands alone.
        if let Some(place @ Place::Part { .. }) = Place::read(text) {
            return Cursor::Of {
                point: None,
                at: None,
                place,
            };
        }
        let mut parts = text.splitn(3, '_');
        let (Some(point), Some(at), Some(place)) = (parts.next(), parts.next(), parts.next()) else {
            return Cursor::None;
        };
        let is_time = at.bytes().all(|one| one.is_ascii_digit());
        let time = (!at.is_empty()).then(|| at.parse().ok());
        let is_point = point.is_empty() || is_identity(point);
        // Where the question itself says the point or the time, the cursor has none. `datum` takes no such question.
        let is_whole = !point.is_empty() && !at.is_empty();
        let place = Place::read(place).filter(|place| is_whole || matches!(place, Place::Part { .. }));
        match (place, time) {
            (Some(place), None | Some(Some(_))) if is_time && is_point => Cursor::Of {
                point: (!point.is_empty()).then(|| point.to_owned()),
                at: time.flatten().map(date_time_text),
                place,
            },
            _ => Cursor::None,
        }
    }
}

/// Whether a text has the form of a cursor, and so is no name of a datum.
pub fn reads_as_cursor(text: &str) -> bool {
    !matches!(Cursor::read(text), Cursor::None)
}

impl Place {
    fn read(text: &str) -> Option<Self> {
        let parts: Vec<&str> = text.split('.').collect();
        let is_number = |text: &str| {
            let is_digit = |one: u8| one.is_ascii_digit() || (b'a'..=b'f').contains(&one);
            !text.is_empty() && text.bytes().all(is_digit)
        };
        let is_datum = |text: &str| is_number(text) || text.strip_prefix('-').is_some_and(|word| !word.is_empty());
        match parts[..] {
            // The end from which it goes, the scope, the position, the membership, the datum, and the check.
            [end @ ("e" | "s"), scope, position, membership, datum, check] => {
                let fits = (scope.is_empty() || is_datum(scope))
                    && (position.is_empty() || is_number(position))
                    && is_datum(membership)
                    && is_datum(datum)
                    && is_number(check);
                fits.then(|| Place::Part {
                    next: text.to_owned(),
                    is_from_the_end: end == "s",
                })
            }
            [way @ (NEWEST | OLDEST), view, from] => {
                let is_view = view.is_empty() || is_identity(view) || is_named_so(view);
                let fits = is_view && is_identity(from);
                fits.then(|| Place::Datum {
                    from: from.to_owned(),
                    view: view.to_owned(),
                    oldest_first: way == OLDEST,
                })
            }
            _ => None,
        }
    }

    /// The direction, which a cursor keeps.
    fn is_reversed(&self) -> bool {
        match self {
            Place::Part { is_from_the_end, .. } => *is_from_the_end,
            Place::Datum { oldest_first, .. } => *oldest_first,
        }
    }
}

const NEWEST: &str = "newest";
const OLDEST: &str = "oldest";

/// The lists that go page by page.
enum List {
    /// The service gives it in parts.
    Parts,
    /// `datum`, in this view, or in none when that is empty.
    Datums { view: String },
    /// `log`, of which the service gives the parts. It also goes on from a point.
    Steps,
}

/// The page of a list that was asked for.
pub struct Page {
    point: Option<String>,
    at: Option<String>,
    /// Where the service goes on.
    from: Option<String>,
    is_reversed: bool,
    /// It goes on from an earlier page, and not only from a datum.
    is_later: bool,
    list: List,
}

fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    i64::try_from(since.as_micros()).unwrap_or(i64::MAX)
}

impl Page {
    /// Where the service goes on. It is a datum for `datum`.
    pub fn from(&self) -> Option<&str> {
        self.from.as_deref()
    }

    /// Whether the last comes first. A cursor goes on in the direction that it was given in.
    pub fn is_reversed(&self) -> bool {
        self.is_reversed
    }

    /// Has the question asked as of when the first page was read.
    fn hold(&self, asked: &mut Value) {
        for (name, value) in [("recorded_by", &self.point), ("at", &self.at)] {
            if let Some(value) = value {
                asked[name] = value.as_str().into();
            }
        }
    }

    fn cursor(&self, next: &str) -> String {
        let at = self.at.as_deref().and_then(date_time);
        let at = at.map(|at| at.to_string()).unwrap_or_default();
        let point = self.point.as_deref().unwrap_or_default();
        match &self.list {
            List::Parts | List::Steps => format!("{point}_{at}_{next}"),
            List::Datums { view } => {
                let way = if self.is_reversed { OLDEST } else { NEWEST };
                format!("{point}_{at}_{way}.{view}.{next}")
            }
        }
    }

    /// Has the question asked as of what is recorded and holds now, where it does not say another moment itself.
    fn as_of_now(&mut self, names: &Names<'_>, request: &mut Value) -> Result<(), Stop> {
        let asked = &request["asked"];
        let (is_by, is_at) = (!asked["recorded_by"].is_null(), !asked["at"].is_null());
        if !is_by || !is_at {
            let last = &names.ask(&json!({ "do": "about" }))?["last"];
            if !is_by {
                self.point = last["id"].as_str().map(Into::into);
            }
            if !is_at {
                // The last recording can have a time a little after now, and what it says holds.
                let last = last["at"].as_str().and_then(date_time);
                self.at = Some(date_time_text(last.map_or_else(now, |last| last.max(now()))));
            }
        }
        self.hold(&mut request["asked"]);
        Ok(())
    }

    /// Asks as of now. In a scope with a timeline of its own no date can be asked about (ask#R236), and there the point alone
    /// says what holds.
    fn ask_as_of_now(&mut self, names: &Names<'_>, request: &mut Value) -> Result<Value, Stop> {
        let is_at = !request["asked"]["at"].is_null();
        self.as_of_now(names, request)?;
        match names.ask(request) {
            Err(Stop::Refused(refused)) if !is_at && refused["cause"] == "not-on-timeline" => {
                self.at = None;
                request["asked"]["at"] = Value::Null;
                names.ask(request)
            }
            answer => answer,
        }
    }

    /// Asks for a page, and gives the answer with a cursor in the place of each `next`. The first page is asked for again
    /// when there are more, as of a point that the pages after it can be read by.
    pub fn ask(mut self, names: &Names<'_>, out: &Out<'_>, request: &mut Value, lists: &[&str]) -> Result<Value, Stop> {
        self.hold(&mut request["asked"]);
        let as_typed = request["asked"].clone();
        // To tell whether the view leaves members out, DNA looks at every membership. So this one is read once, as of a
        // point from the beginning, and is counted along.
        let is_of_a_list = request["do"] == "members";
        if is_of_a_list && request["without"].as_array().is_none_or(Vec::is_empty) {
            request["count"] = true.into();
        }
        let is_gone_on = self.is_later || matches!(self.list, List::Steps) && self.from.is_some();
        let answer = match is_of_a_list && !self.is_later {
            true => self.ask_as_of_now(names, request),
            false => names.ask(request),
        };
        let mut answer = answer.map_err(|stop| match is_gone_on {
            true => self.told(out, names, stop),
            false => stop,
        })?;
        if !self.is_later {
            match has_next(&answer, lists) {
                true if !is_of_a_list => answer = self.ask_as_of_now(names, request)?,
                true => {}
                // It is all there is, so it is told as it was asked for.
                false => request["asked"] = as_typed,
            }
        }
        for next in nexts(&mut answer, lists) {
            if let Some(text) = next.as_str() {
                *next = self.cursor(text).into();
            }
        }
        Ok(answer)
    }

    /// Only the service knows whether a cursor in the right form is of this question, and of this store.
    fn told(&self, out: &Out<'_>, names: &Names<'_>, stop: Stop) -> Stop {
        stop.map_refused(|refused| match refused["cause"].as_str() {
            Some("another-question" | "another-store" | "not-held" | "not-a-view-yet") => {
                not_its_cursor(out, names.view_if_any())
            }
            _ => refused.into(),
        })
    }
}

/// Each `next` of an answer: its own, and those of its lists.
fn nexts<'v>(answer: &'v mut Value, lists: &[&str]) -> Vec<&'v mut Value> {
    let mut found = vec![];
    let all = answer.as_object_mut().into_iter().flatten();
    for (name, value) in all {
        if name == "next" {
            found.push(value);
        } else if lists.contains(&name.as_str()) {
            let lists = value.as_array_mut().into_iter().flatten();
            found.extend(lists.filter_map(|list| list.get_mut("next")));
        }
    }
    found
}

fn has_next(answer: &Value, lists: &[&str]) -> bool {
    let is_there = |value: &Value| value["next"].is_string();
    let of_lists = lists
        .iter()
        .flat_map(|name| answer[*name].as_array().into_iter().flatten());
    is_there(answer) || of_lists.into_iter().any(is_there)
}

impl Paged {
    /// The page of a list that the service gives in parts. `asked` are the settings of its question.
    pub fn page(&self, names: &Names<'_>, out: &Out<'_>, asked: &Value) -> Result<Page, Stop> {
        self.page_of(List::Parts, names, out, asked)
    }

    /// The page of `datum`.
    pub fn page_of_datums(&self, names: &Names<'_>, out: &Out<'_>) -> Result<Page, Stop> {
        let view = names.view_if_any().and_then(|_| names.entry().ok());
        let view = view.as_ref().and_then(|view| view["id"].as_str());
        let view = view.unwrap_or_default().to_owned();
        self.page_of(List::Datums { view }, names, out, &Value::Null)
    }

    /// The page of `log`.
    pub fn page_of_steps(&self, names: &Names<'_>, out: &Out<'_>) -> Result<Page, Stop> {
        self.page_of(List::Steps, names, out, &Value::Null)
    }

    fn page_of(&self, list: List, names: &Names<'_>, out: &Out<'_>, asked: &Value) -> Result<Page, Stop> {
        let mut page = Page {
            point: None,
            at: None,
            from: None,
            is_reversed: self.reverse,
            is_later: false,
            list,
        };
        let Some(typed) = &self.cursor else {
            return Ok(page);
        };
        let not_of_it = || Err(not_its_cursor(out, names.view_if_any()));
        match (Cursor::read(typed), &page.list) {
            (Cursor::Of { point, at, place }, list) => {
                // The question said it itself for the page before, or it did not.
                let is_said_twice =
                    point.is_some() && !asked["recorded_by"].is_null() || at.is_some() && !asked["at"].is_null();
                if is_said_twice || self.reverse && !place.is_reversed() {
                    return not_of_it();
                }
                page.is_reversed = place.is_reversed();
                page.from = Some(match (place, list) {
                    (Place::Part { next, .. }, List::Parts | List::Steps) => next,
                    (Place::Datum { from, view, .. }, List::Datums { view: here }) if view == *here => from,
                    _ => return not_of_it(),
                });
                (page.point, page.at, page.is_later) = (point, at, true);
            }
            // Any datum can be gone on from there, also one that the list does not have.
            (Cursor::None, List::Datums { .. }) => page.from = Some(names.datum(typed)?),
            // Beyond that change, which nobody else has to have asked for.
            (Cursor::None, List::Steps) if is_identity(typed) => page.from = Some(typed.clone()),
            (Cursor::None, List::Parts | List::Steps) => return not_of_it(),
        }
        Ok(page)
    }

    /// The part that a request asks for, or null for the whole list.
    pub fn part(&self, out: &Out<'_>, page: &Page) -> Value {
        let most = out.rows();
        let from = match (page.from(), self.reverse) {
            (Some(next), _) => Some(next),
            (None, true) => Some("last"),
            (None, false) => None,
        };
        match from.is_none() && most >= EVERY {
            true => Value::Null,
            false => json!({ "from": from, "most": most }),
        }
    }

    /// The same options in a command that is offered.
    pub fn words(&self) -> Vec<super::steps::Word> {
        let mut words = limit_words(self.limit);
        if let Some(cursor) = &self.cursor {
            words.extend(super::facts::command(&["--cursor", cursor]));
        }
        words.extend(self.reverse.then(|| "--reverse".into()));
        words
    }
}

fn not_its_cursor(out: &Out<'_>, view: Option<&str>) -> Stop {
    let refused = json!({
        "cause": "another-question",
        "message": "the cursor is not of this list, asked for in this way. The options that choose what is listed, and its order, have to be as they were for the page before",
    });
    let words = super::steps::without_in_front(out.words(), "--cursor");
    Stop::offered(refused, Told::Again(words, view.map(Into::into)))
}

pub fn limit_words(limit: Option<Limit>) -> Vec<super::steps::Word> {
    match limit {
        None => vec![],
        Some(Limit::All) => super::facts::command(&["--limit", "all"]),
        Some(Limit::Most(most)) => super::facts::command(&["--limit", &most.to_string()]),
    }
}

impl Out<'_> {
    /// The most rows of a table.
    pub fn rows(&self) -> usize {
        match self.limit {
            Some(Limit::Most(most)) => most,
            Some(Limit::All) => EVERY,
            None if self.is_json() => EVERY,
            None => SHOWN,
        }
    }
}
