//! How much of a list is shown, and where the next part goes on (commands#R581, R582).

use super::{
    names::{is_identity, Names},
    run::{Out, Stop, Told, SHOWN},
};
use crate::service::{date_time, date_time_text};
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

/// What the pages of one list are read as of, so that they are pages of one list also when others record between them:
/// the last that was recorded, and the time in the world, when the first page was read (commands#R581).
///
/// A cursor is these two and then the `next` of the service, which guards that it goes on with its own question.
#[derive(Clone, Default)]
pub struct Page {
    point: Option<String>,
    at: Option<String>,
    next: Option<String>,
    /// What stands before the `next` of a list that the service gives no direction and no view with, as `datum` has it.
    mark: String,
}

/// Whether a text looks like a `next` of the service: from the start, or from the end.
fn is_of_the_service(next: &str) -> bool {
    next.starts_with("e.") || next.starts_with("s.")
}

fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    i64::try_from(since.as_micros()).unwrap_or(i64::MAX)
}

impl Page {
    /// What was typed as `--cursor`. A text that is no cursor of the command line is given on as it is.
    pub fn read(cursor: Option<&str>) -> Self {
        let Some(cursor) = cursor else {
            return Page::default();
        };
        let mut parts = cursor.splitn(3, '_');
        let (point, at, next) = (parts.next(), parts.next(), parts.next());
        let some = |text: Option<&str>| text.filter(|text| !text.is_empty()).map(str::to_owned);
        let time = match at {
            Some("") => Some(None),
            Some(at) => at.parse().ok().map(|at| Some(date_time_text(at))),
            None => None,
        };
        // An alias can have a `_` too.
        let is_point = point.is_some_and(|point| match point.is_empty() {
            true => next.is_some_and(is_of_the_service),
            false => is_identity(point),
        });
        match (time.filter(|_| is_point), next) {
            (Some(at), Some(next)) => Page {
                point: some(point),
                at,
                next: some(Some(next)),
                mark: String::new(),
            },
            _ => Page {
                next: Some(cursor.into()),
                ..Page::default()
            },
        }
    }

    /// The page after the first one, of a question that is asked now.
    fn held(names: &Names<'_>, asked: &Value) -> Result<Self, Stop> {
        let mut page = Page::default();
        if asked["recorded_by"].is_null() {
            let about = names.ask(&json!({ "do": "about" }))?;
            page.point = about["last"]["id"].as_str().map(Into::into);
        }
        if asked["at"].is_null() {
            page.at = Some(date_time_text(now()));
        }
        Ok(page)
    }

    pub fn next(&self) -> Option<&str> {
        self.next.as_deref()
    }

    /// Whether what the service gave goes from the end.
    pub fn is_from_the_end(&self) -> bool {
        self.next().is_some_and(|next| next.starts_with("s."))
    }

    /// The datum from which `datum` goes on, and whether the one recorded first comes first. Its cursor says of which view
    /// it is and in which direction, because the `next` of the service is only a datum there. Any other datum is one too,
    /// and then the page is read as the first one is.
    pub fn goes_on_from(
        &mut self,
        names: &Names<'_>,
        reverse: bool,
        not_its_cursor: impl Fn() -> Stop,
    ) -> Result<(Option<String>, bool), Stop> {
        let view = names.view_if_any().and_then(|_| names.entry().ok());
        let view = view.as_ref().and_then(|view| view["id"].as_str()).unwrap_or_default();
        let marked = |oldest_first: bool| format!("{}.{view}.", if oldest_first { "oldest" } else { "newest" });
        let is_held = self.point.is_some();
        let (from, oldest_first) = match self.next.as_deref() {
            None => (None, reverse),
            Some(next) if is_held => {
                let of = |oldest_first| next.strip_prefix(&marked(oldest_first)).map(str::to_owned);
                match (of(true), of(false)) {
                    (Some(from), _) => (Some(from), true),
                    (_, Some(from)) if !reverse => (Some(from), false),
                    _ => return Err(not_its_cursor()),
                }
            }
            Some(text) => match names.datum(text) {
                Err(_) if is_of_the_service(text) => return Err(not_its_cursor()),
                from => (Some(from?), reverse),
            },
        };
        if !is_held {
            self.next = None;
        }
        self.mark = marked(oldest_first);
        Ok((from, oldest_first))
    }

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
        let mark = &self.mark;
        format!("{}_{at}_{mark}{next}", self.point.as_deref().unwrap_or_default())
    }

    /// Asks for a page, and gives the answer with a cursor in the place of each `next`. The first page is asked for again
    /// when there are more, as of a point that the pages after it can be read by.
    pub fn ask(&self, names: &Names<'_>, request: &mut Value, lists: &[&str]) -> Result<Value, Stop> {
        self.hold(&mut request["asked"]);
        let mut answer = names.ask(request)?;
        let mut held = self.clone();
        if self.next.is_none() && has_next(&answer, lists) {
            held = Page::held(names, &request["asked"])?;
            held.mark.clone_from(&self.mark);
            held.hold(&mut request["asked"]);
            answer = names.ask(request)?;
        }
        for next in nexts(&mut answer, lists) {
            if let Some(text) = next.as_str() {
                *next = held.cursor(text).into();
            }
        }
        Ok(answer)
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
    pub fn page(&self) -> Page {
        Page::read(self.cursor.as_deref())
    }

    /// The part that a request asks for, or null for the whole list.
    pub fn part(&self, out: &Out<'_>, page: &Page) -> Value {
        let most = out.rows();
        let from = match (page.next(), self.reverse) {
            (Some(next), _) => Some(next),
            (None, true) => Some("last"),
            (None, false) => None,
        };
        match from.is_none() && most >= EVERY {
            true => Value::Null,
            false => json!({ "from": from, "most": most }),
        }
    }

    /// Whether the last comes first. A cursor goes on in the direction that it was given in.
    pub fn is_reversed(&self, page: &Page) -> bool {
        self.reverse || page.is_from_the_end()
    }

    /// Refuses a cursor of a list in the other direction.
    pub fn agrees(&self, page: &Page) -> bool {
        !(self.reverse && page.next().is_some() && !page.is_from_the_end())
    }

    /// A refusal of the cursor says so, and offers the list from its start.
    pub fn told(&self, out: &Out<'_>, view: Option<&str>, stop: Stop) -> Stop {
        stop.map_refused(|refused| {
            let is_of_it = refused["cause"] == "another-question";
            match is_of_it && self.cursor.is_some() {
                true => not_its_cursor(out, view),
                false => refused.into(),
            }
        })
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

pub fn not_its_cursor(out: &Out<'_>, view: Option<&str>) -> Stop {
    let refused = json!({
        "cause": "another-question",
        "message": "the cursor is not of this list, asked for in this way. Each option has to be as it was for the page before",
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
