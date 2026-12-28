//! A set and its members: what it holds, what is put in it, and what is moved between sets. A thread is one.

use super::{
    alias::tell_also_name_of,
    facts::{command, with_by},
    included::Placed,
    names::Names,
    new_datum::{differing_by_case, hinted, name_is_alias_of, New},
    run::{hides_members, tell_outside, Cli, Stop, Told, SHOWN},
    shown::{self, Shown},
    steps::written,
    word_beside, Asked, Only, Part,
};
use crate::service::for_a_reader;
use clap::{Args, Subcommand};
use serde_json::{json, Map, Value};
use std::{collections::HashSet, num::NonZeroUsize};

#[derive(Subcommand)]
pub enum SetDo {
    /// List the members of a set, in order
    Show(Box<Show>),
    /// Put a datum at the end of a set, or make one there
    Add(Add),
    /// Take a datum out of one set, and put it at the end of another
    Move(Move),
}

#[derive(Args)]
pub struct Show {
    set: String,
    /// Show this field of each member
    #[arg(long = "field")]
    fields: Vec<String>,
    /// Leave out each member that has a fact in this field, whatever its value: a field `done` with the value false
    /// hides it too
    #[arg(long = "without-field", value_name = "FIELD")]
    without_fields: Vec<String>,
    /// List the members of members too, down to this many levels, as an outline
    #[arg(long, conflicts_with_all = ["after", "from", "most"])]
    depth: Option<NonZeroUsize>,
    #[command(flatten)]
    only: Only,
    #[command(flatten)]
    part: Part,
    #[command(flatten)]
    pub asked: Asked,
}

#[derive(Args)]
pub struct Read {
    thread: String,
    /// Begin after this datum, such as the last message you read
    #[arg(long, value_name = "DATUM")]
    after: Option<String>,
    #[command(flatten)]
    part: Part,
    #[command(flatten)]
    pub asked: Asked,
}

#[derive(Args)]
pub struct Add {
    set: String,
    /// The datum to put there. Without it, --name or --alias makes a new one
    datum: Option<String>,
    /// What the new datum is called
    #[arg(long)]
    name: Option<String>,
    /// A text that finds the new datum again
    #[arg(long = "alias", value_name = "ALIAS")]
    aliases: Vec<String>,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
}

#[derive(Args)]
pub struct Move {
    datum: String,
    /// The set it leaves
    #[arg(long, value_name = "SET")]
    from: String,
    /// The set it joins, at the end
    #[arg(long, value_name = "SET")]
    to: String,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
}

/// The place after the members that the set has now. `None` when the last one has no number, so that the new one comes
/// after it in the order of recording.
fn place_at_end(names: &Names<'_>, set: &str) -> Result<Option<i64>, Stop> {
    let question = json!({ "do": "members", "set": set, "part": { "from": "last", "most": 1 }, "asked": names.now()? });
    let answer = names.ask(&question)?;
    let Some(last) = answer["sets"][0]["members"][0]["membership"].as_str() else {
        return Ok(Some(1));
    };
    let got = names.ask(&json!({ "do": "get", "ids": [last] }))?;
    let held = &got["datums"][0]["content"];
    #[allow(clippy::cast_possible_truncation)]
    let after = held
        .as_f64()
        .filter(|at| at.abs() < 9e15)
        .map(|at| at.floor() as i64 + 1);
    Ok(after)
}

fn membership(names: &Names<'_>, set: &str, member: &str) -> Result<Value, Stop> {
    let mut membership = json!({ "key": "place", "connects": { "member": member, "set": set } });
    if let Some(place) = place_at_end(names, set)? {
        membership["content"] = place.into();
    }
    Ok(membership)
}

/// What connects all of these now.
fn connecting(names: &Names<'_>, connects: &[(&str, &str)]) -> Result<Value, Stop> {
    let connects: Vec<_> = connects
        .iter()
        .map(|(role, to)| json!({ "role": role, "to": to }))
        .collect();
    Ok(json!({ "do": "connecting", "connects": connects, "asked": names.now()? }))
}

fn found(names: &Names<'_>, question: &Value) -> Result<Vec<String>, Stop> {
    let answer = names.ask(question)?;
    let datums = answer["answers"][0]["datums"].as_array().into_iter().flatten();
    let mut ids: Vec<String> = datums.filter_map(|one| one["id"].as_str()).map(Into::into).collect();
    ids.dedup();
    Ok(ids)
}

/// Refuses a second membership. When the view in use does not show the first, it says which of the two is not in it,
/// and offers what puts it there (reach#R903).
fn member_already(names: &Names<'_>, datum: &str, set: &str, by: &str) -> Stop {
    let message = format!("{datum} is a member of {set} already");
    let view = names.view_if_any().map(str::to_owned);
    let mut outside = names
        .not_in_view(&[set.to_owned(), datum.to_owned()])
        .unwrap_or_default();
    // What is included brings with it what is said of it, so one of the two is enough.
    let Some(view) = view.clone().filter(|_| !outside.is_empty()) else {
        let refused = json!({ "cause": "already-there", "message": message });
        return Stop::offered(refused, Told::Show(names.typed(set), view));
    };
    outside.sort_by_key(|one| one != set);
    let message = format!("{message}. The view {view} does not have {}", outside.join(" and "));
    let refused = json!({ "cause": "already-there", "message": message, "not_in_view": outside });
    let change = command(&["view", "change", &view, "--include", &outside[0]]);
    Stop::offered(refused, Told::Commands(vec![with_by(change, by)], None))
}

fn not_a_member(datum: &str, set: &str) -> Stop {
    let message = format!("{datum} is no member of {set}");
    Stop::refused("not-a-member", message)
}

impl Add {
    pub fn understood(&self) -> Result<(), Stop> {
        let makes = self.name.is_some() || !self.aliases.is_empty();
        if self.datum.is_some() == makes {
            let why = "set add takes a datum, or --name or --alias to make one, and not both";
            return Err(Stop::NotUnderstood(why.into()));
        }
        Ok(())
    }

    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let view = names.view()?.to_owned();
        let by = names.person(&self.by)?;
        let set = names.datum(&self.set)?;
        let datum = names.optional(self.datum.as_ref())?;
        let new = New {
            text: None,
            name: self.name.as_deref(),
            aliases: &self.aliases,
            connects: Map::new(),
            from: vec![],
        };
        let (datums, unless) = match &datum {
            Some(datum) => {
                let question = connecting(&names, &[("member", datum), ("set", &set)])?;
                if !found(&names, &question)?.is_empty() {
                    return Err(member_already(&names, datum, &set, &self.by));
                }
                (vec![membership(&names, &set, datum)?], vec![question])
            }
            None => {
                new.can_be_made(&names)?;
                let mut datums = new.datums();
                datums.push(membership(&names, &set, "#it")?);
                (datums, new.guards(&names)?)
            }
        };
        let capture =
            json!({ "do": "capture", "by": by, "datums": datums, "unless": unless, "view": names.view_if_any() });
        let taken = name_is_alias_of(&names, self.name.as_deref());
        let like = differing_by_case(&names, self.name.as_deref());
        let mut answer = names.ask(&capture).map_err(|stop| {
            stop.map_refused(|refused| match &datum {
                Some(datum) if refused["cause"] == "already-there" => member_already(&names, datum, &set, &self.by),
                _ => new.taken(cli, &names, &self.by, refused),
            })
        })?;
        let added = datum.clone().or_else(|| answer["keys"]["it"].as_str().map(Into::into));
        let mut steps = cli.out.steps();
        steps.offer(&["set", "show", &written(&names.said(&set))], Some(&view));
        let mut lead = vec![
            ("datum", added.unwrap_or_default().into()),
            ("membership", answer["keys"]["place"].clone()),
        ];
        let id = lead[0].1.as_str().unwrap_or_default().to_owned();
        if let Some(note) = tell_also_name_of(cli, &names, &self.aliases, &id, &mut lead, &mut answer) {
            lead.push(("note", note.clone().into()));
            answer["note"] = note.into();
        }
        hinted(cli, &names, "name_is_alias_of", taken, &mut lead, &mut answer);
        hinted(cli, &names, "name_differs_by_case_from", like, &mut lead, &mut answer);
        cli.tell_taken_out(&names, (&[&id, &set], &self.by), &mut lead, &mut answer, &mut steps);
        cli.captured(&answer, &lead, steps);
        Ok(())
    }
}

/// A membership can hold several datums, and be in several sets. Withdrawing it takes all of them out, so what else it
/// held is put back where it was, in the same capture.
fn others_kept(names: &Names<'_>, old: &[String], datum: &str, from: &str) -> Result<Vec<Value>, Stop> {
    let mut kept = vec![];
    for one in old {
        let got = names.ask(&json!({ "do": "get", "ids": [one] }))?;
        let held = &got["datums"][0];
        let all_of = |role: &str| held["connects"][role].as_array().cloned().unwrap_or_default();
        let (members, sets) = (all_of("member"), all_of("set"));
        // One member, or one set, is the one that is moved, whatever identity it is named by.
        let without = |all: &[Value], gone: &str| match all.len() {
            1 => vec![],
            _ => all.iter().filter(|one| *one != gone).cloned().collect::<Vec<_>>(),
        };
        let others = [
            (without(&members, datum), vec![Value::from(from)]),
            (members.clone(), without(&sets, from)),
        ];
        for (members, sets) in others {
            if members.is_empty() || sets.is_empty() {
                continue;
            }
            let mut connects = held["connects"].as_object().cloned().unwrap_or_default();
            connects.retain(|role, _| !matches!(role.as_str(), "replaces" | "follows"));
            connects.insert("member".into(), members.into());
            connects.insert("set".into(), sets.into());
            let mut again = json!({ "connects": connects });
            if !held["content"].is_null() {
                again["content"] = held["content"].clone();
            }
            kept.push(again);
        }
    }
    Ok(kept)
}

impl Move {
    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let view = names.view()?.to_owned();
        let by = names.person(&self.by)?;
        let datum = names.changed(&self.datum)?;
        let (from, to) = (names.changed(&self.from)?, names.datum(&self.to)?);
        let old = found(&names, &connecting(&names, &[("member", &datum), ("set", &from)])?)?;
        if old.is_empty() {
            return Err(not_a_member(&datum, &from));
        }
        let there = connecting(&names, &[("member", &datum), ("set", &to)])?;
        if !found(&names, &there)?.is_empty() {
            return Err(member_already(&names, &datum, &to, &self.by));
        }
        let mut datums: Vec<Value> = old
            .iter()
            .map(|one| json!({ "connects": { "withdraws": one } }))
            .collect();
        datums.extend(others_kept(&names, &old, &datum, &from)?);
        datums.push(membership(&names, &to, &datum)?);
        // Nobody joined it to the second set, and nobody took back or changed what made it a member of the first,
        // since it was looked at.
        let mut unless = vec![there];
        for one in &old {
            unless.push(connecting(&names, &[("withdraws", one)])?);
            unless.push(connecting(&names, &[("replaces", one)])?);
        }
        let capture =
            json!({ "do": "capture", "by": by, "datums": datums, "unless": unless, "view": names.view_if_any() });
        let mut answer = names.ask(&capture).map_err(|stop| {
            stop.map_refused(|refused| match refused["question"].as_u64() {
                Some(0) if refused["cause"] == "already-there" => member_already(&names, &datum, &to, &self.by),
                Some(_) if refused["cause"] == "already-there" => not_a_member(&datum, &from),
                _ => refused.into(),
            })
        })?;
        let mut steps = cli.out.steps();
        steps.offer(&["set", "show", &written(&names.said(&to))], Some(&view));
        let mut lead = vec![
            ("datum", datum.clone().into()),
            ("withdrawn", old.into()),
            ("membership", answer["keys"]["place"].clone()),
        ];
        cli.tell_taken_out(&names, (&[&datum, &to], &self.by), &mut lead, &mut answer, &mut steps);
        cli.captured(&answer, &lead, steps);
        Ok(())
    }
}

impl Show {
    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.asking(&self.asked);
        let asked = self.asked.resolved(&names)?;
        let set = names.datum(&self.set)?;
        let instead = |stop| word_beside::again(stop, cli.out.words(), &["--field", "--without-field"], &names);
        let fields = names.fields(&self.fields).map_err(instead)?;
        let mut request = json!({
            "do": "members", "set": set, "fields": fields, "part": self.part.json(), "asked": asked,
        });
        self.only.put(&mut request, &names, &cli.conditions)?;
        for field in &self.without_fields {
            let condition = json!({ "role": "subject", "connects": [{ "role": "field", "to": names.field(field).map_err(instead)? }] });
            if let Value::Array(all) = &mut request["without"] {
                all.push(condition);
            }
        }
        match self.depth {
            Some(depth) => outline(cli, &names, &request, depth.get()),
            None => cli.answer(request, &names, false),
        }
    }
}

impl Read {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.asking(&self.asked);
        let asked = self.asked.resolved(&names)?;
        let thread = names.datum(&self.thread)?;
        let after = names.optional(self.after.as_ref())?;
        let request = json!({
            "do": "members", "set": thread, "part": self.part.json(), "after": after, "asked": asked,
        });
        cli.answer(request, &names, true)
    }
}

/// A member with where it is in an outline.
struct Row {
    member: Value,
    depth: usize,
    set: String,
    scope: Value,
    under: Vec<usize>,
}

/// The members of a set and theirs, down to some depth. Each set is gone into once, at the least depth where it is
/// met, and there at its first row.
fn outline(cli: &Cli<'_>, names: &Names<'_>, request: &Value, depth: usize) -> Result<(), Stop> {
    let asked = &request["asked"];
    let scopes: Vec<Value> = match asked["scopes"].as_array() {
        Some(scopes) => scopes.clone(),
        None => vec![Value::Null],
    };
    let (mut said, mut removed) = (Map::new(), Map::new());
    // The sets that have members which the view leaves out.
    let mut hiding: Vec<String> = vec![];
    let mut rows: Vec<Row> = vec![];
    let mut roots = vec![];
    let root = request["set"].as_str().unwrap_or_default().to_owned();
    for scope in &scopes {
        let mut members_of = |set: &str, level: usize, rows: &mut Vec<Row>| -> Result<Vec<usize>, Stop> {
            let mut question = request.clone();
            question["set"] = set.into();
            if !scope.is_null() || scopes.len() > 1 {
                question["asked"]["scopes"] = json!([scope]);
            }
            if question["fields"].as_array().is_none_or(Vec::is_empty) {
                question["fields"] = json!(["dna:name", "dna:text"]);
            }
            let answer = names.ask(&question)?;
            if let Some(found) = answer["names"].as_object() {
                said.extend(found.clone());
            }
            if let Some(found) = answer["removed"].as_object() {
                removed.extend(found.clone());
            }
            if hides_members(&answer) && !hiding.iter().any(|one| one == set) {
                hiding.push(set.to_owned());
            }
            let members = answer["sets"][0]["members"].as_array().into_iter().flatten();
            Ok(members
                .map(|member| {
                    rows.push(Row {
                        member: member.clone(),
                        depth: level,
                        set: set.into(),
                        scope: scope.clone(),
                        under: vec![],
                    });
                    rows.len() - 1
                })
                .collect())
        };
        let top = members_of(&root, 1, &mut rows)?;
        roots.extend(top.iter().copied());
        // Level by level, so that a set is gone into at the least depth where it is met. Within a level the rows are
        // in the order of the outline.
        let mut gone_into = HashSet::from([root.clone()]);
        let mut level = top;
        for at in 2..=depth {
            let mut next = vec![];
            for row in level {
                let id = rows[row].member["id"].as_str().unwrap_or_default().to_owned();
                if gone_into.insert(id.clone()) {
                    let under = members_of(&id, at, &mut rows)?;
                    next.extend(under.iter().copied());
                    rows[row].under = under;
                }
            }
            level = next;
        }
    }
    let mut order = vec![];
    let mut open: Vec<usize> = roots.into_iter().rev().collect();
    while let Some(at) = open.pop() {
        order.push(at);
        open.extend(rows[at].under.iter().rev().copied());
    }
    let place = |row: &Row, mut item: Map<String, Value>| {
        item.insert("depth".into(), row.depth.into());
        item.insert("set".into(), row.set.clone().into());
        if !row.scope.is_null() {
            item.insert("scope".into(), row.scope.clone());
        }
        Value::Object(item)
    };
    let placed = Placed::of(names, &root)?;
    if cli.out.is_json() {
        let members: Vec<_> = order
            .iter()
            .map(|at| place(&rows[*at], rows[*at].member.as_object().cloned().unwrap_or_default()))
            .collect();
        let mut answer = json!({ "members": members, "names": said, "members_outside": hiding });
        if !removed.is_empty() {
            answer["removed"] = removed.into();
        }
        placed.put_json(&mut answer);
        cli.out.json(&answer);
        return Ok(());
    }
    let answer = json!({ "names": said, "removed": removed });
    let mut fields: Vec<String> = request["fields"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|one| one.as_str().map(Into::into))
        .collect();
    if fields.is_empty() {
        fields = vec!["dna:name".into(), "dna:text".into()];
    }
    let shown = if cli.out.full {
        order.len()
    } else {
        order.len().min(SHOWN)
    };
    let items: Vec<Map<String, Value>> = order[..shown]
        .iter()
        .map(|at| {
            let row = &rows[*at];
            if cli.out.full {
                let member = for_a_reader(row.member.clone());
                let item = place(row, member.as_object().cloned().unwrap_or_default());
                return item.as_object().cloned().unwrap_or_default();
            }
            let mut item = Map::new();
            item.insert("id".into(), row.member["id"].clone());
            item.insert("depth".into(), row.depth.into());
            item.insert("set".into(), row.set.clone().into());
            item.extend(shown::member_row(&row.member, &answer, &fields, &|field| {
                names.typed(field)
            }));
            if !row.scope.is_null() {
                item.insert("scope".into(), row.scope.clone());
            }
            item
        })
        .collect();
    let labels: Vec<String> = fields.iter().map(|field| shown::column(names.typed(field))).collect();
    let mut may_go: Vec<&str> = vec!["marks", "content"];
    may_go.extend(labels.iter().map(String::as_str));
    let mut listing = Shown::new(cli.out.steps());
    placed.put(&mut listing, asked["view"].as_str());
    listing.list(
        "members",
        shown::filled(shown::alike(items), &may_go),
        &shown::nothing_of(asked, &|id| names.typed(id), format!("0 members of {root}")),
    );
    let view = asked["view"].as_str();
    if order.len() > shown {
        listing.put("more", true);
        listing.steps.again_full(view);
    }
    for set in &hiding {
        tell_outside(names, cli.out.words(), set, asked, &mut listing)?;
    }
    if let Some(first) = order.first().and_then(|at| rows[*at].member["id"].as_str()) {
        listing.steps.offer(&["datum", "show", first], view);
    }
    cli.out.shown(listing);
    Ok(())
}

impl SetDo {
    pub fn understood(&self) -> Result<(), Stop> {
        match self {
            SetDo::Add(add) => add.understood(),
            _ => Ok(()),
        }
    }

    pub fn conditions(&self) -> Option<&Only> {
        match self {
            SetDo::Show(show) => Some(&show.only),
            _ => None,
        }
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        match self {
            SetDo::Show(show) => show.run(cli),
            SetDo::Add(add) => add.run(cli),
            SetDo::Move(mv) => mv.run(cli),
        }
    }
}
