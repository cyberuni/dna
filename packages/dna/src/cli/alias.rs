//! `dna alias`: gives, changes, removes, shows and lists the texts that lead to a datum. Each one is read in the view in use.

use super::Part;
use super::{
    names::{listed, Names},
    run::{Cli, Stop, Told, SHOWN},
    shown::{self, Shown},
    steps::{Steps, ALIAS, IDENTITY},
};
use clap::Subcommand;
use serde_json::{json, Map, Value};

#[derive(Subcommand)]
pub enum AliasDo {
    /// Give a datum an alias
    Add {
        /// The datum, by identity, alias, or name
        datum: String,
        /// The text that is to lead to it, such as `ada-work`
        alias: String,
        #[command(flatten)]
        who: Who,
    },
    /// Give the datum of an alias another one in its place
    Change {
        alias: String,
        new_alias: String,
        /// The datum, when the alias leads to several
        #[arg(long, value_name = "DATUM")]
        of: Option<String>,
        #[command(flatten)]
        who: Who,
    },
    /// Make an alias lead nowhere. Nothing is deleted, and it can then be given again
    Remove {
        alias: String,
        /// The datum, when the alias leads to several
        #[arg(long, value_name = "DATUM")]
        of: Option<String>,
        #[command(flatten)]
        who: Who,
    },
    /// Show what an alias leads to, and each alias of that datum, with who gave it and since when
    Show {
        /// An alias, or the identity or name of a datum
        alias: String,
        /// The view in use, by name or identity
        #[arg(long, env = "DNA_VIEW")]
        view: Option<String>,
    },
    /// List the aliases of the view, each with the datum it leads to. `alias show` gives those of one datum. Those
    /// that DNA made for fields are only counted
    List {
        #[command(flatten)]
        part: Part,
        /// The view in use, by name or identity
        #[arg(long, env = "DNA_VIEW")]
        view: Option<String>,
    },
}

#[derive(clap::Args)]
pub struct Who {
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
}

/// One connection that makes an alias lead to one datum.
struct Found {
    of: String,
    connection: String,
}

fn texts(all: &Value) -> Vec<String> {
    let all = all.as_array().into_iter().flatten();
    all.filter_map(Value::as_str).map(Into::into).collect()
}

/// The person who makes the change. Nobody would read what one whom the view does not include says about an alias.
fn author(names: &Names<'_>, by: &str) -> Result<String, Stop> {
    let person = names.person(by)?;
    if names.included()?.contains(&person) {
        return Ok(person);
    }
    let message = format!("the view does not include {by:?}, so what they say of an alias does not count in it");
    let refused = json!({ "cause": "not-included", "message": message });
    Err(Stop::offered(refused, Told::Views))
}

/// The one datum that an alias leads to, and what connects the two. `of` settles it when there are several.
fn leading(
    names: &Names<'_>,
    alias: &str,
    of: Option<&str>,
    offer: impl Fn(String) -> Told,
) -> Result<(String, Vec<Found>), Stop> {
    let of = of.map(|of| names.datum(of)).transpose()?;
    let answer = names.ask(&json!({ "do": "aliases", "alias": alias, "of": of, "asked": names.now()? }))?;
    let found: Vec<Found> = answer["aliases"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| Found {
            of: one["of"].as_str().unwrap_or_default().into(),
            connection: one["connection"].as_str().unwrap_or_default().into(),
        })
        .collect();
    let mut all: Vec<String> = found.iter().map(|one| one.of.clone()).collect();
    // Ordered by the datum already, as the answer is.
    all.dedup();
    match all.len() {
        1 => Ok((all.remove(0), found)),
        0 => {
            let message = match &of {
                Some(of) => format!("{alias:?} is no alias of {of}"),
                None => format!("{alias:?} is no alias of a datum"),
            };
            let refused = json!({ "cause": "not-named", "message": message });
            let view = names.view()?.to_owned();
            let next = match of {
                Some(of) => Told::Aliased(of, view),
                None => Told::Aliases(view),
            };
            Err(Stop::offered(refused, next))
        }
        _ => {
            let message = format!(
                "the alias {alias:?} leads to {} datums: {}. Name one with --of",
                all.len(),
                listed(&all)
            );
            let refused = json!({ "cause": "several-named", "message": message, "found": all });
            Err(Stop::offered(refused, offer(all[0].clone())))
        }
    }
}

/// What takes the alias from the datum: the withdrawal of each connection, and, in the same capture, what else such a
/// connection held, said again. Beside them, the questions that find something when another command changed one.
fn taken_from(names: &Names<'_>, alias: &str, of: &str, found: &[Found]) -> Result<(Vec<Value>, Vec<Value>), Stop> {
    let (mut datums, mut unless) = (vec![], vec![]);
    let mut done: Vec<&str> = vec![];
    for one in found {
        let id = one.connection.as_str();
        if done.contains(&id) {
            continue;
        }
        done.push(id);
        datums.push(json!({ "connects": { "withdraws": id } }));
        for role in ["withdraws", "replaces"] {
            unless.push(json!({
                "do": "connecting", "connects": [{ "role": role, "to": id }], "asked": names.now()?,
            }));
        }
        let got = names.ask(&json!({ "do": "get", "ids": [id] }))?;
        let held = &got["datums"][0];
        let (all, things) = (texts(&held["connects"]["alias"]), texts(&held["connects"]["of"]));
        let said = names.ask(&json!({ "do": "get", "ids": all }))?;
        let (this, others): (Vec<&Value>, Vec<&Value>) = said["datums"]
            .as_array()
            .into_iter()
            .flatten()
            .partition(|text| text["content"] == alias);
        let ids = |of: &[&Value]| of.iter().map(|one| one["id"].clone()).collect::<Vec<_>>();
        let other_things: Vec<&String> = things.iter().filter(|thing| *thing != of).collect();
        let kept = [(ids(&others), json!(things)), (ids(&this), json!(other_things))];
        for (aliases, things) in kept {
            if aliases.is_empty() || things.as_array().is_none_or(Vec::is_empty) {
                continue;
            }
            let mut connects: Map<String, Value> = held["connects"].as_object().cloned().unwrap_or_default();
            connects.retain(|role, _| !matches!(role.as_str(), "replaces" | "follows"));
            connects.insert("alias".into(), aliases.into());
            connects.insert("of".into(), things);
            let mut again = json!({ "connects": connects });
            if !held["content"].is_null() {
                again["content"] = held["content"].clone();
            }
            datums.push(again);
        }
    }
    Ok((datums, unless))
}

/// The datums of an alias that is given: the text, and what connects it.
fn given(alias: &str, of: &str) -> [Value; 2] {
    [
        json!({ "key": "alias", "content": alias }),
        json!({ "connects": { "alias": "#alias", "of": of } }),
    ]
}

/// Says what the alias leads to already, when the question whether it leads anywhere found something.
fn taken(cli: &Cli<'_>, names: &Names<'_>, given: (&str, &str), by: &str, refused: &Value) -> Stop {
    let (alias, datum) = given;
    let found = texts(&refused["found"]);
    let labels = match names
        .view()
        .map(str::to_owned)
        .and_then(|view| Ok((view, cli.labels(names, &found)?)))
    {
        Ok(labels) => labels,
        Err(stop) => return stop,
    };
    let (view, labels) = labels;
    let message = match found.as_slice() {
        [one] if one == datum => format!("{alias:?} is an alias of {labels} already"),
        _ => format!("the alias {alias:?} leads to {labels} already"),
    };
    let refused = json!({ "cause": "already-there", "message": message, "found": found });
    let next = match found.as_slice() {
        [one] if one == datum => Told::Get(found),
        _ => Told::Taken(found, alias.into(), by.into(), view),
    };
    Stop::offered(refused, next)
}

/// Where a text that was taken from a datum still leads: what it is an alias of, else what it is the name of.
fn still_leads(cli: &Cli<'_>, names: &Names<'_>, text: &str) -> Result<Option<(Value, Value)>, Stop> {
    let mut found = names.alias(text)?;
    if found.is_empty() {
        found = names.having(text)?;
    }
    if found.is_empty() {
        return Ok(None);
    }
    let shown = cli.named(
        names,
        &found.iter().map(|id| Value::from(id.as_str())).collect::<Vec<_>>(),
    )?;
    Ok(Some((found.into(), shown.into())))
}

fn gone(alias: &str, view: &str) -> Stop {
    let message = format!("another command changed the alias {alias:?} meanwhile");
    let refused = json!({ "cause": "already-there", "message": message });
    Stop::offered(refused, Told::Aliases(view.into()))
}

/// What else the text is the name of. An alias is read before a name, so the text no longer finds those.
fn also_name_of(names: &Names<'_>, alias: &str, datum: &str) -> Result<Vec<Value>, Stop> {
    let having = names.having(alias)?;
    Ok(having.into_iter().filter(|one| one != datum).map(Value::from).collect())
}

/// The next step after an alias was given.
fn find_it(steps: &mut Steps<'_>, alias: &str, view: &str) {
    steps.offer(&["datum", "find", alias], Some(view));
}

fn told(
    cli: &Cli<'_>,
    names: &Names<'_>,
    mut answer: Value,
    datum: &str,
    alias: &str,
    more: Vec<(&str, Value)>,
) -> Result<(), Stop> {
    let view = names.view()?.to_owned();
    let mut steps = cli.out.steps();
    find_it(&mut steps, alias, &view);
    let mut lead = vec![("datum", datum.into()), ("alias", alias.into())];
    lead.extend(more);
    let also = also_name_of(names, alias, datum)?;
    if !also.is_empty() {
        lead.push(("also_name_of", cli.named(names, &also)?.into()));
        // One that the view includes can be called so, and now the text means another where a command takes a person.
        let included = names.included()?;
        if also
            .iter()
            .any(|one| one.as_str().is_some_and(|one| included.iter().any(|id| id == one)))
        {
            let label = cli.labels(names, &[datum.to_owned()])?;
            let note = match included.iter().any(|id| id == datum) {
                true => format!("`--by {alias}` now means {label}"),
                false => format!("`--by {alias}` is refused as long as the view does not include {label}"),
            };
            lead.push(("note", note.clone().into()));
            answer["note"] = note.into();
        }
        answer["also_name_of"] = also.into();
    }
    cli.captured(&answer, &lead, steps);
    Ok(())
}

impl AliasDo {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        match self {
            AliasDo::Add { datum, alias, who } => add(cli, datum, alias, who),
            AliasDo::Change {
                alias,
                new_alias,
                of,
                who,
            } => change(cli, alias, new_alias, of.as_deref(), who),
            AliasDo::Remove { alias, of, who } => remove(cli, alias, of.as_deref(), who),
            AliasDo::Show { alias, view } => show(cli, alias, view.as_deref()),
            AliasDo::List { part, view } => list(cli, part, view.as_deref()),
        }
    }
}

fn add(cli: &Cli<'_>, datum: &str, alias: &str, who: &Who) -> Result<(), Stop> {
    let names = cli.names(who.view.as_deref());
    let by = author(&names, &who.by)?;
    let datum = names.datum(datum)?;
    names.can_be_an_alias(alias, Some(&datum))?;
    let unless = json!([{ "do": "alias", "alias": alias, "asked": names.now()? }]);
    let capture = json!({ "do": "capture", "by": by, "datums": given(alias, &datum), "unless": unless });
    let answer = names.ask(&capture).map_err(|stop| {
        stop.map_refused(|refused| match refused["cause"] == "already-there" {
            true => taken(cli, &names, (alias, &datum), &who.by, &refused),
            false => refused.into(),
        })
    })?;
    told(cli, &names, answer, &datum, alias, vec![])
}

fn change(cli: &Cli<'_>, alias: &str, new: &str, of: Option<&str>, who: &Who) -> Result<(), Stop> {
    let names = cli.names(who.view.as_deref());
    let view = names.view()?.to_owned();
    let by = author(&names, &who.by)?;
    let offer = |first: String| Told::Change([alias.into(), new.into()], first, who.by.clone(), view.clone());
    let (datum, found) = leading(&names, alias, of, offer)?;
    names.can_be_an_alias(new, Some(&datum))?;
    let (mut datums, mut unless) = taken_from(&names, alias, &datum, &found)?;
    datums.extend(given(new, &datum));
    unless.insert(0, json!({ "do": "alias", "alias": new, "asked": names.now()? }));
    let capture = json!({ "do": "capture", "by": by, "datums": datums, "unless": unless });
    let answer = names.ask(&capture).map_err(|stop| {
        stop.map_refused(
            |refused| match (refused["cause"] == "already-there", refused["question"].as_u64()) {
                (true, Some(0)) => taken(cli, &names, (new, &datum), &who.by, &refused),
                (true, _) => gone(alias, &view),
                _ => refused.into(),
            },
        )
    })?;
    let mut answer = answer;
    let mut more = vec![("removed", alias.into())];
    if let Some((found, shown)) = still_leads(cli, &names, alias)? {
        more.push(("still_leads_to", shown));
        answer["still_leads_to"] = found;
    }
    told(cli, &names, answer, &datum, new, more)
}

fn remove(cli: &Cli<'_>, alias: &str, of: Option<&str>, who: &Who) -> Result<(), Stop> {
    let names = cli.names(who.view.as_deref());
    let view = names.view()?.to_owned();
    let by = author(&names, &who.by)?;
    let offer = |first: String| Told::Remove(alias.into(), first, who.by.clone(), view.clone());
    let (datum, found) = leading(&names, alias, of, offer)?;
    let (datums, unless) = taken_from(&names, alias, &datum, &found)?;
    let capture = json!({ "do": "capture", "by": by, "datums": datums, "unless": unless });
    let answer = names.ask(&capture).map_err(|stop| {
        stop.map_refused(|refused| match refused["cause"] == "already-there" {
            true => gone(alias, &view),
            false => refused.into(),
        })
    })?;
    let mut steps = cli.out.steps();
    steps.offer(&["datum", "show", &datum], Some(&view));
    let mut answer = answer;
    let mut lead = vec![("datum", datum.as_str().into()), ("removed", alias.into())];
    if let Some((found, shown)) = still_leads(cli, &names, alias)? {
        lead.push(("still_leads_to", shown));
        answer["still_leads_to"] = found;
    }
    cli.captured(&answer, &lead, steps);
    Ok(())
}

fn show(cli: &Cli<'_>, typed: &str, view: Option<&str>) -> Result<(), Stop> {
    let names = cli.names(view);
    let asked = names.now()?;
    let view = names.view()?.to_owned();
    let datum = names.datum(typed)?;
    let answer = names.ask(&json!({ "do": "aliases", "of": datum, "asked": asked }))?;
    let all = answer["aliases"].as_array().cloned().unwrap_or_default();
    let connections: Vec<&Value> = all.iter().map(|one| &one["connection"]).collect();
    let got = match connections.is_empty() {
        true => Value::Null,
        false => names.ask(&json!({ "do": "get", "ids": connections }))?,
    };
    // Each alias once, with what was recorded of the first connection that gives it.
    let mut aliases: Vec<(Value, Value)> = vec![];
    for one in &all {
        if aliases.last().is_some_and(|(alias, _)| *alias == one["alias"]) {
            continue;
        }
        let connection = got["datums"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|datum| datum["id"] == one["connection"]);
        let recording = connection.map_or(Value::Null, |datum| datum["recording"].clone());
        aliases.push((one["alias"].clone(), recording));
    }
    let id = Value::from(datum.as_str());
    let givers = aliases.iter().map(|(_, recording)| &recording["by"]);
    let people = cli.people_of(&names, givers.chain([&id]))?;
    let name = people["names"][&datum].clone();
    let items: Vec<Value> = aliases
        .iter()
        .map(|(alias, recording)| {
            let by = match cli.out.full || cli.out.is_json() {
                true => recording["by"].clone(),
                false => shown::who(&people, &recording["by"]),
            };
            json!({ "alias": alias, "by": by, "since": recording["at"] })
        })
        .collect();
    if cli.out.is_json() {
        let whole = json!({ "datum": datum, "name": name, "count": items.len(), "aliases": items });
        cli.out.json(&whole);
        return Ok(());
    }
    let mut shown = Shown::new(cli.out.steps());
    shown.put("datum", datum.as_str());
    if !name.is_null() {
        shown.put("name", name);
    }
    shown.put("count", items.len());
    let none = items.is_empty();
    shown.list("aliases", items, "0 aliases");
    match none {
        true => shown
            .steps
            .offer(&["alias", "add", &datum, ALIAS, "--by", IDENTITY], Some(&view)),
        false => shown.steps.offer(&["datum", "show", &datum], Some(&view)),
    }
    cli.out.shown(shown);
    Ok(())
}

fn list(cli: &Cli<'_>, part: &Part, view: Option<&str>) -> Result<(), Stop> {
    let names = cli.names(view);
    let mut request = json!({ "do": "aliases", "without_fields": true, "asked": names.now()? });
    let part = part.json();
    let whole = part.is_null() && (cli.out.full || cli.out.is_json());
    if !whole {
        request["part"] = match part.is_null() {
            true => json!({ "most": SHOWN }),
            false => part,
        };
    }
    let answer = names.ask(&request)?;
    // Two connections can say the same, which is one alias.
    let mut pairs: Vec<(Value, Value)> = vec![];
    for one in answer["aliases"].as_array().into_iter().flatten() {
        let pair = (one["alias"].clone(), one["of"].clone());
        if pairs.last() != Some(&pair) {
            pairs.push(pair);
        }
    }
    let known = cli.people_of(&names, pairs.iter().map(|(_, of)| of))?;
    let items: Vec<Value> = pairs
        .iter()
        .map(|(alias, of)| {
            let name = &known["names"][of.as_str().unwrap_or_default()];
            json!({ "alias": alias, "datum": of, "name": name })
        })
        .collect();
    let count = answer["count"].clone();
    let not_shown = match answer["for_fields"].as_u64() {
        Some(1) => Some("1 alias that DNA made for a field".to_owned()),
        Some(many) => Some(format!("{many} aliases that DNA made for fields")),
        None => None,
    };
    let next = answer["next"].as_str();
    if cli.out.is_json() {
        let mut told = json!({ "count": count, "aliases": items });
        if let Some(not_shown) = not_shown {
            told["not_shown"] = not_shown.into();
        }
        if let Some(next) = next {
            told["next"] = next.into();
        }
        cli.out.json(&told);
        return Ok(());
    }
    let mut shown = Shown::new(cli.out.steps());
    shown.put("count", count);
    if let Some(not_shown) = not_shown {
        shown.put("not_shown", not_shown);
    }
    let first = items.first().and_then(|one| one["datum"].as_str()).map(str::to_owned);
    shown.list("aliases", items, "0 aliases");
    if let Some(next) = next {
        shown.put("more", true);
        shown.steps.go_on("--part", next);
    }
    if let Some(first) = first {
        shown.steps.offer(&["datum", "show", &first], view);
    }
    cli.out.shown(shown);
    Ok(())
}
