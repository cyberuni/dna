//! Who or what a text names: an identity, a word of DNA, an alias, or a name. A person who acts, named by an alias or a
//! name, is one that the view includes. A field is named by its alias `field:<text>`, or else by an alias of a field,
//! and never by a name. A text is first read exactly. When nothing is named so, it is read the same way again without
//! regard to letter case (R1002).

use super::run::{Stop, Told};
use crate::service::{caseless, has_word, renamed, Client};
use serde_json::{json, Value};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    time::Duration,
};

/// Looks a text up in the store. It records nothing.
pub struct Names<'a> {
    client: &'a Client,
    /// The view in use, as the command or the environment named it, or the only one of the store.
    view: Option<String>,
    /// Whether it reads what anybody recorded, where no view is in use (reach#R1182).
    is_of_all: bool,
    /// How each datum that was looked up was typed, so that the next command says it the same way.
    typed: RefCell<HashMap<String, String>>,
    /// The fields that were named only when letter case is not regarded.
    folded: RefCell<HashSet<String>>,
    /// Whose datums the command reads, when it names others than the view does.
    whose: RefCell<Option<Value>>,
    /// Whether names are read by these at the moment.
    is_wider: Cell<bool>,
    /// The view in use, once it was asked for: a command reads many names in it.
    entry: RefCell<Option<Value>>,
    /// Each view that is there, with its name, once they were asked for.
    views: RefCell<Option<Vec<(String, String)>>>,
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
            typed: RefCell::default(),
            folded: RefCell::default(),
            whose: RefCell::default(),
            is_wider: Cell::default(),
            entry: RefCell::default(),
            views: RefCell::default(),
        }
    }

    /// The same, for a question of what anybody recorded, which needs no view.
    pub fn of_all(self) -> Self {
        let is_of_all = self.view.is_none();
        Names { is_of_all, ..self }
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

    /// The view in use, for a question that needs one unless it asks what anybody recorded.
    pub fn view_if_needed(&self) -> Result<Option<&str>, Stop> {
        match self.is_of_all {
            true => Ok(None),
            false => self.view().map(Some),
        }
    }

    /// The settings of a question about the present, in the view in use.
    pub fn now(&self) -> Result<Value, Stop> {
        if self.is_of_all {
            return Ok(json!({ "only": "every" }));
        }
        let mut asked = json!({ "view": self.view()? });
        if let (true, Some(whose)) = (self.is_wider.get(), &*self.whose.borrow()) {
            asked["only"] = whose.clone();
        }
        Ok(asked)
    }

    /// Reads what names nothing in the view by those whose datums the command reads as well (reach#R1085).
    pub fn also_by(&self, whose: &Value) {
        *self.whose.borrow_mut() = Some(whose.clone()).filter(|whose| !whose.is_null());
    }

    /// What a text leads to in the view in use, and else what it leads to for those whose datums the command reads.
    fn wider<T>(&self, read: impl Fn() -> Result<Option<T>, Stop>) -> Result<Option<T>, Stop> {
        let found = read()?;
        if found.is_some() || self.is_wider.get() || self.whose.borrow().is_none() {
            return Ok(found);
        }
        self.is_wider.set(true);
        let found = read();
        self.is_wider.set(false);
        found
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
        let mut message = format!("{text:?} is no identity, no word of DNA, no alias, and no name of a datum");
        if let Some(new) = renamed::word(text) {
            message += &format!(". The word {text:?} is now {new:?}");
        }
        let next = match &self.view {
            Some(view) if has_word(text) => Told::Search(
                text.into(),
                view.clone(),
                self.names_something_removed(text).unwrap_or(false),
            ),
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
            return Ok(Some(text.into()));
        }
        let found = match self.word(text)? {
            Some(word) => {
                self.only_the_word(text, &word, text)?;
                Some(word)
            }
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

    /// Refuses a text that became a word of DNA in a rename, when a person had given it as this alias before. Taking the
    /// word would read or change something else than it did (D144).
    fn only_the_word(&self, text: &str, word: &str, alias: &str) -> Result<(), Stop> {
        if !renamed::is_new_word(text) || self.view.is_none() {
            return Ok(());
        }
        let mut found = self.alias(alias)?;
        found.retain(|one| one != word);
        if found.is_empty() {
            return Ok(());
        }
        found.insert(0, word.into());
        Err(self.several(text, &found, 1))
    }

    /// Refuses the old name of a word for a new field, when facts of this store are in the field of that word. They are
    /// shown under its new name, so a field with the old one would part them from what is said next (D144).
    pub fn not_an_old_field(&self, text: &str) -> Result<(), Stop> {
        let Some(new) = renamed::word(text) else {
            return Ok(());
        };
        let Some(word) = self.word(new)? else {
            return Ok(());
        };
        let mut asked = self.now()?;
        asked["only"] = "every".into();
        let connects = json!([{ "role": "field", "to": word }]);
        let answer = self.ask(&json!({
            "do": "connecting", "connects": connects, "corrected_too": true, "asked": asked, "part": { "most": 1 },
        }))?;
        match answer["answers"][0]["datums"]
            .as_array()
            .is_some_and(|all| !all.is_empty())
        {
            true => Err(self.none(text)),
            false => Ok(()),
        }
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
        asked["only"] = "every".into();
        let answer = self.ask(&json!({ "do": "aliases", "of": id, "asked": asked }))?;
        // Whether a datum names it as a field is looked at in every scope, whoever recorded that datum.
        let mut aliases = answer["aliases"].as_array().into_iter().flatten();
        Ok(answer["used_as_field"] == true
            || aliases
                .any(|one| one["of"] == id && one["alias"].as_str().is_some_and(|alias| alias.starts_with("field:"))))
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
        } else if caseless(alias).starts_with("field:")
            && !datum.map(|datum| self.is_field(datum)).transpose()?.unwrap_or(false)
        {
            format!("{alias:?} begins with `field:`, which is for the alias of a field. Use another text")
        } else {
            return Ok(());
        };
        Err(Stop::refused("not-an-alias", why))
    }

    /// The datum that a text stands for, also by its name, which can be the name of a view.
    pub fn datum(&self, text: &str) -> Result<String, Stop> {
        if is_identity(text) {
            return Ok(text.into());
        }
        match self.wider(|| self.led(text)) {
            Ok(Some((id, Lead::Exact))) => Ok(id),
            Ok(led) => self.beside_views(text, led),
            Err(stop) => Err(self.with_the_view(text, stop)),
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

    fn field_led(&self, text: &str) -> Result<Option<String>, Stop> {
        let alias = format!("field:{text}");
        if is_identity(text) {
            return self.found(text);
        }
        if let Some(word) = self.word(text)? {
            // The field comes first, because the text can be a plain alias of something else as well.
            self.only_the_word(text, &word, &alias)?;
            return self.found(text);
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
        let mut other = self.alias(text)?;
        if other.is_empty() {
            other = self.alias_in_any_case(text)?;
        }
        if other.is_empty() {
            return Err(self.none(text));
        }
        let message = format!("{text:?} is an alias of {}, which is no field", listed(&other));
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
    fn entry(&self) -> Result<Value, Stop> {
        if let Some(entry) = &*self.entry.borrow() {
            return Ok(entry.clone());
        }
        let named = self.view()?;
        let view = self.ask(&json!({ "do": "view", "view": named }))?;
        let rows = view["includes"].as_array().into_iter().flatten();
        let includes: Vec<&Value> = rows.map(|row| &row["datum"]).collect();
        let is_removed = !view["removed_by"][0].is_null();
        let removed_by = &view["removed_by"];
        let entry = json!({ "id": view["view"], "name": view["name"], "includes": includes, "is_removed": is_removed, "removed_by": removed_by });
        *self.entry.borrow_mut() = Some(entry.clone());
        Ok(entry)
    }

    pub fn included(&self) -> Result<Vec<String>, Stop> {
        if self.is_of_all {
            return Ok(vec![]);
        }
        self.view_entry()?;
        self.counted()
    }

    /// Those whose records the view counts. A removed one still tells, since what is shown by identity goes on.
    pub fn counted(&self) -> Result<Vec<String>, Stop> {
        let entry = self.entry()?;
        let includes = entry["includes"].as_array().into_iter().flatten();
        Ok(includes.filter_map(Value::as_str).map(Into::into).collect())
    }

    /// Those whose field `name` holds this text now, as the view in use counts.
    fn told_by_name(&self, name: &str, any_case: bool) -> Result<Vec<String>, Stop> {
        let mut request = json!({ "do": "named", "name": name, "asked": self.now()? });
        if any_case {
            request["any_case"] = true.into();
        }
        let answer = self.ask(&request)?;
        let found = answer["datums"].as_array().into_iter().flatten();
        Ok(found.filter_map(Value::as_str).map(Into::into).collect())
    }

    /// Every datum that has this name, included or not: by its field `name`, and, for one that the view includes and
    /// that has no such fact, by its content.
    pub fn having(&self, name: &str, any_case: bool) -> Result<Vec<String>, Stop> {
        let mut all = self.told_by_name(name, any_case)?;
        for one in self.included_named(name, any_case)? {
            if !all.contains(&one) {
                all.push(one);
            }
        }
        all.sort_by_key(|id| id.rsplit('/').next().and_then(|number| number.parse::<u64>().ok()));
        Ok(all)
    }

    /// Those that the view in use includes and that have this name: what the field `name` holds, or, for one with no
    /// such fact, its content.
    pub fn included_named(&self, name: &str, any_case: bool) -> Result<Vec<String>, Stop> {
        // Without a view, nobody is included.
        if self.is_of_all {
            return Ok(vec![]);
        }
        // Nobody is named in a view that was removed.
        self.view_entry()?;
        self.named_in(json!("included"), name, any_case)
    }

    /// Those of these datums that have this name.
    pub fn named_among(&self, all: &[String], name: &str, any_case: bool) -> Result<Vec<String>, Stop> {
        self.named_in(all.into(), name, any_case)
    }

    fn named_in(&self, among: Value, name: &str, any_case: bool) -> Result<Vec<String>, Stop> {
        let request =
            json!({ "do": "named", "name": name, "any_case": any_case, "among": among, "asked": self.now()? });
        let answer = self.ask(&request)?;
        let found = answer["datums"].as_array().into_iter().flatten();
        Ok(found.filter_map(Value::as_str).map(Into::into).collect())
    }

    /// What one that the view includes is called when nobody that counts named them: their content, or else what anybody
    /// called them (reach#R1102).
    fn own_names(&self, datum: &str) -> Result<Vec<Value>, Stop> {
        let content = self.ask(&json!({ "do": "get", "ids": [datum] }))?["datums"][0]["content"].clone();
        if !content.is_null() {
            return Ok(vec![content]);
        }
        let mut asked = self.now()?;
        asked["only"] = "every".into();
        let answer = self.ask(&json!({ "do": "state", "thing": datum, "field": "name", "asked": asked }))?;
        let states = answer["state"].as_array().into_iter().flatten();
        let facts = states.flat_map(|state| state["facts"].as_array().into_iter().flatten());
        Ok(facts.map(|fact| fact["content"].clone()).collect())
    }

    pub fn not_a_person(word: &str) -> Stop {
        let message =
            format!("{word} is a word of DNA itself, and no person. Use another name, or the identity of the person");
        Stop::refused("not-a-person", message)
    }

    /// The person that a text stands for. No person is made.
    pub fn person(&self, text: &str) -> Result<String, Stop> {
        if is_identity(text) {
            // What somebody does in a view that was removed is refused before anything is recorded (reach#R1185).
            if self.view.is_some() && !self.is_of_all {
                self.view_entry()?;
            }
            return Ok(text.into());
        }
        if self.word(text)?.is_some() {
            return Err(Self::not_a_person(text));
        }
        for any_case in [false, true] {
            if any_case {
                // Somebody who has exactly this name, and is not included, is who was typed.
                let included = self.included()?;
                let mut exact = self.told_by_name(text, false)?;
                exact.retain(|one| !included.contains(one));
                if !exact.is_empty() {
                    return Err(self.not_among(text)?);
                }
                if self.word_in_any_case(text)?.is_some() {
                    return Err(Self::not_a_person(text));
                }
            }
            if let Some(found) = self.one_of(text, text, any_case)? {
                return self.acting(text, found);
            }
            let named = self.included_named(text, any_case)?;
            if let Some(found) = self.only_one(text, named)? {
                return Ok(found);
            }
        }
        Err(self.not_among(text)?)
    }

    /// The datum of an alias as the one who acts. An alias of one that the view does not include would record what does
    /// not count, without a word.
    fn acting(&self, text: &str, found: String) -> Result<String, Stop> {
        if self.included()?.contains(&found) {
            self.keep(&found, text);
            return Ok(found);
        }
        let view = self.view()?;
        let mut message = format!("the view {view} does not include {text:?}, which is an alias of {found}");
        // One that the view includes can have the text as its name, and be who typed it.
        let named = self.merged_once(self.included_named(text, false)?)?;
        let next = match named.as_slice() {
            [one] => {
                message += &format!(". The view includes {text} ({one}), whose name it is too");
                Told::Shadowed(text.into(), one.clone(), found.clone(), view.into())
            }
            _ => {
                message += &self.near(text, &found)?;
                Told::Include(vec![found.clone()], view.into())
            }
        };
        let refused = json!({ "cause": "not-included", "message": message, "found": [found] });
        Err(Stop::offered(refused, next))
    }

    /// Says which of those that the view includes, but for `other`, has an alias or a name that differs from the text
    /// only by case, and what that one is called. Nothing when there is none.
    fn near(&self, text: &str, other: &str) -> Result<String, Stop> {
        let included = self.included()?;
        let aliased = self.aliases_like(text)?;
        let mut near: Vec<(String, String)> = aliased
            .into_iter()
            .filter(|(alias, of)| alias != text && included.contains(of))
            .collect();
        for one in self.included_named(text, true)? {
            if let Some(name) = self.called(&one, text)? {
                near.push((name, one));
            }
        }
        near.retain(|(_, one)| one != other);
        let Some((called, one)) = near.into_iter().next() else {
            return Ok(String::new());
        };
        Ok(format!(
            ". The view includes {called} ({one}), which differs from it only by case"
        ))
    }

    /// The name of a datum that differs from a text only by case.
    fn called(&self, datum: &str, text: &str) -> Result<Option<String>, Stop> {
        let asked = caseless(text);
        let question = json!({ "do": "state", "thing": datum, "field": "name", "asked": self.now()? });
        let answer = self.ask(&question)?;
        let states = answer["state"].as_array().into_iter().flatten();
        let facts = states.flat_map(|state| state["facts"].as_array().into_iter().flatten());
        let mut names: Vec<Value> = facts.map(|fact| fact["content"].clone()).collect();
        if names.is_empty() {
            names = self.own_names(datum)?;
        }
        let mut names = names.iter().filter_map(Value::as_str);
        Ok(names
            .find(|name| *name != text && caseless(name) == asked)
            .map(Into::into))
    }

    /// Nobody that the view includes has this name. When some datum has it, the refusal says which, and how to include it.
    fn not_among(&self, text: &str) -> Result<Stop, Stop> {
        let view = self.view()?;
        let mut found = self.told_by_name(text, false)?;
        if found.is_empty() {
            found = self.told_by_name(text, true)?;
        }
        if found.is_empty() {
            let message = format!("the view {view} includes nobody with the name {text:?}");
            let refused = json!({ "cause": "no-such-included", "message": message });
            return Ok(Stop::offered(refused, Told::Views));
        }
        let mut message = format!(
            "the view {view} does not include {text:?}, which is the name of {}",
            listed(&found)
        );
        message += &self.near(text, "")?;
        let refused = json!({ "cause": "not-included", "message": message, "found": found });
        Ok(Stop::offered(refused, Told::Include(found, view.into())))
    }

    pub fn people(&self, texts: &[String]) -> Result<Vec<String>, Stop> {
        texts.iter().map(|text| self.person(text)).collect()
    }
}
