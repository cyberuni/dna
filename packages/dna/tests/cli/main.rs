//! What the `dna` command prints: groups, forms, refusals, lists, cuts, and the commands it offers next.

use serde_json::{json, Value};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::{
        atomic::{AtomicUsize, Ordering},
        OnceLock,
    },
};

mod alias;
mod answers;
mod case;
mod erased;
mod facts;
mod field_names;
mod fields;
mod forms;
mod included;
mod kept_options;
mod lines;
mod links;
mod list_change;
mod lists;
mod log;
mod misread;
mod names;
mod nothing_lost;
mod offered;
mod paging;
mod prefix;
mod quotes;
mod recorded;
mod recorded_by;
mod removed;
mod renamed;
mod reviewed;
mod search;
mod seen;
mod show;
mod things;
mod unknown;
mod view_names;
mod views;
mod words;

const DNA: &str = env!("CARGO_BIN_EXE_dna");

/// A capture as the request that `request` sends, in the view `chat` when it names none.
fn captured(capture: &(impl AsRef<str> + ?Sized)) -> String {
    let mut request: Value = serde_json::from_str(capture.as_ref()).unwrap();
    request["do"] = "capture".into();
    if request["view"].is_null() {
        request["view"] = "chat".into();
    }
    request.to_string()
}

/// What a refusal says.
fn said(told: &Told) -> &str {
    told.out.lines().next().unwrap()
}

/// The commands that a refusal offers, each without the store and the view that it names.
fn offers(told: &Told) -> Vec<String> {
    let short = |line: String| {
        let after = line
            .split_once(".dna")
            .map_or(line.clone(), |(_, after)| after.to_owned());
        after.trim_start_matches('\'').trim().replace(" --view chat", "")
    };
    told.help().into_iter().map(short).collect()
}

/// A store of its own, with a view, the one who set it up, and a thread.
struct Place {
    folder: tempfile::TempDir,
    /// The view that the environment names, once there is one.
    view: OnceLock<&'static str>,
}

struct Told {
    status: i32,
    out: String,
    err: String,
}

impl Told {
    fn done(self) -> String {
        assert_eq!(self.status, 0, "{} {}", self.out, self.err);
        self.out
    }

    /// The commands that are offered next.
    fn help(&self) -> Vec<String> {
        let lines = self.out.lines().skip_while(|line| !line.starts_with("help["));
        lines.skip(1).map(|line| line.trim().to_owned()).collect()
    }
}

impl Place {
    fn new() -> Self {
        Place {
            folder: tempfile::tempdir().unwrap(),
            view: OnceLock::new(),
        }
    }

    fn store(&self) -> PathBuf {
        self.folder.path().join("a.dna")
    }

    fn set(command: &mut Command, home: &std::path::Path) {
        command.env("HOME", home);
        for name in ["XDG_DATA_HOME", "DNA_STORE", "DNA_VIEW", "DNA_BY", "DNA_FORMAT"] {
            command.env_remove(name);
        }
    }

    fn run(&self, typed: &[&str]) -> Told {
        let mut command = Command::new(DNA);
        Self::set(&mut command, self.folder.path());
        command.envs(self.view.get().map(|view| ("DNA_VIEW", view)));
        command.arg("--store").arg(self.store()).args(typed);
        Self::told(command)
    }

    /// Runs a command where the environment names the view.
    fn run_in(&self, view: &str, typed: &[&str]) -> Told {
        let mut command = Command::new(DNA);
        Self::set(&mut command, self.folder.path());
        command.env("DNA_VIEW", view);
        command.arg("--store").arg(self.store()).args(typed);
        Self::told(command)
    }

    /// Runs a command where the environment says these.
    fn run_with(&self, set: &[(&str, &str)], typed: &[&str]) -> Told {
        let mut command = Command::new(DNA);
        Self::set(&mut command, self.folder.path());
        command.envs(set.iter().copied());
        command.arg("--store").arg(self.store()).args(typed);
        Self::told(command)
    }

    /// Runs a command as it was offered, in a shell, with a value for each placeholder.
    fn follow(&self, offered: &str, me: &str) -> Told {
        self.follow_in("", offered, me)
    }

    /// The same, where the environment names a view, as it does in the shell of who typed the first command.
    fn follow_in(&self, view: &str, offered: &str, me: &str) -> Told {
        if offered.starts_with("export ") || offered == "unset DNA_VIEW" {
            // It sets a variable of the shell, and asks nothing of DNA.
            let mut command = Command::new("sh");
            command.args(["-c", &offered.replace("<view>", "general")]);
            return Self::told(command);
        }
        let typed = offered.strip_prefix("dna ").unwrap();
        let file = self.folder.path().join(format!("copy-{}.dna", typed.len()));
        // Any view that is there stands for the placeholder.
        let any = match typed.contains("<view>") {
            true => self.json(&["view", "list"])["views"][0]["id"].as_str().map(Into::into),
            false => None,
        };
        // What was put on a list before is refused, so each is another one.
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let item = format!("Something-{}", NEXT.fetch_add(1, Ordering::Relaxed));
        let typed = typed
            .replace("<your-identity>", me)
            .replace("<you>", "Somebody")
            .replace("<view>", &any.unwrap_or("general".to_owned()))
            .replace("<text>", "more")
            .replace("<name>", "other")
            .replace("<alias>", "other-alias")
            .replace("<value>", "new")
            .replace("<field>", "colour")
            .replace("<datum>", "Ada")
            .replace("<item>", &item)
            .replace("<words>", "nurse")
            .replace("<file>", &file.display().to_string());
        let mut command = Command::new("sh");
        Self::set(&mut command, self.folder.path());
        command.env("DNA_VIEW", view);
        command.args(["-c", &format!("\"{DNA}\" {typed}")]);
        Self::told(command)
    }

    fn told(mut command: Command) -> Told {
        let output = command.output().unwrap();
        let told = Told {
            status: output.status.code().unwrap(),
            out: String::from_utf8(output.stdout).unwrap(),
            err: String::from_utf8(output.stderr).unwrap(),
        };
        // Every offer of every test passes here.
        field_names::offers_only_names_that_fit(&told);
        told
    }

    fn json(&self, typed: &[&str]) -> Value {
        let typed = [typed, &["--format", "json"]].concat();
        serde_json::from_str(&self.run(&typed).done()).unwrap()
    }

    fn json_in(&self, view: &str, typed: &[&str]) -> Value {
        let typed = [typed, &["--format", "json"]].concat();
        serde_json::from_str(&self.run_in(view, &typed).done()).unwrap()
    }

    fn chat(&self) -> (String, String) {
        let new_view = self.json(&["view", "add", "chat", "--by", "me"]);
        let me = new_view["by"].as_str().unwrap().to_owned();
        self.view.set("chat").unwrap();
        let added = self.json(&["datum", "add", "Launch", "--by", &me]);
        (me, added["ids"][0].as_str().unwrap().to_owned())
    }

    fn post(&self, thread: &str, text: &str, me: &str) -> String {
        let post = serde_json::json!({ "do": "post", "thread": thread, "text": text, "by": me, "view": "chat" });
        let posted = self.json(&["request", &post.to_string()]);
        posted["message"].as_str().unwrap().into()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        for entry in fs::read_dir(self.folder.path()).into_iter().flatten().flatten() {
            if entry.path().extension().is_some_and(|one| one == "door") {
                let door: Value = serde_json::from_slice(&fs::read(entry.path()).unwrap()).unwrap();
                let _ = Command::new("kill").args(["-9", &door["process"].to_string()]).status();
            }
        }
    }
}

const GROUPS: [(&str, &[&str]); 8] = [
    ("store", &["show", "check", "copy"]),
    ("view", &["list", "add", "change", "remove", "show"]),
    ("datum", &["add", "show", "search", "remove", "erase"]),
    ("alias", &["add", "change", "remove", "show", "list"]),
    ("fact", &["add", "change", "correct", "remove", "show"]),
    ("field", &["list", "show", "add", "change"]),
    ("list", &["add", "change", "move", "remove", "show"]),
    ("service", &["start", "stop"]),
];

#[test]
fn commands_are_a_group_and_what_to_do_and_help_shows_one_node() {
    let place = Place::new();
    let top = place.run(&["--help"]).done();
    for hidden in [
        "door",
        "speaks",
        "serve",
        "install-this",
        "answer",
        "thread",
        "change",
        "set",
    ] {
        assert!(!top.contains(&format!("\n  {hidden}")), "R574: {top}");
    }
    for (group, verbs) in GROUPS {
        assert!(top.contains(&format!("\n  {group}")), "R586: {top}");
        let help = place.run(&[group, "--help", "--format", "json"]).done();
        for verb in verbs {
            assert!(help.contains(&format!("\n  {verb}")), "R586: {help}");
            // A verb that is a group too, as `change` is, is listed once, as that group.
            let listed = usize::from(GROUPS.iter().any(|(group, _)| group == verb));
            assert_eq!(top.matches(&format!("\n  {verb} ")).count(), listed, "R586: {top}");
            place.run(&[group, verb, "--help"]).done();
        }
    }
    for old in [
        "about",
        "check",
        "views",
        "new-view",
        "add",
        "capture",
        "get",
        "state",
        "members",
        "connecting",
        "fresh",
        "derived-list",
        "changes",
        "threads",
        "post",
        "recent",
        "erase",
        "edit",
        "copy",
        "drop",
        "help",
        "derived",
    ] {
        let told = place.run(&[old]);
        assert_eq!(told.status, 2, "R574: {old}: {}", told.out);
        assert!(
            told.out.contains(old) && told.out.contains("cause: not-understood"),
            "R583: {}",
            told.out
        );
        assert_eq!(told.help(), ["dna --help"], "R583: {old}");
    }
    for old in [
        ["datum", "state"],
        ["datum", "members"],
        ["datum", "alias"],
        ["fact", "drop"],
    ] {
        let told = place.run(&old);
        assert_eq!(told.status, 2, "R574: {old:?}: {}", told.out);
    }
    let told = place.run(&["datum", "add", "x"]).help();
    assert!(told.last().unwrap().ends_with(" datum add --help"), "R583: {told:?}");
    assert!(!place.store().exists(), "R524");
}

#[test]
fn an_exit_status_and_a_stream_tell_what_happened() {
    let place = Place::new();
    let done = place.run(&["store", "show"]);
    let refused = place.run(&["datum", "show", "nothing/1"]);
    let unknown = place.run(&["datum", "stat"]);
    assert_eq!(
        [done.status, refused.status, unknown.status],
        [0, 1, 2],
        "R523: {}",
        done.out
    );

    assert_eq!(
        refused.out,
        r#"error: "\"nothing/1\" does not exist. It belongs to another store""#.to_owned()
            + "\ncause: another-store\nhelp[1]:\n  dna --store "
            + &place.store().display().to_string()
            + " log --all\n",
        "R587"
    );
    assert!(refused.err.is_empty(), "R587");
    let text = place.run(&["datum", "show", "nothing/1", "--format", "text"]);
    assert!(text.out.contains("cause: another-store") && text.err.is_empty(), "R587");

    for typed in [
        &["datum", "show", "nothing/1"][..],
        &["request", "{"],
        &["datum", "stat"],
    ] {
        let told = place.run(&[typed, &["--format", "json"]].concat());
        assert!(told.out.is_empty(), "R587: {}", told.out);
        let last: Value = serde_json::from_str(told.err.lines().last().unwrap()).unwrap();
        assert!(last["cause"].is_string() && last["message"].is_string(), "R587: {last}");
    }
    // A form that is not known is answered in TOON.
    let told = place.run(&["store", "show", "--format", "yaml"]);
    assert!(
        told.status == 2 && told.out.contains("cause: not-understood"),
        "R575: {}",
        told.out
    );
}

#[test]
fn what_programs_run_keeps_its_form() {
    let place = Place::new();
    for typed in ["door", "speaks"] {
        let out = place.run(&[typed]).done();
        assert_eq!(out.lines().count(), 1, "R573: {out}");
        serde_json::from_str::<Value>(&out).unwrap();
        let told = place.run(&[typed, "--format", "toon"]);
        assert!(told.status == 2 && told.out.is_empty(), "R573: {}", told.out);
        serde_json::from_str::<Value>(&told.err).unwrap();
    }
    for wrong in [
        &["--format", "toon"][..],
        &["--limit", "2"],
        &["--cursor", "x/1"],
        &["--reverse"],
    ] {
        let told = place.run(&[&["log", "--all", "--follow"], wrong].concat());
        assert!(told.status == 2 && told.out.is_empty(), "R1371: {}", told.out);
        let refused = serde_json::from_str::<Value>(&told.err).unwrap();
        assert_eq!(refused["help"][0], "dna log --help", "R1371: {refused}");
    }
}

#[test]
fn a_list_is_a_table_and_one_thing_is_lines() {
    let place = Place::new();
    let (me, thread) = place.chat();
    let message = place.post(&thread, "We launch, on Friday.", &me);

    let members = place.run(&["list", "show", &thread, "--view", "chat"]).done();
    let table = format!("items[1]{{item,name,by}}:\n  {message},\"We launch, on Friday.\",me ({me})\nhelp[2]:\n");
    assert!(members.starts_with(&table), "R577, R578: {members}");
    let text = place
        .run(&["list", "show", &thread, "--view", "chat", "--format", "text"])
        .done();
    assert!(
        text.starts_with("items (1):\n  item") && text.contains("We launch, on Friday."),
        "R577: {text}"
    );

    let threads = r#"{"do":"threads","asked":{"view":"chat"}}"#;
    let threads = place.run(&["request", threads]).done();
    assert!(
        threads.starts_with("threads[1]{id,name,by,recorded_at}:\n"),
        "R578: {threads}"
    );
    let views = place.run(&["view", "list"]).done();
    assert!(
        views.starts_with("views[2]{id,name,included_in,built_in}:\n"),
        "R578: {views}"
    );
    let changes = place.run(&["request", r#"{"do":"recent","most":1}"#]).done();
    assert!(
        changes.starts_with("changes[1]{kind,point,by,count,says}:\n"),
        "R578: {changes}"
    );

    let added = place.run(&["datum", "add", "x", "--by", &me]).done();
    assert!(
        added.starts_with("datum: ") && added.contains("point: ") && !added.contains("ids["),
        "R579: {added}"
    );

    let as_json = place.run(&["store", "show", "--format", "json"]).done();
    let as_json: Value = serde_json::from_str(&as_json).unwrap();
    let sent = place.run(&["request", r#"{"do":"about"}"#, "--format", "json"]).done();
    let mut sent: Value = serde_json::from_str(&sent).unwrap();
    let last = sent["last"].as_object_mut().unwrap();
    let at = last.remove("at").unwrap();
    last.insert("recorded_at".into(), at);
    assert_eq!(as_json, sent, "R576, R1178");
    assert!(as_json.get("help").is_none(), "R576");

    let status = place.run(&["service"]).done();
    assert!(status.contains("running: true"), "R575: {status}");
    let opened = place.run(&["gui", "--no-browser"]).done();
    assert!(opened.starts_with("address: \"http://127.0.0.1:"), "R575: {opened}");
    let sent = place.run(&["request", r#"{"do":"views"}"#]).done();
    assert!(
        sent.starts_with("views[1]{id,name,included_in,built_in}:\n"),
        "R575: {sent}"
    );
}

/// Sets the rule that a field holds one value, as an application does.
fn rule_of(place: &Place, me: &str, view: &str, field: &str) {
    let views = place.json(&["view", "list"]);
    let all = views["views"].as_array().unwrap();
    let id = all.iter().find(|one| one["name"] == view).unwrap()["id"]
        .as_str()
        .unwrap();
    let says = serde_json::json!({ "view": id, "reads": field, "by_rule": "dna:current" });
    let capture = serde_json::json!({ "by": me, "datums": [{ "connects": says }] });
    place.run(&["request", &captured(&capture.to_string())]).done();
}

#[test]
fn a_fact_that_disagrees_is_marked() {
    let place = Place::new();
    let (me, thing) = place.chat();
    let facts = format!(
        r##"{{"by":"{me}","datums":[{{"content":"red","connects":{{"subject":"{thing}","field":"dna:name"}}}},{{"content":"blue","connects":{{"subject":"{thing}","field":"dna:name"}}}}]}}"##
    );
    place.run(&["request", &captured(&facts)]).done();
    // With no rule for the field, DNA cannot know that the two are one value, and says nothing of it.
    let state = place.run(&["datum", "show", &thing, "--view", "chat"]).done();
    assert!(state.contains("\nfacts[2]{field,value,by,fact}:\n"), "R1018: {state}");
    rule_of(&place, &me, "chat", "dna:name");
    let state = place.run(&["datum", "show", &thing, "--view", "chat"]).done();
    assert!(
        state.contains("\nfacts[2]{field,value,by,fact,marks}:\n"),
        "R578: {state}"
    );
    assert_eq!(state.matches("disagree").count(), 2, "R578: {state}");
}

#[test]
fn an_empty_list_says_so_in_words() {
    let place = Place::new();
    let (me, _) = place.chat();
    place
        .run(&["list", "add", "Todo", "--by", &me, "--view", "chat"])
        .done();
    for (typed, said) in [
        (
            &["request", r#"{"do":"threads","asked":{"view":"chat"}}"#][..],
            "threads: 0 threads in the view chat".to_owned(),
        ),
        (
            &["list", "show", "Todo", "--view", "chat"],
            "items: 0 items on Todo".into(),
        ),
        (
            &["datum", "search", "--stale", "--view", "chat"],
            "found: nothing is stale".into(),
        ),
        (
            &["datum", "search", "zzz", "--view", "chat"],
            "found: \"0 things or notes fit: zzz\"".into(),
        ),
        (&["store", "check"], "problems: 0 problems".into()),
        (
            &[
                "request",
                &captured(&format!(r#"{{"by":"{me}","datums":[{{"content":1}}]}}"#)),
            ],
            "keys: 0 keys".into(),
        ),
    ] {
        let out = place.run(typed).done();
        assert!(out.lines().any(|line| line == said), "R580: {said}: {out}");
    }
    let empty = Place::new();
    assert!(
        empty
            .run(&["request", r#"{"do":"changes"}"#])
            .done()
            .starts_with("changes: 0 changes after beginning\n"),
        "R580"
    );
}

/// The identities in the first column of a table.
fn ids(out: &str) -> Vec<String> {
    let rows = out.lines().skip_while(|line| !line.contains("]{"));
    let rows = rows.skip(1).take_while(|line| line.starts_with("  "));
    rows.map(|row| row.trim().split(',').next().unwrap().to_owned())
        .collect()
}

#[test]
fn a_long_list_stops_at_30_and_goes_on_with_nothing_left_out() {
    let place = Place::new();
    let (me, thread) = place.chat();
    let messages: Vec<String> = (0..35).map(|at| place.post(&thread, &format!("m{at}"), &me)).collect();

    let first = place.run(&["list", "show", &thread, "--view", "chat"]);
    assert!(
        first.out.starts_with("items_count: 35\nitems[30]") && first.out.contains("\nmore: true\n"),
        "R581: {}",
        first.out
    );
    let next = first.help().into_iter().find(|one| one.contains("--cursor")).unwrap();
    let rest = place.follow(&next, &me).done();
    assert_eq!([ids(&first.out), ids(&rest)].concat(), messages, "R581");
    assert!(!rest.contains("more: true"), "R581: {rest}");
    let all = place
        .run(&["list", "show", &thread, "--view", "chat", "--limit", "all"])
        .done();
    assert!(all.starts_with("items[35]"), "R582");

    let every: Value = place.json(&["log", "--all", "--limit", "all"]);
    let every: Vec<Value> = every["steps"].as_array().unwrap().clone();
    let row = |one: &Value| format!("{},{}", one["did"].as_str().unwrap(), one["point"].as_str().unwrap());
    let rows = |out: &str| {
        let rows = out.lines().skip(1).take_while(|line| line.starts_with("  "));
        let ends = |row: &str| {
            let parts: Vec<_> = row.split(',').collect();
            format!("{},{}", parts[2], parts[parts.len() - 1])
        };
        rows.map(ends).collect::<Vec<_>>()
    };
    for way in [&[][..], &["--reverse"]] {
        let first = place.run(&[&["log", "--all"], way].concat());
        assert!(
            first.out.starts_with("steps[30]") && first.out.contains("\nmore: true\n"),
            "R581"
        );
        let mut told = rows(&first.out);
        let mut page = first;
        while let Some(next) = page.help().into_iter().find(|one| one.contains("--cursor")) {
            page = place.follow(&next, &me);
            told.extend(rows(&page.out));
        }
        if !way.is_empty() {
            told.reverse();
        }
        assert_eq!(told, every.iter().map(row).collect::<Vec<_>>(), "R581, R1375");
    }
    let exact = place.run(&["log", "--all", "--limit", &every.len().to_string()]);
    assert!(!exact.out.contains("more: true"), "R580: {}", exact.out);

    for at in 0..31 {
        let thing = place.json(&["datum", "add", &format!("t{at}"), "--by", &me])["ids"][0]
            .as_str()
            .unwrap()
            .to_owned();
        place.post(&thing, "hello", &me);
    }
    let sent = place
        .run(&["request", r#"{"do":"threads","asked":{"view":"chat"}}"#])
        .done();
    assert!(sent.starts_with("threads[32]"), "R575: {sent}");
}

#[test]
fn a_long_text_is_cut_and_says_so() {
    let place = Place::new();
    let (me, thread) = place.chat();
    let long = "é".repeat(600);
    place.post(&thread, &long, &me);
    let cut = place.run(&["list", "show", &thread, "--view", "chat"]);
    let next = cut
        .help()
        .into_iter()
        .find(|one| one.contains("--no-truncate"))
        .unwrap();
    let cut = cut.done();
    let said = format!("{}… (600 characters)", "é".repeat(500));
    assert!(cut.contains(&said) && !cut.contains(&"é".repeat(501)), "R582: {cut}");
    let full = place.follow(&next, &me).done();
    assert!(full.contains(&long), "R582");
    let json = place.run(&["log", "--all", "--format", "json"]).done();
    assert!(json.contains(&long), "R582");
}

#[test]
fn a_group_alone_shows_data_and_its_own_commands() {
    let place = Place::new();
    let (me, thread) = place.chat();
    place.post(&thread, "hello", &me);
    for group in ["store", "view", "datum", "fact", "list"] {
        let told = place.run(&[group]);
        assert_eq!(told.status, 0, "R584: {group}: {}", told.out);
        for offered in told.help() {
            let is_the_log = group == "fact" && offered.contains(" log ");
            assert!(
                is_the_log || offered.contains(&format!(" {group} ")),
                "R584: {group}: {offered}"
            );
        }
    }
    let service = place.run(&["service"]).done();
    assert!(service.contains("running: true"), "R584: {service}");
    assert!(place.run(&["datum"]).out.starts_with("datums["), "R584");
}

#[test]
fn dna_alone_shows_what_the_store_holds() {
    let place = Place::new();
    let (me, thread) = place.chat();
    place.post(&thread, "hello", &me);
    let points = place.json(&["store", "show"])["last"]["id"].clone();
    let home = place.run(&[]).done();
    for part in [
        "dna: ",
        "about: ",
        "file: ",
        "last:\n",
        "view: chat (",
        "views[2]",
        "steps[5]",
        "help[",
    ] {
        assert!(home.contains(part), "R588: {part}: {home}");
    }
    assert!(home.contains(&place.store().display().to_string()), "R588");
    let as_json = place.json(&[]);
    assert!(
        as_json["store"].is_object() && as_json["views"].is_object() && as_json["steps"].is_object(),
        "R588"
    );
    assert_eq!(place.json(&["store", "show"])["last"]["id"], points, "R588");
}

#[test]
fn what_somebody_wrote_never_runs_in_an_offered_command() {
    let place = Place::new();
    let (me, _) = place.chat();
    let mark = place.folder.path().join("ran");
    let name = format!("<$(touch${{IFS}}{})>", mark.display());
    let new_view = place.run(&["view", "add", &name, "--by", &me]);
    let listed = place.run(&["view", "list"]);
    for offered in [new_view.help(), listed.help(), place.run(&["list"]).help()].concat() {
        place.follow(&offered, &me);
    }
    assert!(!mark.exists(), "R583");
}

#[test]
fn what_a_request_sent_goes_on_with_a_request() {
    let place = Place::new();
    let (me, thread) = place.chat();
    place.post(&thread, "hello", &me);
    let other = place.json(&["datum", "add", "t", "--by", &me])["ids"][0]
        .as_str()
        .unwrap()
        .to_owned();
    place.post(&other, "x", &me);
    for request in [
        r#"{"do":"recent","most":1}"#,
        r#"{"do":"changes","most":1}"#,
        r#"{"do":"threads","most":1,"asked":{"view":"chat"}}"#,
    ] {
        let offered = place.run(&["request", request]).help();
        assert!(
            offered.iter().any(|one| one.contains(" request '")),
            "R581: {offered:?}"
        );
        for offered in offered {
            assert_eq!(place.follow(&offered, &me).status, 0, "R583: {offered}");
        }
    }
}

#[test]
fn what_a_datum_says_is_marked_and_counted_whole() {
    let place = Place::new();
    let (me, thread) = place.chat();
    let message = place.post(&thread, &"a".repeat(600), &me);
    let recent = place.run(&["request", r#"{"do":"recent","most":1}"#]).done();
    assert!(!recent.contains("(540 characters"), "R582: {recent}");
    // A second included person gives the message another text.
    let added = place.json(&["datum", "add", "Ben", "--by", &me, "--view", "chat"]);
    let ben = added["keys"]["it"].as_str().unwrap().to_owned();
    place
        .run(&["view", "add", "both", "--by", &me, "--include", &me, "--include", &ben])
        .done();
    let other = format!(
        r##"{{"by":"{ben}","datums":[{{"content":"other","connects":{{"subject":"{message}","field":"dna:text"}}}}]}}"##
    );
    place.run(&["request", &captured(&other)]).done();
    rule_of(&place, &me, "both", "dna:text");
    let got = place.run(&["datum", "show", &message, "--view", "both"]).done();
    assert!(
        got.matches(",disagree").count() == 2
            && got.contains("(600 characters")
            && got.contains("\n  \"dna:text\",other,"),
        "R578: {got}"
    );
}

#[test]
fn every_command_that_is_offered_is_done() {
    // A store that holds nobody offers nothing that needs somebody.
    for typed in [&[][..], &["store"], &["datum"], &["fact"], &["list"]] {
        let empty = Place::new();
        for offered in empty.run(typed).help() {
            assert_eq!(empty.follow(&offered, "nobody").status, 0, "R583: {offered}");
        }
    }
    let place = Place::new();
    let (me, thread) = place.chat();
    let message = place.post(&thread, "hello", &me);
    place
        .run(&["datum", "add", "summary", "--derived-from", &message, "--by", &me])
        .done();
    let asked: &[&[&str]] = &[
        &[],
        &["store"],
        &["view"],
        &["datum"],
        &["fact"],
        &["change"],
        &["log", "--all"],
        &["log", "--view", "chat"],
        &["log", &thread, "--view", "chat"],
        &["list"],
        &["answer", "--view", "chat"],
        &["datum", "search", "summary", "--view", "chat"],
        &["datum", "search", "--stale", "--view", "chat"],
        &["datum", "search", "--derived-from", &message, "--view", "chat"],
        &["store", "show"],
        &["view", "list"],
        &["view", "add", "second one", "--by", &me],
        &["datum", "add", "y", "--by", &me],
        &["list", "show", &thread, "--view", "chat"],
        &["datum", "show", &thread, "--view", "chat"],
        &["datum", "show", &thread, "--view", "chat", "--history"],
        &["list", "show", &thread, "--view", "chat"],
        &["datum", "show", &message, "--view", "chat"],
        &["datum", "show", &message, "--view", "chat"],
        &["datum", "search", "none", "--view", "chat"],
        &["answer", "list", "--view", "chat"],
        &["change", "list"],
        &["change", "recent"],
        &["datum", "show", "nothing/1"],
        &["list", "show", &thread, "--view", "nobody"],
    ];
    for typed in asked {
        let offered = place.run(typed).help();
        for one in offered {
            let told = place.follow(&one, &me);
            assert_eq!(
                told.status, 0,
                "R583: {typed:?} offered {one}: {}{}",
                told.out, told.err
            );
        }
    }
    // More than is shown, in a view that only the environment names.
    let facts: Vec<Value> = (0..32)
        .flat_map(|n| {
            let member = json!({ "content": n, "connects": { "member": format!("#thing{n}"), "set": thread } });
            let fact =
                json!({ "content": n, "connects": { "subject": thread, "field": "dna:text", "added_beside": "dna:text" } });
            [
                json!({ "key": format!("thing{n}"), "content": format!("many {n}") }),
                member,
                fact,
            ]
        })
        .collect();
    let many = json!({ "do": "capture", "view": "chat", "by": me, "datums": facts });
    place.run(&["request", &many.to_string()]).done();
    let asked: &[&[&str]] = &[
        &["fact", "show", &thread],
        &["fact", "show", &thread, "--history"],
        &["fact", "show", "--", &thread],
        &["datum", "show", &thread],
        &["datum", "search", "many"],
        &["list", "show", &thread],
    ];
    for typed in asked {
        let told = place.run_in("chat", typed);
        let offered = told.help();
        assert!(
            offered
                .iter()
                .any(|one| one.contains("--limit all") || one.contains("--cursor")),
            "R581: {}",
            told.out
        );
        for one in offered {
            assert!(one.contains(" --view chat"), "R583: {typed:?} offered {one}");
            let told = place.follow(&one, &me);
            assert_eq!(
                told.status, 0,
                "R583: {typed:?} offered {one}: {}{}",
                told.out, told.err
            );
        }
    }
}

#[test]
fn help_lists_what_is_used_every_day_first_and_keeps_erase_short() {
    let place = Place::new();
    let help = place.run(&["--help"]).done();
    let at = |name: &str| help.find(&format!("\n  {name} ")).unwrap_or_else(|| panic!("{help}"));
    let listed = [
        "datum", "fact", "list", "log", "view", "gui", "store", "update", "service", "mcp", "request",
    ]
    .map(at);
    assert!(listed.is_sorted(), "{help}");
    let help = place.run(&["datum", "--help"]).done();
    let line = help
        .lines()
        .find(|line| line.trim_start().starts_with("erase "))
        .unwrap();
    assert!(line.ends_with("Erase all about a datum for good"), "{line}");
    let whole = place.run(&["datum", "erase", "--help"]).done();
    assert!(whole.contains("--field dna:text"), "{whole}");
}
