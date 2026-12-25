//! `datum alias` gives a datum that is there a text that leads to it.

use super::{
    names::{is_identity, listed, Names},
    run::{Cli, Stop, Told},
};
use serde_json::{json, Value};

#[derive(clap::Args)]
pub struct Give {
    /// The datum, by identity, alias, or name
    datum: String,
    /// The text that is to lead to it, such as `ada-work`
    alias: String,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
}

impl Give {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let view = names.view()?.to_owned();
        self.can_be_an_alias(&names)?;
        let by = names.person(&self.by)?;
        // Nobody would read an alias that does not count in the view.
        if !names.included()?.contains(&by) {
            let message = format!(
                "the view does not include {:?}, so an alias that they give does not count in it",
                self.by
            );
            let refused = json!({ "cause": "not-included", "message": message });
            return Err(Stop::offered(refused, Told::Views));
        }
        let datum = names.datum(&self.datum)?;
        let alias = &self.alias;
        let datums = json!([
            { "key": "alias", "content": alias },
            { "connects": { "alias": "#alias", "of": datum } },
        ]);
        let unless = json!([{ "do": "alias", "alias": alias, "asked": names.now()? }]);
        let capture = json!({ "do": "capture", "by": by, "datums": datums, "unless": unless });
        let answer = names
            .ask(&capture)
            .map_err(|stop| stop.map_refused(|refused| self.taken(&datum, refused)))?;
        let mut steps = cli.out.steps();
        match alias.starts_with('-') {
            // It would be read as an option.
            true => steps.offer(&["datum", "get", &datum], None),
            false => steps.offer(&["datum", "find", alias], Some(&view)),
        }
        let lead = [("datum", datum.as_str().into()), ("alias", alias.as_str().into())];
        cli.captured(&answer, &lead, steps);
        Ok(())
    }

    /// A text that is read as something else, before any alias is, would never lead where it was given.
    fn can_be_an_alias(&self, names: &Names<'_>) -> Result<(), Stop> {
        let alias = &self.alias;
        let why = if alias.trim().is_empty() {
            "an empty text is no alias".to_owned()
        } else if is_identity(alias) {
            format!("{alias:?} has the form of an identity, and is read as one. Use another text")
        } else if names.word(alias)?.is_some() {
            format!("{alias:?} is a word of DNA, and is read as that word. Use another text")
        } else {
            return Ok(());
        };
        Err(Stop::refused("not-an-alias", why))
    }

    /// Says what the alias leads to already, when the guard refused.
    fn taken(&self, datum: &str, refused: Value) -> Stop {
        if refused["cause"] != "already-there" {
            return refused.into();
        }
        let found: Vec<String> = refused["found"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(Into::into)
            .collect();
        let alias = &self.alias;
        let message = match found.as_slice() {
            [one] if one == datum => format!("{alias:?} is an alias of {datum} already"),
            _ => format!("the alias {alias:?} leads to {} already", listed(&found)),
        };
        let refused = json!({ "cause": "already-there", "message": message, "found": found });
        Stop::offered(refused, Told::Get(found))
    }
}
