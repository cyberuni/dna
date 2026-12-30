//! The group `thread` that 0.1.0 had. A thread is a list, so each command is refused, and tells the command of today, made
//! from what was typed (reach#R894).

use super::{
    facts::{command, written},
    gone_options,
    links::typed_as_text,
    names::{is_identity, Names},
    run::{Stop, Told},
    steps::{reads_open, Word, DATUM, IDENTITY, ITEM, LIST, NAME, TEXT, VIEW},
    Asked,
};
use clap::{Args, Subcommand};
use serde_json::{json, Map, Value};

#[derive(Subcommand)]
pub enum ThreadDo {
    List(List),
    Read(Box<Read>),
    Post(Box<Post>),
}

#[derive(Args)]
pub struct List {
    #[arg(long)]
    most: Option<usize>,
    #[command(flatten)]
    asked: Asked,
}

#[derive(Args)]
pub struct Read {
    thread: Option<String>,
    #[arg(long)]
    after: Option<String>,
    #[command(flatten)]
    part: Part,
    #[command(flatten)]
    asked: Asked,
}

/// The part of a list, as 0.1.0 took it.
#[derive(Args)]
pub struct Part {
    #[arg(long = "part", allow_hyphen_values = true)]
    from: Option<String>,
    #[arg(long)]
    most: Option<usize>,
}

impl Part {
    pub fn json(&self) -> Value {
        if self.from.is_none() && self.most.is_none() {
            return Value::Null;
        }
        json!({ "from": self.from, "most": self.most })
    }

    /// The options of today in their place.
    pub fn words(&self) -> Vec<Word> {
        let mut words = vec![];
        if let Some(most) = self.most.filter(|most| *most > 0) {
            words.extend(command(&["--limit", &most.to_string()]));
        }
        match self.from.as_deref() {
            None | Some("first") => {}
            Some("last") => words.push("--reverse".into()),
            Some(next) => words.extend(command(&["--cursor", next])),
        }
        words
    }
}

#[derive(Args)]
pub struct Post {
    thread: Option<String>,
    text: Option<String>,
    #[arg(long, env = "DNA_BY")]
    by: Option<String>,
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
    #[arg(long)]
    direction: bool,
    #[arg(long)]
    answers: Option<String>,
    #[arg(long)]
    awaits: Vec<String>,
    #[arg(long)]
    claimed_in: Option<String>,
    #[arg(long)]
    unless: Vec<String>,
}

const GONE: &str = "`thread` is no command any more";

fn gone(offered: Vec<Vec<Word>>, view: Option<&String>) -> Stop {
    let refused = json!({ "cause": "not-understood", "message": GONE });
    Stop::misread(refused, Told::Commands(offered, view.cloned()))
}

/// A request, as `request` sends it.
fn sent(request: &Value) -> Vec<Word> {
    [command(&["request"]), written(&[&request.to_string()])].concat()
}

/// The threads of a view, which only a request lists.
fn threads(most: Option<usize>, asked: Map<String, Value>) -> Vec<Word> {
    let mut request = json!({ "do": "threads" });
    if let Some(most) = most {
        request["most"] = most.into();
    }
    if !asked.is_empty() {
        request["asked"] = asked.into();
    }
    sent(&request)
}

/// The settings of the request. Without a view it asks the whole store.
fn asked(of: &Asked, names: Option<&Names<'_>>, is_aside: bool) -> Map<String, Value> {
    let mut asked = of.json();
    if let Some(names) = names {
        for part in ["only", "scopes"] {
            for one in asked[part].as_array_mut().into_iter().flatten() {
                if let Some(text) = one.as_str() {
                    *one = led(names, text).unwrap_or_else(|| DATUM.into()).into();
                }
            }
        }
    }
    let said = asked
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, value)| !value.is_null());
    let mut said: Map<String, Value> = said.map(|(name, value)| (name.clone(), value.clone())).collect();
    if of.view.is_none() || is_aside {
        said.shift_remove("view");
        said.insert("all".into(), true.into());
    }
    said
}

/// The datum that a text leads to, when the store holds it. In a question of the whole store when no view is in use.
pub fn led(names: &Names<'_>, text: &str) -> Option<String> {
    if reads_open(text) {
        return None;
    }
    let led = match names.view_if_any() {
        Some(_) => names.held(text),
        None => names.of_whole_store().held(text),
    };
    led.map_err(|stop| nowhere(names, text, stop)).ok()
}

/// Keeps why each of these leads to nothing, also where no offer names it.
pub fn saying_why(names: Option<&Names<'_>>, texts: &[String]) {
    for text in texts {
        names.and_then(|names| led(names, text));
    }
}

/// Keeps why a text leads to nothing, for the refusal to say.
pub fn nowhere(names: &Names<'_>, text: &str, stop: Stop) {
    if let Some(why) = gone_options::why_none(stop) {
        names.led_nowhere.borrow_mut().push((text.to_owned(), why));
    }
}

/// A list in a command that is offered: as it was typed, unless it leads to nothing.
fn list(names: Option<&Names<'_>>, text: Option<&String>) -> Vec<Word> {
    match text {
        Some(text) if names.is_none_or(|names| led(names, text).is_some()) => written(&[text]),
        _ => vec![LIST.into()],
    }
}

/// The value of an option, with a placeholder where it leads to nothing.
pub fn or_open(names: Option<&Names<'_>>, text: &str, open: &'static str) -> Word {
    match text != open && names.is_none_or(|names| led(names, text).is_some()) {
        true => text.to_owned().into(),
        false => open.into(),
    }
}

/// What follows the `@` of a link to somebody or something that was typed without one. Two `@` begin a text, so one whose
/// name begins with one is named by identity.
pub fn to_link(names: Option<&Names<'_>>, text: &str) -> String {
    let is_odd = text.starts_with('@');
    match names {
        Some(names) => match led(names, text) {
            Some(id) if is_odd => id,
            Some(_) => text.to_owned(),
            None => DATUM.into(),
        },
        None if is_odd => DATUM.into(),
        None => text.to_owned(),
    }
}

/// The settings of a question in a command that is offered, but for the view, which each offer carries.
pub fn settings(of: &Asked, names: Option<&Names<'_>>) -> Vec<Word> {
    let mut is_named = false;
    let word = |word: Word| {
        let is_open = is_named && word != "none";
        is_named = word == "--only" || word == "--scope";
        if is_open {
            or_open(names, &word, DATUM)
        } else {
            word
        }
    };
    of.words().into_iter().map(word).collect()
}

/// The group typed alone.
pub fn alone(view: Option<&String>) -> Stop {
    let asked = match view {
        Some(view) => ("view".to_owned(), view.as_str().into()),
        None => ("all".to_owned(), true.into()),
    };
    gone(vec![threads(None, Map::from_iter([asked]))], None)
}

impl ThreadDo {
    /// `names` finds what was named, for a request, which takes identities. With `is_aside`, the view that the
    /// environment names is none, so none is offered. With `is_lost`, the view that was typed is none, and a placeholder
    /// takes its place.
    pub fn told(&self, names: Option<&Names<'_>>, is_aside: bool, is_lost: bool) -> Stop {
        match self {
            ThreadDo::List(list) => {
                let mut asked = asked(&list.asked, names, is_aside);
                if is_lost {
                    asked.insert("view".into(), VIEW.into());
                }
                gone(vec![threads(list.most, asked)], None)
            }
            ThreadDo::Read(read) => read.told(names, is_lost),
            ThreadDo::Post(post) => post.told(names, is_aside, is_lost),
        }
    }
}

impl Read {
    fn told(&self, names: Option<&Names<'_>>, is_lost: bool) -> Stop {
        if self.thread.is_none() {
            return gone(vec![command(&["list", "show", "--help"])], None);
        }
        let mut words = [command(&["list", "show"]), list(names, self.thread.as_ref())].concat();
        if let Some(after) = &self.after {
            words.extend(["--after".into(), or_open(names, after, ITEM)]);
        }
        words.extend(self.part.words());
        words.extend(settings(&self.asked, names));
        gone(vec![words], self.asked.view.as_ref().filter(|_| !is_lost))
    }
}

impl Post {
    fn told(&self, names: Option<&Names<'_>>, is_aside: bool, is_lost: bool) -> Stop {
        let view = self.view.as_ref().filter(|_| !is_aside && !is_lost);
        let by = |words: Vec<Word>| {
            let by = self.by.as_ref().map(|by| or_open(names, by, IDENTITY));
            [words, vec!["--by".into(), by.unwrap_or(IDENTITY.into())]].concat()
        };
        let is_plain = !self.direction && self.answers.is_none() && self.claimed_in.is_none() && self.unless.is_empty();
        if !is_plain {
            let lost = VIEW.to_owned();
            let view = if is_lost { Some(&lost) } else { view };
            return self.saying_unread(gone(vec![self.captured(names, view)], None));
        }
        let mut words = [command(&["datum", "add"]), vec![NAME.into()]].concat();
        match &self.text {
            Some(text) => words.extend(written(&[&format!("dna:text={}", typed_as_text(text))])),
            None => return gone(vec![command(&["datum", "add", "--help"])], None),
        }
        for person in &self.awaits {
            let to = to_link(names, person);
            words.extend(written(&[&format!("dna:awaits=@{to}")]));
        }
        let thread = list(names, self.thread.as_ref());
        let add = [command(&["list", "change"]), thread, vec!["--add".into(), DATUM.into()]].concat();
        gone(vec![by(words), by(add)], view)
    }

    /// The refusal, which also says what the request does not have, because it could not be read.
    fn saying_unread(&self, stop: Stop) -> Stop {
        let Stop::Misread(mut refused, next) = stop else {
            return stop;
        };
        let unread = self.unless.iter();
        for one in unread.filter(|one| serde_json::from_str::<Value>(one).is_err()) {
            let said = refused["message"].as_str().unwrap_or_default();
            refused["message"] = format!("{said}. {one:?} is no JSON, so it is left out of what is offered").into();
        }
        Stop::Misread(refused, next)
    }

    /// The same as a capture, for what no command says. Who acts and each datum are named there by an identity, and what
    /// leads to nothing by a placeholder.
    fn captured(&self, names: Option<&Names<'_>>, view: Option<&String>) -> Vec<Word> {
        let id = |text: Option<&String>, other: &str| -> String {
            let found = text.and_then(|text| match names {
                Some(names) => led(names, text),
                None => Some(text.clone()).filter(|text| is_identity(text)),
            });
            found.unwrap_or_else(|| other.to_owned())
        };
        let mut datums = vec![json!({ "key": "it" })];
        let mut says = |field: &str, put: &dyn Fn(&mut Value)| {
            let mut fact = json!({ "connects": { "subject": "#it", "field": field } });
            put(&mut fact);
            datums.push(fact);
        };
        says("dna:text", &|fact| {
            fact["content"] = self.text.as_deref().unwrap_or(TEXT).into()
        });
        for person in &self.awaits {
            says("dna:awaits", &|fact| {
                fact["connects"]["value"] = id(Some(person), DATUM).into()
            });
        }
        if self.direction {
            datums.push(json!({ "connects": { "typed": "#it", "type": "dna:direction" } }));
        }
        if let Some(answered) = &self.answers {
            datums[0]["connects"]["answers"] = id(Some(answered), DATUM).into();
        }
        if let Some(claimed) = &self.claimed_in {
            for datum in &mut datums {
                datum["connects"]["claimed_in"] = id(Some(claimed), DATUM).into();
            }
        }
        datums.push(json!({ "connects": { "member": "#it", "set": id(self.thread.as_ref(), DATUM) } }));
        let mut request = json!({ "do": "capture", "by": id(self.by.as_ref(), IDENTITY), "datums": datums });
        request["view"] = view.map_or(VIEW, String::as_str).into();
        let unless: Vec<Value> = self
            .unless
            .iter()
            .filter_map(|one| serde_json::from_str(one).ok())
            .collect();
        if !unless.is_empty() {
            request["unless"] = unless.into();
        }
        sent(&request)
    }
}
