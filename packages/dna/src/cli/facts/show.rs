//! `fact show`: the facts about a thing, those of one field, or one fact, and with `--history` also what no longer
//! holds and what became of it (reach#R1024 to R1029).

use super::{command, fact, replaced_by, scope_of, written};
use crate::cli::{
    links::{self, MOST_OFFERED},
    names::Names,
    paging::{limit_words, Limited, EVERY},
    run::{identities, Cli, Stop, Told},
    shown::{self, Shown},
    stale,
    steps::Word,
    word_beside::{self, WordBeside},
    Asked,
};
use crate::service::date_time;
use clap::Args;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Args)]
pub struct Show {
    /// The thing, and a field of it when only that one is asked about; or one fact by its identity or alias
    #[arg(value_name = "WORD", required = true)]
    words: Vec<String>,
    /// Also what no longer holds, newest first, and what became of each
    #[arg(long)]
    history: bool,
    #[command(flatten)]
    limited: Limited,
    #[command(flatten)]
    asked: Asked,
}

/// What became of a fact. Each is one word, the same in TOON and JSON, and every command that tells it is to use
/// them (reach#R1026).
#[derive(Clone, PartialEq)]
enum Became {
    Holds,
    /// Another value took its place from a time on.
    Changed(Vec<String>),
    /// Another value took its place from no later than it started itself.
    NeverHeld(Vec<String>),
    /// It was recorded wrongly, so it never held.
    Corrected(Vec<String>),
    Removed(String),
    /// It reached the end that it was recorded with.
    Ended,
    /// It no longer holds, and nothing in what DNA gives says why.
    Gone,
    /// It starts later.
    NotYet,
    Unplaced,
}

impl Became {
    fn word(&self) -> &'static str {
        match self {
            Became::Holds => "holds",
            Became::Changed(_) => "changed",
            Became::NeverHeld(_) => "never-held",
            Became::Corrected(_) => "corrected",
            Became::Removed(_) => "removed",
            Became::Ended => "ended",
            Became::Gone => "gone",
            Became::NotYet => "not-yet",
            Became::Unplaced => "unplaced",
        }
    }

    /// The facts that took its place.
    fn replacements(&self) -> &[String] {
        match self {
            Became::Changed(into) | Became::NeverHeld(into) | Became::Corrected(into) => into,
            _ => &[],
        }
    }
}

/// One fact and what became of it.
struct Row {
    fact: String,
    field: String,
    value: Value,
    by: Value,
    from: Option<String>,
    until: Option<String>,
    became: Became,
    removed_by: Option<String>,
    scope: Value,
    marks: Vec<String>,
    /// What DNA says of it, when it holds and is a kept answer.
    stale: Option<stale::Told>,
}

/// The past of a thing, or of one field of it.
struct Recalled {
    rows: Vec<Row>,
    dropped: bool,
    /// Says in which fields nothing holds.
    empty: Option<String>,
    /// The other scopes in which a fact about the thing holds.
    also_in: Vec<Value>,
}

/// Reads what holds and what no longer does. `words` are what the thing and the field were typed as.
fn recalled(
    cli: &Cli<'_>,
    names: &Names<'_>,
    asked: &Value,
    thing: &str,
    field: Option<&str>,
    words: &[String],
) -> Result<Recalled, Stop> {
    let mut history = History::read(names, thing, field, None, asked)?;
    let mut fields = history.fields();
    if let Some(field) = field {
        let listed = fields.pop().map(|(_, listed)| listed).unwrap_or_default();
        fields = vec![(field.to_owned(), listed)];
    }
    let mut rows = vec![];
    let mut nothing = vec![];
    for (field, listed) in fields {
        let of_field = history.rows(&listed)?;
        if !of_field.is_empty() && !of_field.iter().any(|row| row.became == Became::Holds) {
            nothing.push(match words.get(1) {
                Some(said) => format!("{said:?}"),
                None => cli.labels(names, std::slice::from_ref(&field))?,
            });
        }
        rows.extend(of_field);
    }
    tell_stale(names, asked, &mut rows)?;
    let said = || format!("0 facts hold in {} for {:?}", nothing.join(", "), words[0]);
    let empty = (!nothing.is_empty()).then(said);
    Ok(Recalled {
        rows,
        dropped: history.dropped,
        empty,
        also_in: history.also_in,
    })
}

/// Asks of each of these that holds and is a kept answer whether it still stands.
fn tell_stale(names: &Names<'_>, asked: &Value, rows: &mut [Row]) -> Result<(), Stop> {
    let mut kept = vec![];
    let mut replaced = vec![];
    for row in rows.iter().filter(|row| row.became == Became::Holds) {
        match stale::is_kept(std::slice::from_ref(&row.value)) {
            true => kept.push(row.fact.clone()),
            false if row.value["connects"]["replaces"].is_null() => {}
            // The history was not asked for the sources, because each fact of it could have a long list of them.
            false => replaced.push(row.fact.as_str()),
        }
    }
    for part in replaced.chunks(AT_ONCE) {
        let request = json!({ "do": "get", "ids": part, "view": names.view_if_any(), "takes_over": ["derived_from"] });
        let got = names.ask(&request)?;
        for (fact, datum) in part.iter().zip(got["datums"].as_array().into_iter().flatten()) {
            if !datum["takes_over"]["derived_from"].is_null() {
                kept.push((*fact).to_owned());
            }
        }
    }
    let mut told = stale::of(names, asked, &kept)?;
    for row in rows {
        row.stale = told.remove(&row.fact);
    }
    Ok(())
}

/// A table of facts, as `datum show` has it.
pub struct Table {
    /// The first rows, as TOON and text show them.
    pub shown: Vec<Value>,
    /// Every row, as JSON has it. When only the first are read, those that give its name.
    pub detail: Vec<Value>,
    pub count: usize,
    /// Whether DNA counted all that there are.
    pub counted_all: bool,
    pub dropped: bool,
    /// Says that nothing holds, where rows are shown that do not hold.
    pub empty: Option<String>,
    /// The other scopes in which a fact about it holds.
    pub also_in: Vec<Value>,
    /// What is told of the facts that are kept answers, by their identity.
    pub stale: HashMap<String, stale::Told>,
}

impl Table {
    /// The facts in it that were erased.
    pub fn erased(&self) -> Vec<String> {
        let is_erased = |row: &&Value| match &row["marks"] {
            Value::Array(all) => all.iter().any(|mark| mark == "erased"),
            Value::String(all) => all.split("; ").any(|mark| mark == "erased"),
            _ => false,
        };
        let erased = self.detail.iter().filter(is_erased);
        erased.filter_map(|row| Some(row["fact"].as_str()?.into())).collect()
    }

    /// Leaves out what was erased along with its thing, which says nothing any more (reach#R1176).
    pub fn leave_out(&mut self, facts: &[String]) {
        let is_out = |row: &Value| facts.iter().any(|fact| row["fact"] == **fact);
        let before = self.detail.len();
        self.detail.retain(|row| !is_out(row));
        self.shown.retain(|row| !is_out(row));
        if before > self.detail.len() && self.shown.iter().all(|row| row["marks"] == "") {
            let rows = self.shown.iter_mut().filter_map(Value::as_object_mut);
            rows.for_each(|row| drop(row.shift_remove("marks")));
        }
        self.count = self.count.saturating_sub(before - self.detail.len());
    }
}

/// The facts about a thing, at one moment, or with all that no longer holds.
pub fn table(
    cli: &Cli<'_>,
    names: &Names<'_>,
    asked: &Value,
    (thing, typed): (&str, &str),
    (history, is_now): (bool, bool),
) -> Result<Table, Stop> {
    let most = |count: usize| count.min(cli.out.rows());
    if history {
        let told = recalled(cli, names, asked, thing, None, &[typed.to_owned()])?;
        let first = &told.rows[..most(told.rows.len())];
        let shown = match cli.out.is_json() {
            true => vec![],
            false => items(cli, &named_in(cli, names, first, true)?, first, true, true),
        };
        return Ok(Table {
            shown,
            count: told.rows.len(),
            counted_all: true,
            detail: told.rows.iter().map(|row| row.detail(true)).collect(),
            dropped: told.dropped,
            empty: told.empty,
            also_in: told.also_in,
            stale: told
                .rows
                .into_iter()
                .filter_map(|row| Some((row.fact, row.stale?)))
                .collect(),
        });
    }
    // JSON tells all of them, and leaves out what goes with an erased thing before it shows the first.
    let limit = limit(cli).filter(|_| !cli.out.is_json());
    let mut now = Now::read(names, asked, is_now, thing, None, limit)?;
    let count = now.count;
    let mut stale = now.tell_stale(cli, names, asked, most(count))?;
    // Its name is told, also when it is not among the first facts.
    if now.is_cut() {
        let mut named = Now::read(names, asked, is_now, thing, Some("dna:name"), limit)?;
        stale.extend(named.tell_stale(cli, names, asked, cli.out.rows())?);
        now.detail = named.detail;
    }
    let (count, counted_all, held) = (now.count, now.counted_all, now.held);
    let (dropped, also_in) = (now.dropped, scopes_of(&now.answer));
    let shown = match cli.out.is_json() {
        true => vec![],
        false => labelled(cli, names, now.columns(), now.rows, most(count))?,
    };
    Ok(Table {
        shown,
        detail: now.detail,
        count,
        counted_all,
        dropped,
        also_in,
        stale,
        empty: (held == 0 && count > 0 && counted_all).then(|| format!("0 facts hold about {typed:?}")),
    })
}

/// Since when a fact holds, and in which scope, also when it has them from what it replaced.
pub fn since_and_scope(names: &Names<'_>, asked: &Value, datum: &Value) -> Result<(Value, Value), Stop> {
    let chain = replaced_by(names, datum)?;
    let since = match chain.iter().find_map(|one| first(one, "starts_at")) {
        Some(point) => Gathered::of(names).date(point)?,
        None => None,
    };
    Ok((since.into(), told_in(&chain, asked)))
}

/// The scope that one fact is told in: of several, the one that the question names, or else the first.
fn told_in(chain: &[Value], asked: &Value) -> Value {
    let its_own = chain.iter().map(|one| &one["connects"]["claimed_in"]);
    let its_own = its_own.filter_map(Value::as_array).find(|all| !all.is_empty());
    let asked = asked["scopes"].as_array();
    let named = its_own
        .into_iter()
        .flatten()
        .find(|scope| asked.is_some_and(|asked| asked.contains(scope)));
    named.cloned().unwrap_or_else(|| scope_of(chain))
}

/// One fact and what became of it, as JSON has it.
pub fn row_of(names: &Names<'_>, asked: &Value, datum: &Value) -> Result<Value, Stop> {
    Ok(Row::of(names, asked, datum, false)?.rows[0].detail(true))
}

impl Row {
    /// The row of one fact, in its own scope, and with `past` those of the facts that gave way to it.
    fn of(names: &Names<'_>, asked: &Value, datum: &Value, past: bool) -> Result<Recalled, Stop> {
        let id = datum["id"].as_str().unwrap_or_default().to_owned();
        let chain = replaced_by(names, datum)?;
        let scope = told_in(&chain, asked);
        let thing = first(datum, "subject").unwrap_or_default();
        let field = first(datum, "field").unwrap_or_default();
        let mut its_own = asked.clone();
        if !scope.is_null() {
            its_own["scopes"] = json!([scope]);
        } else if !asked["scopes"].is_null() {
            // A fact of no scope is told as it is there, whatever scope was named.
            its_own["scopes"] = json!([null]);
        }
        // Whom `--only` names filters the facts that gave way to this one, and never the fact itself (ask#R239).
        let people = its_own.as_object_mut().and_then(|asked| asked.shift_remove("only"));
        // The past of one fact can lie anywhere in the field. Without it, that fact is enough.
        let only = [id.as_str()];
        let mut history = History::read(names, thing, Some(field), (!past).then_some(&only[..]), &its_own)?;
        // Only that field was asked for.
        let listed = history.fields().pop().map(|(_, listed)| listed).unwrap_or_default();
        let is_listed: HashSet<&String> = listed.iter().collect();
        let rows = match is_listed.contains(&id) {
            true => {
                let mut wanted = HashSet::from([id.clone()]);
                let mut open = vec![id.clone()];
                while let Some(at) = open.pop().filter(|_| past) {
                    for role in ["replaces", "follows"] {
                        if let Some(before) = history.gathered.taken(&at, role)? {
                            if is_listed.contains(&before) && wanted.insert(before.clone()) {
                                open.push(before);
                            }
                        }
                    }
                }
                let mut rows = history.rows(&listed)?;
                let people = people.as_ref().and_then(Value::as_array);
                let is_theirs = |row: &Row| row.fact == id || people.is_none_or(|people| people.contains(&row.by));
                rows.retain(|row| wanted.contains(&row.fact) && is_theirs(row));
                rows
            }
            false => vec![history.unlisted(datum, &chain, &its_own)?],
        };
        Ok(Recalled {
            rows,
            dropped: history.dropped,
            empty: None,
            also_in: vec![],
        })
    }
}

impl Show {
    pub(super) fn understood(&self) -> Result<(), Stop> {
        if !(1..=2).contains(&self.words.len()) {
            return Err(Stop::NotUnderstood("fact show takes <datum> <field>, or <fact>".into()));
        }
        if self.history && self.at_a_moment() {
            return Err(self.only_as_it_is_now(true));
        }
        Ok(())
    }

    fn at_a_moment(&self) -> bool {
        self.asked.at.is_some() || self.asked.recorded_by.is_some()
    }

    /// Refuses a moment where it would say nothing. `can_ask_then` when the words ask what holds, which has moments.
    fn only_as_it_is_now(&self, can_ask_then: bool) -> Stop {
        let message =
            "`--at` and `--recorded-by` ask what held at one moment, and what became of a fact is told as it \
                       is now";
        let refused = json!({ "cause": "not-understood", "message": message });
        let mut offered = vec![self.typed(&self.words, self.history)];
        if can_ask_then {
            let mut then = self.typed(&self.words, false);
            for (flag, value) in [("--at", &self.asked.at), ("--recorded-by", &self.asked.recorded_by)] {
                if let Some(value) = value {
                    then.extend(command(&[flag, value]));
                }
            }
            offered.push(then);
        }
        Stop::misread(refused, Told::Commands(offered, self.asked.view.clone()))
    }

    /// This command on these words, with the options that say what is seen, and in which scopes.
    fn typed(&self, words: &[String], history: bool) -> Vec<Word> {
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let mut all = command(&["fact", "show"]);
        all.extend(written(&words));
        if history {
            all.extend(command(&["--history"]));
        }
        all.extend(limit_words(self.limited.limit));
        self.asked_alike(all, &self.asked.scopes)
    }

    /// This command with the word of DNA in place of a field that was typed without its prefix (reach#R1281).
    fn by_the_word(&self, names: &Names<'_>, thing: &str) -> Option<Vec<Word>> {
        let beside = self.beside(names, thing)?;
        Some(self.typed(&[self.words[0].clone(), beside.word().into()], self.history))
    }

    fn beside(&self, names: &Names<'_>, thing: &str) -> Option<WordBeside> {
        WordBeside::of_thing(self.words.get(1)?, names, || Some(thing.into()))
    }

    /// Another command that asks in these scopes, about what the same people said.
    fn asked_alike(&self, all: Vec<Word>, scopes: &[String]) -> Vec<Word> {
        asked_in(all, &self.asked, scopes)
    }

    /// This command in each of these scopes.
    fn in_scopes(&self, scopes: &[Value]) -> Vec<Vec<Word>> {
        let words: Vec<&str> = self.words.iter().map(String::as_str).collect();
        let scopes = scopes.iter().filter_map(Value::as_str).take(MOST_OFFERED);
        scopes
            .map(|scope| {
                let mut all = command(&["fact", "show"]);
                all.extend(written(&words));
                if self.history {
                    all.extend(command(&["--history"]));
                }
                asked_there(all, &self.asked, scope)
            })
            .collect()
    }

    pub(super) fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.asking(&self.asked);
        let view = names.view_if_needed()?;
        let asked = self.asked.resolved(&names)?;
        let thing = names.datum(&self.words[0])?;
        let field = match self.words.get(1) {
            Some(field) => match names.field_if_any(field)? {
                None if self.beside(&names, &thing).is_some() => {
                    let message = format!("there is no field {field:?}");
                    let refused = json!({ "cause": "not-named", "message": message });
                    let offered = Told::Commands(
                        self.by_the_word(&names, &thing).into_iter().collect(),
                        view.map(Into::into),
                    );
                    let beside: Vec<WordBeside> = self.beside(&names, &thing).into_iter().collect();
                    return Err(word_beside::refused(
                        &beside,
                        &names,
                        Some(&thing),
                        Stop::offered(refused, offered),
                    ));
                }
                Some(field) => Some(field),
                None => Some(names.field(field)?),
            },
            // A fact that is named alone is shown itself. Those said about it are asked for with their field.
            None => {
                if let Some(datum) = fact(&names, &thing)? {
                    if self.at_a_moment() {
                        return Err(self.only_as_it_is_now(false));
                    }
                    return self.one(cli, &names, view, &asked, thing, datum);
                }
                None
            }
        };
        match self.history {
            true => self.past(cli, &names, view, &asked, &thing, field.as_deref()),
            false => self.now(cli, &names, view, &asked, &thing, field.as_deref()),
        }
    }

    /// What holds, with who said it and since when.
    fn now(
        &self,
        cli: &Cli<'_>,
        names: &Names<'_>,
        view: Option<&str>,
        asked: &Value,
        thing: &str,
        field: Option<&str>,
    ) -> Result<(), Stop> {
        let mut read = Now::read(names, asked, !self.at_a_moment(), thing, field, limit(cli))?;
        read.tell_stale(cli, names, asked, cli.out.rows())?;
        let columns = read.columns();
        let Now {
            mut answer,
            rows,
            detail,
            count,
            counted_all,
            held,
            dropped,
            ..
        } = read;
        let notes = [
            left_out(names, &self.asked, asked, thing, field)?,
            names.words_beside(Some(thing))?,
        ];
        let notes: Vec<String> = notes.into_iter().flatten().collect();
        let note = (!notes.is_empty()).then(|| notes.join(". "));
        if cli.out.is_json() {
            // What does not hold is told by the rows, as far as it is told here.
            for state in answer["state"].as_array_mut().into_iter().flatten() {
                if let Some(state) = state.as_object_mut() {
                    state.remove("others");
                    state.remove("others_dropped");
                }
            }
            if let (None, Some(states)) = (field, answer["state"].as_array_mut()) {
                states.retain(|state| {
                    let is_empty = |name: &str| state[name].as_array().is_some_and(Vec::is_empty);
                    !(is_empty("facts") && is_empty("unplaced") && state["history_dropped"] == false)
                });
            }
            let most = detail.len().min(cli.out.rows());
            answer["facts"] = detail[..most].to_vec().into();
            if most < count || !counted_all {
                answer["facts_count"] = count.into();
                if !counted_all {
                    answer["facts_counted_all"] = false.into();
                }
                answer["more"] = true.into();
            }
            if let Some(note) = note {
                answer["note"] = note.into();
            }
            cli.out.json(&answer);
            return Ok(());
        }
        let most = count.min(cli.out.rows());
        let rows = labelled(cli, names, columns, rows, most)?;
        let none = match self.words.get(1) {
            Some(field) => format!("0 facts hold in {field:?} for {:?}", self.words[0]),
            None => format!("0 facts hold about {:?}", self.words[0]),
        };
        let none = self.asked.nothing(none);
        let mut listing = Shown::new(cli.out.steps());
        listing.list("facts", rows, &none);
        if held == 0 && count > 0 && counted_all {
            listing.put("holding", none);
        }
        if !strings(&answer["not_in_view"]).is_empty() {
            cli.tell_outside_of_view(names, thing, &mut listing)?;
        }
        if dropped {
            listing.put("history_dropped", true);
        }
        let also_in = scopes_of(&answer);
        if !also_in.is_empty() {
            listing.put("also_holds_in", cli.named(names, &also_in)?);
        }
        if let Some(note) = note {
            listing.put("note", note);
        }
        if count > most {
            listing.put("more", true);
            listing.steps.again_whole(view);
        }
        if let (0, Some(words)) = (count, self.by_the_word(names, thing)) {
            listing.steps.command(&words, view);
        }
        for words in self.in_scopes(&also_in) {
            listing.steps.command(&words, view);
        }
        if self.asked.only.is_empty() || !self.at_a_moment() {
            listing.steps.command(&self.typed(&self.words, true), view);
        }
        cli.out.shown(listing);
        Ok(())
    }

    fn past(
        &self,
        cli: &Cli<'_>,
        names: &Names<'_>,
        view: Option<&str>,
        asked: &Value,
        thing: &str,
        field: Option<&str>,
    ) -> Result<(), Stop> {
        let Recalled {
            rows,
            dropped,
            empty,
            also_in,
        } = recalled(cli, names, asked, thing, field, &self.words)?;
        let empty = empty.map(|words| self.asked.nothing(words));
        let none = match self.words.get(1) {
            Some(field) => format!("0 facts of {field:?} about {:?}", self.words[0]),
            None => format!("0 facts about {:?}", self.words[0]),
        };
        let none = self.asked.nothing(none);
        let mut next = [self.in_scopes(&also_in), vec![self.typed(&self.words, false)]].concat();
        if rows.is_empty() {
            next.splice(0..0, self.by_the_word(names, thing));
        }
        let account = Account {
            of: (thing, field),
            rows,
            dropped,
            history: true,
            empty,
            about_it: 0,
            none,
            next,
            also_in,
        };
        tell(cli, names, view, account)
    }

    /// One fact, and with `--history` also those that gave way to it.
    fn one(
        &self,
        cli: &Cli<'_>,
        names: &Names<'_>,
        view: Option<&str>,
        asked: &Value,
        id: String,
        datum: Value,
    ) -> Result<(), Stop> {
        let word = self.words[0].as_str();
        let chain = replaced_by(names, &datum)?;
        let scope = told_in(&chain, asked);
        let thing = first(&datum, "subject").unwrap_or_default().to_owned();
        let field = first(&datum, "field").unwrap_or_default().to_owned();
        // A fact is shown in its own scope, whichever was typed.
        let scopes = match scope.as_str() {
            Some(scope) => vec![scope.to_owned()],
            None => self.asked.scopes.clone(),
        };
        let Recalled { mut rows, dropped, .. } = Row::of(names, asked, &datum, self.history)?;
        tell_stale(names, asked, &mut rows)?;
        let into: Vec<String> = rows.iter().flat_map(|row| row.became.replacements().to_vec()).collect();
        let mut next = vec![match self.history {
            true => self.asked_alike(
                [
                    command(&["fact", "show"]),
                    written(&[&names.said(&thing), &names.typed(&field)]),
                ]
                .concat(),
                &scopes,
            ),
            false => self.typed(&self.words, true),
        }];
        // What is said about the fact itself is not about the thing, so it is told apart.
        let about = names.ask(&json!({ "do": "state", "thing": id, "asked": asked }))?;
        let said_about = about["state"].as_array().is_some_and(|all| !all.is_empty());
        let about_it: usize = about["state"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|state| state["facts"].as_array().map_or(1, Vec::len))
            .sum();
        if said_about {
            next.push(self.asked_alike(command(&["datum", "show", &id]), &self.asked.scopes));
        }
        if !self.history {
            next.extend(into.iter().map(|one| self.typed(std::slice::from_ref(one), false)));
        }
        let account = Account {
            of: (&thing, Some(&field)),
            rows,
            dropped,
            history: self.history,
            empty: None,
            about_it,
            none: format!("0 facts of {word:?}"),
            next,
            also_in: vec![],
        };
        tell(cli, names, view, account)
    }
}

/// Says that a fact of those whom `--only` names no longer holds, so that it is not shown (reach#R1291).
pub fn left_out(
    names: &Names<'_>,
    typed: &Asked,
    asked: &Value,
    thing: &str,
    field: Option<&str>,
) -> Result<Option<String>, Stop> {
    let Some(theirs) = typed.recorded_by_these() else {
        return Ok(None);
    };
    let request = json!({ "do": "state", "thing": thing, "field": field, "others_too": true, "asked": asked });
    let answer = names.ask(&request)?;
    let states = answer["state"].as_array().into_iter().flatten();
    let others = states.flat_map(|state| state["others"].as_array().into_iter().flatten());
    Ok(match others.filter(|one| one["starts_later"] != true).count() {
        0 => None,
        1 => Some(format!("1 fact of {theirs} no longer holds, so it is not shown")),
        count => Some(format!(
            "{count} facts of {theirs} no longer hold, so they are not shown"
        )),
    })
}

/// The facts that hold for a thing, with what is planned.
pub struct Now {
    pub answer: Value,
    /// A row of the table for each, with identities where the names go.
    pub rows: Vec<Map<String, Value>>,
    /// The same as JSON has it.
    pub detail: Vec<Value>,
    /// How many there are, also when only the first were read.
    pub count: usize,
    pub counted_all: bool,
    pub held: usize,
    pub dropped: bool,
    /// Those that hold and are kept answers.
    kept: Vec<String>,
}

/// Which columns the table of all facts has, also when only the first are read.
#[derive(Clone, Copy)]
pub struct Columns {
    became: bool,
    scope: bool,
}

/// How many facts are read for a table that shows only the first.
fn limit(cli: &Cli<'_>) -> Option<usize> {
    Some(cli.out.rows()).filter(|most| *most < EVERY)
}

impl Now {
    fn is_cut(&self) -> bool {
        self.rows.len() < self.count || !self.counted_all
    }

    fn columns(&self) -> Columns {
        let scopes = self.answer["scopes"].as_array().into_iter().flatten();
        Columns {
            became: self.held < self.count,
            scope: self.rows.iter().any(|row| row.contains_key("scope"))
                || scopes.into_iter().any(|one| !one.is_null()),
        }
    }

    /// Tells of the kept answers among the first rows, or among all where all are shown, whether they still stand. What
    /// gives the name is among them. Of another moment in the world, DNA does not say it.
    fn tell_stale(
        &mut self,
        cli: &Cli<'_>,
        names: &Names<'_>,
        asked: &Value,
        most: usize,
    ) -> Result<HashMap<String, stale::Told>, Stop> {
        if !asked["at"].is_null() {
            return Ok(HashMap::new());
        }
        let shows_all = cli.out.is_json();
        let shown = self.detail.iter().enumerate();
        let shown = shown.filter(|(at, row)| shows_all || *at < most || row["field"] == "dna:name");
        let shown: HashSet<&str> = shown.filter_map(|(_, row)| row["fact"].as_str()).collect();
        self.kept.retain(|id| shown.contains(id.as_str()));
        let told = stale::of(names, asked, &self.kept)?;
        let of = |row: &Value| row.as_str().and_then(|id| told.get(id));
        for row in &mut self.rows {
            let columns = of(&row["fact"]).map_or_else(stale::untold, |told| told.columns(cli));
            row.extend(columns.map(|(name, words)| (name.to_owned(), words)));
        }
        for row in &mut self.detail {
            if let (Some(told), Some(row)) = (of(&row["fact"]), row.as_object_mut()) {
                told.put(row);
            }
        }
        Ok(told)
    }

    pub fn read(
        names: &Names<'_>,
        asked: &Value,
        planned_too: bool,
        thing: &str,
        field: Option<&str>,
        most: Option<usize>,
    ) -> Result<Self, Stop> {
        // What is planned is asked for now, and not for another moment.
        let request = json!({
            "do": "state", "thing": thing, "field": field, "planned_too": planned_too, "scopes_too": true,
            "most": most, "count_to": most.map(|_| COUNTED), "takes_over": ["starts_at", "derived_from"], "asked": asked,
        });
        let answer = names.ask(&request)?;
        let mut gathered = Gathered::of(names);
        let shown = answer["state"].as_array().into_iter().flatten();
        gathered.ahead(shown.flat_map(|state| {
            let planned = state["others"].as_array().into_iter().flatten();
            state["facts"].as_array().into_iter().flatten().chain(planned)
        }))?;
        let mut rows: Vec<Map<String, Value>> = vec![];
        let mut dropped = false;
        let mut detail = vec![];
        let mut held = 0;
        let mut kept = vec![];
        for state in answer["state"].as_array().into_iter().flatten() {
            dropped |= state["history_dropped"] == true;
            let mut of_field = shown::marks(state);
            if state["rule_set"] == false {
                of_field.retain(|mark| mark != "disagree");
            }
            let facts = state["facts"].as_array().cloned().unwrap_or_default();
            let mut put = |(value, links_to): (Value, Value),
                           since: Value,
                           became: &Became,
                           by: Value,
                           fact: Value,
                           marks: Vec<String>| {
                let mut row = Map::new();
                if field.is_none() {
                    row.insert("field".into(), shown::who(&answer, &state["field"]));
                }
                row.insert("value".into(), value);
                row.insert("links_to".into(), links_to);
                // A start that is not known is left out.
                row.insert("since".into(), if since.is_null() { "".into() } else { since });
                row.insert("became".into(), became.word().into());
                row.insert("by".into(), by);
                row.insert("fact".into(), fact);
                row.insert("marks".into(), marks.join("; ").into());
                if !state["scope"].is_null() {
                    row.insert("scope".into(), state["scope"].clone());
                }
                rows.push(row);
            };
            held += facts.len();
            if !state["total"].is_null() {
                held += 1;
                put(
                    (state["total"].clone(), Value::Null),
                    Value::Null,
                    &Became::Holds,
                    Value::Null,
                    Value::Null,
                    of_field.clone(),
                );
            }
            let planned = state["others"].as_array().into_iter().flatten();
            let planned = planned.map(|one| (one.clone(), Became::NotYet));
            let facts = facts.into_iter().map(|one| (one, Became::Holds));
            for (one, became) in facts.chain(planned) {
                let chain = replaced_by(names, &one)?;
                if became == Became::Holds && stale::is_kept(&chain) {
                    kept.extend(one["id"].as_str().map(str::to_owned));
                }
                let since = match chain.iter().find_map(|one| first(one, "starts_at")) {
                    Some(point) => gathered.date(point)?,
                    None => None,
                };
                // A mark of the field is about what holds in it.
                let mut marks = match became {
                    Became::Holds => of_field.clone(),
                    _ => vec![],
                };
                marks.extend(shown::marks(&one));
                let (value, links_to) = links::columns(&one);
                let by = one["recording"]["by"].clone();
                let mut told = json!({
                    "field": state["field"], "value": value, "links_to": links_to, "since": since, "until": Value::Null, "became": became.word(),
                    "into": [], "by": by, "removed_by": Value::Null, "fact": one["id"], "marks": marks,
                });
                if !state["scope"].is_null() {
                    told["scope"] = state["scope"].clone();
                }
                detail.push(told);
                put((value, links_to), since.into(), &became, by, one["id"].clone(), marks);
            }
        }
        let told = |name: &str| answer[name].as_u64().and_then(|count| usize::try_from(count).ok());
        let mut count = rows.len();
        if let (Some(holding), Some(planned)) = (told("count"), told("planned_count")) {
            (held, count) = (holding, holding + planned);
            dropped = answer["history_dropped"] == true;
        }
        Ok(Now {
            counted_all: answer["counted_all"] != false,
            answer,
            rows,
            detail,
            count,
            held,
            dropped,
            kept,
        })
    }
}

/// A command that asks in these scopes, about what the same people said.
pub fn asked_in(mut all: Vec<Word>, asked: &Asked, scopes: &[String]) -> Vec<Word> {
    for scope in scopes {
        all.extend(command(&["--scope", scope]));
    }
    for one in &asked.only {
        all.extend(command(&["--only", one]));
    }
    if asked.all {
        all.extend(command(&["--all"]));
    }
    all
}

/// The same question in another scope, about the same moment too.
pub fn asked_there(mut all: Vec<Word>, asked: &Asked, scope: &str) -> Vec<Word> {
    for (flag, value) in [("--at", &asked.at), ("--recorded-by", &asked.recorded_by)] {
        if let Some(value) = value {
            all.extend(command(&[flag, value]));
        }
    }
    asked_in(all, asked, &[scope.to_owned()])
}

/// The first rows as a table shows them, with only the columns that say something.
pub fn labelled(
    cli: &Cli<'_>,
    names: &Names<'_>,
    columns: Columns,
    mut rows: Vec<Map<String, Value>>,
    most: usize,
) -> Result<Vec<Value>, Stop> {
    // A column that some row fills stays, also when that row is not shown.
    rows.truncate(most);
    let people = cli.people_of(names, rows.iter().flat_map(|row| [&row["by"], &row["links_to"]]))?;
    for row in &mut rows {
        for column in ["by", "links_to"] {
            row[column] = shown::who(&people, &row[column]);
        }
        row["value"] = cli.out.cut(row["value"].take());
        if columns.scope {
            row.entry("scope").or_insert(Value::Null);
        }
        if !columns.became {
            row.shift_remove("became");
        }
    }
    links::parted(&mut rows);
    Ok(shown::filled(
        rows,
        &["since", "by", "fact", "marks", "stale", "unsure"],
    ))
}

/// The other scopes that the state of a thing names.
fn scopes_of(answer: &Value) -> Vec<Value> {
    answer["also_holds_in"].as_array().cloned().unwrap_or_default()
}

/// The facts of a thing, in one field or in all, with what DNA says of each.
struct History<'n, 'a> {
    gathered: Gathered<'n, 'a>,
    dropped: bool,
    also_in: Vec<Value>,
    /// What the question that reads them takes in.
    asked: Value,
}

impl<'n, 'a> History<'n, 'a> {
    /// Reads the facts of one field of a thing, or of every field.
    fn read(
        names: &'n Names<'a>,
        thing: &str,
        field: Option<&str>,
        only: Option<&[&str]>,
        asked: &Value,
    ) -> Result<Self, Stop> {
        let mut history = History {
            gathered: Gathered::of(names),
            dropped: false,
            also_in: vec![],
            asked: asked.clone(),
        };
        let mut roles = vec!["starts_at", "ends_at"];
        // Only the past of one fact is told by what it followed.
        if field.is_some() && only.is_none() {
            roles.push("follows");
        }
        let answer = names.ask(&json!({
            "do": "state", "thing": thing, "field": field, "others_too": true, "scopes_too": only.is_none(),
            "only": only, "takes_over": roles, "asked": asked,
        }))?;
        history.also_in = scopes_of(&answer);
        for state in answer["state"].as_array().into_iter().flatten() {
            history.dropped |= state["history_dropped"] == true || state["others_dropped"] == true;
            let unplaced = strings(&state["unplaced"]);
            let mut held = state["facts"].as_array().cloned().unwrap_or_default();
            // A total names none of the facts that make it.
            if state["facts"].is_null() {
                let connects = json!([
                    { "role": "subject", "to": thing },
                    { "role": "field", "to": state["field"] },
                ]);
                let mut asked = asked.clone();
                asked["scopes"] = json!([state["scope"]]);
                let answer = names.ask(&json!({ "do": "connecting", "connects": connects, "asked": asked }))?;
                let doubted = strings(&state["total_in_doubt_because_of"]);
                for one in answer["answers"][0]["datums"].as_array().into_iter().flatten() {
                    let mut one = one.clone();
                    one["in_doubt"] = one["id"]
                        .as_str()
                        .is_some_and(|id| doubted.iter().any(|by| by == id))
                        .into();
                    held.push(one);
                }
                held.retain(|one| only.is_none_or(|only| only.iter().any(|id| one["id"] == *id)));
            }
            let held = held.into_iter().map(|one| (one, true));
            let others = state["others"].as_array().into_iter().flatten();
            for (one, holds) in held.chain(others.map(|one| (one.clone(), false))) {
                let id = one["id"].as_str().unwrap_or_default().to_owned();
                let past = Past {
                    field: state["field"].as_str().unwrap_or_default().to_owned(),
                    scope: state["scope"].clone(),
                    by: one["recording"]["by"].clone(),
                    corrected_by: strings(&one["corrected_by"]),
                    removed_by: strings(&one["removed_by"]),
                    ended_by: strings(&one["ended_by"]),
                    starts_later: one["starts_later"] == true,
                    in_doubt: one["in_doubt"] == true,
                    is_unplaced: unplaced.contains(&id),
                    holds,
                    also_removed_by: None,
                    fact: one,
                };
                history.gathered.facts.entry(number(&id)).or_insert((id, past));
            }
        }
        history.gathered.what_became()?;
        history.gathered.who_removed(asked)?;
        Ok(history)
    }

    /// The fields that have facts, the one that had a fact first first, each with its facts, the oldest first.
    fn fields(&self) -> Vec<(String, Vec<String>)> {
        let mut all: Vec<(String, Vec<String>)> = vec![];
        let mut places: HashMap<&str, usize> = HashMap::new();
        for (id, past) in self.gathered.facts.values() {
            let place = *places.entry(&past.field).or_insert_with(|| {
                all.push((past.field.clone(), vec![]));
                all.len() - 1
            });
            all[place].1.push(id.clone());
        }
        all
    }

    /// The rows of these facts, newest first.
    fn rows(&mut self, listed: &[String]) -> Result<Vec<Row>, Stop> {
        order(&self.gathered, listed).iter().map(|id| self.row(id)).collect()
    }

    fn row(&mut self, id: &str) -> Result<Row, Stop> {
        let from = self.gathered.since(id)?;
        let past = self.gathered.facts[&number(id)].1.clone();
        let (became, until) = self.became(id, &past)?;
        let mut marks = shown::marks(&past.fact);
        marks.retain(|mark| mark != "corrected" && mark != "removed" && mark != "in-doubt");
        if past.in_doubt {
            marks.push("in-doubt".into());
        }
        Ok(Row {
            fact: id.to_owned(),
            field: past.field,
            value: past.fact,
            by: past.by,
            from,
            until,
            removed_by: match &became {
                Became::Removed(by) => Some(by.clone()),
                _ => past.also_removed_by,
            },
            became,
            scope: past.scope,
            marks,
            stale: None,
        })
    }

    /// What became of a fact, and until when it held, where that is known. DNA says what corrected, removed, or ended it.
    fn became(&mut self, id: &str, past: &Past) -> Result<(Became, Option<String>), Stop> {
        if past.holds {
            return Ok((Became::Holds, None));
        }
        if !past.corrected_by.is_empty() {
            let mut into = vec![];
            let mut withdrawn_by = String::new();
            for by in &past.corrected_by {
                let one = self.gathered.datum(by)?;
                match one["connects"]["withdraws"].is_null() {
                    true => into.push(by.clone()),
                    false => withdrawn_by = one["recording"]["by"].as_str().unwrap_or_default().to_owned(),
                }
            }
            // `fact withdraw` of 0.1.0 put nothing in its place.
            return Ok(match into.is_empty() {
                true => (Became::Removed(withdrawn_by), None),
                false => (Became::Corrected(into), None),
            });
        }
        if let Some(removal) = past.removed_by.first() {
            let one = self.gathered.datum(removal)?;
            let by = one["recording"]["by"].as_str().unwrap_or_default().to_owned();
            let until = match first(&one, "starts_at") {
                Some(point) => self.gathered.date(point)?,
                None => None,
            };
            // A plan that was cancelled never held.
            return Ok((Became::Removed(by), until.filter(|_| !past.starts_later)));
        }
        if !past.ended_by.is_empty() {
            return self.changed(id, &past.scope, past.ended_by.clone());
        }
        if past.is_unplaced {
            return Ok((Became::Unplaced, None));
        }
        if past.starts_later {
            return Ok((Became::NotYet, None));
        }
        if let Some(point) = self.gathered.taken(id, "ends_at")? {
            return Ok((Became::Ended, self.gathered.date(&point)?));
        }
        Ok((Became::Gone, None))
    }

    /// What became of a fact that others followed, and until when it held. What is before what on the timeline of its
    /// scope says it, and never the names of the points (R234).
    fn changed(&mut self, id: &str, scope: &Value, into: Vec<String>) -> Result<(Became, Option<String>), Stop> {
        // Where each follower starts. One with no start does from the beginning of the timeline (R233).
        let mut starts = vec![];
        for one in &into {
            starts.push(self.start(scope, one)?);
        }
        // Of several, which is first is known only when each has a place.
        if starts.len() > 1 && starts.iter().any(|(place, _)| place.is_none()) {
            return Ok((Became::Changed(into), None));
        }
        let Some((until, point)) = starts.into_iter().min_by_key(|(place, _)| *place) else {
            return Ok((Became::Changed(into), None));
        };
        let (since, from) = self.start(scope, id)?;
        // Where the order is not known, it is not said that it never held. Nor is it of a fact with no start that one
        // with none follows: it held until that one was recorded.
        if from.is_some() && since.zip(until).is_some_and(|(since, until)| until <= since) {
            return Ok((Became::NeverHeld(into), None));
        }
        let until = match point {
            Some(point) => self.gathered.date(&point)?,
            None => None,
        };
        Ok((Became::Changed(into), until))
    }

    /// Where a fact starts on the timeline of a scope, with the point that it says. No place means that the point has
    /// none there, and no point that it starts at the beginning.
    fn start(&mut self, scope: &Value, id: &str) -> Result<(Option<i64>, Option<String>), Stop> {
        Ok(match self.gathered.taken(id, "starts_at")? {
            Some(point) => (self.gathered.place(&self.asked, scope, &point)?, Some(point)),
            None => (Some(i64::MIN), None),
        })
    }

    /// The row of one fact that no history lists, and why it does not.
    fn unlisted(&mut self, datum: &Value, chain: &[Value], asked: &Value) -> Result<Row, Stop> {
        let id = datum["id"].as_str().unwrap_or_default().to_owned();
        let by = datum["recording"]["by"].clone();
        let from = match chain.iter().find_map(|one| first(one, "starts_at")) {
            Some(point) => self.gathered.date(point)?,
            None => None,
        };
        Ok(Row {
            fact: id,
            field: first(datum, "field").unwrap_or_default().to_owned(),
            value: datum.clone(),
            by,
            from,
            until: None,
            removed_by: None,
            became: Became::Gone,
            scope: told_in(chain, asked),
            marks: shown::marks(datum),
            stale: None,
        })
    }
}

/// What is to be written about the past.
struct Account<'o> {
    /// The thing, and the field when one is asked about.
    of: (&'o str, Option<&'o str>),
    rows: Vec<Row>,
    dropped: bool,
    /// Whether the past was asked for. Without it, one fact is shown in the columns that then mean something.
    history: bool,
    /// Where nothing holds, said apart from the rows of what held.
    empty: Option<String>,
    /// How many facts are said about the one fact that is shown.
    about_it: usize,
    /// The other scopes in which a fact about the thing holds.
    also_in: Vec<Value>,
    /// What to say when there is no row.
    none: String,
    next: Vec<Vec<Word>>,
}

impl Row {
    /// The row as JSON has it.
    fn detail(&self, with_field: bool) -> Value {
        let (value, links_to) = links::columns(&self.value);
        let mut all = json!({
            "value": value, "links_to": links_to, "since": self.from, "until": self.until, "became": self.became.word(),
            "into": self.became.replacements(), "by": self.by, "removed_by": self.removed_by, "fact": self.fact, "marks": self.marks,
        });
        if !self.scope.is_null() {
            all["scope"] = self.scope.clone();
        }
        if with_field {
            all["field"] = self.field.clone().into();
        }
        if let (Some(told), Some(all)) = (&self.stale, all.as_object_mut()) {
            told.put(all);
        }
        all
    }
}

/// The names of all that these rows name.
fn named_in(cli: &Cli<'_>, names: &Names<'_>, rows: &[Row], with_field: bool) -> Result<Value, Stop> {
    let mut ids: Vec<Value> = rows.iter().map(|row| row.by.clone()).collect();
    ids.extend(rows.iter().filter_map(|row| row.removed_by.clone().map(Value::from)));
    ids.extend(rows.iter().map(|row| links::columns(&row.value).1));
    if with_field {
        ids.extend(rows.iter().map(|row| Value::from(row.field.as_str())));
    }
    cli.people_of(names, ids.iter())
}

/// These rows as a table shows them, with only the columns that say something.
fn items(cli: &Cli<'_>, people: &Value, rows: &[Row], with_field: bool, history: bool) -> Vec<Value> {
    let mut items: Vec<Map<String, Value>> = rows
        .iter()
        .map(|row| {
            let (value, links_to) = links::columns(&row.value);
            let value = cli.out.cut(value);
            let holds = row.became == Became::Holds;
            // Without the past, only what means something for this one fact.
            let timed = history || holds || row.became == Became::NotYet;
            let mut item = Map::new();
            let mut put = |name: &str, value: Value| {
                item.insert(name.into(), value);
            };
            if with_field {
                put("field", shown::who(people, &Value::from(row.field.as_str())));
            }
            put("value", value);
            put("links_to", shown::who(people, &links_to));
            if timed {
                put("since", row.from.clone().unwrap_or_default().into());
            }
            if history || row.became == Became::Ended {
                put("until", row.until.clone().unwrap_or_default().into());
            }
            if history || !holds {
                put("became", row.became.word().into());
                put("into", row.became.replacements().join(" ").into());
            }
            put("by", shown::who(people, &row.by));
            if let Some(by) = &row.removed_by {
                put("removed_by", shown::who(people, &Value::from(by.as_str())));
            } else if history {
                put("removed_by", "".into());
            }
            put("fact", row.fact.clone().into());
            put("marks", row.marks.join("; ").into());
            for (name, words) in row.stale.as_ref().map_or_else(stale::untold, |told| told.columns(cli)) {
                put(name, words);
            }
            if !row.scope.is_null() {
                put("scope", row.scope.clone());
            }
            item
        })
        .collect();
    if items.iter().any(|item| item.contains_key("scope")) {
        for item in &mut items {
            item.entry("scope").or_insert(Value::Null);
        }
    }
    links::parted(&mut items);
    shown::filled(
        items,
        &["since", "until", "into", "by", "removed_by", "marks", "stale", "unsure"],
    )
}

/// Writes what was asked about the past of a thing, a field, or one fact.
fn tell(cli: &Cli<'_>, names: &Names<'_>, view: Option<&str>, account: Account<'_>) -> Result<(), Stop> {
    let Account {
        of,
        rows,
        dropped,
        history,
        empty,
        about_it,
        also_in,
        none,
        next,
    } = account;
    if cli.out.is_json() {
        let most = rows.len().min(cli.out.rows());
        let facts: Vec<Value> = rows[..most].iter().map(|row| row.detail(of.1.is_none())).collect();
        let mut answer = json!({
            "thing": of.0, "field": of.1, "facts": facts, "history_dropped": dropped,
        });
        if most < rows.len() {
            answer["facts_count"] = rows.len().into();
            answer["more"] = true.into();
        }
        if about_it > 0 {
            answer["facts_about_it"] = about_it.into();
        }
        answer["also_holds_in"] = also_in.into();
        let outside = names.not_in_view(&[of.0.to_owned()])?;
        if !outside.is_empty() {
            answer["not_in_view"] = outside.into();
        }
        if let Some(note) = names.words_beside(Some(of.0))? {
            answer["note"] = note.into();
        }
        let ids = identities(&answer);
        cli.name_all(names, &mut answer, &ids)?;
        cli.out.json(&answer);
        return Ok(());
    }
    let shown = rows.len().min(cli.out.rows());
    let people = named_in(cli, names, &rows[..shown], of.1.is_none())?;
    let mut listing = Shown::new(cli.out.steps());
    let items = items(cli, &people, &rows[..shown], of.1.is_none(), history);
    if rows.len() > shown {
        listing.put("facts_count", rows.len());
    }
    listing.list("facts", items, &none);
    if let Some(empty) = empty {
        listing.put("holding", empty);
    }
    if about_it > 0 {
        listing.put("facts_about_it", about_it);
    }
    if let Some(note) = names.words_beside(Some(of.0))? {
        listing.put("note", note);
    }
    if dropped {
        listing.put("history_dropped", true);
    }
    if !also_in.is_empty() {
        listing.put("also_holds_in", cli.named(names, &also_in)?);
    }
    if rows.len() > shown {
        listing.put("more", true);
        listing.steps.again_whole(view);
    }
    cli.tell_outside_of_view(names, of.0, &mut listing)?;
    for words in next {
        listing.steps.command(&words, view);
    }
    cli.out.shown(listing);
    Ok(())
}

/// A fact as the history of its field has it.
#[derive(Clone)]
struct Past {
    fact: Value,
    field: String,
    scope: Value,
    by: Value,
    corrected_by: Vec<String>,
    removed_by: Vec<String>,
    ended_by: Vec<String>,
    starts_later: bool,
    in_doubt: bool,
    is_unplaced: bool,
    holds: bool,
    /// Who removed it, when something else came first and says what became of it (R1026).
    also_removed_by: Option<String>,
}

fn strings(all: &Value) -> Vec<String> {
    let all = all.as_array().into_iter().flatten();
    all.filter_map(|one| one.as_str().map(Into::into)).collect()
}

pub(in crate::cli) fn first<'v>(fact: &'v Value, role: &str) -> Option<&'v str> {
    fact["connects"][role][0].as_str()
}

/// Identities of one store are in the order they were recorded in.
fn number(id: &str) -> u64 {
    id.rsplit('/')
        .next()
        .and_then(|number| number.parse().ok())
        .unwrap_or(0)
}

pub(super) struct Gathered<'n, 'a> {
    names: &'n Names<'a>,
    facts: BTreeMap<u64, (String, Past)>,
    /// What corrected or removed them.
    others: BTreeMap<String, Value>,
    dates: BTreeMap<String, Option<String>>,
    /// The places of the points of each scope that was asked about, or none where it is on the timeline of dates.
    timelines: BTreeMap<String, Option<HashMap<String, i64>>>,
}

/// How many facts are counted for a table that shows only the first. Beyond that it says "at least".
const COUNTED: usize = 1000;

/// How many datums one request gets, so that no answer grows without end.
const AT_ONCE: usize = 1000;

impl<'n, 'a> Gathered<'n, 'a> {
    pub(super) fn of(names: &'n Names<'a>) -> Self {
        Gathered {
            names,
            facts: BTreeMap::new(),
            others: BTreeMap::new(),
            dates: BTreeMap::new(),
            timelines: BTreeMap::new(),
        }
    }

    /// Gets the dates of many datums together, since asking for one at a time is slow for a long history.
    pub(super) fn ahead<'v>(&mut self, datums: impl Iterator<Item = &'v Value>) -> Result<(), Stop> {
        let points: BTreeSet<&str> = datums
            .flat_map(|one| ["starts_at", "ends_at"].map(|role| first(one, role)))
            .flatten()
            .filter(|point| !self.dates.contains_key(*point))
            .collect();
        let points: Vec<&str> = points.into_iter().collect();
        for part in points.chunks(AT_ONCE) {
            let got = self.names.ask(&json!({ "do": "get", "ids": part }))?;
            for (point, datum) in part.iter().zip(got["datums"].as_array().into_iter().flatten()) {
                let date = datum["content"].as_str().map(str::to_owned);
                self.dates.insert((*point).to_owned(), date);
            }
        }
        Ok(())
    }

    /// The same for what corrected or removed the facts, and for all of their dates.
    fn what_became(&mut self) -> Result<(), Stop> {
        let by = self
            .facts
            .values()
            .flat_map(|(_, past)| [&past.corrected_by, &past.removed_by, &past.ended_by])
            .flatten();
        let by: BTreeSet<&String> = by.filter(|id| !self.facts.contains_key(&number(id))).collect();
        let by: Vec<&String> = by.into_iter().collect();
        for part in by.chunks(AT_ONCE) {
            let request =
                json!({ "do": "get", "ids": part, "view": self.names.view_if_any(), "takes_over": ["starts_at"] });
            let got = self.names.ask(&request)?;
            let datums = got["datums"].as_array().into_iter().flatten();
            self.others
                .extend(part.iter().map(|id| (*id).clone()).zip(datums.cloned()));
        }
        let all: Vec<Value> = self.facts.values().map(|(_, past)| past.fact.clone()).collect();
        let others: Vec<Value> = self.others.values().cloned().collect();
        self.ahead(all.iter().chain(&others))
    }

    /// Finds who removed the facts of which DNA tells something else, because that came first.
    fn who_removed(&mut self, asked: &Value) -> Result<(), Stop> {
        let ended = self
            .facts
            .values()
            .filter(|(_, past)| !past.holds && past.removed_by.is_empty());
        let mut open: BTreeSet<String> = ended.map(|(id, _)| id.clone()).collect();
        // What each one replaced, and whether something removes it. Each datum is read once, also in a long chain.
        let mut read: BTreeMap<u64, (String, Vec<String>, bool)> = BTreeMap::new();
        while !open.is_empty() {
            let ids: Vec<String> = std::mem::take(&mut open).into_iter().collect();
            for part in ids.chunks(AT_ONCE) {
                let got = self.names.ask(&json!({ "do": "get", "ids": part }))?;
                for (id, one) in part.iter().zip(got["datums"].as_array().into_iter().flatten()) {
                    let is_removed = strings(&one["connected_as"]).iter().any(|role| role == "removes");
                    read.insert(
                        number(id),
                        (id.clone(), strings(&one["connects"]["replaces"]), is_removed),
                    );
                }
            }
            let before = read.values().flat_map(|(_, before, _)| before);
            open = before.filter(|id| !read.contains_key(&number(id))).cloned().collect();
        }
        // What was removed takes along what replaced it, which was recorded after it.
        let mut named: BTreeMap<u64, BTreeSet<String>> = BTreeMap::new();
        for (at, (id, before, is_removed)) in &read {
            let mut all: BTreeSet<String> = before
                .iter()
                .filter_map(|id| named.get(&number(id)))
                .flatten()
                .cloned()
                .collect();
            if *is_removed {
                all.insert(id.clone());
            }
            if !all.is_empty() {
                named.insert(*at, all);
            }
        }
        for (at, (_, past)) in &mut self.facts {
            if past.holds || !past.removed_by.is_empty() {
                continue;
            }
            for datum in named.get(at).into_iter().flatten() {
                let mut asked = asked.clone();
                asked["scopes"] = json!([past.scope]);
                // What names a removed datum is left out, but for a question for what was corrected too.
                let told = self.names.ask(&json!({
                    "do": "connecting", "connects": [{ "role": "removes", "to": datum }], "corrected_too": true,
                    "asked": asked,
                }))?;
                let mut removals = told["answers"][0]["datums"].as_array().into_iter().flatten();
                let counted = removals.find(|one| one["corrected"] != true && strings(&one["removed_by"]).is_empty());
                past.also_removed_by = counted.and_then(|one| one["recording"]["by"].as_str().map(Into::into));
                if past.also_removed_by.is_some() {
                    break;
                }
            }
        }
        Ok(())
    }

    /// A datum as it was captured, which can be one that the view does not count.
    fn datum(&self, id: &str) -> Result<Value, Stop> {
        if let Some((_, past)) = self.facts.get(&number(id)) {
            return Ok(past.fact.clone());
        }
        if let Some(datum) = self.others.get(id) {
            return Ok(datum.clone());
        }
        let got = self.names.ask(&json!({ "do": "get", "ids": [id] }))?;
        Ok(got["datums"][0].clone())
    }

    /// What a fact says in a role, or what the one that it replaced says (K18).
    fn taken(&self, id: &str, role: &str) -> Result<Option<String>, Stop> {
        let chain = replaced_by(self.names, &self.datum(id)?)?;
        Ok(chain.iter().find_map(|one| first(one, role)).map(Into::into))
    }

    pub(super) fn date(&mut self, point: &str) -> Result<Option<String>, Stop> {
        if let Some(date) = self.dates.get(point) {
            return Ok(date.clone());
        }
        let got = self.names.ask(&json!({ "do": "get", "ids": [point] }))?;
        let date = got["datums"][0]["content"].as_str().map(str::to_owned);
        self.dates.insert(point.into(), date.clone());
        Ok(date)
    }

    /// Where a point stands on the timeline of a scope, as the question takes it, or none when it has no place there.
    fn place(&mut self, asked: &Value, scope: &Value, point: &str) -> Result<Option<i64>, Stop> {
        if let Some(scope) = scope.as_str() {
            if !self.timelines.contains_key(scope) {
                // The timeline that the question takes, as for what holds at a moment (R234).
                let got = self
                    .names
                    .ask(&json!({ "do": "timeline", "scope": scope, "asked": asked }))?;
                let places = got["points"].as_array().map(|points| {
                    let points = points.iter().filter_map(|point| point.as_str().map(str::to_owned));
                    points.zip(0..).collect()
                });
                self.timelines.insert(scope.to_owned(), places);
            }
            if let Some(Some(places)) = self.timelines.get(scope) {
                return Ok(places.get(point).copied());
            }
        }
        Ok(self.date(point)?.as_deref().and_then(date_time))
    }

    fn since(&mut self, id: &str) -> Result<Option<String>, Stop> {
        match self.taken(id, "starts_at")? {
            Some(point) => self.date(&point),
            None => Ok(None),
        }
    }
}

/// The next one listed is the one recorded last among those that no fact still to be listed followed, replaced, or
/// ended. When there is none such, it is the one recorded last.
fn order(gathered: &Gathered<'_, '_>, listed: &[String]) -> Vec<String> {
    let ids: BTreeMap<u64, &String> = listed.iter().map(|id| (number(id), id)).collect();
    let mut over: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for at in ids.keys() {
        let (_, past) = &gathered.facts[at];
        for before in ["follows", "replaces"]
            .map(|role| first(&past.fact, role))
            .into_iter()
            .flatten()
        {
            over.entry(*at).or_default().push(number(before));
        }
        for later in &past.ended_by {
            over.entry(number(later)).or_default().push(*at);
        }
    }
    let numbers: Vec<u64> = ids.keys().copied().collect();
    let ordered = latest_first(&numbers, |one| over.remove(&one).unwrap_or_default());
    ordered.iter().map(|number| ids[number].clone()).collect()
}

/// Puts each one after all that are over it, and otherwise the highest first. In a circle, the highest comes first.
/// `under` gives those that one is over. It is asked once for each, so the work grows with how many there are.
fn latest_first(all: &[u64], mut under: impl FnMut(u64) -> Vec<u64>) -> Vec<u64> {
    let mut left: BTreeSet<u64> = all.iter().copied().collect();
    let mut below: BTreeMap<u64, BTreeSet<u64>> = BTreeMap::new();
    let mut above: BTreeMap<u64, usize> = BTreeMap::new();
    for one in all {
        let under: BTreeSet<u64> = under(*one)
            .into_iter()
            .filter(|other| other != one && left.contains(other))
            .collect();
        for other in &under {
            *above.entry(*other).or_default() += 1;
        }
        below.insert(*one, under);
    }
    let mut free: BTreeSet<u64> = left.iter().filter(|one| !above.contains_key(one)).copied().collect();
    let mut ordered = vec![];
    while let Some(next) = free.pop_last().or_else(|| left.last().copied()) {
        left.remove(&next);
        ordered.push(next);
        for other in below.remove(&next).unwrap_or_default() {
            let above = above.entry(other).or_default();
            *above = above.saturating_sub(1);
            if *above == 0 && left.contains(&other) {
                free.insert(other);
            }
        }
    }
    ordered
}

#[cfg(test)]
mod tests {
    use super::latest_first;

    #[test]
    fn a_long_history_is_ordered_in_one_pass() {
        const MANY: u64 = 100_000;
        let all: Vec<u64> = (0..MANY).collect();
        let mut asked = 0;
        // Each one is over the next, so the numbers alone would give the reverse.
        let ordered = latest_first(&all, |one| {
            asked += 1;
            vec![one + 1]
        });
        assert_eq!(ordered, all, "R891");
        assert_eq!(asked, MANY, "R891: each fact is looked at once");
    }

    #[test]
    fn what_is_over_another_comes_first_and_a_circle_ends() {
        let under = |one| match one {
            1 => vec![4],
            2 => vec![3],
            3 => vec![2],
            _ => vec![],
        };
        // 4 waits for 1. 2 and 3 are over each other, so of those the last one goes first.
        assert_eq!(latest_first(&[1, 2, 3, 4, 5], under), [5, 1, 4, 3, 2], "R891");
    }
}
