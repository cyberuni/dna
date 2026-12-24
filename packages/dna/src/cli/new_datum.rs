//! A new datum, with its name and the handles that find it again. `datum add` and `set add` make one.

use super::{
    names::{is_identity, listed, Names},
    run::{content, Cli, Stop, Told},
};
use serde_json::{json, Map, Value};

/// What a new datum is given.
pub struct New<'t> {
    pub text: Option<&'t str>,
    pub name: Option<&'t str>,
    pub handles: &'t [String],
    /// Each role, and what it connects, as identities.
    pub connects: Map<String, Value>,
}

impl New<'_> {
    /// The datums of the capture. The new one is the first, with the key `it`.
    pub fn datums(&self) -> Vec<Value> {
        let mut first = json!({ "key": "it", "connects": self.connects });
        if let Some(text) = self.text {
            first["content"] = content(text);
        }
        let mut datums = vec![first];
        if let Some(name) = self.name {
            datums.push(json!({ "content": name, "connects": { "subject": "#it", "field": "name" } }));
        }
        for (at, handle) in self.distinct().into_iter().enumerate() {
            let key = format!("handle{at}");
            datums.push(json!({ "key": key, "content": handle }));
            datums.push(json!({ "connects": { "alias": format!("#{key}"), "of": "#it" } }));
        }
        datums
    }

    fn distinct(&self) -> Vec<&String> {
        let mut handles: Vec<&String> = vec![];
        for handle in self.handles {
            if !handles.contains(&handle) {
                handles.push(handle);
            }
        }
        handles
    }

    /// The questions that must find nothing, so that a handle leads to one datum only.
    pub fn guards(&self, names: &Names<'_>) -> Result<Vec<Value>, Stop> {
        let mut guards = vec![];
        for handle in self.distinct() {
            guards.push(json!({ "do": "handle", "handle": handle, "asked": names.now()? }));
        }
        Ok(guards)
    }

    /// Says which handle is taken, and by what, when a guard of this datum refused.
    pub fn taken(&self, refused: Value) -> Stop {
        let at = refused["question"].as_u64().and_then(|at| usize::try_from(at).ok());
        let handle = at.and_then(|at| self.distinct().get(at).copied());
        match handle {
            Some(handle) if refused["cause"] == "already-there" => {
                let found: Vec<String> = refused["found"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(Into::into)
                    .collect();
                let message = format!("the handle {handle:?} leads to {} already", listed(&found));
                let refused = json!({ "cause": "already-there", "message": message, "found": found });
                Stop::offered(refused, Told::Get(found))
            }
            _ => refused.into(),
        }
    }
}

#[derive(clap::Args)]
pub struct Add {
    /// The content of the datum. A number, `true`, or `false` is kept as one when written as DNA writes it back.
    /// Anything else, such as `1.10`, is a text. `'"12"'` keeps a number as text
    #[arg(allow_negative_numbers = true)]
    text: Option<String>,
    /// What the datum is called, as a fact in the field `name`
    #[arg(long)]
    name: Option<String>,
    /// A text that finds the datum again, such as `acme/shop#12`
    #[arg(long = "handle", value_name = "HANDLE")]
    handles: Vec<String>,
    /// Connect a datum, as `role=datum`
    #[arg(long = "connect", value_parser = pair, value_name = "ROLE=DATUM")]
    connects: Vec<(String, String)>,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The instance in use, by name or identity
    #[arg(long, short, env = "DNA_INSTANCE")]
    pub instance: Option<String>,
}

fn pair(text: &str) -> Result<(String, String), String> {
    let (role, to) = text.split_once('=').ok_or("write it as role=datum")?;
    Ok((role.into(), to.into()))
}

impl Add {
    pub fn understood(&self) -> Result<(), Stop> {
        if self.text.is_none() && self.name.is_none() && self.handles.is_empty() {
            let why = "datum add needs a text, --name, or --handle";
            return Err(Stop::NotUnderstood(why.into()));
        }
        Ok(())
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.instance.as_deref());
        if !self.handles.is_empty() {
            names.instance()?;
        }
        let by = names.person(&self.by)?;
        let mut connects = Map::new();
        for (role, to) in &self.connects {
            let (role, to) = (names.datum(role)?, names.datum(to)?);
            if let Value::Array(all) = connects.entry(role).or_insert_with(|| json!([])) {
                all.push(to.into());
            }
        }
        let new = New {
            text: self.text.as_deref(),
            name: self.name.as_deref(),
            handles: &self.handles,
            connects,
        };
        let capture = json!({ "do": "capture", "by": by, "datums": new.datums(), "unless": new.guards(&names)? });
        let answer = names
            .ask(&capture)
            .map_err(|stop| stop.map_refused(|refused| new.taken(refused)))?;
        let id = answer["keys"]["it"].as_str().unwrap_or_default().to_owned();
        let mut steps = cli.out.steps();
        match (self.handles.first(), names.instance_if_any()) {
            (Some(handle), Some(instance)) if !is_identity(handle) => {
                steps.offer(&["datum", "find", handle], Some(instance));
            }
            _ => steps.offer(&["datum", "get", &id], None),
        }
        cli.captured(&answer, &[("datum", id.as_str().into())], steps);
        Ok(())
    }
}
