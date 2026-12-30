//! Lists: which there are, what is on one, and what is put on it, taken off, moved, and placed (lists#UC19). A thread is
//! one.

use super::{
    alias::tell_also_name_of,
    facts::{command, pair, with_by, written},
    included::{add_note, Placed},
    links::{all_lead, meant, Meant, Reads, MOST_OFFERED},
    names::{can_be_given, listed, Names},
    new_datum::{differing_by_case, hinted, name_is_alias_of, notes_of_name, tell_name_is_also_of, New},
    offers::{saying, takes_no},
    paging::{Paged, EVERY},
    remove,
    run::{hides_members, tell_outside, Cli, Stop, Told},
    shown::{self, Shown},
    steps::{Word, IDENTITY, ITEM},
    was_member::Before,
    word_beside, Asked,
};
use clap::{Args, Subcommand};
use serde_json::{json, Map, Value};
use std::{collections::HashSet, num::NonZeroUsize};

#[derive(Subcommand)]
pub enum ListDo {
    /// Make a list, with nothing on it
    Add(Add),
    /// List what is on a list, in order
    Show(Box<Show>),
    /// Put items on a list, and take items off
    ///
    /// Name an item that is there already by its alias, identity or name. A name that nobody has makes a new item.
    ///
    /// A thread is a list of messages. To post, add the message with its text, as in
    /// `dna datum add 'Ship it?' dna:text='Shall we ship?' --alias ask:ship`, and put it on the list:
    /// `dna list change <list> --add ask:ship`.
    Change(Change),
    /// Move an item from one list to another, or to another place on its list
    Move(Move),
    /// Remove a list. What was on it stays
    Remove(Remove),
}

/// `list` alone.
#[derive(Args)]
pub struct Listed {
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
    /// Show the lists of the whole store. It needs no view
    #[arg(long)]
    all: bool,
    #[command(flatten)]
    paged: Paged,
}

#[derive(Args)]
pub struct Show {
    /// The list, by name, alias, or identity
    list: String,
    /// Show this field of each item
    #[arg(long = "field")]
    fields: Vec<String>,
    /// Leave out each item that has a fact in this field, whatever its value: a field `done` with the value false
    /// hides it too. With `=<value>`, only those that have this value there
    #[arg(long, value_name = "FIELD[=VALUE]")]
    without: Vec<String>,
    /// Show also what was on it before: since when, until when, and by whom
    #[arg(long, conflicts_with_all = ["at", "recorded_by", "after", "cursor", "reverse", "depth"])]
    history: bool,
    /// List what is on each item too, down to this many levels, as an outline
    #[arg(long, conflicts_with_all = ["after", "cursor", "reverse"])]
    depth: Option<NonZeroUsize>,
    /// Begin after this item, such as the last message you read
    #[arg(long, value_name = "ITEM")]
    after: Option<String>,
    #[command(flatten)]
    paged: Paged,
    #[command(flatten)]
    pub asked: Asked,
}

#[derive(Args)]
pub struct Add {
    /// What the list is called
    name: String,
    #[arg(hide = true)]
    more: Vec<String>,
    /// A text that finds the list again
    #[arg(long = "alias", value_name = "ALIAS")]
    aliases: Vec<String>,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
}

/// Where on the list the items go. Without it, `change` puts them at the end.
#[derive(Args)]
pub struct Spot {
    /// Put them first
    #[arg(long, group = "spot")]
    first: bool,
    /// Put them last
    #[arg(long, group = "spot")]
    last: bool,
    /// Put them before this item
    #[arg(long, value_name = "ITEM", group = "spot")]
    before: Option<String>,
    /// Put them after this item
    #[arg(long, value_name = "ITEM", group = "spot")]
    after: Option<String>,
}

#[derive(Args)]
pub struct Change {
    /// The list, by name, alias, or identity
    list: String,
    /// Put this on the list. A name that leads to nothing makes a thing of that name
    #[arg(long = "add", value_name = "ITEM")]
    adds: Vec<String>,
    /// Take this off the list. It stays, with all that is said of it
    #[arg(long = "remove", value_name = "ITEM")]
    removes: Vec<String>,
    #[command(flatten)]
    spot: Spot,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
}

#[derive(Args)]
pub struct Move {
    /// What to move, by name, alias, or identity
    item: String,
    /// The list whose order it changes, with --first, --last, --before, or --after
    #[arg(long = "in", value_name = "LIST")]
    within: Option<String>,
    /// The list it leaves
    #[arg(long, value_name = "LIST")]
    from: Option<String>,
    /// The list it joins
    #[arg(long, value_name = "LIST")]
    to: Option<String>,
    #[command(flatten)]
    spot: Spot,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
}

#[derive(Args)]
pub struct Remove {
    /// The list, by name, alias, or identity
    list: String,
    #[arg(hide = true)]
    more: Vec<String>,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
}

fn strings(all: &Value) -> impl Iterator<Item = &str> {
    all.as_array().into_iter().flatten().filter_map(Value::as_str)
}

/// Whether a datum is a list.
fn is_list(names: &Names<'_>, id: &str) -> Result<bool, Stop> {
    let question = json!({ "do": "members", "set": id, "part": { "most": 1 }, "asked": names.now()? });
    Ok(names.ask(&question)?["is_list"] == true)
}

/// Whether it is on the list in no scope.
fn is_on(names: &Names<'_>, item: &str, list: &str) -> Result<bool, Stop> {
    let question = json!({
        "do": "connecting", "connects": [{ "role": "member", "to": item }, { "role": "set", "to": list }],
        "asked": names.now()?,
    });
    let answer = names.ask(&question)?;
    Ok(!answer["answers"][0]["datums"][0].is_null())
}

/// Of the several datums that a text leads to, the one alone that fits (lists#R1367), with those that do not.
fn the_one(
    found: Result<String, Stop>,
    fits: impl Fn(&str) -> Result<bool, Stop>,
) -> Result<(String, Vec<String>), Stop> {
    let (refused, next) = match found {
        Ok(one) => return Ok((one, vec![])),
        Err(Stop::Offered(refused, next)) if refused["cause"] == "several-named" => (refused, next),
        Err(stop) => return Err(stop),
    };
    let mut yes = vec![];
    let mut others = vec![];
    for one in strings(&refused["found"]) {
        match fits(one)? {
            true => yes.push(one.to_owned()),
            false => others.push(one.to_owned()),
        }
    }
    match yes.as_slice() {
        [one] => Ok((one.clone(), others)),
        _ => Err(Stop::Offered(refused, next)),
    }
}

/// A text that stands for a list.
fn a_list(names: &Names<'_>, found: Result<String, Stop>) -> Result<String, Stop> {
    Ok(the_one(found, |id| is_list(names, id))?.0)
}

/// A text that stands for an item that has to be on this list.
fn an_item(names: &Names<'_>, found: Result<String, Stop>, list: &str) -> Result<String, Stop> {
    Ok(the_one(found, |id| is_on(names, id, list))?.0)
}

/// A name with a `=` can be meant as a fact, which no command of a list takes.
fn looks_like_a_fact(name: &str) -> Option<String> {
    let note = || format!("{name:?} is the name of something new. `fact add` says something of a thing");
    name.contains('=').then(note)
}

fn show_of(names: &Names<'_>, list: &str) -> Vec<Word> {
    [command(&["list", "show"]), written(&[&names.said(list)])].concat()
}

impl Spot {
    fn is_there(&self) -> bool {
        self.first || self.last || self.before.is_some() || self.after.is_some()
    }

    /// The options as they were typed.
    fn words(&self) -> Vec<Word> {
        let mut words = vec![];
        words.extend(self.first.then(|| "--first".into()));
        words.extend(self.last.then(|| "--last".into()));
        for (flag, value) in [("--before", &self.before), ("--after", &self.after)] {
            if let Some(value) = value {
                words.push(flag.into());
                words.extend(written(&[value]));
            }
        }
        words
    }

    /// The `place` of a request. The item beside which it goes has to be on the list.
    fn place(&self, names: &Names<'_>, list: &str) -> Result<Value, Stop> {
        let beside = |text: &str| an_item(names, names.datum(text), list);
        Ok(match (&self.before, &self.after) {
            (Some(item), _) => json!({ "before": beside(item)? }),
            (_, Some(item)) => json!({ "after": beside(item)? }),
            _ if self.first => "first".into(),
            _ if self.last => "last".into(),
            _ => Value::Null,
        })
    }
}

impl Listed {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let names = if self.all { names.of_all() } else { names };
        let mut asked = json!({});
        match self.all {
            true => asked["all"] = true.into(),
            false => asked["view"] = names.view()?.into(),
        }
        let page = self.paged.page(&names, cli.out, &asked)?;
        let mut part = self.paged.part(cli.out, &page);
        if part.is_null() {
            part = json!({ "most": EVERY });
        }
        let mut request = json!({ "do": "lists", "asked": asked, "part": part });
        let answer = page.ask(&names, cli.out, &mut request, &[])?;
        if cli.out.is_json() {
            cli.out.json(&answer);
            return Ok(());
        }
        // A list is named by what it is called, where that leads to it.
        let called = |id: &str| match answer["names"][id].as_str() {
            Some(name) if names.datum(name).is_ok_and(|one| one == id) => name.to_owned(),
            _ => names.typed(id),
        };
        let mut shown = Shown::new(cli.out.steps());
        shown::lists(&answer, &request["asked"], &called, &mut shown);
        cli.out.shown(shown);
        Ok(())
    }
}

impl Show {
    pub fn understood(&self) -> Result<(), Stop> {
        let is_json = |text: &&String| text.trim_start().starts_with('{');
        if self.without.iter().any(|text| is_json(&text)) {
            let why = "--without takes a field, or <field>=<value>. A condition as JSON goes into a request, such as \
                       one that `request` sends";
            return Err(Stop::NotUnderstood(why.into()));
        }
        Ok(())
    }

    /// This command with these in `--without`.
    fn typed(&self, without: &[String]) -> Vec<Word> {
        let mut words = [command(&["list", "show"]), written(&[&self.list])].concat();
        for (flag, all) in [("--field", &self.fields[..]), ("--without", without)] {
            for one in all {
                words.extend(command(&[flag, one]));
            }
        }
        if let Some(depth) = self.depth {
            words.extend(command(&["--depth", &depth.to_string()]));
        }
        if let Some(after) = &self.after {
            words.extend(command(&["--after", after]));
        }
        words.extend(self.history.then(|| "--history".into()));
        words.extend(self.paged.words());
        words.extend(self.asked.words());
        words
    }

    /// What leaves an item out: a fact in this field, or one with this value there, read as `fact add` reads it.
    fn condition(&self, names: &Names<'_>, text: &str) -> Result<Value, Stop> {
        let (field, value) = match pair(text) {
            Some((field, value)) => (field, Some(value)),
            None => (text, None),
        };
        let field = names.field(field)?;
        let mut connects = vec![json!({ "role": "field", "to": field })];
        let mut content = None;
        match value.map(|value| meant(names, Some(&field), value)).transpose()? {
            Some(Ok(Meant::Links(to))) => connects.push(json!({ "role": "value", "to": to })),
            Some(Ok(Meant::Holds(held))) => content = Some(held),
            // It was looked at before.
            Some(Err(_)) | None => {}
        }
        let mut condition = json!({ "role": "subject", "connects": connects });
        if let Some(content) = content {
            condition["content"] = content;
        }
        Ok(condition)
    }

    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.asking(&self.asked);
        let asked = self.asked.resolved(&names)?;
        let list = a_list(&names, names.datum(&self.list))?;
        let instead = |stop| word_beside::again(stop, cli.out.words(), &["--field", "--without"], &names);
        let fields = names.fields(&self.fields).map_err(instead)?;
        let page = self.paged.page(&names, cli.out, &asked)?;
        let after = match &self.after {
            Some(after) => Some(an_item(&names, names.datum(after), &list)?),
            None => None,
        };
        let mut request = json!({
            "do": "members", "set": list, "fields": fields, "asked": asked, "after": after,
        });
        // A field that is not there is told before what a value of it leads to.
        for text in &self.without {
            names
                .field(pair(text).map_or(text.as_str(), |(field, _)| field))
                .map_err(instead)?;
        }
        let with_values: Vec<String> = self
            .without
            .iter()
            .filter(|text| pair(text).is_some())
            .cloned()
            .collect();
        all_lead(
            &names,
            &with_values,
            Reads::Asked,
            "",
            &|others| {
                let mut others = others.iter();
                let all = self.without.iter().map(|text| match pair(text) {
                    Some(_) => others.next().unwrap_or(text).clone(),
                    None => text.clone(),
                });
                self.typed(&all.collect::<Vec<_>>())
            },
            &|_| true,
        )?;
        let without = self
            .without
            .iter()
            .map(|text| self.condition(&names, text).map_err(instead));
        request["without"] = without.collect::<Result<Vec<_>, Stop>>()?.into();
        if self.history {
            let before = Before::of(cli, &names, &list, &asked)?;
            request["part"] = self.paged.part(cli.out, &page);
            return cli.answer_with(request, &names, None, Some(before));
        }
        match self.depth {
            Some(depth) => outline(cli, &names, &request, depth.get()),
            None => {
                request["part"] = self.paged.part(cli.out, &page);
                cli.answer_with(request, &names, Some(page), None)
            }
        }
    }
}

/// What is said of a thing that is no list (lists#R899), with the command that does the same for any datum.
pub fn no_list(typed: &str, offered: &[&str], view: Option<&str>) -> Stop {
    let message = format!("{typed:?} is no list");
    let refused = json!({ "cause": "not-a-list", "message": message });
    let words = [command(offered), written(&[typed])].concat();
    Stop::offered(refused, Told::Commands(vec![words], view.map(Into::into)))
}

/// An item with where it is in an outline.
struct Row {
    member: Value,
    depth: usize,
    list: String,
    scope: Value,
    under: Vec<usize>,
}

/// The items of a list and theirs, down to some depth. Each list is gone into once, at the least depth where it is
/// met, and there at its first row.
fn outline(cli: &Cli<'_>, names: &Names<'_>, request: &Value, depth: usize) -> Result<(), Stop> {
    let asked = &request["asked"];
    let scopes: Vec<Value> = match asked["scopes"].as_array() {
        Some(scopes) => scopes.clone(),
        None => vec![Value::Null],
    };
    let (mut said, mut removed) = (Map::new(), Map::new());
    // The lists that have items which the view leaves out.
    let mut hiding: Vec<String> = vec![];
    // The lists that they were merged with, each with how many items are only there.
    let mut merged: Vec<Value> = vec![];
    let mut rows: Vec<Row> = vec![];
    let mut roots = vec![];
    let root = request["set"].as_str().unwrap_or_default().to_owned();
    if !is_list(names, &root)? {
        return Err(no_list(&names.typed(&root), &["datum", "show"], asked["view"].as_str()));
    }
    for scope in &scopes {
        let mut members_of = |list: &str, level: usize, rows: &mut Vec<Row>| -> Result<Vec<usize>, Stop> {
            let mut question = request.clone();
            question["set"] = list.into();
            if !scope.is_null() || scopes.len() > 1 {
                question["asked"]["scopes"] = json!([scope]);
            }
            question["fields"] = with_name_and_text(&request["fields"]).into();
            let answer = names.ask(&question)?;
            if let Some(found) = answer["names"].as_object() {
                said.extend(found.clone());
            }
            if let Some(found) = answer["removed"].as_object() {
                removed.extend(found.clone());
            }
            if hides_members(&answer) && !hiding.iter().any(|one| one == list) {
                hiding.push(list.to_owned());
            }
            for one in answer["merged"].as_array().into_iter().flatten() {
                let mut one = one.clone();
                one["set"] = list.into();
                if !merged.contains(&one) {
                    merged.push(one);
                }
            }
            let members = answer["sets"][0]["members"].as_array().into_iter().flatten();
            Ok(members
                .map(|member| {
                    rows.push(Row {
                        member: member.clone(),
                        depth: level,
                        list: list.into(),
                        scope: scope.clone(),
                        under: vec![],
                    });
                    rows.len() - 1
                })
                .collect())
        };
        let top = members_of(&root, 1, &mut rows)?;
        roots.extend(top.iter().copied());
        // Level by level, so that a list is gone into at the least depth where it is met. Within a level the rows are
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
        item.insert("set".into(), row.list.clone().into());
        if !row.scope.is_null() {
            item.insert("scope".into(), row.scope.clone());
        }
        Value::Object(item)
    };
    let placed = Placed::of(names, &root)?;
    let shown = order.len().min(cli.out.rows());
    if cli.out.is_json() {
        let members: Vec<_> = order[..shown]
            .iter()
            .map(|at| place(&rows[*at], rows[*at].member.as_object().cloned().unwrap_or_default()))
            .collect();
        let mut answer = json!({ "members": members, "names": said, "members_outside": hiding });
        if !removed.is_empty() {
            answer["removed"] = removed.into();
        }
        if shown < order.len() {
            answer["members_count"] = order.len().into();
            answer["more"] = true.into();
        }
        if !merged.is_empty() {
            answer["merged"] = merged.into();
        }
        placed.put_json(&mut answer);
        cli.out.json(&answer);
        return Ok(());
    }
    let answer = json!({ "names": said, "removed": removed, "merged": merged });
    let fields: Vec<String> = with_name_and_text(&request["fields"]);
    let typed = |field: &str| names.typed(field);
    let items: Vec<Map<String, Value>> = order[..shown]
        .iter()
        .map(|at| {
            let row = &rows[*at];
            let mut item = shown::item_row(&row.member, &answer, &fields, &typed, &cli.out.texts);
            item.shift_insert(1, "depth".into(), row.depth.into());
            let list = match row.list == root {
                true => names.typed(&root).into(),
                false => shown::who(&answer, &row.list.as_str().into()),
            };
            item.shift_insert(2, "list".into(), list);
            if !row.scope.is_null() {
                item.insert("scope".into(), row.scope.clone());
            }
            item
        })
        .collect();
    let labels = shown::columns_of(&fields, &typed);
    let mut may_go: Vec<&str> = vec!["marks", "text"];
    may_go.extend(labels.iter().map(String::as_str));
    let mut listing = Shown::new(cli.out.steps());
    listing.fields = labels.clone();
    placed.put(&mut listing, asked["view"].as_str());
    if order.len() > shown {
        listing.put("items_count", order.len());
    }
    listing.list(
        "items",
        shown::filled(items, &may_go),
        &shown::nothing_of(
            asked,
            &|id| names.typed(id),
            format!("0 items on {}", names.typed(&root)),
        ),
    );
    let view = asked["view"].as_str();
    shown::on_merged_lists(&answer, &root, &mut listing);
    if order.len() > shown {
        listing.put("more", true);
        listing.steps.again_whole(view);
    }
    shown::offer_merged(&answer, view, &mut listing);
    for list in &hiding {
        tell_outside(names, cli.out.words(), list, asked, &mut listing)?;
    }
    if let Some(first) = order.first().and_then(|at| rows[*at].member["id"].as_str()) {
        listing.steps.offer(&["datum", "show", first], view);
    }
    cli.out.shown(listing);
    Ok(())
}

/// The fields that each item is asked with: those that were named, and what it is called and says.
pub fn with_name_and_text(fields: &Value) -> Vec<String> {
    let mut all: Vec<String> = strings(fields).map(Into::into).collect();
    for one in ["dna:name", "dna:text"] {
        if !all.iter().any(|field| field == one) {
            all.push(one.into());
        }
    }
    all
}

impl Add {
    /// More words than the name (lists#R1362).
    fn more_than_one(&self, names: &Names<'_>) -> Result<Stop, Stop> {
        let by = |words: Vec<Word>| with_by(words, &self.by);
        let add = |name: &str| {
            let mut add = [command(&["list", "add"]), written(&[name])].concat();
            for alias in &self.aliases {
                add.push("--alias".into());
                add.extend(written(&[alias]));
            }
            by(add)
        };
        let there = match a_list(names, names.datum(&self.name)) {
            Ok(one) if is_list(names, &one)? => vec![self.name.clone()],
            // The text leads elsewhere, so each list that has it as its name is told by its identity.
            _ => {
                let mut lists = vec![];
                for one in names.having(&self.name, false)? {
                    if is_list(names, &one)? {
                        lists.push(one);
                    }
                }
                lists
            }
        };
        let is_there = !there.is_empty();
        let offered = match is_there {
            true => {
                let change = |list: &String| {
                    let mut change = [command(&["list", "change"]), written(&[list])].concat();
                    for one in &self.more {
                        change.push("--add".into());
                        change.extend(written(&[one]));
                    }
                    by(change)
                };
                there.iter().take(MOST_OFFERED).map(change).collect()
            }
            false => {
                let all = [std::slice::from_ref(&self.name), &self.more[..]].concat().join(" ");
                vec![add(&self.name), add(&all)]
            }
        };
        let refused = json!({ "cause": "not-understood", "message": "`list add` makes one list, and takes one name" });
        let stop = Stop::misread(refused, Told::Commands(offered, self.view.clone()));
        Ok(saying(stop, self.without_aliases().filter(|_| is_there)))
    }

    /// What is said where the list is there already, and a change of it is offered.
    fn without_aliases(&self) -> Option<String> {
        (!self.aliases.is_empty()).then(|| takes_no("list change", "--alias"))
    }

    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let view = names.view()?.to_owned();
        if !self.more.is_empty() {
            return Err(self.more_than_one(&names)?);
        }
        let by = names.person(&self.by)?;
        can_be_given(&self.name)?;
        let mut aliases: Vec<String> = vec![];
        for alias in &self.aliases {
            if !aliases.contains(alias) {
                aliases.push(alias.clone());
            }
        }
        let new = New {
            text: None,
            name: Some(&self.name),
            aliases: &aliases,
            connects: Map::new(),
            from: vec![],
        };
        new.can_be_made(&names)?;
        let mut notes = notes_of_name(&names, &self.name)?;
        notes.extend(looks_like_a_fact(&self.name));
        let also = names.having_with_views(&self.name, false)?;
        let taken = name_is_alias_of(&names, Some(&self.name));
        let like = differing_by_case(&names, Some(&self.name));
        let request = json!({
            "do": "change-list", "name": self.name, "aliases": aliases, "by": by, "view": names.view_if_any(),
        });
        let mut answer = names.ask(&request).map_err(|stop| {
            stop.map_refused(|refused| match refused["cause"] == "already-there" {
                true if refused["question"].is_null() => self.is_a_list(&names, &view, refused),
                _ => new.taken(cli, &names, &self.by, refused),
            })
        })?;
        let id = answer["list"].as_str().unwrap_or_default().to_owned();
        let mut steps = cli.out.steps();
        // An alias is read before a name, so a name that is one leads elsewhere.
        let said = match taken.is_empty() {
            true => self.name.as_str(),
            false => aliases.first().map_or(id.as_str(), String::as_str),
        };
        let change = [
            command(&["list", "change"]),
            written(&[said]),
            vec!["--add".into(), ITEM.into(), "--by".into(), IDENTITY.into()],
        ]
        .concat();
        steps.command(&change, Some(&view));
        let mut lead = vec![
            ("list", id.as_str().into()),
            ("name", cli.out.cut(self.name.clone().into())),
        ];
        if !aliases.is_empty() {
            lead.push(("aliases", aliases.clone().into()));
            answer["aliases"] = aliases.clone().into();
        }
        tell_name_is_also_of(cli, &names, also, &mut lead, &mut answer);
        hinted(cli, &names, "name_is_alias_of", taken, &mut lead, &mut answer);
        hinted(cli, &names, "name_differs_by_case_from", like, &mut lead, &mut answer);
        notes.extend(tell_also_name_of(cli, &names, &aliases, &id, &mut lead, &mut answer));
        if !notes.is_empty() {
            add_note(&mut lead, &mut answer, &notes.join(". "));
        }
        cli.told_apart(&answer, &lead, steps);
        Ok(())
    }

    /// How the next command names a list that has the name that was typed. An alias is read before a name, so the name can
    /// lead to something else, and then it is the identity.
    fn said_of(&self, names: &Names<'_>, list: &str) -> String {
        match a_list(names, names.datum(&self.name)) {
            Ok(one) if one == list => self.name.clone(),
            _ => list.to_owned(),
        }
    }

    fn is_a_list(&self, names: &Names<'_>, view: &str, refused: Value) -> Stop {
        let found: Vec<String> = strings(&refused["found"]).map(Into::into).collect();
        let message = format!("{:?} is a list already: {}", self.name, listed(&found));
        let refused = json!({ "cause": "already-there", "message": message, "found": found });
        let mut offered = vec![];
        for list in found.iter().take(MOST_OFFERED) {
            let list = self.said_of(names, list);
            let change = [
                command(&["list", "change"]),
                written(&[&list]),
                vec!["--add".into(), ITEM.into()],
            ];
            offered.push([command(&["list", "show"]), written(&[&list])].concat());
            offered.push(with_by(change.concat(), &self.by));
        }
        let stop = Stop::offered(refused, Told::Commands(offered, Some(view.into())));
        saying(stop, self.without_aliases())
    }
}

/// What `list change` has read of what was typed.
struct Read {
    list: String,
    /// Each identity, or the name of a new thing, with what was typed for it.
    adds: Vec<(String, Value)>,
    removes: Vec<String>,
    /// For each item that was one of several, the others.
    others: Vec<(String, Vec<String>)>,
}

impl Change {
    pub fn understood(&self) -> Result<(), Stop> {
        let why = if self.adds.is_empty() && self.removes.is_empty() {
            "list change takes --add or --remove, which say what changes"
        } else if self.spot.is_there() && self.adds.is_empty() {
            "--first, --last, --before, and --after say where what --add names goes"
        } else {
            return Ok(());
        };
        Err(Stop::NotUnderstood(why.into()))
    }

    /// This command with these to be added.
    fn typed(&self, adds: &[String], spot: Vec<Word>) -> Vec<Word> {
        let mut words = [command(&["list", "change"]), written(&[&self.list])].concat();
        for (flag, all) in [("--add", adds), ("--remove", &self.removes[..])] {
            for one in all {
                words.push(flag.into());
                words.extend(written(&[one]));
            }
        }
        words.extend(spot);
        with_by(words, &self.by)
    }

    /// A list that is not there can be made first.
    fn without_a_list(&self, names: &Names<'_>, stop: Stop) -> Stop {
        let (Stop::Offered(refused, _) | Stop::Refused(refused)) = &stop else {
            return stop;
        };
        if refused["cause"] != "not-named" || can_be_given(&self.list).is_err() {
            return stop;
        }
        let add = [command(&["list", "add"]), written(&[&self.list])].concat();
        let search = [command(&["datum", "search"]), written(&[&self.list])].concat();
        let offered = vec![with_by(add, &self.by), search];
        Stop::offered(
            refused.clone(),
            Told::Commands(offered, names.view_if_any().map(Into::into)),
        )
    }

    fn read(&self, names: &Names<'_>) -> Result<Read, Stop> {
        let found = match self.removes.is_empty() {
            true => names.datum(&self.list),
            false => names.changed(&self.list),
        };
        let list = a_list(names, found).map_err(|stop| self.without_a_list(names, stop))?;
        let mut others = vec![];
        let mut adds = vec![];
        for text in &self.adds {
            let one = match the_one(names.datum(text), |id| is_on(names, id, &list)) {
                Ok((id, rest)) => {
                    if !rest.is_empty() {
                        others.push((id.clone(), rest));
                    }
                    Value::from(id)
                }
                Err(Stop::Offered(refused, _)) if refused["cause"] == "not-named" => json!({ "new": text }),
                Err(stop) => return Err(stop),
            };
            adds.push((text.clone(), one));
        }
        let mut removes = vec![];
        for text in &self.removes {
            removes.push(an_item(names, names.changed(text), &list)?);
        }
        Ok(Read {
            list,
            adds,
            removes,
            others,
        })
    }

    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let view = names.view()?.to_owned();
        let by = names.person(&self.by)?;
        let read = self.read(&names)?;
        let place = self.spot.place(&names, &read.list)?;
        let adds: Vec<&Value> = read.adds.iter().map(|(_, one)| one).collect();
        let request = json!({
            "do": "change-list", "list": read.list, "add": adds, "remove": read.removes, "place": place, "by": by,
            "view": names.view_if_any(),
        });
        let mut answer = names.ask(&request).map_err(|stop| {
            stop.map_refused(|refused| match refused["cause"].as_str() {
                Some("already-there") => self.on_it_already(cli, &names, &read, &refused),
                Some("not-a-member") => not_on(&names, &read.list, &refused, &self.spot, &|spot| {
                    self.typed(&self.adds, spot)
                }),
                Some("too-many-to-number") => too_many(&names, refused, &|spot| self.typed(&self.adds, spot)),
                _ => refused.into(),
            })
        })?;
        let mut steps = cli.out.steps();
        if let Some(removal) = answer["removal"].as_str() {
            let undo = [command(&["datum", "remove"]), written(&[removal])].concat();
            steps.command(&with_by(undo, &self.by), Some(&view));
        }
        steps.command(&show_of(&names, &read.list), Some(&view));
        let mut lead = shown::change_parts(&answer);
        cli.tell_entered(&names, &mut lead, &mut answer);
        let added: Vec<String> = strings_of(&answer["added"], "item");
        let things: Vec<&str> = added.iter().map(String::as_str).chain([read.list.as_str()]).collect();
        cli.tell_taken_out(&names, (&things, &self.by), &mut lead, &mut answer, &mut steps);
        // A text with a `=` can be meant as a fact, and it is a name here.
        let new = read.adds.iter().filter_map(|(_, one)| one["new"].as_str());
        let mut notes: Vec<String> = new.filter_map(looks_like_a_fact).collect();
        if answer["comes_back_elsewhere"] == true {
            let note = "other items got a number for that place, so what was taken off would come back at another place among \
                        them";
            notes.push(note.into());
        }
        if !notes.is_empty() {
            add_note(&mut lead, &mut answer, &notes.join(". "));
        }
        cli.told_apart(&answer, &lead, steps);
        Ok(())
    }

    /// Refuses a second membership, and says what is known of the item, so that whoever adds it again sees what became of
    /// it (lists#R903).
    fn on_it_already(&self, cli: &Cli<'_>, names: &Names<'_>, read: &Read, refused: &Value) -> Stop {
        let found: Vec<String> = strings(&refused["found"]).map(Into::into).collect();
        // What was typed for each of these stays out of the command that is offered.
        let rest: Vec<String> = read
            .adds
            .iter()
            .filter(|(_, one)| !found.iter().any(|id| one == id.as_str()))
            .map(|(text, _)| text.clone())
            .collect();
        let mut offered = vec![];
        let mut note = None;
        if !rest.is_empty() || !self.removes.is_empty() {
            // Without anything to add, a place is for nothing.
            let spot = match (rest.is_empty(), self.spot.words()) {
                (true, spot) => {
                    note = spot
                        .first()
                        .map(|flag| format!("`{flag}` is left out of what is offered, which adds nothing"));
                    vec![]
                }
                (false, spot) => spot,
            };
            offered.push(self.typed(&rest, spot));
        }
        let is_one = self.removes.is_empty() && self.spot.is_there();
        if let ([one], [_], true) = (found.as_slice(), read.adds.as_slice(), is_one) {
            let mut words = [command(&["list", "move"]), written(&[&names.said(one)])].concat();
            words.push("--in".into());
            words.extend(written(&[&self.list]));
            words.extend(self.spot.words());
            offered.push(with_by(words, &self.by));
            note = None;
        }
        let others: Vec<String> = read
            .others
            .iter()
            .filter(|(id, _)| found.contains(id))
            .flat_map(|(_, rest)| rest.clone())
            .collect();
        saying(
            already(cli, names, &read.list, &found, &others, offered, &self.by),
            note,
        )
    }
}

fn strings_of(rows: &Value, part: &str) -> Vec<String> {
    let rows = rows.as_array().into_iter().flatten();
    rows.filter_map(|row| row[part].as_str()).map(Into::into).collect()
}

/// The facts that hold for these, but for what each is called, 5 at most for each.
fn holding(cli: &Cli<'_>, names: &Names<'_>, items: &[String]) -> Result<Vec<Value>, Stop> {
    let mut rows = vec![];
    for item in items.iter().take(MOST_OFFERED) {
        let answer = names.ask(&json!({ "do": "state", "thing": item, "asked": names.now()? }))?;
        let mut of_item = 0;
        for state in answer["state"].as_array().into_iter().flatten() {
            let field = state["field"].as_str().unwrap_or_default();
            if field == "dna:name" {
                continue;
            }
            for fact in state["facts"].as_array().into_iter().flatten() {
                if of_item == 5 {
                    break;
                }
                of_item += 1;
                let value = match fact["connects"]["value"][0].as_str() {
                    Some(to) if fact["content"].is_null() => cli.labels(names, &[to.to_owned()])?.into(),
                    _ => cli.out.cut(fact["content"].clone()),
                };
                let item = cli.labels(names, std::slice::from_ref(item))?;
                let field = answer["names"][field].as_str().unwrap_or(field);
                rows.push(json!({ "item": item, "field": field, "value": value }));
            }
        }
    }
    Ok(rows)
}

/// The refusal for what is on the list already.
fn already(
    cli: &Cli<'_>,
    names: &Names<'_>,
    list: &str,
    items: &[String],
    others: &[String],
    mut offered: Vec<Vec<Word>>,
    by: &str,
) -> Stop {
    let view = names.view_if_any().map(str::to_owned);
    let label = |id: &String| names.typed(id);
    let all: Vec<String> = items.iter().map(label).collect();
    let are = if all.len() == 1 { "is" } else { "are" };
    let mut message = format!("{} {are} on {} already", all.join(", "), label(&list.to_owned()));
    if !others.is_empty() {
        let most = &others[..others.len().min(MOST_OFFERED)];
        message += &format!(". The same text also leads to {}", listed(most));
    }
    // When the view does not show the membership, it says which of the two is not in it (lists#R903).
    let mut outside = names
        .not_in_view(&[&[list.to_owned()], items].concat())
        .unwrap_or_default();
    outside.sort_by_key(|one| one != list);
    if let Some(view) = view.clone().filter(|_| !outside.is_empty()) {
        let named: Vec<String> = outside.iter().map(label).collect();
        message += &format!(". The view {view} does not have {}", named.join(" and "));
        let refused = json!({ "cause": "already-there", "message": message, "not_in_view": outside });
        let change = command(&["view", "change", &view, "--include", &outside[0]]);
        return Stop::offered(refused, Told::Commands(vec![with_by(change, by)], None));
    }
    let mut refused = json!({ "cause": "already-there", "message": message });
    // Only a hint, so what cannot be asked is left out.
    if let Ok(facts) = holding(cli, names, items) {
        if !facts.is_empty() {
            refused["facts"] = facts.into();
        }
    }
    offered.push(show_of(names, list));
    Stop::offered(refused, Told::Commands(offered, view))
}

/// The refusal for what is not on the list that it is to leave, or beside which something is to go (lists#R905).
fn not_on(names: &Names<'_>, list: &str, refused: &Value, spot: &Spot, typed: &dyn Fn(Vec<Word>) -> Vec<Word>) -> Stop {
    let items: Vec<String> = strings(&refused["found"]).map(|id| names.typed(id)).collect();
    let is = if items.len() == 1 { "is" } else { "are" };
    let message = format!("{} {is} not on {}", items.join(", "), names.typed(list));
    let mut told = json!({ "cause": "not-a-member", "message": message, "found": refused["found"] });
    let view = names.view_if_any().map(str::to_owned);
    let beside = [&spot.before, &spot.after].into_iter().flatten().next();
    let beside = beside.and_then(|text| names.datum(text).ok());
    let offered = match beside.is_some_and(|id| strings(&refused["found"]).any(|one| one == id)) {
        true => {
            // It can be something that the view does not show, of which no more is told than was typed (lists#R1365).
            told.as_object_mut().map(|told| told.remove("found"));
            vec![typed(vec!["--first".into()]), typed(vec!["--last".into()])]
        }
        false => vec![show_of(names, list)],
    };
    Stop::offered(told, Told::Commands(offered, view))
}

/// The refusal for more items than one change gives a number, with what gives none to the others (lists#R1365).
fn too_many(names: &Names<'_>, refused: Value, typed: &dyn Fn(Vec<Word>) -> Vec<Word>) -> Stop {
    let offered = vec![typed(vec!["--first".into()]), typed(vec!["--last".into()])];
    let view = names.view_if_any().map(str::to_owned);
    Stop::offered(refused, Told::Commands(offered, view))
}

impl Move {
    pub fn understood(&self) -> Result<(), Stop> {
        let why = match (&self.within, &self.from, &self.to) {
            (Some(_), None, None) if self.spot.is_there() => return Ok(()),
            (Some(_), None, None) => "--in takes --first, --last, --before, or --after, which say where it goes",
            (Some(_), ..) => "--in changes the place on one list, and takes neither --from nor --to",
            // Without `--from` it is told which lists the item is on.
            (None, _, Some(_)) => return Ok(()),
            _ => "list move takes --from and --to, or --in with the new place",
        };
        Err(Stop::NotUnderstood(why.into()))
    }

    /// This command from this list.
    fn typed(&self, from: Option<&str>, spot: Vec<Word>) -> Vec<Word> {
        let mut words = [command(&["list", "move"]), written(&[&self.item])].concat();
        for (flag, value) in [
            ("--in", self.within.as_deref()),
            ("--from", from),
            ("--to", self.to.as_deref()),
        ] {
            if let Some(value) = value {
                words.push(flag.into());
                words.extend(written(&[value]));
            }
        }
        words.extend(spot);
        with_by(words, &self.by)
    }

    /// Refuses a command without `--from`, with each list that the item is on (lists#R904).
    fn without_from(&self, names: &Names<'_>) -> Result<Stop, Stop> {
        let item = names.changed(&self.item)?;
        let question = json!({
            "do": "connecting", "connects": [{ "role": "member", "to": item }], "kind": "membership",
            "asked": names.now()?, "part": { "from": "last", "most": 100 },
        });
        let answer = names.ask(&question)?;
        let mut lists: Vec<String> = vec![];
        for one in answer["answers"][0]["datums"].as_array().into_iter().flatten() {
            for list in strings(&one["connects"]["set"]) {
                if !lists.iter().any(|known| known == list) {
                    lists.push(list.to_owned());
                }
            }
        }
        let offered = lists
            .iter()
            .take(MOST_OFFERED)
            .map(|list| self.typed(Some(&names.said(list)), self.spot.words()))
            .collect();
        let message = "list move takes --from, the list that the item leaves";
        let refused = json!({ "cause": "not-understood", "message": message });
        Ok(Stop::misread(refused, Told::Commands(offered, self.view.clone())))
    }

    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let view = names.view()?.to_owned();
        if self.within.is_none() && self.from.is_none() {
            return Err(self.without_from(&names)?);
        }
        if self.within.is_none() && self.to.is_none() {
            let why = "list move takes --to, the list that the item joins";
            return Err(Stop::NotUnderstood(why.into()));
        }
        let by = names.person(&self.by)?;
        let source = self.within.as_ref().or(self.from.as_ref()).cloned().unwrap_or_default();
        let source = a_list(&names, names.changed(&source))?;
        let item = an_item(&names, names.changed(&self.item), &source)?;
        let to = match &self.to {
            Some(to) => Some(a_list(&names, names.datum(to))?),
            None => None,
        };
        let target = to.clone().unwrap_or_else(|| source.clone());
        let place = self.spot.place(&names, &target)?;
        let request = match &to {
            Some(to) => json!({ "do": "change-list", "list": to, "from": source, "add": [item], "place": place }),
            None => json!({ "do": "change-list", "list": source, "move": [item], "place": place }),
        };
        let mut request = request;
        request["by"] = by.into();
        request["view"] = names.view_if_any().into();
        let mut answer = names.ask(&request).map_err(|stop| {
            stop.map_refused(|refused| match refused["cause"].as_str() {
                Some("already-there") => {
                    already(cli, &names, &target, std::slice::from_ref(&item), &[], vec![], &self.by)
                }
                Some("not-a-member") => {
                    // What is not on the list it leaves, or what it was to be placed beside.
                    let list = match strings(&refused["found"]).any(|one| one == item) {
                        true => &source,
                        false => &target,
                    };
                    let from = self.from.as_deref();
                    not_on(&names, list, &refused, &self.spot, &|spot| self.typed(from, spot))
                }
                Some("too-many-to-number") => too_many(&names, refused, &|spot| self.typed(self.from.as_deref(), spot)),
                _ => refused.into(),
            })
        })?;
        let mut steps = cli.out.steps();
        steps.command(&show_of(&names, &target), Some(&view));
        let mut lead = shown::change_parts(&answer);
        cli.tell_entered(&names, &mut lead, &mut answer);
        cli.tell_taken_out(
            &names,
            (&[&item, &target], &self.by),
            &mut lead,
            &mut answer,
            &mut steps,
        );
        cli.told_apart(&answer, &lead, steps);
        Ok(())
    }
}

impl Remove {
    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let view = names.view()?.to_owned();
        if !self.more.is_empty() {
            let mut change = [command(&["list", "change"]), written(&[&self.list])].concat();
            for one in &self.more {
                change.push("--remove".into());
                change.extend(written(&[one]));
            }
            let message = "`list remove` removes a whole list, and takes no item";
            let refused = json!({ "cause": "not-understood", "message": message });
            let offered = vec![with_by(change, &self.by)];
            return Err(Stop::misread(refused, Told::Commands(offered, self.view.clone())));
        }
        let list = a_list(&names, names.changed(&self.list))?;
        if !is_list(&names, &list)? {
            let words = [command(&["datum", "remove"]), written(&[&self.list])].concat();
            let message = format!("{:?} is no list", self.list);
            let refused = json!({ "cause": "not-a-list", "message": message });
            let offered = vec![with_by(words, &self.by)];
            return Err(Stop::offered(refused, Told::Commands(offered, Some(view))));
        }
        remove::Remove::of(list, self.by.clone(), self.view.clone()).run(cli)
    }
}

impl ListDo {
    pub fn understood(&self) -> Result<(), Stop> {
        match self {
            ListDo::Show(show) => show.understood(),
            ListDo::Change(change) => change.understood(),
            ListDo::Move(mv) => mv.understood(),
            ListDo::Add(_) | ListDo::Remove(_) => Ok(()),
        }
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        match self {
            ListDo::Show(show) => show.run(cli),
            ListDo::Add(add) => add.run(cli),
            ListDo::Change(change) => change.run(cli),
            ListDo::Move(mv) => mv.run(cli),
            ListDo::Remove(remove) => remove.run(cli),
        }
    }
}
