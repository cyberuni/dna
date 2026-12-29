//! `dna alias`: gives, changes, removes, shows and lists the texts that lead to a datum. Each one is read in the view in use.

use super::{
    names::{listed, Names},
    new_datum::taken_already,
    paging::Paged,
    run::{Cli, Stop, Told},
    shown::{self, Shown},
    steps::{written, Steps, ALIAS, IDENTITY},
    views::cause,
};
use crate::service::caseless;
use clap::Subcommand;
use serde_json::{json, Map, Value};

#[derive(Subcommand)]
pub enum AliasDo {
    /// Give a datum an alias
    ///
    /// An alias leads to one datum. Give one when a name leads to several, and to all that you will need later.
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
    /// Show what an alias leads to, and each alias of that datum, with who gave it and when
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
        paged: Paged,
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

/// An alias that leads to one datum, and what connects the two.
struct Leading {
    /// As it is held, which can differ by case from what was typed.
    alias: String,
    of: String,
    found: Vec<Found>,
}

/// The one datum that an alias leads to, and what connects the two. `of` settles it when there are several.
fn leading(names: &Names<'_>, typed: &str, of: Option<&str>, offer: impl Fn(String) -> Told) -> Result<Leading, Stop> {
    let of = of.map(|of| names.datum(of)).transpose()?;
    let mut request = json!({ "do": "aliases", "alias": typed, "of": of, "asked": names.now()? });
    let mut answer = names.ask(&request)?;
    if answer["aliases"].as_array().is_none_or(Vec::is_empty) {
        request["any_case"] = true.into();
        answer = names.ask(&request)?;
    }
    let all_of = |key: &str| {
        let all = answer["aliases"].as_array().into_iter().flatten();
        let mut all: Vec<String> = all.filter_map(|one| one[key].as_str()).map(Into::into).collect();
        // Ordered by the text and then the datum, as the answer is.
        all.sort();
        all.dedup();
        all
    };
    let texts = all_of("alias");
    if texts.len() > 1 {
        let quoted: Vec<String> = texts.iter().map(|text| format!("{text:?}")).collect();
        let message = format!(
            "{typed:?} differs only by case from several aliases: {}. Type one of them exactly",
            quoted.join(", ")
        );
        let refused = json!({ "cause": "several-named", "message": message });
        return Err(Stop::offered(refused, Told::Aliases(names.view()?.into())));
    }
    let found: Vec<Found> = answer["aliases"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| Found {
            of: one["of"].as_str().unwrap_or_default().into(),
            connection: one["connection"].as_str().unwrap_or_default().into(),
        })
        .collect();
    let mut all = all_of("of");
    match (all.len(), texts.into_iter().next()) {
        (1, Some(alias)) => Ok(Leading {
            alias,
            of: all.remove(0),
            found,
        }),
        (0, _) | (_, None) => {
            // What a command changes is found only in the view in use (reach#R1282).
            if of.is_none() {
                for any_case in [false, true] {
                    let found = names.alias_anywhere(typed, any_case)?;
                    if !found.is_empty() {
                        return Err(names.elsewhere(typed, &found)?);
                    }
                }
            }
            let message = match &of {
                Some(of) => format!("{typed:?} is no alias of {of}"),
                None => match names.datum(typed) {
                    Err(stop) if cause(&stop) == "not-named" => format!("{typed:?} does not exist"),
                    _ => format!("{typed:?} is no alias"),
                },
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
            let all: Vec<String> = found.iter().map(|one| one.of.clone()).fold(vec![], |mut all, of| {
                if !all.contains(&of) {
                    all.push(of);
                }
                all
            });
            let message = format!(
                "the alias {typed:?} leads to {} datums: {}. Name one with --of",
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

/// Says what stands in the way, when the question whether the alias leads anywhere found something.
fn taken(
    cli: &Cli<'_>,
    names: &Names<'_>,
    given: (&str, &str),
    by: &str,
    refused: &Value,
    changed: Option<(&str, &str)>,
) -> Stop {
    let (alias, datum) = given;
    taken_already(cli, names, alias, Some(datum), by, texts(&refused["found"]), changed)
}

/// Where a text that was taken from a datum still leads, found as a command finds what a text leads to, so that the two
/// cannot differ: one datum, or each of those for which the text is refused.
fn still_leads(cli: &Cli<'_>, view: &str, text: &str) -> Result<Option<(Value, Value)>, Stop> {
    // What was looked up before the alias was taken is not to be answered from.
    let names = cli.names(Some(view));
    let found = match names.datum(text) {
        Ok(id) => vec![Value::from(id)],
        Err(Stop::Offered(refused, _)) if refused["cause"] == "several-named" => {
            refused["found"].as_array().cloned().unwrap_or_default()
        }
        Err(_) => return Ok(None),
    };
    let shown = cli.named(&names, &found)?;
    Ok(Some((found.into(), shown.into())))
}

fn gone(alias: &str, view: &str) -> Stop {
    let message = format!("another command changed the alias {alias:?} meanwhile");
    let refused = json!({ "cause": "already-there", "message": message });
    Stop::offered(refused, Told::Aliases(view.into()))
}

/// What else the text is the name of. An alias is read before a name, so the text no longer finds those.
fn also_name_of(names: &Names<'_>, alias: &str, datum: &str) -> Result<Vec<Value>, Stop> {
    // Also those whose name differs only by case, which the text found until now.
    let having = names.having_with_views(alias, true)?;
    Ok(having.into_iter().filter(|one| one != datum).map(Value::from).collect())
}

/// The next step after an alias was given.
fn find_it(steps: &mut Steps<'_>, alias: &str, view: &str) {
    steps.offer(&["datum", "show", &written(alias)], Some(view));
}

fn told(
    cli: &Cli<'_>,
    names: &Names<'_>,
    mut answer: Value,
    datum: &str,
    alias: &str,
    more: Vec<(&str, Value)>,
    by: &str,
) -> Result<(), Stop> {
    let view = names.view()?.to_owned();
    let mut steps = cli.out.steps();
    find_it(&mut steps, alias, &view);
    let mut lead = vec![("datum", datum.into()), ("alias", alias.into())];
    lead.extend(more);
    if let Some(note) = tell_also_name_of(cli, names, &[alias.to_owned()], datum, &mut lead, &mut answer) {
        lead.push(("note", note.clone().into()));
        answer["note"] = note.into();
    }
    cli.tell_entered(names, &mut lead, &mut answer);
    cli.tell_taken_out(names, (&[datum], by), &mut lead, &mut answer, &mut steps);
    cli.captured(&answer, &lead, steps);
    Ok(())
}

/// Says which other datums have a name that is an alias that was given. It is only a hint, told after the write, so what
/// cannot be asked is left out and never makes the command fail (reach#R1246).
pub fn tell_also_name_of(
    cli: &Cli<'_>,
    names: &Names<'_>,
    aliases: &[String],
    datum: &str,
    lead: &mut Vec<(&str, Value)>,
    answer: &mut Value,
) -> Option<String> {
    let (all, shown, note) = also_named(cli, names, aliases, datum).ok()?;
    if !all.is_empty() {
        lead.push(("also_name_of", shown.into()));
        answer["also_name_of"] = all.into();
    }
    note
}

/// Those that are named too, as identities and as they are shown, and a note.
type Also = (Vec<Value>, Vec<Value>, Option<String>);

/// The others that have the name, as they are and as they are shown, and what that means for `--by`.
fn also_named(cli: &Cli<'_>, names: &Names<'_>, aliases: &[String], datum: &str) -> Result<Also, Stop> {
    let mut all: Vec<Value> = vec![];
    let mut notes = vec![];
    for alias in aliases {
        let also = also_name_of(names, alias, datum)?;
        if also.is_empty() {
            continue;
        }
        // An alias is read before a name, also where a command takes a person.
        let label = cli.labels(names, &[datum.to_owned()])?;
        notes.push(format!("`--by {alias}` now means {label}"));
        for one in also {
            if !all.contains(&one) {
                all.push(one);
            }
        }
    }
    let shown = match all.is_empty() {
        true => vec![],
        false => cli.named(names, &all)?,
    };
    Ok((all, shown, (!notes.is_empty()).then(|| notes.join(". "))))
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
            AliasDo::List { paged, view } => list(cli, paged, view.as_deref()),
        }
    }
}

fn add(cli: &Cli<'_>, datum: &str, alias: &str, who: &Who) -> Result<(), Stop> {
    let names = cli.names(who.view.as_deref());
    let by = names.person(&who.by)?;
    let datum = names.datum(datum)?;
    names.can_be_an_alias(alias, Some(&datum))?;
    let unless = json!([{ "do": "alias", "alias": alias, "any_case": true, "asked": names.now()? }]);
    let capture = json!({ "do": "capture", "by": by, "datums": given(alias, &datum), "unless": unless, "view": names.view_if_any() });
    let answer = names.ask(&capture).map_err(|stop| {
        stop.map_refused(|refused| match refused["cause"].as_str() {
            Some("already-there") => taken(cli, &names, (alias, &datum), &who.by, &refused, None),
            _ => no_alias(refused),
        })
    })?;
    told(cli, &names, answer, &datum, alias, vec![], &who.by)
}

/// A name that does not fit a field, given as its alias, is no alias (reach#R986).
fn no_alias(mut refused: Value) -> Stop {
    if refused["cause"] == "not-a-name" {
        refused["cause"] = "not-an-alias".into();
    }
    refused.into()
}

fn change(cli: &Cli<'_>, alias: &str, new: &str, of: Option<&str>, who: &Who) -> Result<(), Stop> {
    let names = cli.names(who.view.as_deref());
    let view = names.view()?.to_owned();
    let by = names.person(&who.by)?;
    let offer = |first: String| Told::Change([alias.into(), new.into()], first, who.by.clone(), view.clone());
    let Leading {
        alias,
        of: datum,
        found,
    } = leading(&names, alias, of, offer)?;
    let alias = alias.as_str();
    names.can_be_an_alias(new, Some(&datum))?;
    let (mut datums, mut unless) = taken_from(&names, alias, &datum, &found)?;
    datums.extend(given(new, &datum));
    let mut free = json!({ "do": "alias", "alias": new, "any_case": true, "asked": names.now()? });
    // A change of case only: what is taken away does not stand in the way.
    if new != alias && caseless(new) == caseless(alias) {
        free["but"] = json!({ "alias": alias, "of": datum });
    }
    unless.insert(0, free);
    let changed = (caseless(new) == caseless(alias)).then_some((alias, datum.as_str()));
    let capture = json!({ "do": "capture", "by": by, "datums": datums, "unless": unless, "view": names.view_if_any() });
    let answer = names.ask(&capture).map_err(|stop| {
        stop.map_refused(
            |refused| match (refused["cause"] == "already-there", refused["question"].as_u64()) {
                (true, Some(0)) => taken(cli, &names, (new, &datum), &who.by, &refused, changed),
                (true, _) => gone(alias, &view),
                _ => no_alias(refused),
            },
        )
    })?;
    let mut answer = answer;
    let mut more = vec![("removed", alias.into())];
    // After a change of case only, the old text leads where the new one does.
    let other = match caseless(new) == caseless(alias) {
        true => None,
        false => still_leads(cli, &view, alias).unwrap_or_default(),
    };
    if let Some((found, shown)) = other {
        more.push(("still_leads_to", shown));
        answer["still_leads_to"] = found;
    }
    told(cli, &names, answer, &datum, new, more, &who.by)
}

fn remove(cli: &Cli<'_>, alias: &str, of: Option<&str>, who: &Who) -> Result<(), Stop> {
    let names = cli.names(who.view.as_deref());
    let view = names.view()?.to_owned();
    let by = names.person(&who.by)?;
    let offer = |first: String| Told::Remove(alias.into(), first, who.by.clone(), view.clone());
    let Leading {
        alias,
        of: datum,
        found,
    } = leading(&names, alias, of, offer)?;
    let alias = alias.as_str();
    let (datums, unless) = taken_from(&names, alias, &datum, &found)?;
    let capture = json!({ "do": "capture", "by": by, "datums": datums, "unless": unless, "view": names.view_if_any() });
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
    if let Some((found, shown)) = still_leads(cli, &view, alias).unwrap_or_default() {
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
    let name = match cli.out.is_json() {
        true => people["names"][&datum].clone(),
        false => shown::name_of(&people, &id),
    };
    let items: Vec<Value> = aliases
        .iter()
        .map(|(alias, recording)| {
            let by = match cli.out.is_json() {
                true => recording["by"].clone(),
                false => shown::who(&people, &recording["by"]),
            };
            json!({ "alias": alias, "by": by, "recorded_at": recording["at"] })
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

fn list(cli: &Cli<'_>, paged: &Paged, view: Option<&str>) -> Result<(), Stop> {
    let names = cli.names(view);
    let mut request = json!({ "do": "aliases", "without_fields": true, "asked": names.now()? });
    let page = paged.page(&names, cli.out, &request["asked"])?;
    let is_reversed = page.is_reversed();
    request["part"] = paged.part(cli.out, &page);
    let mut answer = page.ask(&names, cli.out, &mut request, &[])?;
    if is_reversed {
        // DNA gives the last ones in the order of the list.
        answer["aliases"]
            .as_array_mut()
            .into_iter()
            .for_each(|all| all.reverse());
    }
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
            let name = match cli.out.is_json() {
                true => known["names"][of.as_str().unwrap_or_default()].clone(),
                false => shown::name_of(&known, of),
            };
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
            told["more"] = true.into();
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
        shown.steps.go_on("--cursor", next, view);
    }
    if let Some(first) = first {
        shown.steps.offer(&["datum", "show", &first], view);
    }
    cli.out.shown(shown);
    Ok(())
}
