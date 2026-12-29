//! `datum remove`, which takes a datum away and brings it back, and `datum erase` (reach#R1170 to R1175).

use super::{
    facts::{self, command, with_by, written},
    links::MOST_OFFERED,
    names::{is_identity, Names},
    paging::Limited,
    recorded_by::RecordedBy,
    run::{Cli, Stop, Told},
    shown::{self, Shown},
    steps::{Word, ERASURES},
    views::{cause, not_in_use},
    word_beside::WordBeside,
};
use crate::service::for_a_reader;
use clap::Args;
use serde_json::{json, Value};

#[derive(Args)]
pub struct Remove {
    /// The thing, note, fact, list or view. To bring one back, the removal that took it away
    #[arg(required_unless_present = "recorded_by")]
    datum: Option<String>,
    /// Remove what this person recorded in the view, in place of a datum. What somebody else built on stays
    #[arg(long, value_name = "PERSON", conflicts_with = "datum")]
    recorded_by: Option<String>,
    /// With `--recorded-by`: remove it. Without this, the command only says what would be removed
    #[arg(long)]
    yes: bool,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
    #[command(flatten)]
    limited: Limited,
}

#[derive(Args)]
pub struct Erase {
    /// What to erase, by identity, alias, or name
    #[arg(required = true, value_name = "DATUM")]
    ids: Vec<String>,
    /// Erase only the facts about the datums in this field, in every version, such as `--field dna:text` for the
    /// words of a message
    #[arg(long = "field")]
    fields: Vec<String>,
    /// Erase it. Without this, the command only says what would be erased
    #[arg(long)]
    yes: bool,
    /// Who erases
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
}

fn strings(all: &Value) -> impl Iterator<Item = &str> {
    all.as_array().into_iter().flatten().filter_map(Value::as_str)
}

fn is_none(all: &Value) -> bool {
    strings(all).next().is_none()
}

/// The view that a removal brings back or takes away, or the datum itself when it is a view.
pub fn view_of(names: &Names<'_>, id: &str) -> Result<Option<String>, Stop> {
    let mut id = id.to_owned();
    loop {
        match names.ask(&json!({ "do": "view", "view": id })) {
            Ok(view) if view["view"] == id.as_str() => return Ok(Some(id)),
            Ok(_) => return Ok(None),
            Err(stop) if ["not-a-view", "removed-view"].contains(&cause(&stop)) => {}
            Err(stop) => return Err(stop),
        }
        // A removal can itself be removed, any number of times.
        let got = names.ask(&json!({ "do": "get", "ids": [id] }))?;
        let removed = strings(&got["datums"][0]["connects"]["removes"])
            .next()
            .map(str::to_owned);
        match removed {
            Some(removed) => id = removed,
            None => return Ok(None),
        }
    }
}

impl Remove {
    pub fn of(datum: String, by: String, view: Option<String>) -> Self {
        Remove {
            datum: Some(datum),
            recorded_by: None,
            yes: false,
            by,
            view,
            limited: Limited { limit: None },
        }
    }

    pub fn datum(&self) -> Option<&str> {
        self.datum.as_deref()
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        if self.yes && self.recorded_by.is_none() {
            let why = "`--yes` goes with `--recorded-by`. One datum is removed without it";
            return Err(Stop::NotUnderstood(why.into()));
        }
        match (&self.datum, &self.recorded_by) {
            (Some(datum), _) => self.one(cli, datum),
            (None, person) => RecordedBy {
                person: person.as_deref().unwrap_or_default(),
                yes: self.yes,
                by: &self.by,
                view: self.view.as_deref(),
            }
            .run(cli),
        }
    }

    fn one(&self, cli: &Cli<'_>, datum: &str) -> Result<(), Stop> {
        // What is done to a view that is named by its identity is recorded in that view, so it needs no other
        // (reach#R1181).
        let of_view = match is_identity(datum) && !cli.out.names_a_view() {
            true => view_of(&cli.names(None), datum)?,
            false => None,
        };
        let names = match &of_view {
            Some(view) => cli.names(Some(view)).also_removed(),
            None => cli.names(self.view.as_deref()),
        };
        if let Some(view) = &of_view {
            if view == datum {
                not_in_use(&names, view, self.typed(datum))?;
            }
        }
        let by = names.person(&self.by)?;
        let view = match of_view {
            Some(_) => None,
            None => Some(names.view()?.to_owned()),
        };
        let id = names.taken_away(datum, false, &|id| self.typed(id))?;
        if facts::fact(&names, &id)?.is_some() {
            return facts::Remove::one(&id, &self.by, self.view.clone()).run(cli);
        }
        let request = json!({ "do": "remove", "datum": id, "by": by, "view": view });
        let mut answer = names
            .ask(&request)
            .map_err(|stop| self.refused(&names, stop, datum, view.as_deref()))?;
        if cli.out.is_json() {
            // Those recorded last are at the end, and how many there are stands beside each.
            for part in ["removes", "taken_away", "brought_back"] {
                if let Some(all) = answer[part].as_array_mut() {
                    all.drain(..all.len().saturating_sub(cli.out.rows()));
                }
            }
            cli.out.json(&answer);
            return Ok(());
        }
        // The lines say themselves what became of each.
        let mut plain = answer.clone();
        if let Some(plain) = plain.as_object_mut() {
            plain.shift_remove("removed");
        }
        let named = |all: &Value| shown::who(&plain, all);
        let mut told = Shown::new(cli.out.steps());
        let removal = answer["removal"].as_str().unwrap_or_default();
        let still = answer["still_removed_by"].as_object().cloned().unwrap_or_default();
        let is_undo = strings(&answer["removes"]).any(|one| is(&names, one, "removes"));
        let gone: Vec<Value> = strings(&answer["taken_away"])
            .filter(|one| !(is_undo && still.contains_key(*one)))
            .map(Value::from)
            .collect();
        // One removal can take away a hundred thousand, and bring them back (R1171). Those recorded last are at the end.
        let most = cli.out.rows();
        let listed = |name: &str, all: &[Value], count: &Value, told: &mut Shown<'_>| {
            if all.is_empty() {
                return;
            }
            let last = &all[all.len().saturating_sub(most)..];
            told.put(name, named(&last.to_vec().into()));
            if count.as_u64().is_some_and(|count| count > last.len() as u64) {
                told.put(&format!("{name}_count"), count.clone());
            }
        };
        // What is taken away still by another removal is told below.
        let gone_count = match is_undo && !still.is_empty() {
            true => gone.len().into(),
            false => answer["taken_away_count"].clone(),
        };
        listed("removed", &gone, &gone_count, &mut told);
        let back = answer["brought_back"].as_array().cloned().unwrap_or_default();
        listed("brought_back", &back, &answer["brought_back_count"], &mut told);
        let mut steps = vec![];
        if !still.is_empty() {
            let mut rows = vec![];
            for (datum, by) in &still {
                for by in strings(by) {
                    rows.push(json!({ "datum": named(&datum.as_str().into()), "removal": by }));
                    // What was erased cannot come back.
                    if !is(&names, by, "erased") {
                        steps.push(self.typed(by));
                    }
                }
            }
            let count = answer["still_removed_by_count"].as_u64().unwrap_or_default();
            rows.truncate(most);
            told.put("still_removed_by", rows);
            if count > still.len().min(most) as u64 {
                told.put("still_removed_by_count", count);
            }
        }
        told.put("removal", removal);
        told.put(
            "linked_by_count",
            match answer["linked_by_counted_all"] == true {
                true => answer["linked_by_count"].clone(),
                false => format!("at least {}", answer["linked_by_count"]).into(),
            },
        );
        let leads = answer["also_leads_to"].as_array().cloned().unwrap_or_default();
        if !leads.is_empty() {
            let row = |one: &Value| json!({ "alias": one["alias"], "datum": named(&one["also"]) });
            told.put("also_leads_to", leads.iter().map(row).collect::<Vec<_>>());
            for one in &leads {
                let alias = one["alias"].as_str().unwrap_or_default();
                let of = one["of"].as_str().unwrap_or_default();
                let mut words = command(&["alias", "remove"]);
                words.extend(written(&[alias]));
                words.extend(command(&["--of", of]));
                steps.push(with_by(words, &self.by));
            }
        }
        told.put("point", answer["point"].clone());
        told.put("recorded_at", answer["at"].clone());
        steps.truncate(MOST_OFFERED);
        if !is_undo {
            steps.push(self.typed(removal));
        }
        for words in steps {
            told.steps.command(&words, view.as_deref());
        }
        let shown =
            |part: &'static str| strings(&answer[part]).skip(strings(&answer[part]).count().saturating_sub(most));
        let about = shown("brought_back").chain(shown("taken_away")).next();
        if let Some(one) = about.or_else(|| strings(&answer["removes"]).next()) {
            told.steps.offer(&["datum", "show", one], view.as_deref());
        }
        cli.out.shown(told);
        Ok(())
    }

    /// The command that takes away what a removal says, or brings it back.
    fn typed(&self, id: &str) -> Vec<Word> {
        with_by(command(&["datum", "remove", id]), &self.by)
    }

    /// A refusal with the command that helps: to bring back what is removed, or to show what is in its way.
    fn refused(&self, names: &Names<'_>, stop: Stop, datum: &str, view: Option<&str>) -> Stop {
        stop.map_refused(|refused| {
            let found = || strings(&refused["found"]).take(MOST_OFFERED);
            let offered = match refused["cause"].as_str() {
                Some("already-removed") => found()
                    .filter(|by| names.stays(by).is_none())
                    .map(|by| self.typed(by))
                    .collect(),
                Some("corrected") => found().map(|id| command(&["datum", "show", id])).collect(),
                Some("field-in-use" | "erased" | "no-end") => {
                    vec![[command(&["datum", "show"]), written(&[datum])].concat()]
                }
                Some("view-in-use" | "not-allowed") => {
                    return Stop::offered(refused, Told::Commands(vec![command(&["view", "list"])], None));
                }
                _ => return refused.into(),
            };
            Stop::offered(refused, Told::Commands(offered, view.map(Into::into)))
        })
    }
}

/// Whether a datum connects others in a role, by which a removal or an erasure is known.
fn is(names: &Names<'_>, id: &str, role: &str) -> bool {
    let got = names.ask(&json!({ "do": "get", "ids": [id] })).unwrap_or_default();
    !got["datums"][0]["connects"][role].is_null()
}

/// What something that stays is to what goes, as a person reads it.
fn what_it_is(left: &Value) -> String {
    let role = left["role"].as_str().unwrap_or_default();
    match left["what"].as_str().unwrap_or_default() {
        "fact" => "a fact about it".into(),
        "value" => "a fact that links to it".into(),
        "alias" => "an alias of it".into(),
        "alias-text" => "the word of an alias of it".into(),
        "merged" => "merged with it".into(),
        "reason" => "a reason for it".into(),
        _ => format!("links to it as {role}"),
    }
}

impl Erase {
    /// This command for these datums. Without `--yes` it only says what it would erase.
    fn typed(&self, ids: &[String]) -> Vec<Word> {
        self.typed_with(ids, &self.fields)
    }

    fn typed_with(&self, ids: &[String], fields: &[String]) -> Vec<Word> {
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        let mut words = command(&["datum", "erase"]);
        words.extend(written(&ids));
        for field in fields {
            words.extend(command(&["--field"]));
            words.extend(written(&[field]));
        }
        with_by(words, &self.by)
    }

    /// The fields. One that was typed by the plain name of a word of DNA is refused when it holds nothing for one of the
    /// datums (reach#R1281). What was meant can be in the field of DNA, and nobody is to think that it is gone.
    fn fields_of(&self, names: &Names<'_>, ids: &[String], request: &Value) -> Result<Vec<String>, Stop> {
        let mut fields = vec![];
        let mut said = vec!["Nothing was erased".to_owned()];
        let mut unknown = None;
        let mut instead = self.fields.clone();
        for (at, text) in self.fields.iter().enumerate() {
            let has_one = |one: &WordBeside| ids.iter().any(|id| one.is_of(names, Some(id)));
            let Some(beside) = WordBeside::of_any(text, None).filter(has_one) else {
                fields.push(names.field(text)?);
                continue;
            };
            match names.field(text) {
                Ok(field) => {
                    let without = self.first_without(names, ids, &field, request)?;
                    fields.push(field);
                    let Some(without) = without else { continue };
                    said.push(format!("{:?} has nothing in the field {text:?}", self.ids[without]));
                }
                // A program can make a field without an alias. Then the thing can have a fact there all the same.
                Err(stop) if cause(&stop) == "not-named" => {
                    said.push(format!("No field has the alias {text:?}"));
                    unknown = Some(&self.ids[0]);
                }
                Err(stop) => return Err(stop),
            }
            said.push(beside.stays(names, None)?);
            instead[at] = beside.word().into();
        }
        if said.len() == 1 {
            return Ok(fields);
        }
        let refused = json!({ "cause": "no-fact", "message": said.join(". ") });
        let mut offered = vec![self.typed_with(&self.of_those_that_hold(names, ids, &instead, request)?, &instead)];
        if let Some(id) = unknown {
            // It names each field that has no alias by its identity.
            offered.push([command(&["fact", "show"]), written(&[id])].concat());
        }
        let view = names.view_if_any().map(Into::into);
        Err(Stop::offered(refused, Told::Commands(offered, view)))
    }

    /// The place of the first datum of which this field alone would erase nothing, and of which nothing is gone already. A
    /// fact there that is also about something else stays, and the answer names it (forget#{R431, R432}).
    fn first_without(
        &self,
        names: &Names<'_>,
        ids: &[String],
        field: &str,
        request: &Value,
    ) -> Result<Option<usize>, Stop> {
        for (at, id) in ids.iter().enumerate() {
            let parts = ["erased", "already_erased", "already_dropped", "linked"];
            if !has_any(names, id, field, request, &parts)? {
                return Ok(Some(at));
            }
        }
        Ok(None)
    }

    /// The datums as they were typed. In place of one of which these fields would erase nothing stands each one that was
    /// merged with it and holds something there.
    fn of_those_that_hold(
        &self,
        names: &Names<'_>,
        ids: &[String],
        fields: &[String],
        request: &Value,
    ) -> Result<Vec<String>, Stop> {
        let mut found: Vec<String> = vec![];
        for (id, typed) in ids.iter().zip(&self.ids) {
            let mut there = vec![];
            for field in fields {
                // A field that nobody made holds nothing.
                if let Some(field) = names.field_if_any(field)? {
                    there.extend(holders(names, id, &field, request)?);
                }
            }
            let is_it = there.is_empty() || there.contains(id);
            if is_it && !found.contains(typed) {
                found.push(typed.clone());
            }
            for one in there {
                if one != *id && !ids.contains(&one) && !found.contains(&one) {
                    found.push(one);
                }
            }
        }
        Ok(found)
    }

    /// The words of DNA that a field of a person was named as, in whose fields this erase leaves something, with the datums
    /// that hold it (reach#R1175).
    fn words_left(
        &self,
        names: &Names<'_>,
        ids: &[String],
        fields: &[String],
        request: &Value,
    ) -> Result<(Vec<WordBeside>, Vec<String>), Stop> {
        let (mut left, mut held_by): (Vec<WordBeside>, Vec<String>) = (vec![], vec![]);
        for (text, field) in self.fields.iter().zip(fields) {
            let Some(one) = WordBeside::of_field(text, field, names)? else {
                continue;
            };
            let is_known = |known: &WordBeside| known.word() == one.word();
            if fields.iter().any(|field| field == one.word()) || left.iter().any(is_known) {
                continue;
            }
            let mut there = vec![];
            for id in ids {
                there.extend(holders(names, id, one.word(), request)?);
            }
            if !there.is_empty() {
                left.push(one);
            }
            for id in there {
                if !held_by.contains(&id) {
                    held_by.push(id);
                }
            }
        }
        Ok((left, held_by))
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let by = names.person(&self.by)?;
        let taken = self.ids.iter().enumerate().map(|(at, text)| {
            let instead = |id: &str| {
                let mut ids = self.ids.clone();
                ids[at] = id.into();
                self.typed(&ids)
            };
            names.taken_away(text, true, &instead)
        });
        let ids: Vec<String> = taken.collect::<Result<_, _>>()?;
        let what = if self.fields.is_empty() { "whole" } else { "only-fields" };
        let mut request = json!({ "do": "erase", "datums": ids, "what": what, "only_tell": !self.yes, "by": by });
        // Only a view that the command itself names takes the record of it (store#R1200).
        request[if cli.out.names_a_view() { "view" } else { "fixed_view" }] = self.view.clone().into();
        let fields = self.fields_of(&names, &ids, &request)?;
        request["fields"] = json!(fields);
        let (beside, held_by) = self.words_left(&names, &ids, &fields, &request)?;
        // Afterwards nothing knows how they were called.
        let ids_of = |ids: &[String]| -> Vec<Value> { ids.iter().map(|id| id.as_str().into()).collect() };
        let all_named = cli.named(&names, &ids_of(&ids))?;
        let mut named = all_named.clone();
        if !fields.is_empty() {
            let of = self.fields.join(" and ");
            named = named
                .iter()
                .map(|one| format!("{of} of {}", one.as_str().unwrap_or_default()).into())
                .collect();
        }
        let mut answer = names.ask(&request)?;
        if !answer["record"].is_null() {
            answer["recorded_in"] = ERASURES.into();
        }
        let left = answer["left"].as_array().cloned().unwrap_or_default();
        let linked = answer["linked"].as_array().cloned().unwrap_or_default();
        let parts = [
            ("names", "names"),
            ("aliases", "aliases"),
            ("current facts", "facts"),
            ("old facts", "old_facts"),
        ];
        let mut parts: Vec<Value> = parts
            .iter()
            .map(|(what, part)| json!({ "what": what, "count": answer["parts"][part] }))
            .collect();
        // Only a store that an older DNA wrote has these.
        if !linked.is_empty() {
            parts.push(json!({ "what": "links of erased facts", "count": linked.len() }));
        }
        let heading = if self.yes { "erased" } else { "would_erase" };
        let note = match answer["copied_from_another"] == true {
            true => "this store was copied from another one, which can still hold it. DNA cannot tell whether other texts say the same",
            false => "DNA cannot tell whether other texts say the same",
        };
        let only = match ids.as_slice() {
            [one] => Some(one.as_str()),
            _ => None,
        };
        let stays: Vec<String> = beside
            .iter()
            .map(|one| one.stays(&names, only))
            .collect::<Result<_, _>>()?;
        let note = stays.into_iter().chain([note.into()]).collect::<Vec<_>>().join(". ");
        let about = answer["about"].as_array().into_iter().flatten();
        let known = left.iter().flat_map(|one| [&one["id"], &one["by"], &one["also_about"]]);
        let known = cli.people_of(&names, known.chain(about.clone()))?;
        let row = |one: &Value, is_shown: bool| {
            let who = |id: &Value| if is_shown { shown::who(&known, id) } else { id.clone() };
            let also = match is_none(&one["also_about"]) && is_shown {
                true => Value::Null,
                false => who(&one["also_about"]),
            };
            let mut row = json!({
                "datum": who(&one["id"]), "what": one["what"], "role": one["role"], "field": one["field"],
                "by": who(&one["by"]), "also_about": also, "alias": one["alias"],
            });
            if let Some(row) = row.as_object_mut().filter(|_| is_shown) {
                row["what"] = what_it_is(one).into();
                // What connects an alias is known by its word, and the words of `what` say the role.
                if let Some(alias) = one["alias"].as_str() {
                    let id = one["id"].as_str().unwrap_or_default();
                    row["datum"] = format!("{} ({id})", cli.out.cut(alias.into()).as_str().unwrap_or(alias)).into();
                }
                row.shift_remove("role");
                row.shift_remove("alias");
            }
            row
        };
        if cli.out.is_json() {
            let rows: Vec<Value> = left.iter().map(|one| row(one, false)).collect();
            answer["left"] = rows.into();
            answer["parts"] = parts.into();
            answer["note"] = note.into();
            answer["names"] = known["names"].clone();
            answer["removed"] = known["removed"].clone();
            if let Some(answer) = answer.as_object_mut() {
                answer.shift_remove("only_told");
                let all = answer.shift_remove("erased").unwrap_or_default();
                answer.insert(heading.into(), all);
                answer.retain(|name, value| name != "removed" || !value.is_null());
            }
            cli.out.json(&answer);
            return Ok(());
        }
        let mut told = Shown::new(cli.out.steps());
        let nothing = is_none(&answer["erased"]) && linked.is_empty();
        // Each datum of the request is told once: as erased now, or as gone before.
        let gone = ["already_erased", "already_dropped"];
        let was = |part: &str, id: &String| strings(&answer[part]).any(|one| one == id);
        let is_new: Vec<bool> = ids.iter().map(|id| !gone.iter().any(|part| was(part, id))).collect();
        match nothing {
            true if is_none(&answer["already_erased"]) => told.put(heading, "nothing"),
            true => told.put(heading, "nothing, it is erased already"),
            false if is_none(&answer["erased"]) => {
                let of = cli.named(&names, &linked)?;
                let of = of
                    .iter()
                    .map(|one| format!("the link of {}", one.as_str().unwrap_or_default()).into());
                told.put(heading, of.collect::<Vec<Value>>());
            }
            false => {
                if is_new.contains(&true) && fields.is_empty() {
                    let mut new = is_new.iter();
                    named.retain(|_| *new.next().unwrap_or(&true));
                }
                told.put(heading, named);
            }
        }
        for part in gone {
            let rows = ids.iter().zip(&all_named).filter(|(id, _)| was(part, id));
            let rows: Vec<Value> = rows.map(|(_, named)| named.clone()).collect();
            if !rows.is_empty() {
                told.put(part, rows);
            }
        }
        let about: Vec<Value> = about.map(|one| shown::who(&known, one)).collect();
        if !about.is_empty() {
            told.put("about", about);
        }
        told.put("parts", parts);
        let most = left.len().min(cli.out.rows());
        if most < left.len() || answer["more_left"] == true && most > 0 {
            let count = left.len();
            told.put(
                "left_count",
                match answer["more_left"] == true {
                    true => Value::from(format!("at least {count}")),
                    false => count.into(),
                },
            );
        }
        let rows = left[..most]
            .iter()
            .filter_map(|one| row(one, true).as_object().cloned());
        told.list(
            "left",
            shown::filled(rows.collect(), &["field", "also_about"]),
            match answer["more_left"] == true {
                true => "none that DNA saw, but so much links to it that DNA did not look at all of it",
                false => "0 datums that link to it stay",
            },
        );
        let copies = for_a_reader(answer["copies"].clone());
        let copies = copies.as_array().cloned().unwrap_or_default();
        told.list("copies", copies, "0 copies are known");
        if self.yes {
            told.put("pending", answer["pending"].clone());
            told.put("recorded_in", answer["recorded_in"].clone());
        }
        told.put("note", note);
        let view = names.view_if_any();
        if most < left.len() {
            told.put("more", true);
        }
        match self.yes {
            true => {
                told.steps.offer(&["datum", "show", &ids[0]], view);
            }
            false if !nothing => {
                let mut words = self.typed(&ids);
                words.extend(command(&["--yes"]));
                told.steps.command(&words, view);
            }
            false => told.steps.offer(&["datum", "show", &ids[0]], view),
        }
        if !beside.is_empty() {
            let of_dna: Vec<String> = beside.iter().map(|one| one.word().into()).collect();
            told.steps.command(&self.typed_with(&held_by, &of_dna), view);
        }
        cli.out.shown(told);
        Ok(())
    }
}

/// Which of a datum and those that were merged with it have something in this field that an erase of it would erase, or would
/// leave because it is also about something else.
fn holders(names: &Names<'_>, id: &str, field: &str, request: &Value) -> Result<Vec<String>, Stop> {
    let got = names.ask(&json!({ "do": "get", "ids": [id], "view": names.view_if_any() }))?;
    let mut found = vec![];
    for one in [id].into_iter().chain(strings(&got["datums"][0]["merged_with"])) {
        let mut request = request.clone();
        request["datums"] = json!([one]);
        request["fields"] = json!([field]);
        request["only_tell"] = true.into();
        let answer = names.ask(&request)?;
        let mut left = answer["left"].as_array().into_iter().flatten();
        if !is_none(&answer["erased"]) || left.any(|left| left["what"] != "merged") {
            found.push(one.to_owned());
        }
    }
    Ok(found)
}

/// Whether an erase of this one field of a datum would name something in one of these `parts`, or something that stays because
/// it is also about something else.
fn has_any(names: &Names<'_>, id: &str, field: &str, request: &Value, parts: &[&str]) -> Result<bool, Stop> {
    let mut request = request.clone();
    request["datums"] = json!([id]);
    request["fields"] = json!([field]);
    request["only_tell"] = true.into();
    let answer = names.ask(&request)?;
    let stays = answer["left"].as_array().is_some_and(|left| !left.is_empty());
    Ok(stays || parts.iter().any(|part| !is_none(&answer[part])))
}
