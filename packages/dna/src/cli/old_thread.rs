//! The group `thread` that 0.1.0 had. A thread is a list, so each command is refused, and tells the command of today, made
//! from what was typed (reach#R894).

use super::{
    facts::{command, with_by, written},
    names::Names,
    run::{Stop, Told},
    steps::{Word, DATUM, IDENTITY, NAME, TEXT, VIEW},
    Asked, Part,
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

/// A request, as `do` sends it.
fn sent(request: &Value) -> Vec<Word> {
    [command(&["do"]), written(&[&request.to_string()])].concat()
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
    let asked = names
        .and_then(|names| of.resolved(names).ok())
        .unwrap_or_else(|| of.json());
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
    /// environment names is none, so none is offered.
    pub fn told(&self, names: Option<&Names<'_>>, is_aside: bool) -> Stop {
        match self {
            ThreadDo::List(list) => gone(vec![threads(list.most, asked(&list.asked, names, is_aside))], None),
            ThreadDo::Read(read) => read.told(),
            ThreadDo::Post(post) => post.told(names, is_aside),
        }
    }
}

impl Read {
    fn told(&self) -> Stop {
        let Some(thread) = &self.thread else {
            return gone(vec![command(&["set", "show", "--help"])], None);
        };
        let mut words = [command(&["set", "show"]), written(&[thread])].concat();
        if let Some(after) = &self.after {
            words.extend(command(&["--after", after]));
        }
        words.extend(self.part.words());
        words.extend(self.asked.words());
        gone(vec![words], self.asked.view.as_ref())
    }
}

impl Post {
    fn told(&self, names: Option<&Names<'_>>, is_aside: bool) -> Stop {
        let view = self.view.as_ref().filter(|_| !is_aside);
        let by = |words: Vec<Word>| match &self.by {
            Some(by) => with_by(words, by),
            None => [words, vec!["--by".into(), IDENTITY.into()]].concat(),
        };
        let thread = match &self.thread {
            Some(thread) => written(&[thread]),
            None => vec![DATUM.into()],
        };
        let is_plain = !self.direction && self.answers.is_none() && self.claimed_in.is_none() && self.unless.is_empty();
        if !is_plain {
            return gone(vec![self.captured(names, view)], None);
        }
        let mut words = [command(&["datum", "add"]), vec![NAME.into()]].concat();
        match &self.text {
            Some(text) => words.extend(written(&[&format!("dna:text={}", super::facts::as_value(text))])),
            None => return gone(vec![command(&["datum", "add", "--help"])], None),
        }
        for person in &self.awaits {
            words.extend(written(&[&format!("dna:awaits=@{person}")]));
        }
        let add = [command(&["set", "add"]), thread, vec![DATUM.into()]].concat();
        gone(vec![by(words), by(add)], view)
    }

    /// The same as a capture, for what no command says. Who acts and each datum are named there by an identity.
    fn captured(&self, names: Option<&Names<'_>>, view: Option<&String>) -> Vec<Word> {
        let id = |text: &str| -> String {
            let found = names.and_then(|names| match names.view_if_any() {
                Some(_) => names.datum(text).ok(),
                None => names.of_whole_store().datum(text).ok(),
            });
            found.unwrap_or_else(|| text.to_owned())
        };
        let or = |text: &Option<String>, other: &str| text.clone().unwrap_or_else(|| other.to_owned());
        let mut datums = vec![json!({ "key": "it" })];
        let mut says = |field: &str, put: &dyn Fn(&mut Value)| {
            let mut fact = json!({ "connects": { "subject": "#it", "field": field } });
            put(&mut fact);
            datums.push(fact);
        };
        says("dna:text", &|fact| fact["content"] = or(&self.text, TEXT).into());
        for person in &self.awaits {
            says("dna:awaits", &|fact| fact["connects"]["value"] = id(person).into());
        }
        if self.direction {
            datums.push(json!({ "connects": { "typed": "#it", "type": "dna:direction" } }));
        }
        if let Some(answered) = &self.answers {
            datums[0]["connects"]["answers"] = id(answered).into();
        }
        if let Some(claimed) = &self.claimed_in {
            for datum in &mut datums {
                datum["connects"]["claimed_in"] = id(claimed).into();
            }
        }
        datums.push(json!({ "connects": { "member": "#it", "set": id(&or(&self.thread, DATUM)) } }));
        let mut request = json!({ "do": "capture", "by": id(&or(&self.by, IDENTITY)), "datums": datums });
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
