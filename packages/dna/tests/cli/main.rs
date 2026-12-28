//! What the `dna` command prints: groups, forms, refusals, lists, cuts, and the commands it offers next.

use serde_json::{json, Value};
use std::{fs, path::PathBuf, process::Command, sync::OnceLock};

mod alias;
mod answers;
mod case;
mod erased;
mod facts;
mod field_names;
mod inbox;
mod included;
mod lines;
mod links;
mod names;
mod nothing_lost;
mod offered;
mod prefix;
mod recorded;
mod removed;
mod renamed;
mod reviewed;
mod search;
mod seen;
mod sets;
mod show;
mod things;
mod view_names;
mod views;
mod words;

const DNA: &str = env!("CARGO_BIN_EXE_dna");

/// A capture as the request that `do` sends, in the view `chat` when it names none.
fn captured(capture: &(impl AsRef<str> + ?Sized)) -> String {
    let mut request: Value = serde_json::from_str(capture.as_ref()).unwrap();
    request["do"] = "capture".into();
    if request["view"].is_null() {
        request["view"] = "chat".into();
    }
    request.to_string()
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
        for name in ["XDG_DATA_HOME", "DNA_STORE", "DNA_VIEW", "DNA_BY"] {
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
        let posted = self.json(&["thread", "post", thread, text, "--by", me]);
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

const GROUPS: [(&str, &[&str]); 9] = [
    ("store", &["show", "check", "copy"]),
    ("view", &["list", "add", "change", "remove", "show"]),
    ("datum", &["add", "show", "search", "remove", "erase"]),
    ("alias", &["add", "change", "remove", "show", "list"]),
    ("fact", &["add", "change", "correct", "remove", "show"]),
    ("set", &["show", "add", "move"]),
    ("thread", &["list", "read", "post"]),
    ("change", &["list", "recent"]),
    ("service", &["status", "start", "stop", "restart"]),
];

#[test]
fn commands_are_a_group_and_what_to_do_and_help_shows_one_node() {
    let place = Place::new();
    let top = place.run(&["--help"]).done();
    for hidden in ["door", "speaks", "serve", "install-this", "answer"] {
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
    assert_eq!([done.status, refused.status, unknown.status], [0, 1, 2], "R523");

    assert_eq!(
        refused.out,
        r#"error: "\"nothing/1\" does not exist. It belongs to another store""#.to_owned()
            + "\ncause: another-store\nhelp[1]:\n  dna --store "
            + &place.store().display().to_string()
            + " change recent\n",
        "R587"
    );
    assert!(refused.err.is_empty(), "R587");
    let text = place.run(&["datum", "show", "nothing/1", "--format", "text"]);
    assert!(text.out.contains("cause: another-store") && text.err.is_empty(), "R587");

    for typed in [&["datum", "show", "nothing/1"][..], &["do", "{"], &["datum", "stat"]] {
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
    let told = place.run(&["change", "list", "--follow", "--format", "text"]);
    assert!(told.status == 2 && told.out.is_empty(), "R573: {}", told.out);
}

#[test]
fn a_list_is_a_table_and_one_thing_is_lines() {
    let place = Place::new();
    let (me, thread) = place.chat();
    let message = place.post(&thread, "We launch, on Friday.", &me);

    let members = place.run(&["thread", "read", &thread, "--view", "chat"]).done();
    let table =
        format!("members[1]{{id,by,\"dna:text\"}}:\n  {message},me ({me}),\"We launch, on Friday.\"\nhelp[2]:\n");
    assert!(members.starts_with(&table), "R577, R578: {members}");
    let text = place
        .run(&["set", "show", &thread, "--view", "chat", "--format", "text"])
        .done();
    assert!(
        text.starts_with("members (1):\n  id") && text.contains("We launch, on Friday."),
        "R577: {text}"
    );

    let threads = place.run(&["thread", "list", "--view", "chat"]).done();
    assert!(
        threads.starts_with("threads[1]{id,name,by,recorded_at}:\n"),
        "R578: {threads}"
    );
    let views = place.run(&["view", "list"]).done();
    assert!(
        views.starts_with("views[2]{id,name,included_in,built_in}:\n"),
        "R578: {views}"
    );
    let changes = place.run(&["change", "recent", "--most", "1"]).done();
    assert!(
        changes.starts_with("changes[1]{kind,point,by,count,says}:\n"),
        "R578: {changes}"
    );
    let full = place.run(&["set", "show", &thread, "--view", "chat", "--full"]).done();
    for part in ["membership:", "recording:", "types[", "names:"] {
        assert!(full.contains(part), "R578: {part}: {full}");
    }

    let posted = place.run(&["thread", "post", &thread, "again", "--by", &me]).done();
    for part in ["message: ", "by: ", "point: ", "recorded_at: "] {
        assert!(posted.contains(part), "R579: {posted}");
    }
    let added = place.run(&["datum", "add", "x", "--by", &me]).done();
    assert!(
        added.starts_with("datum: ") && added.contains("point: ") && !added.contains("ids["),
        "R579: {added}"
    );

    let as_json = place.run(&["store", "show", "--format", "json"]).done();
    let as_json: Value = serde_json::from_str(&as_json).unwrap();
    let sent = place.run(&["do", r#"{"do":"about"}"#, "--format", "json"]).done();
    let mut sent: Value = serde_json::from_str(&sent).unwrap();
    let last = sent["last"].as_object_mut().unwrap();
    let at = last.remove("at").unwrap();
    last.insert("recorded_at".into(), at);
    assert_eq!(as_json, sent, "R576, R1178");
    assert!(as_json.get("help").is_none(), "R576");

    let status = place.run(&["service", "status"]).done();
    assert!(status.contains("running: true"), "R575: {status}");
    let opened = place.run(&["open", "--no-browser"]).done();
    assert!(opened.starts_with("address: http://127.0.0.1:"), "R575: {opened}");
    let sent = place.run(&["do", r#"{"do":"views"}"#]).done();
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
    place.run(&["do", &captured(&capture.to_string())]).done();
}

#[test]
fn a_fact_that_disagrees_is_marked() {
    let place = Place::new();
    let (me, thing) = place.chat();
    let facts = format!(
        r##"{{"by":"{me}","datums":[{{"content":"red","connects":{{"subject":"{thing}","field":"dna:name"}}}},{{"content":"blue","connects":{{"subject":"{thing}","field":"dna:name"}}}}]}}"##
    );
    place.run(&["do", &captured(&facts)]).done();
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
    let (me, thing) = place.chat();
    for (typed, said) in [
        (
            &["thread", "list", "--view", "chat"][..],
            "threads: 0 threads in the view chat".to_owned(),
        ),
        (
            &["set", "show", &thing, "--view", "chat"],
            format!("members: 0 members of {thing}"),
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
                "do",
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
            .run(&["change", "list"])
            .done()
            .starts_with("changes: 0 changes after beginning\n"),
        "R580"
    );
}

/// The identities in the first column of a table.
fn ids(out: &str) -> Vec<String> {
    let rows = out.lines().skip(1).take_while(|line| line.starts_with("  "));
    rows.map(|row| row.trim().split(',').next().unwrap().to_owned())
        .collect()
}

#[test]
fn a_long_list_stops_at_30_and_goes_on_with_nothing_left_out() {
    let place = Place::new();
    let (me, thread) = place.chat();
    let messages: Vec<String> = (0..35).map(|at| place.post(&thread, &format!("m{at}"), &me)).collect();

    let first = place.run(&["set", "show", &thread, "--view", "chat"]);
    assert!(
        first.out.starts_with("members[30]") && first.out.contains("\nmore: true\n"),
        "R581: {}",
        first.out
    );
    let next = first.help().into_iter().find(|one| one.contains("--part")).unwrap();
    let rest = place.follow(&next, &me).done();
    assert_eq!([ids(&first.out), ids(&rest)].concat(), messages, "R581");
    assert!(!rest.contains("more: true"), "R581: {rest}");
    let all = place.run(&["set", "show", &thread, "--view", "chat", "--full"]).done();
    assert!(all.starts_with("members[35]"), "R582");

    let points = |out: &str| {
        let rows = out.lines().skip(1).take_while(|line| line.starts_with("  "));
        rows.map(|row| row.split(',').nth(1).unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let every: Value = place.json(&["change", "list"]);
    let every: Vec<String> = every["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["point"].as_str().unwrap().into())
        .collect();
    let first = place.run(&["change", "list"]);
    assert!(
        first.out.starts_with("changes[30]") && first.out.contains("\nmore: true\n"),
        "R581"
    );
    let next = first.help().into_iter().find(|one| one.contains("--after")).unwrap();
    let rest = place.follow(&next, &me).done();
    assert_eq!([points(&first.out), points(&rest)].concat(), every, "R581");
    let exact = place.run(&["change", "list", "--most", &every.len().to_string()]);
    assert!(!exact.out.contains("more: true"), "R580: {}", exact.out);

    let newest = place.run(&["change", "recent"]);
    let next = newest.help().into_iter().find(|one| one.contains("--before")).unwrap();
    let older = place.follow(&next, &me).done();
    let mut backwards = [points(&newest.out), points(&older)].concat();
    backwards.reverse();
    assert_eq!(backwards, every, "R581");

    for at in 0..31 {
        let thing = place.json(&["datum", "add", &format!("t{at}"), "--by", &me])["ids"][0]
            .as_str()
            .unwrap()
            .to_owned();
        place.post(&thing, "hello", &me);
    }
    let threads = place.run(&["thread", "list", "--view", "chat"]);
    assert!(threads.out.starts_with("threads[30]"), "R581: {}", threads.out);
    let next = threads.help().into_iter().find(|one| one.contains("--most")).unwrap();
    assert!(place.follow(&next, &me).done().starts_with("threads[32]"), "R581");
    let sent = place.run(&["do", r#"{"do":"threads","asked":{"view":"chat"}}"#]).done();
    assert!(sent.starts_with("threads[32]"), "R575: {sent}");
}

#[test]
fn a_long_text_is_cut_and_says_so() {
    let place = Place::new();
    let (me, thread) = place.chat();
    let long = "é".repeat(600);
    place.post(&thread, &long, &me);
    let cut = place.run(&["set", "show", &thread, "--view", "chat"]).done();
    let said = format!("{}… (600 characters, --full shows all)", "é".repeat(500));
    assert!(cut.contains(&said) && !cut.contains(&"é".repeat(501)), "R582: {cut}");
    let full = place.run(&["set", "show", &thread, "--view", "chat", "--full"]).done();
    assert!(full.contains(&long), "R582");
    let json = place.run(&["change", "list", "--format", "json"]).done();
    assert!(json.contains(&long), "R582");
}

#[test]
fn a_group_alone_shows_data_and_its_own_commands() {
    let place = Place::new();
    let (me, thread) = place.chat();
    place.post(&thread, "hello", &me);
    for group in ["store", "view", "datum", "fact", "set", "change", "thread"] {
        let view: &[&str] = match group {
            "thread" => &["--view", "chat"],
            _ => &[],
        };
        let told = place.run(&[&[group][..], view].concat());
        assert_eq!(told.status, 0, "R584: {group}: {}", told.out);
        for offered in told.help() {
            assert!(offered.contains(&format!(" {group} ")), "R584: {group}: {offered}");
        }
    }
    let service = place.run(&["service"]).done();
    assert!(service.contains("running: true"), "R584: {service}");
    // Without a view in use, the views are offered, also the only one.
    assert!(place.run(&["thread"]).out.starts_with("threads[1]"), "R585");
    assert!(place.run_in("", &["thread"]).out.starts_with("views[1]"), "R585");
    place.run(&["view", "add", "second", "--by", &me]).done();
    let told = place.run_in("", &["thread"]);
    assert!(
        told.status == 0 && told.out.starts_with("views[2]"),
        "R585: {}",
        told.out
    );
    assert!(told.help()[0].ends_with("thread --view <view>"), "R585: {}", told.out);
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
        "changes[",
        "help[",
    ] {
        assert!(home.contains(part), "R588: {part}: {home}");
    }
    assert!(home.contains(&place.store().display().to_string()), "R588");
    let as_json = place.json(&[]);
    assert!(
        as_json["store"].is_object() && as_json["views"].is_object() && as_json["changes"].is_object(),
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
    for offered in [new_view.help(), listed.help(), place.run(&["thread"]).help()].concat() {
        place.follow(&offered, &me);
    }
    assert!(!mark.exists(), "R583");
}

#[test]
fn what_do_sent_goes_on_with_do() {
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
        let offered = place.run(&["do", request]).help();
        assert!(offered.iter().any(|one| one.contains(" do '")), "R581: {offered:?}");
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
    let recent = place.run(&["change", "recent", "--most", "1"]).done();
    assert!(!recent.contains("(540 characters"), "R582: {recent}");
    // A second included person gives the message another text.
    let added = place.json(&["view", "change", "chat", "--include", "Ben", "--by", &me]);
    let ben = added["new"][0].as_str().unwrap().to_owned();
    place
        .run(&["view", "add", "both", "--by", &me, "--include", &me, "--include", &ben])
        .done();
    let other = format!(
        r##"{{"by":"{ben}","datums":[{{"content":"other","connects":{{"subject":"{message}","field":"dna:text"}}}}]}}"##
    );
    place.run(&["do", &captured(&other)]).done();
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
    for typed in [&[][..], &["store"], &["datum"], &["fact"], &["set"]] {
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
        &["set"],
        &["thread"],
        &["answer", "--view", "chat"],
        &["datum", "search", "summary", "--view", "chat"],
        &["datum", "search", "--stale", "--view", "chat"],
        &["datum", "search", "--derived-from", &message, "--view", "chat"],
        &["thread", "--view", "chat"],
        &["store", "show"],
        &["view", "list"],
        &["view", "add", "second one", "--by", &me],
        &["datum", "add", "y", "--by", &me],
        &["thread", "list", "--view", "chat"],
        &["thread", "post", &thread, "again", "--by", &me],
        &["set", "show", &thread, "--view", "chat"],
        &["datum", "show", &thread, "--view", "chat"],
        &["datum", "show", &thread, "--view", "chat", "--history"],
        &["thread", "read", &thread, "--view", "chat"],
        &["set", "show", &thread, "--view", "chat"],
        &["datum", "show", &message, "--view", "chat"],
        &["datum", "show", &message, "--view", "chat"],
        &["datum", "search", "none", "--view", "chat"],
        &["answer", "list", "--view", "chat"],
        &["change", "list"],
        &["change", "recent"],
        &["datum", "show", "nothing/1"],
        &["thread", "list"],
        &["thread", "list", "--view", "nobody"],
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
    place.run(&["do", &many.to_string()]).done();
    let asked: &[&[&str]] = &[
        &["fact", "show", &thread],
        &["fact", "show", &thread, "--history"],
        &["fact", "show", "--", &thread],
        &["datum", "show", &thread],
        &["datum", "search", "many"],
        &["set", "show", &thread],
    ];
    for typed in asked {
        let told = place.run_in("chat", typed);
        let offered = told.help();
        assert!(
            offered
                .iter()
                .any(|one| one.contains("--full") || one.contains("--part")),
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
        "datum", "fact", "set", "thread", "inbox", "change", "open", "view", "store", "mcp", "do", "service", "update",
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
