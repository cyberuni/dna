//! Who or what a text names: an identity, a word of DNA, an alias, or a name. A field is named by its alias
//! `field:<text>`, or else by an alias of a field, and never by a name. A text is first read exactly. When nothing is
//! named so, it is read the same way again without regard to letter case (R1002). It is looked for in the view in use,
//! and then in the whole store (R880), but for what a command changes, which is found only in the view (R1282).

use super::{
    links::MOST_OFFERED,
    run::{Stop, Told},
    shown::who,
    steps::{called, written, Word, REST},
    word_beside::{self, WordBeside},
};
use crate::service::{caseless, field_named_by, has_word, is_reserved, renamed, reserved, Client};
use serde_json::{json, Value};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    time::Duration,
};

/// Looks a text up in the store. It records nothing.
pub struct Names<'a> {
    client: &'a Client,
    /// The view in use, as the command or the environment named it.
    view: Option<String>,
    /// Whether it reads the whole store, where no view is in use (reach#R1182).
    is_of_all: bool,
    /// Whether the view in use can be a removed one, as when a command brings it back (reach#R1181).
    can_be_removed: bool,
    /// How each datum that was looked up was typed, so that the next command says it the same way.
    typed: RefCell<HashMap<String, String>>,
    /// The fields that were named only when letter case is not regarded.
    folded: RefCell<HashSet<String>>,
    /// Whether the whole store is read at the moment.
    is_wider: Cell<bool>,
    /// What each text led to that was found only outside of the view in use.
    outside: RefCell<Vec<String>>,
    /// The view in use, once it was asked for: a command reads many names in it.
    entry: RefCell<Option<Value>>,
    /// The fields that were typed by the name of a word of DNA without its prefix.
    beside: RefCell<Vec<String>>,
    /// Each text that led to nothing where a placeholder can take its place, and why.
    pub led_nowhere: RefCell<Vec<(String, String)>>,
    /// Each view that is there, with its name, once they were asked for.
    views: RefCell<Option<Vec<(String, String)>>>,
}

/// Why a text leads to no single thing here, in the words of the refusal. `None` when it was refused for something else.
pub fn why_none(stop: Stop) -> Option<String> {
    let (Stop::Refused(why) | Stop::Offered(why, _) | Stop::Misread(why, _)) = stop else {
        return None;
    };
    let is_none = [
        "not-named",
        "not-in-view",
        "several-named",
        "not-a-view",
        "removed-view",
        "not-held",
        "another-store",
    ];
    is_none
        .contains(&why["cause"].as_str()?)
        .then(|| why["message"].as_str().unwrap_or_default().to_owned())
}

/// The alias that keeps another from being given.
pub struct InTheWay {
    pub held: String,
    /// What it leads to.
    pub found: Vec<String>,
    /// Whether that is the very datum that the other was for.
    pub is_own: bool,
    pub message: String,
}

/// How a text led to a datum.
#[derive(Clone, Copy, PartialEq)]
enum Lead {
    /// As a word of DNA or an alias, exactly as typed.
    Exact,
    /// As the name of a datum, exactly as typed.
    Name,
    /// As a word or an alias, when letter case is not regarded.
    Folded,
    /// As the name of a datum, when letter case is not regarded.
    FoldedName,
}

/// The view that has exactly this name.
enum Called {
    View(String),
    /// The view of this name was removed. The refusal says so.
    Removed(Stop),
    None,
}

/// The search for the words of a text in the whole store.
pub fn search_all(text: &str) -> Vec<Word> {
    let mut words = super::facts::command(&["datum", "search"]);
    // As `Steps::search` has it.
    if text.contains(['=', '<', '>']) {
        words.push(REST.into());
    }
    words.push(written(&text.replace(char::is_control, " ")));
    words.push("--all".into());
    words
}

/// Refuses a name in the form that only the names of DNA have, for whatever it is given to (store#R1279).
pub fn can_be_given(name: &str) -> Result<(), Stop> {
    match is_reserved(name) {
        true => Err(Stop::refused("not-a-name", reserved(name))),
        false => Ok(()),
    }
}

/// An identity is a mark, a slash, and the number that a store gave. Anything else is not taken for one.
pub fn is_identity(text: &str) -> bool {
    let number = text.split_once('/').and_then(|(_, number)| number.parse::<u64>().ok());
    number.is_some_and(|number| number > 0 && i64::try_from(number).is_ok())
}

pub fn no_view() -> Stop {
    Stop::refused("no-view", "no view is named: give --view, or set DNA_VIEW")
}

/// Texts of a list of identities, on one line.
pub fn listed(ids: &[String]) -> String {
    ids.join(", ")
}

impl<'a> Names<'a> {
    pub fn new(client: &'a Client, view: Option<&str>) -> Self {
        Names {
            client,
            view: view.map(Into::into),
            is_of_all: false,
            can_be_removed: false,
            typed: RefCell::default(),
            folded: RefCell::default(),
            is_wider: Cell::default(),
            outside: RefCell::default(),
            entry: RefCell::default(),
            beside: RefCell::default(),
            led_nowhere: RefCell::default(),
            views: RefCell::default(),
        }
    }

    /// The same, for a question of the whole store, which needs no view.
    pub fn of_all(self) -> Self {
        let is_of_all = self.view.is_none();
        Names { is_of_all, ..self }
    }

    /// The same store as a whole, whatever view is in use.
    pub fn of_whole_store(&self) -> Self {
        Names::new(self.client, None).of_all()
    }

    /// The same store, with this view in use.
    pub fn within(&self, view: &str) -> Self {
        Names::new(self.client, Some(view))
    }

    /// The same, where the view in use can be a removed one.
    pub fn also_removed(self) -> Self {
        Names {
            can_be_removed: true,
            ..self
        }
    }

    pub fn ask(&self, request: &Value) -> Result<Value, Stop> {
        if self.is_of_all && request["do"] == "get" {
            let mut request = request.clone();
            request["only"] = "every".into();
            return Ok(self.client.ask(&request, Duration::ZERO)?);
        }
        Ok(self.client.ask(request, Duration::ZERO)?)
    }

    pub fn view(&self) -> Result<&str, Stop> {
        self.view.as_deref().ok_or_else(no_view)
    }

    /// The view in use when one is named. A request that needs one refuses without it.
    pub fn view_if_any(&self) -> Option<&str> {
        self.view.as_deref()
    }

    /// The view in use, for a question that needs one unless it asks the whole store.
    pub fn view_if_needed(&self) -> Result<Option<&str>, Stop> {
        match self.is_of_all {
            true => Ok(None),
            false => self.view().map(Some),
        }
    }

    /// The settings of a question about the present, in the view in use.
    pub fn now(&self) -> Result<Value, Stop> {
        if self.is_of_all {
            return Ok(json!({ "all": true }));
        }
        let mut asked = json!({ "view": self.view()? });
        if self.is_wider.get() {
            asked["all"] = true.into();
        }
        Ok(asked)
    }

    /// What is read in the whole store.
    fn everywhere<T>(&self, read: impl Fn() -> Result<T, Stop>) -> Result<T, Stop> {
        let was = self.is_wider.replace(true);
        let found = read();
        self.is_wider.set(was);
        found
    }

    /// What a text leads to in the view in use, and else what it leads to in the whole store (reach#R880).
    fn wider(&self, read: impl Fn() -> Result<Option<String>, Stop>) -> Result<Option<String>, Stop> {
        let found = read()?;
        if found.is_some() || self.is_wider.get() || self.is_of_all {
            return Ok(found);
        }
        let found = self.everywhere(read)?;
        if let Some(id) = found.as_ref().filter(|id| is_identity(id)) {
            self.outside.borrow_mut().push(id.clone());
        }
        Ok(found)
    }

    /// What texts led to outside of the view in use, and what is in it now, after the command recorded something.
    pub fn entered(&self) -> Result<Vec<String>, Stop> {
        let mut entered = self.outside.borrow().clone();
        entered.sort();
        entered.dedup();
        let outside = self.not_in_view(&entered)?;
        entered.retain(|one| !outside.contains(one));
        Ok(entered)
    }

    /// How a datum was named by the command, or its identity.
    pub fn typed(&self, id: &str) -> String {
        self.typed.borrow().get(id).cloned().unwrap_or_else(|| id.into())
    }

    fn keep(&self, id: &str, text: &str) {
        if id != text {
            self.typed.borrow_mut().insert(id.into(), text.into());
        }
    }

    /// The word of the starting vocabulary that a text is, when it is one.
    pub fn word(&self, text: &str) -> Result<Option<String>, Stop> {
        if is_identity(text) {
            return Ok(None);
        }
        match self.client.ask(&json!({ "do": "get", "ids": [text] }), Duration::ZERO) {
            Ok(answer) => Ok(answer["datums"][0]["id"].as_str().map(Into::into)),
            Err(refused) if refused["cause"] == "not-an-identity" => Ok(None),
            Err(refused) => Err(refused.into()),
        }
    }

    /// The word that a text is when letter case is not regarded, and is not as it is typed. Words are written small.
    pub fn word_in_any_case(&self, text: &str) -> Result<Option<String>, Stop> {
        let small = caseless(text);
        match small == text {
            true => Ok(None),
            false => self.word(&small),
        }
    }

    /// What an alias leads to now, in the view in use.
    pub fn alias(&self, alias: &str) -> Result<Vec<String>, Stop> {
        self.led_by(alias, false)
    }

    /// What an alias leads to in the whole store.
    pub fn alias_anywhere(&self, alias: &str, any_case: bool) -> Result<Vec<String>, Stop> {
        self.everywhere(|| self.led_by(alias, any_case))
    }

    /// The same, for every alias that differs from this text at most by case.
    pub fn alias_in_any_case(&self, alias: &str) -> Result<Vec<String>, Stop> {
        self.led_by(alias, true)
    }

    fn led_by(&self, alias: &str, any_case: bool) -> Result<Vec<String>, Stop> {
        let mut request = json!({ "do": "alias", "alias": alias, "asked": self.now()? });
        if any_case {
            request["any_case"] = true.into();
        }
        let answer = self.ask(&request)?;
        let found = answer["datums"].as_array().into_iter().flatten();
        Ok(found.filter_map(Value::as_str).map(Into::into).collect())
    }

    /// The aliases of the thing that a question about its state names, read with the settings of that question.
    pub fn aliases_of(&self, request: &Value) -> Result<Vec<String>, Stop> {
        let mut asked = request["asked"].clone();
        // An alias is in no scope.
        if let Some(asked) = asked.as_object_mut() {
            asked.shift_remove("scopes");
        }
        let answer = self.ask(&json!({ "do": "aliases", "of": request["thing"], "asked": asked }))?;
        let mut found: Vec<String> = vec![];
        for one in answer["aliases"].as_array().into_iter().flatten() {
            if let Some(alias) = one["alias"].as_str() {
                if !found.iter().any(|known| known == alias) {
                    found.push(alias.into());
                }
            }
        }
        Ok(found)
    }

    /// The aliases in use that differ from this text at most by case, each with its datum.
    pub fn aliases_like(&self, alias: &str) -> Result<Vec<(String, String)>, Stop> {
        let request = json!({ "do": "aliases", "alias": alias, "any_case": true, "asked": self.now()? });
        let answer = self.ask(&request)?;
        let all = answer["aliases"].as_array().into_iter().flatten();
        let pair = |one: &Value| Some((one["alias"].as_str()?.into(), one["of"].as_str()?.into()));
        Ok(all.filter_map(pair).collect())
    }

    /// The one datum that an alias leads to, when it leads to any.
    pub fn one_of(&self, text: &str, alias: &str, any_case: bool) -> Result<Option<String>, Stop> {
        let mut found = self.led_by(alias, any_case)?;
        if found.len() > 1 {
            return Err(self.several(text, &found, 0));
        }
        Ok(found.pop())
    }

    /// Refuses a text that leads to several, and offers an alias for the one at `other`, which tells it apart.
    fn several(&self, text: &str, found: &[String], other: usize) -> Stop {
        let message = format!(
            "{text:?} leads to {} datums: {}. Use an identity, or give one of them an alias with `dna alias add`",
            found.len(),
            listed(found)
        );
        let refused = json!({ "cause": "several-named", "message": message, "found": found });
        let view = self.view.clone().unwrap_or_default();
        Stop::offered(refused, Told::Several(found.to_vec(), found[other].clone(), view))
    }

    /// A text that is an alias of no datum. What it says can still be searched for.
    fn none(&self, text: &str) -> Stop {
        self.none_but(text, renamed::word(text))
    }

    /// The same, with the name of the word that the text was once.
    fn none_but(&self, text: &str, new: Option<&str>) -> Stop {
        let mut message = format!("{text:?} does not exist");
        if let Some(new) = new {
            message += &format!(". The word {text:?} is now {new:?}");
        }
        let next = match &self.view {
            Some(view) if has_word(text) => Told::Search(
                text.into(),
                view.clone(),
                self.names_something_removed(text).unwrap_or(false),
            ),
            None if self.is_of_all && has_word(text) => Told::Commands(vec![search_all(text)], None),
            _ => Told::Recent,
        };
        Stop::offered(json!({ "cause": "not-named", "message": message }), next)
    }

    /// Whether something that is removed is called so, or has this alias (reach#R1173).
    fn names_something_removed(&self, text: &str) -> Result<bool, Stop> {
        let request = json!({
            "do": "search", "words": text, "history_too": true, "most": super::run::SHOWN, "asked": self.now()?,
        });
        let answer = self.ask(&request)?;
        let mut found = answer["answers"][0]["datums"].as_array().into_iter().flatten();
        Ok(found.any(|one| !one["removed_by"][0].is_null()))
    }

    /// The datum that a text stands for, when it stands for one.
    fn found(&self, text: &str) -> Result<Option<String>, Stop> {
        if is_identity(text) {
            return self.taken(text).map(Some);
        }
        let found = match self.word(text)? {
            Some(word) => Some(word),
            None => self.one_of(text, text, false)?,
        };
        if let Some(id) = &found {
            self.keep(id, text);
        }
        Ok(found)
    }

    /// The datum that a text stands for as a word or an alias, when letter case is not regarded.
    fn found_in_any_case(&self, text: &str) -> Result<Option<String>, Stop> {
        let found = match self.word_in_any_case(text)? {
            Some(word) => Some(word),
            None => self.one_of(text, text, true)?,
        };
        if let Some(id) = &found {
            self.keep(id, text);
        }
        Ok(found)
    }

    /// How to name a datum in the next command: as it was typed, when that still leads to it, else by its identity.
    pub fn said(&self, id: &str) -> String {
        let typed = self.typed(id);
        if typed == id {
            return typed;
        }
        let mut now = Names::new(self.client, self.view.as_deref());
        now.is_of_all = self.is_of_all;
        match now.datum(&typed) {
            Ok(found) if found == id => typed,
            _ => id.into(),
        }
    }

    /// The datum that this one was merged into, followed to the end, or itself. The service follows the merges, because
    /// there can be any number of them.
    pub fn merged_into(&self, datum: &str) -> Result<String, Stop> {
        let got = self.ask(&json!({ "do": "get", "ids": [datum], "view": self.view_if_needed()? }))?;
        Ok(got["datums"][0]["merged_into"].as_str().unwrap_or(datum).to_owned())
    }

    /// Those that were merged are one. Of each such group the datum they were merged into stands for it when it is among
    /// these, and else the first of them.
    fn merged_once(&self, all: Vec<String>) -> Result<Vec<String>, Stop> {
        if all.len() < 2 {
            return Ok(all);
        }
        let mut groups: Vec<(String, String)> = vec![];
        for one in &all {
            let into = self.merged_into(one)?;
            match groups.iter_mut().find(|(group, _)| *group == into) {
                Some(group) if *one == into => group.1 = one.clone(),
                Some(_) => {}
                None => groups.push((into, one.clone())),
            }
        }
        Ok(groups.into_iter().map(|(_, one)| one).collect())
    }

    /// Whether a datum is used as a field: a word of DNA, one with an alias `field:<text>`, or one that some datum names
    /// as a field.
    pub fn is_field(&self, id: &str) -> Result<bool, Stop> {
        if !is_identity(id) {
            return Ok(true);
        }
        let mut asked = self.now()?;
        asked["all"] = true.into();
        let answer = self.ask(&json!({ "do": "aliases", "of": id, "asked": asked }))?;
        // Whether a datum names it as a field is looked at in every scope, whoever recorded that datum.
        let mut aliases = answer["aliases"].as_array().into_iter().flatten();
        Ok(answer["used_as_field"] == true
            || aliases.any(|one| {
                one["of"] == id
                    && one["alias"]
                        .as_str()
                        .is_some_and(|alias| field_named_by(alias).is_some())
            }))
    }

    /// Refuses a text that would never lead where it is given: one that is read as something else before any alias is,
    /// and one that begins with `field:` for a datum that is no field, which would be read as that field.
    pub fn can_be_an_alias(&self, alias: &str, datum: Option<&str>) -> Result<(), Stop> {
        let why = if alias.trim().is_empty() {
            "an empty text is no alias".to_owned()
        } else if is_identity(alias) {
            format!("{alias:?} has the form of an identity, and is read as one. Use another text")
        } else if self.word(alias)?.is_some() {
            format!("{alias:?} is a word of DNA, and is read as that word. Use another text")
        } else if is_reserved(alias) {
            reserved(alias)
        } else if field_named_by(alias).is_some()
            && !datum.map(|datum| self.is_field(datum)).transpose()?.unwrap_or(false)
        {
            format!("{alias:?} begins with `field:`, which is for the alias of a field. Use another text")
        } else {
            return self.free_on_trial(alias, datum);
        };
        Err(Stop::refused("not-an-alias", why))
    }

    /// Refuses an alias that leads to another datum. The capture does so, and a trial does not come that far.
    fn free_on_trial(&self, alias: &str, datum: Option<&str>) -> Result<(), Stop> {
        // Without a view in use it is not known where to look.
        if !self.client.is_on_trial() || self.view_if_any().is_none() {
            return Ok(());
        }
        let in_use = self.aliases_like(alias)?;
        if in_use.iter().all(|(_, of)| Some(of.as_str()) == datum) {
            return Ok(());
        }
        Err(Stop::refused(
            "already-there",
            self.in_the_way(alias, datum, in_use, vec![])?.message,
        ))
    }

    /// What stands in the way of an alias, among those `in_use` that differ from it at most by case. What is said is of
    /// this very text, or else of one that differs from it by case. `found` is what the store found, when none is told.
    pub fn in_the_way(
        &self,
        alias: &str,
        datum: Option<&str>,
        in_use: Vec<(String, String)>,
        found: Vec<String>,
    ) -> Result<InTheWay, Stop> {
        let is_it = in_use.iter().any(|(held, _)| held == alias);
        let other = in_use.first().filter(|_| !is_it).map(|(held, _)| held.clone());
        let held = other.unwrap_or_else(|| alias.to_owned());
        let of_held = in_use.into_iter().filter(|(text, _)| *text == held);
        let mut of_held: Vec<String> = of_held.map(|(_, of)| of).collect();
        of_held.dedup();
        let found = if of_held.is_empty() { found } else { of_held };
        let labels = self.labels(&found)?;
        let is_own = matches!(found.as_slice(), [one] if Some(one.as_str()) == datum);
        let message = match (held == alias, is_own) {
            (true, true) => format!("{alias:?} is an alias of {labels} already"),
            (true, false) => format!("the alias {alias:?} leads to {labels} already"),
            (false, _) => {
                format!("{alias:?} differs only by case from the alias {held:?}, which leads to {labels} already")
            }
        };
        Ok(InTheWay {
            held,
            found,
            is_own,
            message,
        })
    }

    /// The names of these datums and people, for an answer that names them.
    pub fn people_of<'v>(&self, people: impl Iterator<Item = &'v Value>) -> Result<Value, Stop> {
        let each = people.flat_map(|one| match one.as_array() {
            Some(all) => all.iter().collect(),
            None => vec![one],
        });
        // A word of DNA says itself, as a role without its prefix.
        let mut ids: Vec<&str> = each.filter_map(Value::as_str).filter(|id| is_identity(id)).collect();
        ids.sort_unstable();
        ids.dedup();
        if ids.is_empty() {
            return Ok(json!({ "names": {} }));
        }
        self.ask(&json!({ "do": "get", "ids": ids, "view": self.view_if_any(), "only_names": true }))
    }

    /// Datums with their names, as a table has them.
    pub fn named(&self, ids: &[Value]) -> Result<Vec<Value>, Stop> {
        let known = self.people_of(ids.iter())?;
        Ok(ids.iter().map(|id| who(&known, id)).collect())
    }

    /// Datums with their names, on one line.
    pub fn labels(&self, ids: &[String]) -> Result<String, Stop> {
        let ids: Vec<Value> = ids.iter().map(|id| id.as_str().into()).collect();
        let all = self.named(&ids)?;
        let all: Vec<&str> = all.iter().filter_map(Value::as_str).collect();
        Ok(all.join(", "))
    }

    /// The datum that a text stands for, also by its name, which can be the name of a view.
    pub fn datum(&self, text: &str) -> Result<String, Stop> {
        if is_identity(text) {
            return self.taken(text);
        }
        self.found_or_view(text, true)
    }

    /// The same, and refused where the store does not hold it.
    pub fn held(&self, text: &str) -> Result<String, Stop> {
        let id = self.datum(text)?;
        if !self.client.is_on_trial() || !is_identity(text) {
            self.is_held(&id)?;
        }
        Ok(id)
    }

    /// Whether a text leads to a datum that the store holds, for an offer that names it. Without a view in use the whole
    /// store is asked. Why it does not is kept, for the refusal to say.
    pub fn leads(&self, text: &str) -> bool {
        let held = match self.view_if_any() {
            Some(_) => self.held(text),
            None => self.of_whole_store().held(text),
        };
        let why = held.err().map(why_none);
        if let Some(Some(why)) = &why {
            self.led_nowhere.borrow_mut().push((text.to_owned(), why.clone()));
        }
        why.is_none()
    }

    fn is_held(&self, id: &str) -> Result<(), Stop> {
        self.ask(&json!({ "do": "get", "ids": [id] })).map(drop)
    }

    /// A text in the form of an identity, taken for one without a look at the store, which tells when it records or answers.
    /// A trial does not come that far, so there it is looked up.
    fn taken(&self, id: &str) -> Result<String, Stop> {
        if self.client.is_on_trial() {
            self.is_held(id)?;
        }
        Ok(id.into())
    }

    fn found_or_view(&self, text: &str, is_wide: bool) -> Result<String, Stop> {
        let how = Cell::new(None);
        let read = || {
            let led = self.led(text)?;
            how.set(led.as_ref().map(|(_, lead)| *lead));
            Ok(led.map(|(id, _)| id))
        };
        let found = match is_wide {
            true => self.wider(read),
            false => read(),
        };
        match found.map(|found| found.zip(how.get())) {
            Ok(Some((id, Lead::Exact))) => Ok(id),
            Ok(led) => self.beside_views(text, led),
            Err(stop) => Err(self.with_the_view(text, stop)),
        }
    }

    /// The datum that a command changes, moves, removes, or erases. An alias or a name of it is read only in the view in
    /// use, so that a command never reaches something of the same name in another view (reach#R1282).
    pub fn changed(&self, text: &str) -> Result<String, Stop> {
        match self.is_of_all {
            true => self.datum(text),
            false => self.only_here(text, self.found_or_view(text, false), |names| names.datum(text)),
        }
    }

    /// The datum that a command takes away. A text is taken only when it leads to one datum in every way in which it is
    /// read (reach#R1285). `offered` makes the command for one of several, and `each_merged` says that it takes only the
    /// one that it names, so that those that were merged are several.
    pub fn taken_away(
        &self,
        text: &str,
        each_merged: bool,
        offered: &dyn Fn(&str) -> Vec<super::steps::Word>,
    ) -> Result<String, Stop> {
        if is_identity(text) {
            return Ok(text.into());
        }
        if let Some(word) = self.word(text)? {
            return Ok(word);
        }
        let view = self.view()?.to_owned();
        let read = || -> Result<Vec<String>, Stop> {
            let word = self.word_in_any_case(text)?.into_iter().collect();
            Ok([word, self.led_by(text, true)?, self.having(text, true)?].concat())
        };
        let mut all = read()?;
        let (of_name, is_removed) = match self.view_called(text)? {
            Called::View(id) => (Some(id), false),
            Called::Removed(Stop::Refused(refused)) => (refused["found"][0].as_str().map(Into::into), true),
            Called::Removed(_) | Called::None => (None, false),
        };
        if let Some(id) = &of_name {
            all.extend(self.everywhere(read)?);
            all.push(id.clone());
        }
        all = match each_merged {
            true => self.with_merged(all)?,
            false => self.merged_once(all)?,
        };
        all.sort_unstable();
        all.dedup();
        match all.as_slice() {
            [] => self.only_here(text, Err(self.none(text)), |names| names.datum(text)),
            [one] => {
                self.keep(one, text);
                Ok(one.clone())
            }
            _ => {
                let commands =
                    all.iter()
                        .take(MOST_OFFERED)
                        .map(|one| match is_removed && of_name.as_ref() == Some(one) {
                            true => super::facts::command(&["view", "show", one]),
                            false => offered(one),
                        });
                let commands = commands.collect();
                let message = format!(
                    "{text:?} leads to {} datums: {}. Name the one that you mean by its identity",
                    all.len(),
                    listed(&all)
                );
                let refused = json!({ "cause": "several-named", "message": message, "found": all });
                Err(Stop::offered(refused, Told::Commands(commands, Some(view))))
            }
        }
    }

    /// These, and each datum that was merged with one of them.
    fn with_merged(&self, mut all: Vec<String>) -> Result<Vec<String>, Stop> {
        if all.is_empty() {
            return Ok(all);
        }
        let got = self.ask(&json!({ "do": "get", "ids": all, "view": self.view_if_needed()? }))?;
        for one in got["datums"].as_array().into_iter().flatten() {
            let merged = one["merged_with"].as_array().into_iter().flatten();
            all.extend(merged.filter_map(Value::as_str).map(str::to_owned));
        }
        Ok(all)
    }

    /// Refuses a text that leads to nothing in the view in use, and says where it leads to something.
    pub fn only_here(
        &self,
        text: &str,
        here: Result<String, Stop>,
        read: impl Fn(&Names<'a>) -> Result<String, Stop>,
    ) -> Result<String, Stop> {
        let stop = match here {
            Err(stop) if super::views::cause(&stop) == "not-named" => stop,
            here => return here,
        };
        let anywhere = Names::new(self.client, None).of_all();
        let found = match read(&anywhere) {
            Ok(one) => vec![one],
            Err(Stop::Offered(refused, _)) if refused["cause"] == "several-named" => {
                let all = refused["found"].as_array().into_iter().flatten();
                all.filter_map(Value::as_str).map(Into::into).collect()
            }
            Err(_) => return Err(stop),
        };
        // What is in the view all the same is one that the text does not name well enough, such as a view by its name
        // in another case (reach#R1285).
        match self.not_in_view(&found)?.is_empty() {
            true => Err(stop),
            false => Err(self.elsewhere(text, &found)?),
        }
    }

    /// The refusal for what is not in the view in use, with the views that have it.
    pub fn elsewhere(&self, text: &str, found: &[String]) -> Result<Stop, Stop> {
        let mut each = vec![];
        let mut rows = vec![];
        for id in found.iter().take(MOST_OFFERED) {
            let views = self.views_having(id)?;
            rows.push(json!({ "datum": id, "views": views }));
            each.push((id.clone(), views));
        }
        let entry = self.entry()?;
        let message = format!("{text:?} does not exist in {}", called(&entry).unwrap_or(self.view()?));
        let refused = json!({ "cause": "not-in-view", "message": message, "found": rows });
        Ok(Stop::offered(refused, Told::Elsewhere(text.into(), each)))
    }

    /// The first few of the views that are there and have a datum in them.
    pub fn views_having(&self, id: &str) -> Result<Vec<String>, Stop> {
        let answer = self.ask(&json!({ "do": "views" }))?;
        let mut having = vec![];
        for view in answer["views"].as_array().into_iter().flatten() {
            let request = json!({ "do": "get", "ids": [id], "view": view["id"] });
            if self.ask(&request)?["not_in_view"][0].is_null() {
                having.extend(super::steps::called(view).map(str::to_owned));
            }
            if having.len() == super::run::NAMED {
                break;
            }
        }
        Ok(having)
    }

    /// Those of some datums that are not in the view in use.
    pub fn not_in_view(&self, ids: &[String]) -> Result<Vec<String>, Stop> {
        let (Some(view), false) = (&self.view, ids.is_empty()) else {
            return Ok(vec![]);
        };
        let answer = self.ask(&json!({ "do": "get", "ids": ids, "view": view }))?;
        let outside = answer["not_in_view"].as_array().into_iter().flatten();
        Ok(outside.filter_map(Value::as_str).map(Into::into).collect())
    }

    /// The first few views in which a list has a member that the view in use leaves out.
    pub fn views_with_more(&self, set: &str, asked: &Value) -> Result<Vec<String>, Stop> {
        let answer = self.ask(&json!({ "do": "views" }))?;
        let mut having = vec![];
        for view in answer["views"].as_array().into_iter().flatten() {
            let mut there = asked.clone();
            there["view"] = view["id"].clone();
            if self.has_more(set, &there)? {
                having.extend(super::steps::called(view).map(str::to_owned));
            }
            if having.len() == super::run::NAMED {
                break;
            }
        }
        Ok(having)
    }

    /// Whether a list has a member with these settings that is not in the view in use, or whose membership is not.
    fn has_more(&self, set: &str, asked: &Value) -> Result<bool, Stop> {
        let mut part = json!({ "most": super::run::SHOWN });
        loop {
            let request = json!({ "do": "members", "set": set, "part": part, "asked": asked });
            let answer = self.ask(&request)?;
            let mut nexts = vec![];
            for one in answer["sets"].as_array().into_iter().flatten() {
                let members = one["members"].as_array().into_iter().flatten();
                let ids = members.flat_map(|member| [&member["id"], &member["membership"]]);
                let ids: Vec<String> = ids.filter_map(Value::as_str).map(str::to_owned).collect();
                if !self.not_in_view(&ids)?.is_empty() {
                    return Ok(true);
                }
                nexts.extend(one["next"].as_str().map(str::to_owned));
            }
            // Each scope has parts of its own, and the first part of each was looked at.
            match nexts.pop() {
                Some(next) => part["from"] = next.into(),
                None => return Ok(false),
            }
        }
    }

    fn led(&self, text: &str) -> Result<Option<(String, Lead)>, Stop> {
        if let Some(id) = self.found(text)? {
            return Ok(Some((id, Lead::Exact)));
        }
        if let Some(id) = self.by_name(text, false)? {
            return Ok(Some((id, Lead::Name)));
        }
        if let Some(id) = self.found_in_any_case(text)? {
            return Ok(Some((id, Lead::Folded)));
        }
        Ok(self.by_name(text, true)?.map(|id| (id, Lead::FoldedName)))
    }

    /// Puts what a text led to beside the view of that name. A text that could mean both is refused (reach#R1241), so
    /// that what named a datum never comes to mean a view.
    fn beside_views(&self, text: &str, led: Option<(String, Lead)>) -> Result<String, Stop> {
        let mut removed = None;
        match self.view_called(text)? {
            Called::View(view) => {
                let all = led.map(|(id, _)| id).into_iter().chain([view]).collect();
                return self.only_one(text, all)?.ok_or_else(|| self.none(text));
            }
            Called::Removed(stop) => removed = Some(stop),
            Called::None => {}
        }
        // A view whose name differs only by case is read where nothing is found exactly.
        if let Some((id, lead)) = &led {
            if *lead != Lead::FoldedName {
                return Ok(id.clone());
            }
        }
        let mut all: Vec<String> = led.map(|(id, _)| id).into_iter().collect();
        // What was meant for a removed view goes to no other view (ask#R1147).
        let views = match removed {
            Some(_) => vec![],
            None => self.views_in_any_case(text)?,
        };
        for view in views {
            if !all.contains(&view) {
                all.push(view);
            }
        }
        match self.only_one(text, all)? {
            Some(id) => Ok(id),
            None => Err(removed.unwrap_or_else(|| self.none(text))),
        }
    }

    /// The view of this name is listed with the several datums that a text leads to (reach#R1241).
    fn with_the_view(&self, text: &str, stop: Stop) -> Stop {
        let Stop::Offered(_, next) = &stop else {
            return stop;
        };
        let Told::Several(found, ..) = next.as_ref() else {
            return stop;
        };
        match self.view_called(text) {
            Ok(Called::View(view)) if !found.contains(&view) => {
                let all: Vec<String> = found.iter().cloned().chain([view]).collect();
                self.several(text, &all, 0)
            }
            Ok(_) => stop,
            Err(other) => other,
        }
    }

    /// Asks for the view that has exactly this name, as `view show` reads it.
    fn view_called(&self, text: &str) -> Result<Called, Stop> {
        let stop = match self.ask(&json!({ "do": "view", "view": text })) {
            // It is also asked for by identity, which is no name of it.
            Ok(view) if view["name"] != text => return Ok(Called::None),
            Ok(view) => return Ok(Called::View(view["view"].as_str().unwrap_or_default().into())),
            Err(stop) => stop,
        };
        match &stop {
            Stop::Refused(refused) if refused["cause"] == "not-a-view" => Ok(Called::None),
            Stop::Refused(refused) if refused["cause"] == "removed-view" => Ok(Called::Removed(stop)),
            _ => Err(stop),
        }
    }

    /// The views that are there and whose name differs from this text at most by case.
    fn views_in_any_case(&self, text: &str) -> Result<Vec<String>, Stop> {
        if self.views.borrow().is_none() {
            let answer = self.ask(&json!({ "do": "views" }))?;
            let all = answer["views"].as_array().into_iter().flatten();
            let pair = |view: &Value| Some((view["name"].as_str()?.into(), view["id"].as_str()?.into()));
            *self.views.borrow_mut() = Some(all.filter_map(pair).collect());
        }
        let small = caseless(text);
        let views = self.views.borrow();
        let like = views.iter().flatten().filter(|(name, _)| caseless(name) == small);
        Ok(like.map(|(_, id)| id.clone()).collect())
    }

    /// Those that have this name, and the view that has it (reach#R1245).
    pub fn having_with_views(&self, name: &str, any_case: bool) -> Result<Vec<String>, Stop> {
        let mut all = self.having(name, any_case)?;
        let views = match any_case {
            true => self.views_in_any_case(name)?,
            false => match self.view_called(name)? {
                Called::View(view) => vec![view],
                _ => vec![],
            },
        };
        for view in views {
            if !all.contains(&view) {
                all.push(view);
            }
        }
        Ok(all)
    }

    /// The name of a datum that is a view, as the command `view show` takes it: its identity once it was removed.
    pub fn view_shown_as(&self, id: &str) -> Result<Option<String>, Stop> {
        // A word of DNA is no view.
        if !is_identity(id) {
            return Ok(None);
        }
        // What is asked for as a view also matches by name, so the view that comes back has to be this datum.
        let view = match self.ask(&json!({ "do": "view", "view": id })) {
            Ok(view) if view["view"] == id => view,
            Ok(_) => return Ok(None),
            Err(Stop::Refused(refused)) if matches!(refused["cause"].as_str(), Some("not-a-view" | "removed-view")) => {
                return Ok(None)
            }
            Err(stop) => return Err(stop),
        };
        let is_removed = !view["removed_by"][0].is_null();
        Ok(Some(match view["name"].as_str() {
            Some(name) if !is_removed => name.into(),
            _ => id.into(),
        }))
    }

    /// The one datum that has this name, when there is one.
    fn by_name(&self, text: &str, any_case: bool) -> Result<Option<String>, Stop> {
        let named = self.having(text, any_case)?;
        self.only_one(text, named)
    }

    /// The one of those that have a name, when there is one.
    pub fn only_one(&self, text: &str, named: Vec<String>) -> Result<Option<String>, Stop> {
        let mut named = self.merged_once(named)?;
        if named.len() > 1 {
            return Err(self.several(text, &named, 0));
        }
        let found = named.pop();
        if let Some(id) = &found {
            self.keep(id, text);
        }
        Ok(found)
    }

    pub fn datums(&self, texts: &[String]) -> Result<Vec<String>, Stop> {
        texts.iter().map(|text| self.datum(text)).collect()
    }

    pub fn optional(&self, text: Option<&String>) -> Result<Option<String>, Stop> {
        text.map(|text| self.datum(text)).transpose()
    }

    /// The field that a text stands for, or `None` when there is none yet.
    pub fn field_if_any(&self, text: &str) -> Result<Option<String>, Stop> {
        self.wider(|| self.field_led(text))
    }

    /// What DNA has for each field that was typed by the name of one of its words without the prefix (reach#R1281).
    pub fn words_beside(&self, thing: Option<&str>) -> Result<Option<String>, Stop> {
        let typed = self.beside.borrow().clone();
        let notes = typed
            .iter()
            .filter_map(|text| WordBeside::of_thing(text, self, || thing.map(Into::into)));
        let notes: Vec<String> = notes.map(|one| one.note(self, thing)).collect::<Result<_, _>>()?;
        Ok((!notes.is_empty()).then(|| notes.join(". ")))
    }

    fn field_led(&self, text: &str) -> Result<Option<String>, Stop> {
        if WordBeside::of_any(text, None).is_some() && !self.beside.borrow().iter().any(|known| known == text) {
            self.beside.borrow_mut().push(text.into());
        }
        let alias = format!("field:{text}");
        if is_identity(text) {
            return self.found(text);
        }
        if let Some(word) = self.word(text)? {
            self.keep(&word, text);
            return Ok(Some(word));
        }
        let mut found = self.field_by_alias(text, &alias, false)?;
        if found.is_none() {
            found = match self.word_in_any_case(text)? {
                Some(word) => Some(word),
                None => self.field_by_alias(text, &alias, true)?,
            };
            self.folded.borrow_mut().extend(found.clone());
        }
        if let Some(id) = &found {
            self.keep(id, text);
        }
        Ok(found)
    }

    /// The field that has the alias `field:<text>`, or else the one field that the text is an alias of.
    fn field_by_alias(&self, text: &str, alias: &str, any_case: bool) -> Result<Option<String>, Stop> {
        if let Some(found) = self.one_of(text, alias, any_case)? {
            return Ok(Some(found));
        }
        // A plain alias counts only when it leads to a field.
        let mut fields = vec![];
        for one in self.led_by(text, any_case)? {
            if self.is_field(&one)? {
                fields.push(one);
            }
        }
        if fields.len() > 1 {
            return Err(self.several(text, &fields, 0));
        }
        Ok(fields.pop())
    }

    /// What a field is called: as the command named it, or by its name.
    pub fn called_field(&self, id: &str) -> Result<String, Stop> {
        let typed = self.typed(id);
        if typed != id || !is_identity(id) {
            return Ok(typed);
        }
        let known = self.ask(&json!({ "do": "get", "ids": [id], "view": self.view_if_any() }))?;
        Ok(known["names"][id].as_str().unwrap_or(id).into())
    }

    /// Whether a field was named by a text that differs by case from how it is held.
    pub fn was_folded(&self, id: &str) -> bool {
        self.folded.borrow().contains(id)
    }

    pub fn field(&self, text: &str) -> Result<String, Stop> {
        if let Some(found) = self.field_if_any(text)? {
            return Ok(found);
        }
        let mut other = self.alias_anywhere(text, false)?;
        if other.is_empty() {
            other = self.alias_anywhere(text, true)?;
        }
        if other.is_empty() {
            let beside: Vec<WordBeside> = WordBeside::of(text, None).into_iter().collect();
            // Of such a text a command speaks only where a fact is in the field of the word.
            let is_untold = beside.is_empty() && WordBeside::of_any(text, None).is_some();
            let new = renamed::word(text).filter(|_| !is_untold);
            return Err(word_beside::refused(&beside, self, None, self.none_but(text, new)));
        }
        let message = format!("{text:?} is no field");
        let refused = json!({ "cause": "not-named", "message": message });
        Err(Stop::offered(refused, Told::Datums(other, self.view.clone())))
    }

    pub fn fields(&self, texts: &[String]) -> Result<Vec<String>, Stop> {
        texts.iter().map(|text| self.field(text)).collect()
    }

    /// The view in use, as the list of views shows it. One that was removed is refused as such, also by its identity.
    pub fn view_entry(&self) -> Result<Value, Stop> {
        let entry = self.entry()?;
        if entry["is_removed"] == true {
            let view = self.view()?;
            let message = match self.is_erased(&entry["removed_by"])? {
                true => format!("the view {view:?} was erased for good, so it cannot be brought back"),
                false => format!("the view {view:?} was removed"),
            };
            return Err(json!({ "cause": "removed-view", "message": message, "found": [entry["id"]] }).into());
        }
        Ok(entry)
    }

    /// The refusal of a removal that would take away the view that always stays, when this one would. It is asked as what
    /// an erasure would do, which changes nothing, and told as a removal.
    pub fn stays(&self, id: &str) -> Option<Stop> {
        let request = json!({ "do": "erase", "datums": [id], "what": "whole", "only_tell": true, "by": id });
        let mut refused = self.ask(&request).err()?;
        let (Stop::Refused(why) | Stop::Offered(why, _)) = &mut refused else {
            return None;
        };
        if why["cause"] != "view-stays" {
            return None;
        }
        if let Some(asked) = why["message"].as_str().and_then(|said| said.strip_suffix("erased")) {
            why["message"] = format!("{asked}removed").into();
        }
        Some(refused)
    }

    /// Whether one of the datums that removed something is the record of an erasure, which nothing takes back.
    pub fn is_erased(&self, removed_by: &Value) -> Result<bool, Stop> {
        let removals = self.ask(&json!({ "do": "get", "ids": removed_by }))?;
        let mut removals = removals["datums"].as_array().into_iter().flatten();
        Ok(removals.any(|one| !one["connects"]["erased"].is_null()))
    }

    /// The same, also when it was removed.
    pub fn entry(&self) -> Result<Value, Stop> {
        if let Some(entry) = &*self.entry.borrow() {
            return Ok(entry.clone());
        }
        let named = self.view()?;
        let view = self.ask(&json!({ "do": "view", "view": named }))?;
        let is_removed = !view["removed_by"][0].is_null();
        let removed_by = &view["removed_by"];
        let entry =
            json!({ "id": view["view"], "name": view["name"], "is_removed": is_removed, "removed_by": removed_by });
        *self.entry.borrow_mut() = Some(entry.clone());
        Ok(entry)
    }

    /// Every datum that has this name, by its field `name`, or, for a thing that has no such fact, by its content.
    pub fn having(&self, name: &str, any_case: bool) -> Result<Vec<String>, Stop> {
        let mut request = json!({ "do": "named", "name": name, "or_content": true, "asked": self.now()? });
        if any_case {
            request["any_case"] = true.into();
        }
        let answer = self.ask(&request)?;
        let found = answer["datums"].as_array().into_iter().flatten();
        Ok(found.filter_map(Value::as_str).map(Into::into).collect())
    }

    pub fn not_a_person(word: &str) -> Stop {
        let message = format!("{word} is a word of DNA itself. Use another name, or the identity of the one you mean");
        Stop::refused("not-a-person", message)
    }

    /// Refuses where nothing is recorded: with no view in use, or in one that was removed.
    fn can_record(&self) -> Result<(), Stop> {
        if !self.is_of_all && !self.can_be_removed {
            self.view_entry()?;
        }
        Ok(())
    }

    /// The person that a text stands for. No person is made.
    pub fn person(&self, text: &str) -> Result<String, Stop> {
        // What somebody does in a view that was removed is refused before anything is recorded (reach#R1185).
        if !is_identity(text) && self.word(text)?.is_some() {
            return Err(Self::not_a_person(text));
        }
        if !is_identity(text) || self.view.is_some() {
            self.can_record()?;
        }
        self.who(text)
    }

    /// The person that a question names, which records nothing.
    pub fn who(&self, text: &str) -> Result<String, Stop> {
        if is_identity(text) {
            return self.taken(text);
        }
        if self.word(text)?.is_some() {
            return Err(Self::not_a_person(text));
        }
        let found = self.wider(|| {
            for any_case in [false, true] {
                // A word of DNA is given as it is held, and is then refused as that word.
                if any_case && self.word_in_any_case(text)?.is_some() {
                    return Err(Self::not_a_person(text));
                }
                if let Some(found) = self.one_of(text, text, any_case)? {
                    self.keep(&found, text);
                    return Ok(Some(found));
                }
                if let Some(found) = self.by_name(text, any_case)? {
                    return Ok(Some(found));
                }
            }
            Ok(None)
        })?;
        found.ok_or_else(|| self.none(text))
    }

    pub fn people(&self, texts: &[String]) -> Result<Vec<String>, Stop> {
        texts.iter().map(|text| self.who(text)).collect()
    }
}
