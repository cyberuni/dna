//! What a text names: a datum, a field, a person. And the datums, and what a view includes, that are made by name.

use super::{captured, Place, Told, DNA};
use serde_json::{json, Value};
use std::process::{Command, Stdio};

/// A store with a view `chat` that Ada set up, and commands that read in it as Ada.
pub struct Ada {
    pub place: Place,
    pub me: String,
}

impl Ada {
    pub fn new() -> Self {
        let place = Place::new();
        let new_view = place.json(&["view", "add", "chat", "--by", "Ada"]);
        let me = new_view["by"].as_str().unwrap().to_owned();
        Ada { place, me }
    }

    pub fn command(&self, typed: &[&str]) -> Command {
        let mut command = Command::new(DNA);
        Place::set(&mut command, self.place.folder.path());
        command.env("DNA_VIEW", "chat").env("DNA_BY", "Ada");
        command.arg("--store").arg(self.place.store()).args(typed);
        command
    }

    pub fn run(&self, typed: &[&str]) -> Told {
        Place::told(self.command(typed))
    }

    pub fn done(&self, typed: &[&str]) -> String {
        self.run(typed).done()
    }

    pub fn json(&self, typed: &[&str]) -> Value {
        serde_json::from_str(&self.done(&[&["--format", "json"], typed].concat())).unwrap()
    }

    /// A datum as it was captured.
    pub fn got(&self, id: &str) -> Value {
        let got = self.json(&["do", &json!({ "do": "get", "ids": [id] }).to_string()]);
        got["datums"][0].clone()
    }

    /// A datum that only has content, as a capture or DNA 0.1.0 makes it.
    pub fn content(&self, content: impl Into<Value>) -> String {
        let capture =
            json!({ "do": "capture", "by": self.me, "view": "chat", "datums": [{ "content": content.into() }] });
        self.json(&["do", &capture.to_string()])["ids"][0]
            .as_str()
            .unwrap()
            .to_owned()
    }

    /// Posts in a thread, as programs do: no command does it any more (R894). Gives the identity of the message.
    pub fn post(&self, thread: &str, text: &str, more: Value) -> String {
        let mut post = json!({ "do": "post", "thread": thread, "text": text, "by": self.me, "view": "chat" });
        for (part, value) in more.as_object().into_iter().flatten() {
            post[part] = value.clone();
        }
        let posted = self.json(&["do", &post.to_string()]);
        posted["message"].as_str().unwrap().to_owned()
    }

    /// Makes a datum and gives its identity.
    pub fn add(&self, typed: &[&str]) -> String {
        // Where only an alias matters, the name does not.
        let name: &[&str] = if typed[0].starts_with("--") && typed[0] != "--" {
            &["thing"]
        } else {
            &[]
        };
        let added = self.json(&[&["datum", "add"][..], name, typed].concat());
        added["keys"]["it"].as_str().unwrap().to_owned()
    }

    /// Makes one of each name, and has the view `chat` include them.
    pub fn take_in(&self, names: &[&str]) -> Vec<String> {
        let made: Vec<String> = names.iter().map(|name| self.add(&[name])).collect();
        let include = made.iter().flat_map(|one| ["--include", one]);
        self.done(
            &["view", "change", "chat"]
                .into_iter()
                .chain(include)
                .collect::<Vec<_>>(),
        );
        made
    }

    pub fn last(&self) -> Value {
        self.json(&["store", "show"])["last"]["id"].clone()
    }

    /// A datum with an alias that `--alias` would refuse, such as that of a field, connected as a capture can.
    pub fn captured_alias(&self, typed: &[&str], alias: &str) -> String {
        let id = self.add(typed);
        let datums = serde_json::json!([
            { "key": "alias", "content": alias },
            { "connects": { "alias": "#alias", "of": id } },
        ]);
        let capture = serde_json::json!({ "by": self.me, "datums": datums });
        self.done(&["do", &captured(&capture.to_string())]);
        id
    }

    /// The command is refused with this cause, and nothing of it is recorded.
    pub fn refused(&self, typed: &[&str], cause: &str) -> Value {
        let before = self.last();
        let told = self.run(&[typed, &["--format", "json"]].concat());
        assert_eq!(told.status, 1, "{typed:?}: {}{}", told.out, told.err);
        let refused: Value = serde_json::from_str(told.err.lines().last().unwrap()).unwrap();
        assert_eq!(refused["cause"], cause, "{typed:?}: {refused}");
        assert_eq!(self.last(), before, "{typed:?} changed the store");
        refused
    }

    pub fn not_understood(&self, typed: &[&str]) {
        let before = self.last();
        let told = self.run(typed);
        assert_eq!(told.status, 2, "R524: {typed:?}: {}{}", told.out, told.err);
        assert_eq!(self.last(), before, "R524: {typed:?} changed the store");
    }

    /// Runs a command as it was offered, where the environment names what it named before.
    pub fn follow(&self, offered: &str) -> Told {
        let typed = offered
            .strip_prefix("dna ")
            .unwrap()
            .replace("<your-identity>", &self.me)
            .replace("<alias>", "other-alias")
            .replace("<value>", "new")
            .replace("<field>", "colour")
            .replace("<datum>", "Ada")
            .replace("<words>", "nurse");
        let mut command = Command::new("sh");
        Place::set(&mut command, self.place.folder.path());
        command.env("DNA_VIEW", "chat").env("DNA_BY", "Ada");
        command.args(["-c", &format!("\"{DNA}\" {typed}")]);
        Place::told(command)
    }

    /// Follows each offered step of an answer.
    pub fn follow_all(&self, told: &Told) {
        let offered: Vec<String> = match told.err.lines().last() {
            Some(line) if line.starts_with('{') => {
                let refused: Value = serde_json::from_str(line).unwrap();
                let help = refused["help"].as_array().cloned().unwrap_or_default();
                help.iter().map(|one| one.as_str().unwrap().to_owned()).collect()
            }
            _ => told.help(),
        };
        for one in offered {
            let next = self.place.follow_in("chat", &one, &self.me);
            assert_eq!(next.status, 0, "R583: {one}: {}{}", next.out, next.err);
        }
    }

    /// Runs the commands at once, and gives how many were done.
    pub fn at_once(&self, typed: &[Vec<String>]) -> usize {
        let children: Vec<_> = typed
            .iter()
            .map(|typed| {
                let typed: Vec<&str> = typed.iter().map(String::as_str).collect();
                let mut command = self.command(&typed);
                command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap()
            })
            .collect();
        children
            .into_iter()
            .filter(|_| true)
            .map(|child| child.wait_with_output().unwrap())
            .filter(|output| output.status.success())
            .count()
    }
}

pub fn words(typed: &[&str]) -> Vec<String> {
    typed.iter().map(|one| (*one).to_owned()).collect()
}

#[test]
fn a_datum_is_named_by_identity_word_or_handle() {
    let ada = Ada::new();
    let id = ada.add(&["Milk", "--alias", "shop/milk"]);
    for named in [id.as_str(), "shop/milk"] {
        let got = ada.json(&["datum", "show", named]);
        assert_eq!(got["datum"], *id, "R880");
    }
    assert_eq!(
        ada.json(&["datum", "show", "dna:claimed-in"])["datum"],
        "dna:claimed_in",
        "R880"
    );
    // An alias that looks like a word is read as the word.
    ada.captured_alias(&["x"], "dna:name");
    assert_eq!(ada.json(&["datum", "show", "dna:name"])["datum"], "dna:name", "R880");
    // An alias is read for the present, whatever else the command asks about.
    let tea = ada.add(&["Tea"]);
    let before = ada.last().as_str().unwrap().to_owned();
    let alias = format!(
        r##"{{"by":"{}","datums":[{{"key":"h","content":"shop/tea"}},{{"connects":{{"alias":"#h","of":"{tea}"}}}}]}}"##,
        ada.me
    );
    ada.done(&["do", &captured(&alias)]);
    ada.done(&["datum", "show", "shop/tea", "--recorded-by", &before]);

    let told = ada.run(&["datum", "show", "nothing"]);
    assert_eq!(told.status, 1);
    assert!(
        told.out.contains("nothing") && told.out.contains("cause: not-named"),
        "R881: {}",
        told.out
    );
    ada.follow_all(&told);
    ada.refused(&["datum", "erase", "nothing"], "not-named");
    ada.refused(&["datum", "add", "y", "member=@nothing"], "not-named");

    let other = ada.add(&["Oat milk"]);
    let two = format!(
        r##"{{"by":"{}","datums":[{{"key":"h","content":"both"}},{{"connects":{{"alias":"#h","of":["{id}"]}}}},{{"connects":{{"alias":"#h","of":["{other}"]}}}}]}}"##,
        ada.me
    );
    ada.done(&["do", &captured(&two)]);
    let refused = ada.refused(&["datum", "show", "both"], "several-named");
    assert_eq!(refused["found"].as_array().unwrap().len(), 2, "R881: {refused}");
    assert!(refused["message"].as_str().unwrap().contains(&other), "R881: {refused}");
    ada.follow_all(&ada.run(&["datum", "show", "both"]));

    // Without a view, an alias cannot be read, also when the store has only one.
    let told = ada.place.run(&["datum", "show", "shop/milk"]);
    assert!(
        told.status == 1 && told.out.contains("cause: no-view"),
        "R881: {}",
        told.out
    );
    ada.follow_all(&told);
    ada.place.run(&["datum", "show", &id]).done();
    ada.place.run(&["datum", "show", "shop/milk", "--view", "chat"]).done();
}

#[test]
fn a_person_is_named_by_identity_alias_or_name() {
    let ada = Ada::new();
    let thread = ada.add(&["Launch"]);
    let added = ada.json(&["fact", "add", &thread, "size=big"]);
    assert_eq!(
        ada.got(added["ids"][0].as_str().unwrap())["recording"]["by"],
        *ada.me,
        "R882, R884"
    );
    ada.refused(&["fact", "add", &thread, "size=big", "--by", "Bob"], "not-named");
    ada.follow_all(&ada.run(&["fact", "add", &thread, "size=big", "--by", "Bob"]));
    ada.refused(&["datum", "show", &thread, "--only", "Bob"], "not-named");
    ada.refused(&["inbox", "--by", "Bob"], "not-named");
    ada.refused(&["datum", "add", "x", "--by", "dna:subject"], "not-a-person");
    ada.done(&["datum", "show", &thread, "--all"]);
    ada.done(&["datum", "show", &thread, "--only", "Ada"]);

    // A name is read after an alias.
    let other = ada.add(&["someone", "--alias", "Ada"]);
    let added = ada.json(&["datum", "add", "y", "--by", "Ada"]);
    let got = ada.json(&["datum", "show", added["keys"]["it"].as_str().unwrap()]);
    assert_eq!(got["by"], *other, "R882");

    // Two people of one name.
    let ada = Ada::new();
    ada.take_in(&["Cy"]);
    let second = format!(
        r##"{{"by":"{}","datums":[{{"key":"p","content":"Cy"}},{{"content":"Cy","connects":{{"subject":"#p","field":"dna:name"}}}},{{"connects":{{"view":"{}","includes":"#p"}}}}]}}"##,
        ada.me,
        ada.json(&["view", "list"])["views"][0]["id"].as_str().unwrap()
    );
    ada.done(&["do", &captured(&second)]);
    let refused = ada.refused(&["datum", "add", "x", "--by", "Cy"], "several-named");
    assert_eq!(refused["found"].as_array().unwrap().len(), 2, "R882: {refused}");

    // Also the only view of a store has to be named (store#R1214).
    let told = ada.place.run(&["inbox", "--by", "Ada"]);
    assert!(
        told.status == 1 && told.out.contains("cause: no-view"),
        "R883: {}",
        told.out
    );
}

#[test]
fn the_environment_names_the_author_and_by_wins() {
    let ada = Ada::new();
    ada.take_in(&["Ben"]);
    let thing = ada.add(&["x", "--by", "Ben"]);
    let by = ada.got(&thing)["recording"]["by"].clone();
    assert_ne!(by, *ada.me, "R884");
    let told = ada.place.run(&["datum", "add", "x"]);
    assert_eq!(told.status, 2, "R884: {}", told.out);
    let told = ada.place.run(&["inbox", "--view", "chat"]);
    assert_eq!(told.status, 2, "R884: {}", told.out);
    // What `do` sends is sent as it was written.
    let told = ada.run(&["do", r#"{"do":"capture","datums":[{"content":1}]}"#]);
    assert!(
        told.status == 1 && told.out.contains("cause: no-author"),
        "R884: {}",
        told.out
    );
}

#[test]
fn a_datum_is_added_with_its_name_and_handles() {
    let ada = Ada::new();
    let out = ada.done(&[
        "datum",
        "add",
        "Twelve",
        "count=12",
        "--alias",
        "n/twelve",
        "--alias",
        "n/a dozen",
    ]);
    assert!(
        out.starts_with("datum: ") && out.contains("point: ") && !out.contains("ids["),
        "R885, R579: {out}"
    );
    ada.follow_all(&ada.run(&["datum", "add", "thing", "--alias", "n/13"]));
    let shown = ada.json(&["fact", "show", "n/a dozen", "dna:name"]);
    assert_eq!(shown["state"][0]["facts"][0]["content"], "Twelve", "R885, R576");
    let got = ada.json(&["fact", "show", "n/twelve", "count"]);
    assert_eq!(got["facts"][0]["value"], 12, "R885, R525");
    let linked = ada.add(&["about", "derived_from=@n/twelve"]);
    let got = ada.json(&["datum", "show", &linked]);
    assert!(
        got["facts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|one| one["links_to"].is_string()),
        "R885: {got}"
    );
    ada.not_understood(&["datum", "add"]);
    ada.not_understood(&["datum", "add", "--connect", "member=n/twelve"]);

    let refused = ada.refused(
        &["datum", "add", "other", "--alias", "n/new", "--alias", "n/twelve"],
        "already-there",
    );
    let message = refused["message"].as_str().unwrap();
    assert!(
        message.contains("n/twelve") && message.contains(got_id(&ada, "n/twelve").as_str()),
        "R886: {message}"
    );
    ada.refused(&["datum", "show", "n/new"], "not-named");
    ada.place
        .run_in("chat", &["datum", "add", "x", "--alias", "n/z", "--by", &ada.me])
        .done();

    for round in 0..3 {
        let alias = format!("n/race{round}");
        let typed = words(&["datum", "add", "one", "--alias", &alias]);
        assert_eq!(ada.at_once(&vec![typed; 6]), 1, "R886");
    }
}

fn got_id(ada: &Ada, named: &str) -> String {
    ada.json(&["datum", "show", named])["datum"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn what_is_included_counts_from_then_on() {
    let ada = Ada::new();
    ada.add(&["helper"]);
    let out = ada.done(&["view", "change", "chat", "--include", "helper"]);
    assert!(
        out.contains("\nincluded[1]{datum,kind}:\n  helper (") && out.contains("point: "),
        "R895, R579: {out}"
    );
    let listed = ada.json(&["view", "list"])["views"][0].clone();
    assert_eq!(listed["includes"].as_array().unwrap().len(), 1, "R1311: {listed}");
    assert!(listed["names"].to_string().contains("helper"), "R1311: {listed}");
    // Whoever records it, it is seen in the view that it is recorded in.
    let thing = ada.add(&["Door"]);
    ada.done(&["fact", "add", &thing, "colour=red", "--by", "helper"]);
    let shown = ada.json(&["fact", "show", &thing, "colour"]);
    assert_eq!(shown["state"][0]["facts"][0]["content"], "red", "R895");

    // An identity or an alias adds that datum.
    let person = ada.add(&["Ben", "--alias", "who/ben"]);
    let added = ada.json(&["view", "change", "chat", "--include", "who/ben"]);
    assert!(added["new"].is_null(), "R895: {added}");
    let other = ada.add(&["Cy"]);
    ada.done(&["view", "change", "chat", "--include", &other]);
    let includes = ada.json(&["view", "list"])["views"][0]["includes"].clone();
    for one in [&person, &other] {
        assert!(
            includes
                .as_array()
                .unwrap()
                .iter()
                .any(|included| included == one.as_str()),
            "R895"
        );
    }

    for there in ["helper", "who/ben", person.as_str(), "Ben", "ben"] {
        ada.refused(&["view", "change", "chat", "--include", there], "already-there");
        ada.follow_all(&ada.run(&["view", "change", "chat", "--include", there]));
    }
    // Whoever changes it need not be included (store#R1204).
    let stranger = ada.add(&["Eve", "--alias", "who/eve"]);
    let dan = ada.add(&["Dan"]);
    ada.done(&["view", "change", "chat", "--include", &dan, "--by", &stranger]);
    ada.refused(&["view", "change", "chat", "--include", ""], "not-a-name");
    ada.refused(&["view", "change", "chat", "--include", "dna:awaits"], "not-a-person");
    ada.refused(&["view", "change", "chat", "--include", "nothing/999"], "another-store");
}

/// The names that a view lists for what it includes.
fn includes(ada: &Ada) -> Vec<Value> {
    ada.json(&["view", "list"])["views"][0]["includes"]
        .as_array()
        .unwrap()
        .clone()
}

#[test]
fn several_are_included_in_one_capture() {
    let ada = Ada::new();
    let held = ada.add(&["Ben", "--alias", "who/ben"]);
    let [cy, dee, eve, flo] = ["Cy", "Dee", "Eve", "Flo"].map(|name| ada.add(&[name]));
    let typed = [
        "view",
        "change",
        "chat",
        "--include",
        "Cy",
        "--include",
        "who/ben",
        "--include",
        "Dee",
    ];
    let added = ada.json(&[&typed[..], &["--include", "Cy", "--include", &held]].concat());
    assert_eq!(added["included"], json!([cy, held, dee]), "R895: each once");
    let now = includes(&ada);
    assert_eq!(now.len(), 3, "R895: {now:?}");
    for one in [&cy, &dee, &held] {
        assert!(now.contains(&json!(one)), "R895: {one} in {now:?}");
    }
    assert_eq!(ada.last(), added["point"], "R895, one capture");
    let out = ada.done(&["view", "change", "chat", "--include", &eve, "--include", &flo]);
    assert!(
        out.contains("\nincluded[2]{datum,kind}:\n  Eve (") && out.contains("Flo ("),
        "{out}"
    );
}

#[test]
fn nothing_is_included_when_one_is_refused() {
    let ada = Ada::new();
    ada.take_in(&["Cy"]);
    ada.add(&["Dee"]);
    let before = includes(&ada);
    // Each refusal is checked to have changed nothing.
    for (refused, cause) in [
        ("Cy", "already-there"),
        ("dna:awaits", "not-a-person"),
        ("", "not-a-name"),
        ("  ", "not-a-name"),
        ("nothing/999", "another-store"),
    ] {
        ada.refused(
            &["view", "change", "chat", "--include", "Dee", "--include", refused],
            cause,
        );
    }
    assert_eq!(includes(&ada), before, "R896");
}

#[test]
fn the_view_to_change_is_the_argument_and_no_variable_stands_in() {
    let ada = Ada::new();
    // `DNA_VIEW` is set, and names no view to change.
    for typed in [
        &["view", "change", "--include", "Cy"][..],
        &["view", "change", "chat"],
        &["view", "change", "chat", "--view", "chat", "--include", "Cy"],
    ] {
        let told = ada.run(typed);
        assert_eq!(told.status, 2, "R895 {typed:?}: {}", told.out);
    }
    ada.refused(&["view", "change", "nothing", "--include", "Cy"], "not-a-view");
    let id = ada.json(&["view", "list"])["views"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    ada.add(&["Cy"]);
    let mut command = ada.command(&["view", "change", &id, "--include", "Cy"]);
    command.env_remove("DNA_VIEW").env("DNA_INSTANCE", "chat");
    Place::told(command).done();
    assert_eq!(includes(&ada).len(), 1, "R895");
}

#[test]
fn a_new_view_takes_a_name_for_a_new_person() {
    let ada = Ada::new();
    // The person who was made by a name is found by it.
    let thing = ada.add(&["x"]);
    assert_eq!(ada.got(&thing)["recording"]["by"], *ada.me, "R897, R882");
    let person = ada.add(&["--alias", "ben-alias"]);
    ada.add(&["Cy"]);
    let new_view = ada.json(&[
        "view",
        "add",
        "team",
        "--by",
        "ben-alias",
        "--include",
        "ben-alias",
        "--include",
        "Cy",
    ]);
    assert_eq!(new_view["by"], *person, "R897");
    ada.done(&["datum", "add", "y", "--by", "Cy", "--view", "team"]);
    // With no view in use, an alias is read in the whole store.
    let new_view = ada.place.json(&["view", "add", "solo", "--by", "ben-alias"]);
    assert_eq!(new_view["by"], *person, "R897");

    // A name that one of any view has is that one, so no second datum of the name is made, with a view in use or none.
    let new_view = ada.json(&["view", "add", "again", "--by", "Ada"]);
    assert_eq!(new_view["by"], *ada.me, "R897");
    assert!(new_view["new"].is_null(), "R989: {new_view}");
    let new_view = ada.place.json(&["view", "add", "apart", "--by", "Ada"]);
    assert_eq!(new_view["by"], *ada.me, "R897");
    assert!(new_view["new"].is_null(), "R989: {new_view}");

    let two = format!(
        r##"{{"by":"{}","datums":[{{"key":"h","content":"both"}},{{"connects":{{"alias":"#h","of":"{}"}}}},{{"connects":{{"alias":"#h","of":"{person}"}}}}]}}"##,
        ada.me, ada.me
    );
    ada.done(&["do", &captured(&two)]);
    ada.refused(&["view", "add", "more", "--by", "both"], "several-named");
}

#[test]
fn an_offered_command_quotes_what_was_typed() {
    let ada = Ada::new();
    let mark = ada.place.folder.path().join("ran");
    let alias = format!("a b'$(touch {})", mark.display());
    let set = ada.add(&["--alias", &alias]);
    let out = ada.run(&["set", "add", &alias, "--name", "one"]);
    ada.follow_all(&out);
    ada.follow_all(&ada.run(&["set", "show", &alias]));
    ada.follow_all(&ada.run(&["datum", "show", &alias]));
    ada.follow_all(&ada.run(&["fact", "add", &alias, "a $(field)=1"]));
    ada.follow_all(&ada.run(&["fact", "add", &alias, "a $(field)=2"]));
    ada.follow_all(&ada.run(&["fact", "show", &alias, "a $(field)", "--history"]));
    assert!(!mark.exists(), "R583");
    assert!(!set.is_empty());
    // The next command names the datum as it was typed.
    let help = ada.run(&["set", "show", &alias]).help();
    assert!(help.iter().any(|one| one.contains("set add 'a b")), "R583: {help:?}");
    // This one offers to take the alias away, so it is followed last.
    ada.follow_all(&ada.run(&["datum", "add", "again", "--alias", &alias]));
}

#[test]
fn every_command_takes_a_name_where_it_takes_a_person_or_a_datum() {
    let ada = Ada::new();
    ada.add(&["why", "--alias", "n/why"]);
    let note = ada.add(&["a note", "--alias", "n/note"]);
    ada.add(&["--alias", "t/one"]);
    let copy = ada.place.folder.path().join("copy.dna");
    ada.done(&["store", "copy", copy.to_str().unwrap(), "--why", "n/why"]);
    ada.done(&["fact", "add", "t/one", "size=big", "--because", "n/why"]);
    let listed = ada.done(&["datum", "show", "n/why"]);
    assert!(
        listed.contains("connected_by[1]{role,datum,about,field,says,by}:\n  because,"),
        "R880, R1046: {listed}"
    );
    // Every role of a datum is in its one row.
    let why = got_id(&ada, "n/why");
    let both = json!({ "by": ada.me, "datums": [{ "content": "y", "connects": { "because": why, "of": why } }] });
    let twice = ada.json(&["do", &captured(&both.to_string())])["ids"][0].clone();
    let asked = json!({ "do": "connecting", "connects": [{ "to": why }], "asked": { "view": "chat" } });
    let listed = ada.done(&["do", &asked.to_string()]);
    let twice = twice.as_str().unwrap();
    let rows: Vec<_> = listed.lines().filter(|row| row.contains(twice)).collect();
    assert!(rows.len() == 1 && rows[0].contains(",because of,y"), "R260: {listed}");
    let erased = ada.json(&["datum", "erase", "n/note", "--field", "dna:name", "--yes"]);
    assert!(
        erased["erased"]
            .as_array()
            .unwrap()
            .iter()
            .all(|one| one != note.as_str()),
        "R880, R1174: only the fact goes: {erased}"
    );
    ada.refused(&["datum", "erase", "n/why", "--by", "Zed"], "not-named");
    ada.done(&["datum", "show", "t/one", "--scope", "n/why", "--scope", "none"]);
    // A long value is cut in a refusal too.
    let long = "x".repeat(600);
    ada.done(&["fact", "add", "t/one", &format!("dna:name={}", long)]);
    let told = ada.run(&["fact", "add", "t/one", "dna:name=y"]);
    assert!(
        told.out.contains("(600 characters, --full shows all)") && !told.out.contains(&long),
        "R582: {}",
        told.out
    );
    let refused = ada.refused(&["fact", "change", "t/one", "dna:name=z"], "several-facts");
    assert!(refused.to_string().contains(&long), "R582");
}
