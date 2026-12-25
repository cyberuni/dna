//! What a text names: a datum, a field, a person. And the datums and viewpoints that are made by name.

use super::{Place, Told, DNA};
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
        let new_view = place.json(&["view", "new", "chat", "--by", "Ada"]);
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
        let typed = [typed, &["--format", "json"]].concat();
        serde_json::from_str(&self.done(&typed)).unwrap()
    }

    /// Makes a datum and gives its identity.
    pub fn add(&self, typed: &[&str]) -> String {
        let added = self.json(&[&["datum", "add"][..], typed].concat());
        added["keys"]["it"].as_str().unwrap().to_owned()
    }

    pub fn last(&self) -> Value {
        self.json(&["store", "show"])["last"]["id"].clone()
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
            .replace("<your-identity>", &self.me);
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
            let next = self.place.follow(&one, &self.me);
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
    let id = ada.add(&["Milk", "--handle", "shop/milk", "--name", "Milk"]);
    for named in [id.as_str(), "shop/milk"] {
        let got = ada.json(&["datum", "get", named]);
        assert_eq!(got["datums"][0]["id"], *id, "R880");
    }
    assert_eq!(
        ada.json(&["datum", "get", "claimed-in"])["datums"][0]["id"],
        "claimed in",
        "R880"
    );
    // A handle that looks like a word is read as the word.
    ada.add(&["x", "--handle", "name"]);
    assert_eq!(ada.json(&["datum", "get", "name"])["datums"][0]["id"], "name", "R880");
    // A handle is read for the present, whatever else the command asks about.
    let tea = ada.add(&["Tea"]);
    let before = ada.last().as_str().unwrap().to_owned();
    let handle = format!(
        r##"{{"by":"{}","datums":[{{"key":"h","content":"shop/tea"}},{{"connects":{{"alias":"#h","of":"{tea}"}}}}]}}"##,
        ada.me
    );
    ada.done(&["datum", "capture", &handle]);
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
    ada.refused(&["datum", "add", "y", "--connect", "member=nothing"], "not-named");

    let other = ada.add(&["Oat milk"]);
    let two = format!(
        r##"{{"by":"{}","datums":[{{"key":"h","content":"both"}},{{"connects":{{"alias":"#h","of":["{id}"]}}}},{{"connects":{{"alias":"#h","of":["{other}"]}}}}]}}"##,
        ada.me
    );
    ada.done(&["datum", "capture", &two]);
    let refused = ada.refused(&["datum", "get", "both"], "several-named");
    assert_eq!(refused["found"].as_array().unwrap().len(), 2, "R881: {refused}");
    assert!(refused["message"].as_str().unwrap().contains(&other), "R881: {refused}");
    ada.follow_all(&ada.run(&["datum", "get", "both"]));

    // Without a view, a handle cannot be read.
    let told = ada.place.run(&["datum", "get", "shop/milk"]);
    assert!(
        told.status == 1 && told.out.contains("cause: no-view"),
        "R881: {}",
        told.out
    );
    ada.follow_all(&told);
    ada.place.run(&["datum", "get", &id]).done();
    ada.place.run(&["datum", "get", "shop/milk", "--view", "chat"]).done();
}

#[test]
fn a_person_is_named_by_identity_handle_or_the_name_of_a_viewpoint() {
    let ada = Ada::new();
    let thread = ada.add(&["--name", "Launch"]);
    let posted = ada.json(&["thread", "post", &thread, "hi"]);
    assert_eq!(posted["by"], *ada.me, "R882, R884");
    ada.refused(&["thread", "post", &thread, "hi", "--by", "Bob"], "no-such-viewpoint");
    ada.follow_all(&ada.run(&["thread", "post", &thread, "hi", "--by", "Bob"]));
    ada.refused(
        &["thread", "post", &thread, "hi", "--awaits", "Bob"],
        "no-such-viewpoint",
    );
    ada.refused(&["datum", "show", &thread, "--viewpoint", "Bob"], "no-such-viewpoint");
    ada.refused(&["inbox", "--by", "Bob"], "no-such-viewpoint");
    ada.refused(&["datum", "add", "x", "--by", "subject"], "not-a-person");
    ada.done(&["datum", "show", &thread, "--viewpoint", "every"]);
    ada.done(&["datum", "show", &thread, "--viewpoint", "Ada"]);

    // A name is read after a handle.
    let other = ada.add(&["someone", "--handle", "Ada"]);
    let added = ada.json(&["datum", "add", "y", "--by", "Ada"]);
    let got = ada.json(&["datum", "get", added["keys"]["it"].as_str().unwrap()]);
    assert_eq!(got["datums"][0]["recording"]["by"], *other, "R882");

    // Two viewpoints of one name.
    let ada = Ada::new();
    ada.done(&["view", "add-viewpoint", "Cy"]);
    let second = format!(
        r##"{{"by":"{}","datums":[{{"key":"p","content":"Cy"}},{{"content":"Cy","connects":{{"subject":"#p","field":"name"}}}},{{"connects":{{"view":"{}","viewpoint":"#p"}}}}]}}"##,
        ada.me,
        ada.json(&["view", "list"])["views"][0]["id"].as_str().unwrap()
    );
    ada.done(&["datum", "capture", &second]);
    let refused = ada.refused(&["datum", "add", "x", "--by", "Cy"], "several-named");
    assert_eq!(refused["found"].as_array().unwrap().len(), 2, "R882: {refused}");

    let told = ada.place.run(&["datum", "add", "x", "--by", "Ada"]);
    assert!(
        told.status == 1 && told.out.contains("cause: no-view"),
        "R883: {}",
        told.out
    );
}

#[test]
fn the_environment_names_the_author_and_by_wins() {
    let ada = Ada::new();
    ada.done(&["view", "add-viewpoint", "Ben"]);
    let thing = ada.add(&["x", "--by", "Ben"]);
    let by = ada.json(&["datum", "get", &thing])["datums"][0]["recording"]["by"].clone();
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
        "12",
        "--name",
        "Twelve",
        "--handle",
        "n/twelve",
        "--handle",
        "n/a dozen",
    ]);
    assert!(
        out.starts_with("datum: ") && out.contains("ids[6]: "),
        "R885, R579: {out}"
    );
    ada.follow_all(&ada.run(&["datum", "add", "--handle", "n/13"]));
    let shown = ada.json(&["datum", "show", "n/a dozen", "--field", "name"]);
    assert_eq!(shown["state"][0]["facts"][0]["content"], "Twelve", "R885, R576");
    let got = ada.json(&["datum", "get", "n/twelve"]);
    assert_eq!(got["datums"][0]["content"], 12, "R885, R525");
    let linked = ada.add(&["--name", "about", "--connect", "derived from=n/twelve"]);
    let got = ada.json(&["datum", "get", &linked]);
    assert!(got["datums"][0]["connects"]["derived from"][0].is_string(), "R885");
    ada.not_understood(&["datum", "add"]);
    ada.not_understood(&["datum", "add", "--connect", "member=n/twelve"]);

    let refused = ada.refused(
        &["datum", "add", "other", "--handle", "n/new", "--handle", "n/twelve"],
        "already-there",
    );
    let message = refused["message"].as_str().unwrap();
    assert!(
        message.contains("n/twelve") && message.contains(got_id(&ada, "n/twelve").as_str()),
        "R886: {message}"
    );
    ada.refused(&["datum", "get", "n/new"], "not-named");
    let told = ada
        .place
        .run(&["datum", "add", "x", "--handle", "n/z", "--by", &ada.me]);
    assert!(
        told.status == 1 && told.out.contains("cause: no-view"),
        "R886: {}",
        told.out
    );

    for round in 0..3 {
        let handle = format!("n/race{round}");
        let typed = words(&["datum", "add", "one", "--handle", &handle]);
        assert_eq!(ada.at_once(&vec![typed; 6]), 1, "R886");
    }
}

fn got_id(ada: &Ada, named: &str) -> String {
    ada.json(&["datum", "get", named])["datums"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn a_viewpoint_is_added_and_then_counts() {
    let ada = Ada::new();
    let out = ada.done(&["view", "add-viewpoint", "helper"]);
    assert!(
        out.starts_with("viewpoint: ") && out.contains("point: "),
        "R895, R579: {out}"
    );
    let listed = ada.done(&["view", "list"]);
    assert!(listed.contains("Ada") && listed.contains("helper"), "R895: {listed}");
    // What the new viewpoint records counts in a question.
    let thing = ada.add(&["--name", "Door"]);
    ada.done(&["fact", "add", &thing, "colour", "red", "--by", "helper"]);
    let shown = ada.json(&["datum", "show", &thing, "--field", "colour"]);
    assert_eq!(shown["state"][0]["facts"][0]["content"], "red", "R895");

    // An identity or a handle adds that datum.
    let person = ada.add(&["--handle", "who/ben", "--name", "Ben"]);
    let added = ada.json(&["view", "add-viewpoint", "who/ben"]);
    assert_eq!(added["keys"], json!({}), "R895");
    let other = ada.add(&["--name", "Cy"]);
    ada.done(&["view", "add-viewpoint", &other]);
    let viewpoints = ada.json(&["view", "list"])["views"][0]["viewpoints"].clone();
    for one in [&person, &other] {
        assert!(
            viewpoints
                .as_array()
                .unwrap()
                .iter()
                .any(|viewpoint| viewpoint == one.as_str()),
            "R895"
        );
    }

    for there in ["helper", "Ada", "who/ben", ada.me.as_str(), "Ben"] {
        ada.refused(&["view", "add-viewpoint", there], "already-there");
        ada.follow_all(&ada.run(&["view", "add-viewpoint", there]));
    }
    let stranger = ada.add(&["--name", "Eve", "--handle", "who/eve"]);
    ada.refused(&["view", "add-viewpoint", "Dan", "--by", &stranger], "not-a-viewpoint");
    ada.refused(&["view", "add-viewpoint", ""], "not-a-name");
    ada.refused(&["view", "add-viewpoint", "awaits"], "not-a-person");
    ada.refused(&["view", "add-viewpoint", "nothing/999"], "another-store");
}

#[test]
fn a_new_view_takes_a_name_for_a_new_person() {
    let ada = Ada::new();
    // The person who was made by a name is found by it.
    let thing = ada.add(&["x"]);
    assert_eq!(
        ada.json(&["datum", "get", &thing])["datums"][0]["recording"]["by"],
        *ada.me,
        "R897, R882"
    );
    let person = ada.add(&["--handle", "ben-handle"]);
    let new_view = ada.json(&[
        "view",
        "new",
        "team",
        "--by",
        "ben-handle",
        "--viewpoint",
        "ben-handle",
        "--viewpoint",
        "Cy",
    ]);
    assert_eq!(new_view["by"], *person, "R897");
    ada.done(&["datum", "add", "y", "--by", "Cy", "--view", "team"]);
    // Without DNA_VIEW, a handle is not read, and the text names a new person.
    let new_view = ada.place.json(&["view", "new", "solo", "--by", "ben-handle"]);
    assert_ne!(new_view["by"], *person, "R897");

    // The names that a store already holds are not looked for: a second new view makes a second person.
    let new_view = ada.json(&["view", "new", "again", "--by", "Ada"]);
    assert_ne!(new_view["by"], *ada.me, "R897");

    let two = format!(
        r##"{{"by":"{}","datums":[{{"key":"h","content":"both"}},{{"connects":{{"alias":"#h","of":"{}"}}}},{{"connects":{{"alias":"#h","of":"{person}"}}}}]}}"##,
        ada.me, ada.me
    );
    ada.done(&["datum", "capture", &two]);
    ada.refused(&["view", "new", "more", "--by", "both"], "several-named");
}

#[test]
fn an_offered_command_quotes_what_was_typed() {
    let ada = Ada::new();
    let mark = ada.place.folder.path().join("ran");
    let handle = format!("a b'$(touch {})", mark.display());
    let set = ada.add(&["--handle", &handle]);
    let out = ada.run(&["set", "add", &handle, "--name", "one"]);
    ada.follow_all(&out);
    ada.follow_all(&ada.run(&["set", "show", &handle]));
    ada.follow_all(&ada.run(&["datum", "show", &handle]));
    ada.follow_all(&ada.run(&["datum", "add", "again", "--handle", &handle]));
    ada.follow_all(&ada.run(&["fact", "add", &handle, "a $(field)", "1"]));
    ada.follow_all(&ada.run(&["fact", "add", &handle, "a $(field)", "2"]));
    ada.follow_all(&ada.run(&["fact", "history", &handle, "a $(field)"]));
    assert!(!mark.exists(), "R583");
    assert!(!set.is_empty());
    // The next command names the datum as it was typed.
    let help = ada.run(&["set", "show", &handle]).help();
    assert!(help.iter().any(|one| one.contains("set add 'a b")), "R583: {help:?}");
}

#[test]
fn every_command_takes_a_name_where_it_takes_a_person_or_a_datum() {
    let ada = Ada::new();
    ada.add(&["why", "--handle", "n/why"]);
    let note = ada.add(&["--handle", "n/note", "--name", "a note"]);
    ada.add(&["--handle", "t/one"]);
    let first = ada.json(&["thread", "post", "t/one", "first", "--claimed-in", "n/why"]);
    let message = first["message"].as_str().unwrap();
    ada.done(&["thread", "post", "t/one", "second", "--answers", message]);
    let copy = ada.place.folder.path().join("copy.dna");
    ada.done(&["store", "copy", copy.to_str().unwrap(), "--why", "n/why"]);
    ada.add(&["x", "--connect", "because=n/why"]);
    let listed = ada.done(&["datum", "connections", "n/why", "--role", "because"]);
    assert!(listed.starts_with("datums["), "R880: {listed}");
    // Every role of a datum is in its one row.
    let twice = ada.add(&["y", "--connect", "because=n/why", "--connect", "of=n/why"]);
    let listed = ada.done(&["datum", "connections", "n/why"]);
    let rows: Vec<_> = listed.lines().filter(|row| row.contains(&twice)).collect();
    assert!(rows.len() == 1 && rows[0].contains(",because of,y"), "R260: {listed}");
    let erased = ada.json(&["datum", "erase", "n/note", "--field", "name"]);
    assert!(
        erased["erased"]
            .as_array()
            .unwrap()
            .iter()
            .any(|one| one == note.as_str()),
        "R880: {erased}"
    );
    ada.refused(&["datum", "erase", "n/why", "--by", "Zed"], "no-such-viewpoint");
    ada.done(&["datum", "show", "t/one", "--scope", "n/why", "--scope", "none"]);
    // A long value is cut in a refusal too.
    let long = "x".repeat(600);
    ada.done(&["fact", "add", "t/one", "name", &long]);
    let told = ada.run(&["fact", "add", "t/one", "name", "y"]);
    assert!(
        told.out.contains("(600 characters, --full shows all)") && !told.out.contains(&long),
        "R582: {}",
        told.out
    );
    let refused = ada.refused(&["fact", "add", "t/one", "name", "y"], "already-there");
    assert!(refused.to_string().contains(&long), "R582");
}
