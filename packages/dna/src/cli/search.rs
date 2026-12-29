//! `datum search`: finds things and notes by words, by facts, and by what they were worked out from (reach#R1075 to
//! R1079).

use super::{
    facts::{command, one_field, pair, show as facts},
    links::{self, Meant, Reads, MOST_OFFERED},
    names::Names,
    offers::after_a_space,
    run::{content, Cli, Stop, Told, LISTED, SHOWN},
    shown::{self, Shown},
    stale::{self, Report},
    steps::{self, Word, DATUM, FIELD, REST, VALUE, WORDS},
    word_beside::{self, WordBeside},
    Asked,
};
use crate::service::has_word;
use clap::Args;
use serde_json::{json, Map, Value};

#[derive(Args)]
pub struct Search {
    /// Words that it says or is called, in any order, and facts that hold about it. A word also finds longer words that
    /// begin with it. A value that begins with `@` links to a datum, as in assignee=@ben. A word with `<` or `>` goes
    /// after `--`, and a value with two dots is written as in due='"..2026"'
    #[arg(value_name = "WORD|FIELD=VALUE", allow_negative_numbers = true)]
    parts: Vec<String>,
    /// After `--`, everything is a word, also a=b
    #[arg(last = true, value_name = "WORD")]
    words: Vec<String>,
    /// Only what is stale: a text of which a source has changed since. What DNA is unsure
    /// of follows in a table of its own
    #[arg(long)]
    stale: bool,
    /// Only what was derived from this datum. Given several times, from each of them
    #[arg(long, value_name = "DATUM")]
    derived_from: Vec<String>,
    /// Also find by what no longer holds, or does not hold yet, and tell what became of it
    #[arg(long)]
    history: bool,
    /// The options of 0.1.0
    #[arg(long, hide = true)]
    corrected_too: bool,
    #[arg(long, hide = true, allow_hyphen_values = true)]
    part: Option<String>,
    #[arg(long, hide = true, allow_hyphen_values = true)]
    most: Option<String>,
    #[command(flatten)]
    asked: Asked,
}

/// The words with no space around a field that is none yet, when one of them has such a space: `job = nurse` asks
/// for the field `job`.
fn unspaced(names: &Names<'_>, words: &[String]) -> Result<Option<Vec<String>>, Stop> {
    let mut all = words.to_vec();
    let mut found = false;
    for word in &mut all {
        let Some((field, value)) = pair(word) else {
            continue;
        };
        if field != field.trim() && !field.trim().is_empty() && names.field_if_any(field)?.is_none() {
            // The space before the value belongs to the one before the `=`.
            let value = match field.ends_with(char::is_whitespace) {
                true => value.trim_start(),
                false => value,
            };
            *word = format!("{}={value}", field.trim());
            found = true;
        }
    }
    Ok(found.then_some(all))
}

/// The refusal of such a field, with the command without the space.
fn spaced(offered: Vec<Word>, view: Option<&str>) -> Stop {
    let message = "a field does not start or end with a space. Write field=value with none around the field";
    let refused = json!({ "cause": "not-named", "message": message });
    Stop::offered(refused, Told::Commands(vec![offered], view.map(Into::into)))
}

/// One thing that was typed to search for.
#[derive(Clone, PartialEq)]
enum Part {
    Words(String),
    /// A `field=value`.
    Fact(String),
}

impl Part {
    fn written(&self) -> Word {
        let (Part::Words(word) | Part::Fact(word)) = self;
        steps::written(word)
    }
}

impl Search {
    fn parts(&self) -> Vec<Part> {
        let typed = self.parts.iter().map(|word| match pair(word) {
            Some(_) => Part::Fact(word.clone()),
            None => Part::Words(word.clone()),
        });
        typed.chain(self.words.iter().cloned().map(Part::Words)).collect()
    }

    /// Every `field=value` that was typed.
    fn facts(&self) -> Vec<String> {
        self.parts.iter().filter(|word| pair(word).is_some()).cloned().collect()
    }

    fn words(&self) -> Vec<String> {
        let words = self.parts().into_iter().filter_map(|part| match part {
            Part::Words(word) => Some(word),
            Part::Fact(_) => None,
        });
        words.collect()
    }

    /// The parts with other facts in the place of those that were typed.
    fn with_facts(&self, facts: &[String]) -> Vec<Part> {
        let mut facts = facts.iter().cloned();
        let parts = self.parts().into_iter().map(|part| match part {
            Part::Fact(typed) => Part::Fact(facts.next().unwrap_or(typed)),
            words => words,
        });
        parts.collect()
    }

    /// This command on these parts, with the other options that were typed, but for the moment and the scopes.
    fn command_of(&self, parts: &[Part], history: bool) -> Vec<Word> {
        // Such a word can only follow `--`, so it comes last.
        let is_plain = |part: &&Part| match part {
            Part::Fact(_) => true,
            Part::Words(word) => pair(word).is_none() && !word.starts_with('-') && !is_compared(word),
        };
        let (plain, others): (Vec<&Part>, Vec<&Part>) = parts.iter().partition(is_plain);
        let mut all = command(&["datum", "search"]);
        all.extend(plain.into_iter().map(Part::written));
        if self.stale {
            all.extend(command(&["--stale"]));
        }
        for from in &self.derived_from {
            all.extend(command(&["--derived-from", from]));
        }
        if history {
            all.extend(command(&["--history"]));
        }
        if !others.is_empty() {
            all.push(REST.into());
        }
        all.extend(others.into_iter().map(Part::written));
        all
    }

    /// The same with the options that say what is seen, as of when, and in these scopes.
    fn typed(&self, parts: &[Part], history: bool, scopes: &[String]) -> Vec<Word> {
        let mut all = self.command_of(parts, history);
        for (flag, value) in [("--at", &self.asked.at), ("--recorded-by", &self.asked.recorded_by)] {
            if let Some(value) = value {
                all.extend(command(&[flag, value]));
            }
        }
        facts::asked_in(all, &self.asked, scopes)
    }

    fn again(&self, parts: &[Part]) -> Vec<Word> {
        self.typed(parts, self.history, &self.asked.scopes)
    }

    /// The words for a search that found nothing. When only `--stale` asked for it, they say it plainly.
    fn found_nothing(&self, counted_all: bool, has_unsure: bool) -> String {
        self.asked.nothing(self.said_of_nothing(counted_all, has_unsure))
    }

    fn said_of_nothing(&self, counted_all: bool, has_unsure: bool) -> String {
        let of = match self.derived_from.as_slice() {
            [] => String::new(),
            [from, ..] => format!(" that was derived from {from}"),
        };
        let is_plain = self.stale && self.parts().is_empty() && self.derived_from.len() < 2;
        match (is_plain, counted_all, has_unsure) {
            (true, true, true) => format!("nothing{of} is known to be stale"),
            (true, true, false) => format!("nothing{of} is stale"),
            (true, false, _) => format!("nothing{of} was found to be stale among the newest that DNA looked at"),
            (false, true, true) => format!("nothing is known to be stale of what fits: {}", self.said(false)),
            (false, ..) => self.nothing_fits(counted_all),
        }
    }

    fn nothing_fits(&self, counted_all: bool) -> String {
        match counted_all {
            true => format!("0 things or notes fit: {}", self.said(self.stale)),
            false => format!(
                "nothing found among the newest that DNA looked at: {}",
                self.said(self.stale)
            ),
        }
    }

    fn at_a_moment(&self) -> bool {
        self.asked.at.is_some() || self.asked.recorded_by.is_some()
    }

    fn misread(&self, message: &str, offered: Vec<Vec<Word>>) -> Stop {
        let refused = json!({ "cause": "not-understood", "message": message });
        Stop::misread(refused, Told::Commands(offered, self.asked.view.clone()))
    }

    pub fn understood(&self) -> Result<(), Stop> {
        let all = self.parts();
        if let Some(old) = [("--part", &self.part), ("--most", &self.most)]
            .into_iter()
            .find_map(|(old, given)| given.as_ref().map(|_| old))
        {
            let mut offered = self.typed(&all, self.history || self.corrected_too, &self.asked.scopes);
            offered.extend(command(&["--full"]));
            let message = format!("`{old}` is gone: a search shows the first {SHOWN}, and `--full` shows more");
            return Err(self.misread(&message, vec![offered]));
        }
        if self.corrected_too {
            let offered = self.typed(&all, true, &self.asked.scopes);
            return Err(self.misread("`--corrected-too` is now `--history`", vec![offered]));
        }
        if self.history && self.at_a_moment() {
            let message =
                "`--at` and `--recorded-by` ask what held at one moment, and what became of a fact is told as \
                           it is now";
            let now = facts::asked_in(self.command_of(&all, true), &self.asked, &self.asked.scopes);
            return Err(self.misread(message, vec![now, self.typed(&all, false, &self.asked.scopes)]));
        }
        if self.facts().iter().any(|word| {
            let field = pair(word).map_or("", |(field, _)| field);
            field.trim().is_empty()
        }) {
            return Err(Stop::refused("not-named", "a field needs a text"));
        }
        for word in self.facts() {
            let Some(alias) = pair(&word).and_then(|(field, value)| of_alias(field).then_some(value)) else {
                continue;
            };
            if let Some(alias) = alias.strip_prefix('@').filter(|rest| !rest.starts_with('@')) {
                let facts = self.facts().into_iter().map(|one| match one == word {
                    true => format!("dna:alias={alias}"),
                    false => one,
                });
                let offered = self.again(&self.with_facts(&facts.collect::<Vec<_>>()));
                return Err(self.misread(
                    "an alias is a text and links to nothing, so it is written without `@`",
                    vec![offered],
                ));
            }
        }
        let words = self.words();
        let has_words = words.iter().any(|word| has_word(word));
        let asks_nothing = words.is_empty() && self.facts().is_empty() && !self.stale && self.derived_from.is_empty();
        if asks_nothing || (!words.is_empty() && !has_words) {
            let message = match asks_nothing {
                true => {
                    "datum search takes words, or field=value, or both. `--stale` and `--derived-from` find what was \
                     derived from something"
                }
                false => "there is no letter and no digit in the words to search for",
            };
            let search = |with: Vec<Word>| [command(&["datum", "search"]), with].concat();
            let examples = vec![
                search(vec![WORDS.into()]),
                search(vec![format!("{FIELD}={VALUE}").into()]),
                search(vec!["--derived-from".into(), DATUM.into()]),
                search(vec!["--stale".into()]),
            ];
            return Err(self.misread(message, examples));
        }
        Ok(())
    }

    /// Refuses the two forms that are kept for a later DNA (reach#R1075). Each can still be searched for as words, and a
    /// value with two dots as a JSON string.
    fn keeps_for_later(&self, names: &Names<'_>) -> Result<(), Stop> {
        let is_kept = |word: &String| is_compared(word) || is_range(word);
        let Some(first) = self.parts.iter().find(|word| is_kept(word)) else {
            return Ok(());
        };
        let compares = self.parts.iter().any(|word| is_compared(word));
        let ranges = self.parts.iter().any(|word| !is_compared(word) && is_range(word));
        let why = match (compares, ranges) {
            (true, true) => "`<` and `>` before a `=` are kept for comparisons, and two dots in a value for ranges",
            (true, false) => "`<` and `>` before a `=` are kept for comparisons",
            (false, _) => "two dots in a value are kept for ranges",
        };
        let message = format!(
            "{first:?} is not searched for as it stands: {why}, which a later DNA will have. After `--`, everything is a \
             word"
        );
        // Each of the parts as one that is searched for, by what is done with such a one.
        let with = |change: &dyn Fn(&str) -> Option<String>| {
            let parts = self.parts().into_iter().enumerate().map(|(at, part)| match part {
                Part::Words(word) | Part::Fact(word) if at < self.parts.len() && is_kept(&word) => {
                    match change(&word) {
                        Some(fact) => Part::Fact(fact),
                        None => Part::Words(word),
                    }
                }
                other => other,
            });
            self.again(&parts.collect::<Vec<_>>())
        };
        // Spaces around the `=` are no part of the value, unless a field is there that has them.
        let parted = |word: &'_ str| -> Option<(String, String)> {
            let (field, value) = pair(word)?;
            let is_there = matches!(names.field_if_any(field), Ok(Some(_)));
            Some(match is_there {
                true => (field.into(), value.into()),
                false => (field.trim().into(), after_a_space(field, value).into()),
            })
        };
        let as_text = |word: &str| parted(word).map(|(field, value)| as_json(names, &field, &field, &value));
        // A field from before can be called `prio<`. Its identity finds what is in it.
        let by_identity = |word: &str| {
            let (field, value) = pair(word)?;
            let id = names.field_if_any(field).ok().flatten()?;
            Some(as_json(names, field, &id, value))
        };
        let mut offered = vec![with(&|_| None)];
        if ranges {
            offered.push(with(&|word| as_text(word).filter(|_| !is_compared(word))));
        }
        if self
            .parts
            .iter()
            .any(|word| is_compared(word) && by_identity(word).is_some())
        {
            offered.push(with(&|word| match is_compared(word) {
                true => by_identity(word),
                false => as_text(word),
            }));
        }
        Err(self.misread(&message, offered))
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.asking(&self.asked);
        self.keeps_for_later(&names)?;
        let view = names.view_if_needed()?;
        let mut asked = self.asked.resolved(&names)?;
        asked["view"] = view.into();
        let from = names.datums(&self.derived_from)?;
        let typed = self.facts();
        links::all_lead(
            &names,
            &typed,
            Reads::Asked,
            "",
            &|facts| self.again(&self.with_facts(facts)),
            &|facts| self.read(&names, facts).is_ok(),
        )?;
        let (facts, unknown) = self.read(&names, &typed)?;
        let note = (!unknown.is_empty()).then(|| {
            let all: Vec<String> = unknown.iter().map(|field| format!("{field:?}")).collect();
            format!(
                "no field has the alias or the name {}, so nothing fits",
                all.join(" or ")
            )
        });
        let answer = match note.is_some() {
            false => {
                let words = self.words();
                names.ask(&json!({
                    "do": "search",
                    "words": (!words.is_empty()).then(|| words.join(" ")),
                    "facts": facts, "derived_from": from, "stale": self.stale, "history_too": self.history,
                    "most": if cli.out.is_json() || cli.out.full { LISTED } else { SHOWN },
                    "asked": asked,
                }))?
            }
            true => nothing(&names, &asked, self.stale)?,
        };
        let found = Answer::read(&names, &asked, answer)?;
        let is_unknown = note.is_some();
        let note = match (note, names.words_beside(None)?) {
            (Some(note), Some(beside)) => Some(format!("{note}. {beside}")),
            (note, beside) => note.or(beside),
        };
        let note = note.or_else(|| {
            let is_open = found.count.most == 0 && !found.count.is_all;
            is_open.then(|| "DNA did not look at everything. One more word or fact helps".to_owned())
        });
        match cli.out.is_json() {
            true => found.json(cli, note),
            false => self.shown(cli, &names, &asked, found, (note, is_unknown))?,
        }
        Ok(())
    }

    /// The facts as the request takes them, and the fields that nobody made.
    fn read(&self, names: &Names<'_>, typed: &[String]) -> Result<(Vec<Value>, Vec<String>), Stop> {
        if let Some(meant) = unspaced(names, typed)? {
            let meant = links::settled(names, &meant, Reads::Asked)?;
            return Err(spaced(self.again(&self.with_facts(&meant)), names.view_if_any()));
        }
        let (mut facts, mut unknown) = (vec![], vec![]);
        for word in typed {
            one_field(names, word)?;
            let (text, value) = pair(word).unwrap_or_default();
            let Some(field) = names.field_if_any(text)? else {
                if !unknown.iter().any(|one| one == text) {
                    unknown.push(text.to_owned());
                }
                continue;
            };
            let mut fact = json!({ "field": field });
            match links::meant(names, Some(&field), value)? {
                // An alias is always a text, also 42.
                Ok(Meant::Holds(content)) if field == "dna:alias" && !content.is_string() => {
                    fact["content"] = value.into()
                }
                Ok(Meant::Holds(content)) => fact["content"] = content,
                Ok(Meant::Links(to)) => fact["value"] = to.into(),
                Err(_) => return Err(Stop::refused("no-link", format!("{word:?} does not link"))),
            }
            facts.push(fact);
        }
        Ok((facts, unknown))
    }

    /// What was typed to find something by, as it is said when nothing fits.
    fn said(&self, with_stale: bool) -> String {
        let mut all = vec![];
        for part in self.parts() {
            let (Part::Words(word) | Part::Fact(word)) = part;
            all.push(match word.contains(char::is_whitespace) {
                true => format!("{word:?}"),
                false => word,
            });
        }
        if with_stale {
            all.push("--stale".into());
        }
        all.extend(self.derived_from.iter().map(|from| format!("--derived-from {from}")));
        all.join(" ")
    }

    fn shown(
        &self,
        cli: &Cli<'_>,
        names: &Names<'_>,
        asked: &Value,
        found: Answer,
        (note, is_unknown): (Option<String>, bool),
    ) -> Result<(), Stop> {
        let view = names.view_if_any();
        let tells_scope = self.asked.scopes.len() > 1;
        let (mut rows, mut unsure, mut others) = (vec![], vec![], vec![]);
        let mut told = found.told.iter();
        for (scope, list, is_unsure) in found.lists() {
            for thing in each(&list["datums"]) {
                let whole = self.name(cli, &found, asked, thing);
                let mut mark = shown::marks(thing);
                if let Some(became) = became(names, thing)?.filter(|became| ["corrected", "removed"].contains(became)) {
                    mark.push(became.into());
                }
                mark.sort();
                mark.dedup();
                for (at, fit) in each(&thing["fits"]).enumerate() {
                    let mut row = Map::new();
                    row.insert("datum".into(), thing["id"].clone());
                    if at == 0 {
                        row.insert("name".into(), cli.out.cut(whole.clone()));
                    }
                    self.tell_fit(cli, names, asked, &found, (scope, thing, fit), &whole, &mut row)?;
                    let told = fit["state"].is_string().then(|| told.next()).flatten();
                    for (name, words) in told.map_or_else(stale::untold, |one| one.columns(cli)) {
                        let is_why = is_unsure && at == 0 && name == "unsure";
                        row.insert(if is_why { "why" } else { name }.into(), words);
                    }
                    if tells_scope {
                        row.insert("scope".into(), shown::who(&found.answer, &scope["scope"]));
                    }
                    if cli.out.full {
                        // Who connected an alias said it.
                        let said = fit.get("alias_recording").unwrap_or(&fit["recording"]);
                        row.insert("by".into(), shown::who(&found.answer, &said["by"]));
                        row.insert("recorded_at".into(), said["at"].clone());
                        row.insert("fact".into(), fit["id"].clone());
                    }
                    if at == 0 {
                        let more = thing["more_fits"].as_u64().filter(|more| *more > 0);
                        row.insert("more_fits".into(), more.map_or_else(|| "".into(), Value::from));
                        // The column `became` tells it.
                        mark.retain(|mark| mark != "removed");
                        row.insert("marks".into(), mark.join("; ").into());
                        let table = if is_unsure { &mut unsure } else { &mut rows };
                        table.push(row);
                    } else if !others.contains(&row) {
                        others.push(row);
                    }
                }
            }
        }
        let columns = |mut rows: Vec<Map<String, Value>>| {
            if rows.iter().all(|row| row["became"] == "holds") {
                for row in &mut rows {
                    row.shift_remove("became");
                }
            }
            links::parted(&mut rows);
            for cell in rows
                .iter_mut()
                .flat_map(|row| row.values_mut())
                .filter(|cell| cell.is_null())
            {
                *cell = "".into();
            }
            let may_go = [
                "field",
                "value",
                "links_to",
                "stale",
                "unsure",
                "why",
                "scope",
                "by",
                "recorded_at",
                "fact",
                "more_fits",
                "marks",
            ];
            shown::filled(rows, &may_go)
        };
        let mut told = Shown::new(cli.out.steps());
        let is_cut = rows.len() < found.count.most || unsure.len() < found.unsure.most;
        let is_empty = rows.is_empty() && unsure.is_empty();
        let first = rows.first().or(unsure.first()).map(|row| row["datum"].clone());
        let none = self.found_nothing(found.count.is_all, !unsure.is_empty());
        if let Some(count) = found.count.beside(rows.len()) {
            told.put("found_count", count);
        }
        told.list("found", columns(rows), &none);
        if let Some(count) = found.unsure.beside(unsure.len()) {
            told.put("unsure_count", count);
        }
        if !unsure.is_empty() {
            told.put("unsure", columns(unsure));
        }
        if !others.is_empty() {
            told.put("also_fits", columns(others));
        }
        if let Some(note) = note {
            told.put("note", note);
        }
        if found.history_dropped {
            told.put("history_dropped", true);
        }
        if !found.also_in.is_empty() {
            told.put("also_in", cli.named(names, &found.also_in)?);
        }
        if is_cut && !cli.out.full {
            told.put("more", true);
            told.steps.again_full(view);
        }
        if let Some(first) = first.as_ref().and_then(Value::as_str) {
            let show = command(&["datum", "show", first]);
            told.steps
                .command(&facts::asked_in(show, &self.asked, &self.asked.scopes), view);
        }
        let parts = self.parts();
        for scope in found.also_in.iter().filter_map(Value::as_str) {
            told.steps
                .command(&self.typed(&parts, self.history, &[scope.to_owned()]), view);
        }
        if is_empty {
            // What is in a field that nobody made was never there either.
            let asks_only_state = parts.is_empty() && self.derived_from.is_empty();
            let can_have_been = !asks_only_state && !self.history && !self.at_a_moment() && !is_unknown;
            for words in self.instead(names, &parts, can_have_been)? {
                told.steps.command(&words, view);
            }
        }
        cli.out.shown(told);
        Ok(())
    }

    /// The facts with the word of DNA in the place of a text such as `type`, when what is looked for is recorded there
    /// (reach#R1281).
    fn where_held(&self, names: &Names<'_>, facts: &[String]) -> Result<Option<Vec<String>>, Stop> {
        let with = facts.iter().map(|word| {
            let (text, value) = pair(word).unwrap_or_default();
            let beside = WordBeside::of_any(text, None).filter(WordBeside::is_only_held);
            beside.map_or_else(|| word.clone(), |one| format!("{}={value}", one.word()))
        });
        let with: Vec<String> = with.collect();
        if with == facts {
            return Ok(None);
        }
        let typed: Vec<String> = with.iter().filter(|word| !facts.contains(word)).cloned().collect();
        let (facts, _) = self.read(names, &typed)?;
        let mut asked = self.asked.resolved(names)?;
        asked["view"] = names.view_if_any().into();
        let found = names.ask(&json!({ "do": "search", "facts": facts, "most": 1, "asked": asked }))?;
        let has_one = lists(&found).any(|(_, list, _)| each(&list["datums"]).next().is_some());
        Ok(has_one.then_some(with))
    }

    /// The searches that may find something where this one found nothing.
    fn instead(&self, names: &Names<'_>, parts: &[Part], past: bool) -> Result<Vec<Vec<Word>>, Stop> {
        let mut offered = vec![];
        let facts: Vec<String> = self.facts();
        if let Some(with) = word_beside::with_words(names, &facts) {
            offered.push(self.again(&self.with_facts(&with)));
        }
        if let Some(with) = self.where_held(names, &facts)? {
            offered.push(self.again(&self.with_facts(&with)));
        }
        if past {
            offered.push(self.typed(parts, true, &self.asked.scopes));
        }
        for (at, part) in parts.iter().enumerate() {
            let Part::Fact(word) = part else { continue };
            let (field, value) = pair(word).unwrap_or_default();
            // Some fields of DNA hold words, an alias is one, and what already links does not need an `@`.
            let field_id = names.field_if_any(field)?;
            if value.starts_with('@')
                || field_id
                    .as_deref()
                    .is_none_or(|field| field == "dna:alias" || links::holds_words(field))
            {
                continue;
            }
            let could_be = names.could_be(value).unwrap_or_default();
            for one in could_be.iter().take(MOST_OFFERED) {
                let to = if could_be.len() == 1 { value } else { one };
                let mut with = parts.to_vec();
                with[at] = Part::Fact(format!("{field}=@{to}"));
                offered.push(self.again(&with));
            }
        }
        if parts.len() > 1 {
            let alone = parts.iter().filter(|part| match part {
                Part::Words(word) => has_word(word),
                Part::Fact(_) => true,
            });
            for part in alone.take(MOST_OFFERED) {
                offered.push(self.again(std::slice::from_ref(part)));
            }
        }
        Ok(offered)
    }

    /// What a thing or a note is called, or else what it says.
    fn name(&self, cli: &Cli<'_>, found: &Answer, asked: &Value, thing: &Value) -> Value {
        let id = thing["id"].as_str().unwrap_or_default();
        let name = found.answer["names"][id].clone();
        let is_removed = !found.answer["removed"][id].is_null() && !cli.out.is_json();
        if is_removed && name.is_string() {
            return shown::name_of(&found.answer, &thing["id"]);
        }
        let own = &thing["content"];
        match (name.as_str(), own.as_str()) {
            // The names of an answer are short.
            (Some(name), Some(own)) if own.trim().starts_with(name.trim_end_matches('…')) && name.ends_with('…') => {
                own.into()
            }
            (Some(_), _) => name,
            (None, _) => cli.says(asked, thing),
        }
    }

    /// The columns that say what fitted: a fact, an alias, or the text of the datum itself.
    #[allow(clippy::too_many_arguments)]
    fn tell_fit(
        &self,
        cli: &Cli<'_>,
        names: &Names<'_>,
        asked: &Value,
        found: &Answer,
        (scope, thing, fit): (&Value, &Value, &Value),
        name: &Value,
        row: &mut Map<String, Value>,
    ) -> Result<(), Stop> {
        let field = match (&fit["alias"], fit["id"] == thing["id"]) {
            (Value::String(_), _) => "dna:alias".into(),
            (_, true) => Value::Null,
            _ => shown::who(&found.answer, &fit["connects"]["field"][0]),
        };
        let (value, links_to) = links::columns(fit);
        let is_name = match (&value, name.as_str()) {
            (Value::Null, _) | (_, None) => value == *name,
            (Value::String(value), Some(name)) => value.trim() == name.trim(),
            (value, Some(name)) => *name == *value.to_string(),
        };
        row.insert("field".into(), field);
        row.insert("value".into(), if is_name { Value::Null } else { cli.out.cut(value) });
        row.insert("links_to".into(), shown::who(&found.answer, &links_to));
        let word = match fit["holds"] == false {
            // What is said of something that is removed holds no more than that.
            _ if !each(&thing["removed_by"]).all(Value::is_null) => "removed".into(),
            false => "holds".into(),
            // What became of a fact is told as `fact show` tells it.
            true if fit["alias"].is_null() && fit["id"] != thing["id"] => {
                let mut asked = asked.clone();
                asked["scopes"] = json!([scope["scope"]]);
                facts::row_of(names, &asked, fit)?["became"].clone()
            }
            true => became(names, fit)?.unwrap_or("gone").into(),
        };
        row.insert("became".into(), word);
        Ok(())
    }
}

/// How many there are, or at least are when DNA did not look at all.
struct Count {
    most: usize,
    is_all: bool,
}

impl Count {
    fn of<'v>(lists: impl Iterator<Item = &'v Value>) -> Self {
        let mut all = Count { most: 0, is_all: true };
        for list in lists {
            let count = list["count"].as_u64().unwrap_or(0);
            all.most += usize::try_from(count).unwrap_or(usize::MAX);
            all.is_all &= list["counted_all"] == true;
        }
        all
    }

    /// What is said beside a table with so many rows, when the rows do not say it.
    fn beside(&self, shown: usize) -> Option<Value> {
        match self.is_all {
            true => (shown < self.most).then(|| self.most.into()),
            false => (shown > 0).then(|| format!("at least {}", self.most).into()),
        }
    }
}

/// What was found, and what is said of each kept answer in it.
struct Answer {
    answer: Value,
    /// What is told of each datum that fitted and is a kept answer, in the order of `lists`.
    told: Vec<stale::Told>,
    count: Count,
    /// Those of which DNA cannot tell whether they are stale.
    unsure: Count,
    history_dropped: bool,
    also_in: Vec<Value>,
}

/// The lists of an answer to a search: of each scope what was found, and then what DNA is unsure of.
fn lists(answer: &Value) -> impl Iterator<Item = (&Value, &Value, bool)> {
    let scopes = || each(&answer["answers"]);
    let unsure = scopes().map(|scope| (scope, &scope["unsure"], true));
    scopes().map(|scope| (scope, scope, false)).chain(unsure)
}

fn each(all: &Value) -> impl Iterator<Item = &Value> {
    all.as_array().into_iter().flatten()
}

impl Answer {
    fn lists(&self) -> impl Iterator<Item = (&Value, &Value, bool)> {
        lists(&self.answer)
    }

    fn read(names: &Names<'_>, asked: &Value, answer: Value) -> Result<Self, Stop> {
        let fits = lists(&answer)
            .flat_map(|(_, list, _)| each(&list["datums"]))
            .flat_map(|thing| each(&thing["fits"]));
        let reports = fits.filter(|fit| fit["state"].is_string()).map(|fit| Report {
            id: fit["id"].as_str().unwrap_or_default().to_owned(),
            state: fit["state"].clone(),
            because: fit["because"].clone(),
        });
        let told = stale::told(names, asked, reports.collect())?;
        let scopes = || each(&answer["answers"]);
        let mut also_in: Vec<Value> = vec![];
        for one in scopes().flat_map(|scope| each(&scope["also_in"])) {
            if !also_in.contains(one) && !scopes().any(|scope| scope["scope"] == *one) {
                also_in.push(one.clone());
            }
        }
        let count = Count::of(scopes());
        let unsure = Count::of(scopes().map(|scope| &scope["unsure"]).filter(|list| list.is_object()));
        let history_dropped = scopes().any(|scope| scope["history_dropped"] == true);
        Ok(Answer {
            count,
            unsure,
            history_dropped,
            also_in,
            told,
            answer,
        })
    }

    fn json(mut self, cli: &Cli<'_>, note: Option<String>) {
        let mut told = self.told.iter();
        let mut tell = |list: &mut Value| {
            for thing in list["datums"].as_array_mut().into_iter().flatten() {
                for fit in thing["fits"].as_array_mut().into_iter().flatten() {
                    if let (true, Some(fit)) = (fit["state"].is_string(), fit.as_object_mut()) {
                        if let Some(told) = told.next() {
                            told.put(fit);
                        }
                    }
                }
            }
        };
        if let Some(scopes) = self.answer["answers"].as_array_mut() {
            scopes.iter_mut().for_each(&mut tell);
            let unsure = scopes.iter_mut().filter_map(|scope| scope.get_mut("unsure"));
            unsure.for_each(&mut tell);
        }
        if let Some(note) = note {
            self.answer["note"] = note.into();
        }
        cli.out.json(&self.answer);
    }
}

/// Whether a word has a `<` or a `>` with no `=` before it, as `prio<=3` and `1 < prio` have.
pub(super) fn is_compared(word: &str) -> bool {
    let before = word.split('=').next().unwrap_or_default();
    before.contains(['<', '>'])
}

/// Whether the value of a `field=value` holds exactly two dots in a row, as `due=2026..2027` does. An alias and a JSON
/// string are always texts.
fn is_range(word: &str) -> bool {
    let Some((field, value)) = pair(word) else {
        return false;
    };
    let mut runs = value.split(|one| one != '.');
    !of_alias(field) && runs.any(|run| run.len() == 2) && !(value.starts_with('"') && content(value) != value)
}

/// `field=value` with a text as a JSON string, when it holds two dots. What links stays a link, by the identity.
fn as_json(names: &Names<'_>, typed: &str, field: &str, value: &str) -> String {
    if !is_range(&format!("{typed}={value}")) {
        return format!("{field}={value}");
    }
    let id = names.field_if_any(typed).ok().flatten();
    let value = match links::meant(names, id.as_deref(), value) {
        Ok(Ok(Meant::Links(to))) => format!("@{to}"),
        Ok(Ok(Meant::Holds(held))) => held.to_string(),
        _ => Value::from(value).to_string(),
    };
    format!("{field}={value}")
}

/// Whether a field that was typed is the word of DNA for an alias.
fn of_alias(field: &str) -> bool {
    field.trim().eq_ignore_ascii_case("dna:alias")
}

/// The answer to a search that nothing can fit, as DNA would give it.
fn nothing(names: &Names<'_>, asked: &Value, stale: bool) -> Result<Value, Stop> {
    // The settings are looked at all the same.
    names.ask(&json!({ "do": "alias", "alias": "", "asked": asked }))?;
    let scopes = asked["scopes"].as_array().cloned().unwrap_or_else(|| vec![Value::Null]);
    let answers = scopes.into_iter().map(|scope| {
        let mut answer = json!({
            "scope": scope, "count": 0, "counted_all": true, "datums": [], "also_in": [], "history_dropped": false,
        });
        if stale {
            answer["unsure"] = json!({ "count": 0, "counted_all": true, "datums": [] });
        }
        answer
    });
    Ok(json!({ "answers": answers.collect::<Vec<_>>(), "names": {} }))
}

/// What became of an alias, a thing or a note that does not hold, in the words that a fact has for it.
fn became(names: &Names<'_>, item: &Value) -> Result<Option<&'static str>, Stop> {
    let has = |name: &str| item[name].as_array().is_some_and(|all| !all.is_empty());
    Ok(if has("corrected_by") {
        let got = names.ask(&json!({ "do": "get", "ids": item["corrected_by"], "view": names.view_if_any() }))?;
        let withdrawn = each(&got["datums"]).all(|one| !one["connects"]["withdraws"].is_null());
        Some(if withdrawn { "removed" } else { "corrected" })
    } else if has("removed_by") {
        Some("removed")
    } else if has("ended_by") {
        Some("changed")
    } else if item["starts_later"] == true {
        Some("not-yet")
    } else {
        None
    })
}
