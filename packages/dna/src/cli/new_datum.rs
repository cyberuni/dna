//! A new datum, with its name and the aliases that find it again. `datum add` and `set add` make one.

use super::{
    names::{is_identity, Names},
    run::{content, Cli, Stop, Told},
};
use serde_json::{json, Map, Value};

/// What a new datum is given.
pub struct New<'t> {
    pub text: Option<&'t str>,
    pub name: Option<&'t str>,
    pub aliases: &'t [String],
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
        for (at, alias) in self.distinct().into_iter().enumerate() {
            let key = format!("alias{at}");
            datums.push(json!({ "key": key, "content": alias }));
            datums.push(json!({ "connects": { "alias": format!("#{key}"), "of": "#it" } }));
        }
        datums
    }

    fn distinct(&self) -> Vec<&String> {
        let mut aliases: Vec<&String> = vec![];
        for alias in self.aliases {
            if !aliases.contains(&alias) {
                aliases.push(alias);
            }
        }
        aliases
    }

    /// The questions that must find nothing, so that an alias leads to one datum only.
    pub fn guards(&self, names: &Names<'_>) -> Result<Vec<Value>, Stop> {
        let mut guards = vec![];
        for alias in self.distinct() {
            guards.push(json!({ "do": "alias", "alias": alias, "asked": names.now()? }));
        }
        Ok(guards)
    }

    /// Refuses what `alias add` refuses, for each alias of the new datum.
    pub fn can_be_made(&self, names: &Names<'_>) -> Result<(), Stop> {
        for alias in self.distinct() {
            names.can_be_an_alias(alias, None)?;
        }
        Ok(())
    }

    /// Says which alias is taken, and by what, when a guard of this datum refused.
    pub fn taken(&self, cli: &Cli<'_>, names: &Names<'_>, by: &str, refused: Value) -> Stop {
        let at = refused["question"].as_u64().and_then(|at| usize::try_from(at).ok());
        let alias = at.and_then(|at| self.distinct().get(at).copied());
        match alias {
            Some(alias) if refused["cause"] == "already-there" => {
                let found: Vec<String> = refused["found"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(Into::into)
                    .collect();
                let told = names
                    .view()
                    .map(str::to_owned)
                    .and_then(|view| Ok((view, cli.labels(names, &found)?)));
                let (view, labels) = match told {
                    Ok(told) => told,
                    Err(stop) => return stop,
                };
                let message = format!("the alias {alias:?} leads to {labels} already");
                let refused = json!({ "cause": "already-there", "message": message, "found": found });
                Stop::offered(refused, Told::Taken(found, alias.clone(), by.into(), view))
            }
            _ => refused.into(),
        }
    }
}

/// What the name of a new datum leads to as an alias, which is read before a name. Asked before the datum is made. It
/// is only said, so what cannot be asked, such as with no view, is left out.
pub fn name_is_alias_of(names: &Names<'_>, name: Option<&str>) -> Vec<Value> {
    let found = name
        .filter(|_| names.view_if_any().is_some())
        .and_then(|name| names.alias(name).ok());
    found.unwrap_or_default().into_iter().map(Value::from).collect()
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
    #[arg(long = "alias", value_name = "ALIAS")]
    aliases: Vec<String>,
    /// Connect a datum, as `role=datum`
    #[arg(long = "connect", value_parser = pair, value_name = "ROLE=DATUM")]
    connects: Vec<(String, String)>,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
}

fn pair(text: &str) -> Result<(String, String), String> {
    let (role, to) = text.split_once('=').ok_or("write it as role=datum")?;
    Ok((role.into(), to.into()))
}

impl Add {
    pub fn understood(&self) -> Result<(), Stop> {
        if self.text.is_none() && self.name.is_none() && self.aliases.is_empty() {
            let why = "datum add needs a text, --name, or --alias";
            return Err(Stop::NotUnderstood(why.into()));
        }
        Ok(())
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        if !self.aliases.is_empty() {
            names.view()?;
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
            aliases: &self.aliases,
            connects,
        };
        new.can_be_made(&names)?;
        let capture = json!({ "do": "capture", "by": by, "datums": new.datums(), "unless": new.guards(&names)? });
        let taken = name_is_alias_of(&names, self.name.as_deref());
        let mut answer = names
            .ask(&capture)
            .map_err(|stop| stop.map_refused(|refused| new.taken(cli, &names, &self.by, refused)))?;
        let id = answer["keys"]["it"].as_str().unwrap_or_default().to_owned();
        let mut steps = cli.out.steps();
        match (self.aliases.first(), names.view_if_any()) {
            (Some(alias), Some(view)) if !is_identity(alias) => {
                steps.offer(&["datum", "find", alias], Some(view));
            }
            _ => steps.offer(&["datum", "get", &id], None),
        }
        let mut lead = vec![("datum", id.as_str().into())];
        if !taken.is_empty() {
            lead.push(("name_is_alias_of", cli.named(&names, &taken)?.into()));
            answer["name_is_alias_of"] = taken.into();
        }
        cli.captured(&answer, &lead, steps);
        Ok(())
    }
}
