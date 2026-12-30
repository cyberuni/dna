//! A new datum, with its name and the aliases that find it again. `datum add` and `list add` make one.

use super::{
    alias::tell_also_name_of,
    facts::{all_named, command, joined, pair, sources, with_by, with_sources, written, Facts, Reasons},
    included::add_note,
    links::{self, typed_as_text, Kept, Reads},
    names::{can_be_given, is_identity, Names},
    old_thread,
    run::{content, Cli, Stop, Told},
    steps::{self, Word, DATUM, IDENTITY, NAME},
    word_beside::{self, WordBeside},
};
use crate::service::caseless;
use serde_json::{json, Map, Value};

/// What a new datum is given.
pub struct New<'t> {
    pub text: Option<&'t str>,
    pub name: Option<&'t str>,
    pub aliases: &'t [String],
    /// Each role, and what it connects, as identities.
    pub connects: Map<String, Value>,
    /// What its name was worked out from.
    pub from: Vec<String>,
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
            let mut fact = json!({ "content": name, "connects": { "subject": "#it", "field": "dna:name" } });
            if !self.from.is_empty() {
                fact["connects"]["derived_from"] = self.from.clone().into();
            }
            datums.push(fact);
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
            guards.push(json!({ "do": "alias", "alias": alias, "any_case": true, "asked": names.now()? }));
        }
        Ok(guards)
    }

    /// Refuses what `alias add` refuses, for each alias of the new datum.
    pub fn can_be_made(&self, names: &Names<'_>) -> Result<(), Stop> {
        if let Some(name) = self.name {
            can_be_given(name)?;
        }
        let aliases = self.distinct();
        for (at, alias) in aliases.iter().enumerate() {
            names.can_be_an_alias(alias, None)?;
            if let Some(one) = aliases[..at].iter().find(|one| caseless(one) == caseless(alias)) {
                let why = format!("{one:?} and {alias:?} differ only by case. Give only one of the two");
                return Err(Stop::refused("not-an-alias", why));
            }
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
                taken_already(cli, names, alias, None, by, found, None)
            }
            _ => refused.into(),
        }
    }
}

/// Refuses an alias that is in use, or that differs only by case from one that is, and says what that one leads to.
/// `datum` is the one that the alias was to be given to, when it was in the store.
pub fn taken_already(
    cli: &Cli<'_>,
    names: &Names<'_>,
    alias: &str,
    datum: Option<&str>,
    by: &str,
    found: Vec<String>,
    // The alias that is being changed, and its datum. It does not stand in the way.
    changed: Option<(&str, &str)>,
) -> Stop {
    let told = names
        .view()
        .map(str::to_owned)
        .and_then(|view| Ok((view, names.aliases_like(alias)?)));
    let (view, mut in_use) = match told {
        Ok(told) => told,
        Err(stop) => return stop,
    };
    in_use.retain(|(text, of)| changed != Some((text.as_str(), of.as_str())));
    // The alias that stands in the way: this very text, or else one that differs from it by case. What is said, and
    // what is offered, is of that one alone.
    let held = match in_use.iter().any(|(held, _)| held == alias) {
        true => alias.to_owned(),
        false => in_use
            .first()
            .map_or_else(|| alias.to_owned(), |(held, _)| held.clone()),
    };
    let mut of_held: Vec<String> = in_use
        .into_iter()
        .filter_map(|(text, of)| (text == held).then_some(of))
        .collect();
    of_held.dedup();
    let found = if of_held.is_empty() { found } else { of_held };
    let labels = match cli.labels(names, &found) {
        Ok(labels) => labels,
        Err(stop) => return stop,
    };
    let is_own = matches!(found.as_slice(), [one] if Some(one.as_str()) == datum);
    let message = match (held == alias, is_own) {
        (true, true) => format!("{alias:?} is an alias of {labels} already"),
        (true, false) => format!("the alias {alias:?} leads to {labels} already"),
        (false, _) => {
            format!("{alias:?} differs only by case from the alias {held:?}, which leads to {labels} already")
        }
    };
    let refused = json!({ "cause": "already-there", "message": message, "found": found });
    let next = match is_own {
        true => Told::Datums(found, Some(view)),
        false => Told::Taken(found, held, by.into(), view),
    };
    Stop::offered(refused, next)
}

/// The datums whose alias or name differs from a new name only by case. It is only said, as what the name leads to as
/// an alias is.
pub fn differing_by_case(names: &Names<'_>, name: Option<&str>) -> Vec<Value> {
    let Some(name) = name.filter(|_| names.view_if_any().is_some()) else {
        return vec![];
    };
    let all = || -> Result<Vec<String>, Stop> {
        let exact = [names.alias(name)?, names.having_with_views(name, false)?].concat();
        let mut found = [names.alias_in_any_case(name)?, names.having_with_views(name, true)?].concat();
        found.retain(|one| !exact.contains(one));
        found.sort_unstable();
        found.dedup();
        Ok(found)
    };
    all().unwrap_or_default().into_iter().map(Value::from).collect()
}

/// What the name of a new datum leads to as an alias, which is read before a name. Asked before the datum is made. It
/// is only said, so what cannot be asked, such as with no view, is left out.
pub fn name_is_alias_of(names: &Names<'_>, name: Option<&str>) -> Vec<Value> {
    let found = name
        .filter(|_| names.view_if_any().is_some())
        .and_then(|name| names.alias(name).ok());
    found.unwrap_or_default().into_iter().map(Value::from).collect()
}

/// Tells a hint that names some datums. It is told after the write, so one that cannot be told is left out and never
/// makes the command fail (reach#R1246).
pub fn hinted<'a>(
    cli: &Cli<'_>,
    names: &Names<'_>,
    part: &'a str,
    ids: Vec<Value>,
    lead: &mut Vec<(&'a str, Value)>,
    answer: &mut Value,
) {
    if ids.is_empty() {
        return;
    }
    if let Ok(shown) = cli.named(names, &ids) {
        lead.push((part, shown.into()));
        answer[part] = ids.into();
    }
}

/// Tells which others have the name of a new datum (datums#R1045).
pub fn tell_name_is_also_of(
    cli: &Cli<'_>,
    names: &Names<'_>,
    also: Vec<String>,
    lead: &mut Vec<(&str, Value)>,
    answer: &mut Value,
) {
    if also.is_empty() {
        return;
    }
    let also: Vec<Value> = also.into_iter().map(Value::from).collect();
    let most = also.len().min(cli.out.rows());
    // Only a hint, told after the write, so what cannot be named is left out (reach#R1246).
    if let Ok(shown) = cli.named(names, &also[..most]) {
        if most < also.len() {
            lead.push(("name_is_also_of_count", also.len().into()));
        }
        lead.push(("name_is_also_of", shown.into()));
        answer["name_is_also_of"] = also.into();
    }
}

/// What follows from a name that is read as something else before it is read as a name.
pub fn notes_of_name(names: &Names<'_>, name: &str) -> Result<Vec<String>, Stop> {
    let mut notes = vec![];
    if is_identity(name) {
        notes.push(format!(
            "{name:?} has the form of an identity, and is read as one. Name this datum by its identity"
        ));
    } else if names.word(name)?.is_some() {
        notes.push(format!(
            "{name:?} is a word of DNA, and is read as that word. Name this datum by its identity"
        ));
    }
    Ok(notes)
}

#[derive(clap::Args)]
pub struct Add {
    /// What the datum is called, kept as a text exactly as typed. One with spaces needs quotes, and one that starts with a
    /// dash goes after `--`, behind all options
    #[arg(allow_negative_numbers = true)]
    name: Option<String>,
    /// Facts about it. The first `=` parts the two. The name of a new field has letters from A to Z, digits, `_`, and
    /// `-`, and begins with a letter. A value that begins with `@` links to a datum, by its identity, alias,
    /// or name, as in friend=@ben, and `@@ben` is the text "@ben". A longer text is dna:text='...'. A number, `true`, or
    /// `false` is kept as one when written as DNA writes it back, and `count='"12"'` keeps a number as text
    #[arg(value_name = "FIELD=VALUE", allow_negative_numbers = true)]
    pairs: Vec<String>,
    /// A text that finds the datum again, such as `acme/shop#12`
    #[arg(long = "alias", value_name = "ALIAS")]
    aliases: Vec<String>,
    /// A source: a datum that the text was derived from, which means worked out from. DNA says when the text is stale. Name the one fact that you used:
    /// after a whole thing, each new fact about it makes the text stale
    #[arg(long, value_name = "DATUM")]
    derived_from: Vec<String>,
    /// The name, as 0.1.0 took it.
    #[arg(long = "name", id = "old-name", hide = true)]
    old_name: Option<String>,
    /// What it connects, as 0.1.0 took it.
    #[arg(long = "connect", hide = true)]
    connects: Vec<String>,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
}

impl Add {
    /// This command with another name and other facts. Without a name, a placeholder stands for it.
    fn typed(&self, name: Option<&str>, pairs: &[String]) -> Vec<Word> {
        self.typed_from(name, pairs, &self.derived_from)
    }

    fn typed_from(&self, name: Option<&str>, pairs: &[String], from: &[String]) -> Vec<Word> {
        with_by(with_sources(self.said(name, pairs), from), &self.by)
    }

    /// The same up to its sources and who says it.
    fn said(&self, name: Option<&str>, pairs: &[String]) -> Vec<Word> {
        let mut words = command(&["datum", "add"]);
        words.push(name.map_or(NAME.into(), steps::written));
        words.extend(pairs.iter().map(|word| steps::written(word)));
        for alias in &self.aliases {
            words.extend(command(&["--alias"]));
            words.push(steps::written(alias));
        }
        words
    }

    fn misread(&self, message: &str, offered: Vec<Word>) -> Stop {
        let refused = json!({ "cause": "not-understood", "message": message });
        Stop::misread(refused, Told::Commands(vec![offered], self.view.clone()))
    }

    /// Whether it was typed with `--name` or `--connect` of 0.1.0.
    pub fn is_old(&self) -> bool {
        self.old_name.is_some() || !self.connects.is_empty()
    }

    /// Refuses `--name` and `--connect` of 0.1.0, and offers the command of today. With names, what leads to nothing or to
    /// several is a placeholder, and never a text (commands#R1369).
    pub fn is_now(&self, names: Option<&Names<'_>>) -> Stop {
        let mut pairs = vec![];
        let name = match (&self.old_name, &self.name) {
            (Some(name), text) => {
                pairs.extend(text.iter().map(|text| format!("dna:text={}", typed_as_text(text))));
                Some(name)
            }
            (None, text) => text.as_ref(),
        };
        pairs.extend(self.pairs.iter().cloned());
        let (mut unread, mut of_words) = (String::new(), None);
        for connect in &self.connects {
            let Some((role, to)) = connect.split_once('=').filter(|(role, _)| !role.trim().is_empty()) else {
                unread += &format!(". {connect:?} is no <role>=<datum>, so it is left out of what is offered");
                continue;
            };
            // What a datum was about has no word of its own any more: it is a fact as any other.
            let field = if role == "subject" { "about" } else { role };
            let word = match names {
                Some(names) => WordBeside::of_thing(field, names, || None),
                None => WordBeside::of(field, None),
            };
            let word = word.as_ref().map_or(field, |one| one.word());
            of_words = of_words.or(links::holds_words(word).then(|| word.to_owned()));
            pairs.push(format!("{field}=@{}", old_thread::to_link(names, to)));
        }
        let message = match self.old_name.is_some() {
            true => "`--name` is gone: the name comes first, as in `datum add <name> <field>=<value>`",
            false => "`--connect` is gone: a fact links with `@`, as in `datum add <name> <field>=@<datum>`",
        };
        let message = format!("{message}{unread}");
        // It could only be offered as a text, and a link was meant.
        if let Some(field) = of_words {
            let message = format!("{message}. The field `{field}` holds words, so it links to nothing");
            let refused = json!({ "cause": "not-understood", "message": message });
            return Stop::misread(
                refused,
                Told::Commands(vec![command(&["datum", "add", "--help"])], None),
            );
        }
        let mut offered = self.said(name.map(String::as_str), &pairs);
        for from in &self.derived_from {
            offered.extend(["--derived-from".into(), old_thread::or_open(names, from, DATUM)]);
        }
        offered.extend(["--by".into(), old_thread::or_open(names, &self.by, IDENTITY)]);
        self.misread(&message, offered)
    }

    pub fn understood(&self) -> Result<(), Stop> {
        if self.is_old() {
            return Err(self.is_now(None));
        }
        let Some(name) = self.name.as_deref() else {
            let message = "datum add takes the name first, and then field=value";
            return Err(match self.aliases.is_empty() {
                true => Stop::NotUnderstood(message.into()),
                false => self.misread(message, self.typed(None, &[])),
            });
        };
        if self.pairs.iter().any(|word| !word.contains('=')) {
            // Words before the first `field=value` belong to the name, such as when its quotes were forgotten.
            let of_name = self.pairs.iter().take_while(|word| pair(word).is_none()).count();
            let name = [&[name.to_owned()], &self.pairs[..of_name]].concat().join(" ");
            let message = "each word after the name is field=value. A name or a value with spaces needs quotes";
            return Err(self.misread(message, self.typed(Some(&name), &joined(&self.pairs[of_name..]))));
        }
        if name.trim().is_empty() {
            return Err(Stop::refused(
                "not-named",
                "a datum needs a name, and an empty text is none",
            ));
        }
        if self
            .pairs
            .iter()
            .any(|word| pair(word).is_none_or(|(field, _)| field.trim().is_empty()))
        {
            return Err(Stop::refused("not-named", "a field needs a text"));
        }
        Ok(())
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        // A `name=Tom` in the place of the name can be meant for a word of DNA as much as one after it (reach#R1281).
        let all: Vec<String> = self.name.iter().chain(&self.pairs).cloned().collect();
        let beside = WordBeside::all_of(&all, &names, || None);
        self.add(cli, &names, &beside)
            .map_err(|stop| word_beside::refused(&beside, &names, None, stop))
    }

    fn add(&self, cli: &Cli<'_>, names: &Names<'_>, beside: &[WordBeside]) -> Result<(), Stop> {
        let name = self.name.as_deref().unwrap_or_default();
        if !self.aliases.is_empty() || !self.pairs.is_empty() {
            names.view()?;
        }
        let by = names.person(&self.by)?;
        let from = sources(names, &self.derived_from, &|from| {
            self.typed_from(Some(name), &self.pairs, from)
        })?;
        // The facts name what they were worked out from, and the name does when there is none.
        let (of_name, of_facts) = match self.pairs.is_empty() {
            true => (from, vec![]),
            false => (vec![], from),
        };
        let new = New {
            text: None,
            name: Some(name),
            aliases: &self.aliases,
            connects: Map::new(),
            from: of_name,
        };
        let checked = |pairs: &[String]| -> Result<Facts, Stop> {
            Facts::read(
                names,
                "#it",
                pairs,
                Reasons {
                    because: vec![],
                    from: of_facts.clone(),
                },
                None,
            )
        };
        let can = |pairs: &[String]| -> Result<bool, Stop> {
            new.can_be_made(names)?;
            for alias in &self.aliases {
                if !names.aliases_like(alias)?.is_empty() {
                    return Ok(false);
                }
            }
            checked(pairs)?.build(names)?;
            Ok(true)
        };
        all_named(names, &self.pairs, &|pairs| self.typed(Some(name), pairs))?;
        links::all_lead(
            names,
            &self.pairs,
            Reads::Pairs,
            &self.by,
            &|pairs| self.typed(Some(name), pairs),
            &|pairs| can(pairs).unwrap_or(false),
        )?;
        let facts = checked(&self.pairs)?;
        new.can_be_made(names)?;
        let mut notes = notes_of_name(names, name)?;
        if name.contains('=') {
            notes.push(format!(
                "{name:?} is the name. The name comes first, and field=value after it"
            ));
        }
        let also = names.having_with_views(name, false)?;
        let taken = name_is_alias_of(names, Some(name));
        let like = differing_by_case(names, Some(name));
        // Another command may make a field between looking and capturing. Then it is used.
        let mut tries = 0;
        let (built, mut answer) = loop {
            tries += 1;
            let built = facts.build(names)?;
            let datums = [new.datums(), built.datums.clone()].concat();
            let mut unless = new.guards(names)?;
            let of_aliases = unless.len() as u64;
            unless.extend(built.unless.iter().cloned());
            let capture =
                json!({ "do": "capture", "by": by, "datums": datums, "unless": unless, "view": names.view_if_any() });
            match names.ask(&capture) {
                Ok(answer) => break (built, answer),
                Err(Stop::Refused(refused))
                    if refused["cause"] == "already-there"
                        && refused["question"].as_u64().is_some_and(|at| at >= of_aliases)
                        && tries < 3 => {}
                Err(stop) => return Err(stop.map_refused(|refused| new.taken(cli, names, &self.by, refused))),
            }
        };
        notes.extend(built.notes(cli, names)?);
        let id = answer["keys"]["it"].as_str().unwrap_or_default().to_owned();
        let mut steps = cli.out.steps();
        let shows = self.aliases.first().unwrap_or(&id);
        steps.command(
            &[command(&["datum", "show"]), written(&[shows])].concat(),
            names.view_if_any(),
        );
        let mut lead = vec![("datum", id.as_str().into()), ("name", cli.out.cut(name.into()))];
        answer["datum"] = id.as_str().into();
        answer["name"] = name.into();
        if !self.aliases.is_empty() {
            lead.push(("aliases", self.aliases.clone().into()));
            answer["aliases"] = self.aliases.clone().into();
        }
        let kept = built.kept(&facts, &answer);
        let rows: Vec<Value> = kept.iter().map(Kept::row).collect();
        if !rows.is_empty() {
            lead.push(("facts", links::shown(cli, names, &rows)?.into()));
        }
        answer["facts"] = rows.into();
        tell_name_is_also_of(cli, names, also, &mut lead, &mut answer);
        hinted(cli, names, "name_is_alias_of", taken, &mut lead, &mut answer);
        hinted(cli, names, "name_differs_by_case_from", like, &mut lead, &mut answer);
        notes.extend(tell_also_name_of(
            cli,
            names,
            &self.aliases,
            &id,
            &mut lead,
            &mut answer,
        ));
        if !kept.is_empty() {
            links::tell_could(cli, names, &kept, &self.by, &mut lead, &mut answer, &mut steps)?;
        }
        let ends = |words| with_by(with_sources(words, &self.derived_from), &self.by);
        let (said, offered) = word_beside::told(beside, names, &id, &ends)?;
        notes.extend(said);
        for words in offered {
            steps.command(&words, names.view_if_any());
        }
        cli.tell_entered(names, &mut lead, &mut answer);
        if !notes.is_empty() {
            add_note(&mut lead, &mut answer, &notes.join(". "));
        }
        built.lead_to_others(names, &answer, &mut steps);
        cli.told_apart(&answer, &lead, steps);
        Ok(())
    }
}
