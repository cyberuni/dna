//! The `dna` command as people and programs use it: many processes, one store.

use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    path::PathBuf,
    process::{Child, Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

struct Place {
    folder: tempfile::TempDir,
}

impl Place {
    fn new() -> Self {
        Place {
            folder: tempfile::tempdir().unwrap(),
        }
    }

    fn store(&self) -> PathBuf {
        self.folder.path().join("a.dna")
    }

    fn command(&self, typed: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_dna"));
        command
            .env_remove("DNA_INSTANCE")
            .arg("--store")
            .arg(self.store())
            .args(typed);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    fn dna(&self, typed: &[&str]) -> Result<Value, Value> {
        told(&self.command(typed).output().unwrap())
    }

    /// Sets up an instance, and gives the identity of the person who did.
    fn me(&self) -> String {
        self.dna(&["set-up", "chat", "--by", "me"]).unwrap()["by"]
            .as_str()
            .unwrap()
            .into()
    }

    fn door(&self) -> Value {
        serde_json::from_slice(&fs::read(self.folder.path().join("a.dna.door")).unwrap()).unwrap()
    }

    /// Stops the service this test started, as abruptly as a crash.
    fn kill(&self) {
        let process = self.door()["process"].to_string();
        assert!(Command::new("kill").args(["-9", &process]).status().unwrap().success());
    }

    fn texts(&self) -> Vec<String> {
        let changes = self.dna(&["changes"]).unwrap();
        let datums = changes["changes"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|one| one["datums"].as_array().unwrap());
        datums
            .filter_map(|datum| datum["content"].as_str().map(String::from))
            .collect()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        if self.folder.path().join("a.dna.door").exists() {
            let _ = Command::new("kill")
                .args(["-9", &self.door()["process"].to_string()])
                .stderr(Stdio::null())
                .status();
        }
    }
}

fn told(output: &Output) -> Result<Value, Value> {
    let read = |bytes: &[u8]| serde_json::from_slice(bytes).unwrap_or_else(|_| panic!("{output:?}"));
    if output.status.success() {
        Ok(read(&output.stdout))
    } else {
        Err(read(&output.stderr))
    }
}

fn cause(told: Result<Value, Value>) -> String {
    told.unwrap_err()["cause"].as_str().unwrap().into()
}

/// R1, R2.
#[test]
fn commands_that_race_to_start_the_service_reach_the_same_one() {
    let place = Place::new();
    let running: Vec<Child> = (0..32).map(|_| place.command(&["about"]).spawn().unwrap()).collect();
    let stores: BTreeSet<String> = running
        .into_iter()
        .map(|one| told(&one.wait_with_output().unwrap()).unwrap()["store"].to_string())
        .collect();
    assert_eq!(stores.len(), 1);

    let place = Place::new();
    let names: BTreeSet<String> = (0..32).map(|at| format!("work {at}")).collect();
    let running: Vec<Child> = names
        .iter()
        .map(|name| place.command(&["set-up", name, "--by", "me"]).spawn().unwrap())
        .collect();
    for one in running {
        told(&one.wait_with_output().unwrap()).unwrap();
    }
    assert!(names.is_subset(&place.texts().into_iter().collect()), "R2");
}

/// R21: with no other program to be found, Node included. R22: this whole suite is what runs on Linux.
#[cfg(target_os = "linux")]
#[test]
fn dna_needs_no_other_program() {
    let place = Place::new();
    let output = place.command(&["about"]).env_clear().output().unwrap();
    told(&output).unwrap();
}

/// R3. At the scale of R4 and R11, which takes minutes, `burst` and `load` of `benches/scale.rs` check it by hand.
#[test]
fn captures_of_many_processes_are_all_kept_in_one_order() {
    let place = Place::new();
    let me = place.me();
    let texts: BTreeSet<String> = (0..40).map(|at| format!("note {at}")).collect();
    let running: Vec<Child> = texts
        .iter()
        .map(|text| place.command(&["add", text, "--by", &me]).spawn().unwrap())
        .collect();
    let points: BTreeSet<String> = running
        .into_iter()
        .map(|one| told(&one.wait_with_output().unwrap()).unwrap()["point"].to_string())
        .collect();
    assert_eq!(points.len(), 40);
    let held = place.texts();
    assert_eq!(held.iter().filter(|text| text.starts_with("note")).count(), 40);
    assert!(texts.is_subset(&held.into_iter().collect()));
}

/// R5, R6.
#[test]
fn a_killed_service_loses_nothing_it_confirmed() {
    let place = Place::new();
    let me = place.me();
    for round in 0..5 {
        let work = |writer: usize| {
            let (place, me) = (&place, &me);
            move || {
                let mut confirmed = vec![];
                for at in 0..200 {
                    let text = format!("{round}.{writer}.{at}");
                    match place.dna(&["add", &text, "--by", me]) {
                        Ok(_) => confirmed.push(text),
                        // It may or may not be held: the command says so, and does not send it again.
                        Err(refused) => {
                            assert_eq!(refused["cause"], "result-not-known");
                            break;
                        }
                    }
                    if at == 40 {
                        break;
                    }
                }
                confirmed
            }
        };
        let confirmed: Vec<String> = thread::scope(|scope| {
            let writers: Vec<_> = (0..4).map(|writer| scope.spawn(work(writer))).collect();
            thread::sleep(Duration::from_millis(40 + 25 * round));
            place.kill();
            writers.into_iter().flat_map(|writer| writer.join().unwrap()).collect()
        });
        let held = place.texts();
        for text in confirmed {
            assert_eq!(held.iter().filter(|one| **one == text).count(), 1, "{text}");
        }
    }
}

#[test]
fn a_follower_hears_a_change_at_once() {
    let place = Place::new();
    let me = place.me();
    let mut follower = place
        .command(&["changes", "--after", "now", "--follow"])
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(follower.stdout.take().unwrap()).lines();
    thread::sleep(Duration::from_millis(300));
    for text in ["one", "two"] {
        let said = Instant::now();
        place.dna(&["add", text, "--by", &me]).unwrap();
        let heard: Value = serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap();
        assert_eq!(heard["datums"][0]["content"], text);
        assert!(said.elapsed() < Duration::from_secs(2), "{:?}", said.elapsed());
    }
    follower.kill().unwrap();
    follower.wait().unwrap();
}

#[test]
fn a_request_without_the_key_is_refused() {
    let place = Place::new();
    place.dna(&["about"]).unwrap();
    let port = u16::try_from(place.door()["port"].as_u64().unwrap()).unwrap();
    for key in ["", "Authorization: Bearer 00\r\n"] {
        let mut line = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let body = r#"{"do":"about"}"#;
        write!(
            line,
            "POST /do HTTP/1.1\r\nHost: x\r\n{key}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut answer = String::new();
        line.read_to_string(&mut answer).unwrap();
        assert!(
            answer.starts_with("HTTP/1.1 401") && answer.contains("no-key"),
            "{answer}"
        );
    }
}

#[cfg(unix)]
#[test]
fn only_its_user_can_read_a_store() {
    use std::os::unix::fs::PermissionsExt;
    let place = Place::new();
    place.me();
    let mut seen = 0;
    for file in fs::read_dir(place.folder.path()).unwrap() {
        let file = file.unwrap();
        assert_eq!(
            file.metadata().unwrap().permissions().mode() & 0o077,
            0,
            "{:?}",
            file.path()
        );
        seen += 1;
    }
    assert!(seen >= 3, "the store, its lock and its door");
}

#[test]
fn an_unused_service_stops_and_the_next_command_starts_it() {
    let place = Place::new();
    let mut service = place.command(&["serve", "--idle-minutes", "0"]).spawn().unwrap();
    assert!(service.wait().unwrap().success());
    let me = place.me();
    place.dna(&["add", "still here", "--by", &me]).unwrap();
    assert!(place.texts().contains(&"still here".into()));
}

#[test]
fn what_cannot_be_a_store_is_refused_and_left_alone() {
    let place = Place::new();
    fs::write(place.store(), "this is a letter, not a store").unwrap();
    assert_eq!(cause(place.dna(&["about"])), "damaged");
    assert_eq!(
        fs::read_to_string(place.store()).unwrap(),
        "this is a letter, not a store"
    );
    let nowhere = Place::new();
    let mut command = Command::new(env!("CARGO_BIN_EXE_dna"));
    let output = command
        .arg("--store")
        .arg(nowhere.folder.path().join("no/such/a.dna"))
        .arg("about")
        .output()
        .unwrap();
    assert_eq!(cause(told(&output)), "bad-location", "R8");
    let closed = Place::new();
    let mut access = fs::metadata(closed.folder.path()).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut access, 0o555);
    fs::set_permissions(closed.folder.path(), access).unwrap();
    let refused = closed.dna(&["about"]).unwrap_err();
    assert_eq!(refused["cause"], "bad-location", "R8");
    let place = closed.folder.path().to_str().unwrap();
    assert!(refused["message"].as_str().unwrap().contains(place), "R8: {refused}");
}

#[test]
fn a_request_can_be_piped_in() {
    let place = Place::new();
    let me = place.me();
    let mut command = place.command(&["capture"]).spawn().unwrap();
    let capture = json!({ "by": me, "datums": [{ "key": "a", "content": "é\n\"" }] });
    command
        .stdin
        .take()
        .unwrap()
        .write_all(capture.to_string().as_bytes())
        .unwrap();
    let captured = told(&command.wait_with_output().unwrap()).unwrap();
    let id = captured["keys"]["a"].as_str().unwrap();
    assert_eq!(place.dna(&["get", id]).unwrap()["datums"][0]["content"], "é\n\"");
}

#[test]
fn a_door_that_leads_to_another_store_is_not_believed() {
    let (place, other) = (Place::new(), Place::new());
    let stores = [&place, &other].map(|place| place.dna(&["about"]).unwrap()["store"].clone());
    place.kill();
    let mut door = place.door();
    door["port"] = other.door()["port"].clone();
    fs::write(place.folder.path().join("a.dna.door"), door.to_string()).unwrap();
    assert_eq!(place.dna(&["about"]).unwrap()["store"], stores[0]);
    assert_ne!(stores[0], stores[1]);
}

struct Agent {
    process: Child,
    lines: std::io::Lines<BufReader<std::process::ChildStdout>>,
}

impl Agent {
    fn new(place: &Place, typed: &[&str]) -> Self {
        let mut process = place.command(&[&["mcp"], typed].concat()).spawn().unwrap();
        let lines = BufReader::new(process.stdout.take().unwrap()).lines();
        Agent { process, lines }
    }

    fn send(&mut self, message: &Value) {
        writeln!(self.process.stdin.as_mut().unwrap(), "{message}").unwrap();
    }

    fn hear(&mut self) -> Value {
        serde_json::from_str(&self.lines.next().unwrap().unwrap()).unwrap()
    }

    fn ask(&mut self, method: &str, params: &Value) -> Value {
        self.send(&json!({ "jsonrpc": "2.0", "id": method, "method": method, "params": params }));
        let heard = self.hear();
        assert_eq!(heard["id"], method);
        heard
    }

    fn call(&mut self, tool: &str, arguments: &Value) -> Value {
        self.ask("tools/call", &json!({ "name": tool, "arguments": arguments }))["result"].clone()
    }
}

/// R24.
#[test]
fn an_agent_uses_the_store_as_itself() {
    let place = Place::new();
    let me = place.me();
    let mut agent = Agent::new(&place, &["--by", &me, "--instance", "chat"]);
    let modern = json!({ "_meta": { "io.modelcontextprotocol/protocolVersion": "2026-07-28" } });
    let found = agent.ask("server/discover", &modern)["result"].clone();
    assert_eq!(found["supportedVersions"], json!(["2026-07-28"]));
    assert!(found["instructions"].as_str().unwrap().contains(&me));
    let listed = agent.ask("tools/list", &modern);
    assert_eq!(listed["result"]["tools"].as_array().unwrap().len(), 17);

    let datums = json!([{ "key": "thing" }, { "key": "field" },
        { "content": "plan", "connects": { "subject": "#thing", "field": "#field" } }]);
    let missing = json!({ "thing": format!("{}/999999", me.split('/').next().unwrap()) });
    let to_agent = agent.call("dna_state", &missing)["structuredContent"].clone();
    let typed = place.dna(&["state", missing["thing"].as_str().unwrap(), "-i", "chat"]);
    assert_eq!(to_agent["cause"], cause(typed), "R24: the same through both");
    // The agent cannot pass for someone else.
    let captured = agent.call("dna_capture", &json!({ "datums": datums, "by": "subject" }));
    assert_eq!(captured["isError"], false, "{captured}");
    let thing = &captured["structuredContent"]["keys"]["thing"];
    let state = agent.call("dna_state", &json!({ "thing": thing }))["structuredContent"].clone();
    let fact = &state["state"][0]["facts"][0];
    assert_eq!(
        (&fact["content"], &fact["recording"]["by"]),
        (&json!("plan"), &json!(me))
    );

    let refused = agent.call("dna_edit", &json!({ "fact": fact["id"], "content": "x" }));
    assert_eq!(
        (&refused["isError"], &refused["structuredContent"]["cause"]),
        (&json!(true), &json!("which-meaning"))
    );
    assert_eq!(
        agent.ask("tools/call", &json!({ "name": "dna_nothing" }))["error"]["code"],
        -32602
    );
    assert_eq!(agent.ask("prompts/list", &modern)["error"]["code"], -32601);
    let old = json!({ "_meta": { "io.modelcontextprotocol/protocolVersion": "1900-01-01" } });
    assert_eq!(agent.ask("tools/list", &old)["error"]["code"], -32022);

    drop(agent.process.stdin.take());
    assert!(agent.process.wait().unwrap().success());
}

#[test]
fn an_agent_of_the_older_protocol_waits_without_holding_up_its_other_calls() {
    let place = Place::new();
    let me = place.me();
    let mut agent = Agent::new(&place, &[]);
    let hello = agent.ask(
        "initialize",
        &json!({ "protocolVersion": "2025-06-18", "capabilities": {} }),
    );
    assert_eq!(hello["result"]["protocolVersion"], "2025-06-18");
    agent.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
    let wait = json!({ "name": "dna_changes", "arguments": { "after": "now", "wait_seconds": 30 } });
    agent.send(&json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": wait }));
    thread::sleep(Duration::from_millis(300));
    assert_eq!(agent.ask("ping", &json!({}))["id"], "ping");
    place.dna(&["add", "news", "--by", &me]).unwrap();
    let heard = agent.hear();
    assert_eq!(heard["id"], 7);
    assert_eq!(
        heard["result"]["structuredContent"]["changes"][0]["datums"][0]["content"],
        "news"
    );
    agent.process.kill().unwrap();
    agent.process.wait().unwrap();
}

#[test]
fn a_service_that_stops_for_lack_of_use_refuses_nobody() {
    let place = Place::new();
    let me = place.me();
    place.kill();
    // Each service stops at once when nothing asks, so requests keep meeting one that is stopping.
    let stop = std::sync::atomic::AtomicBool::new(false);
    thread::scope(|scope| {
        scope.spawn(|| {
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                place.command(&["serve", "--idle-minutes", "0"]).output().unwrap();
            }
        });
        let writers: Vec<_> = (0..4)
            .map(|writer| {
                let (place, me) = (&place, &me);
                scope.spawn(move || {
                    for at in 0..15 {
                        place.dna(&["add", &format!("w{writer}.{at}"), "--by", me]).unwrap();
                        thread::sleep(Duration::from_millis(7 * writer + 11));
                    }
                })
            })
            .collect();
        let done: Vec<_> = writers.into_iter().map(|writer| writer.join()).collect();
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        done.into_iter().for_each(|one| one.unwrap());
    });
    assert_eq!(place.texts().iter().filter(|text| text.starts_with('w')).count(), 60);
}

#[test]
fn a_newer_dna_takes_over_and_an_older_one_does_not() {
    let place = Place::new();
    let me = place.me();
    let first = place.door();
    let door_file = place.folder.path().join("a.dna.door");
    let mut waiting = Agent::new(&place, &[]);
    let wait = json!({ "name": "dna_changes", "arguments": { "after": "now", "wait_seconds": 50 } });
    waiting.send(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": wait }));
    thread::sleep(Duration::from_millis(300));

    let put = |version: &str| {
        let mut door = place.door();
        door["version"] = version.into();
        fs::write(&door_file, door.to_string()).unwrap();
    };
    put("999.0.0");
    place.dna(&["add", "one", "--by", &me]).unwrap();
    assert_eq!(place.door()["process"], first["process"]);
    // The wait of the agent heard that change. It waits again.
    assert_eq!(waiting.hear()["id"], 1);
    waiting.send(&json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": wait }));
    thread::sleep(Duration::from_millis(300));
    put("0.0.0-old");
    place.dna(&["add", "two", "--by", &me]).unwrap();
    assert_ne!(place.door()["process"], first["process"]);
    let heard = waiting.hear();
    assert_eq!(
        (&heard["id"], &heard["result"]["structuredContent"]["changes"]),
        (&json!(2), &json!([]))
    );
    assert_eq!(
        place
            .texts()
            .iter()
            .filter(|text| *text == "one" || *text == "two")
            .count(),
        2
    );
    waiting.process.kill().unwrap();
    waiting.process.wait().unwrap();
}

#[test]
fn a_request_that_is_too_large_is_refused_as_such() {
    let place = Place::new();
    let me = place.me();
    let mut command = place.command(&["capture"]).spawn().unwrap();
    let capture = json!({ "by": me, "datums": [{ "content": "x".repeat(65 * 1024 * 1024) }] });
    command
        .stdin
        .take()
        .unwrap()
        .write_all(capture.to_string().as_bytes())
        .unwrap();
    assert_eq!(cause(told(&command.wait_with_output().unwrap())), "too-large");
    assert_eq!(place.texts().iter().filter(|text| text.starts_with("xx")).count(), 0);
}

#[test]
fn a_follower_from_now_misses_nothing_when_dna_stops() {
    let place = Place::new();
    let me = place.me();
    let mut follower = place
        .command(&["changes", "--after", "now", "--follow"])
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(follower.stdout.take().unwrap()).lines();
    thread::sleep(Duration::from_millis(300));
    // It was given nothing yet.
    for text in ["one", "two", "three"] {
        place.kill();
        place.dna(&["add", text, "--by", &me]).unwrap();
    }
    for text in ["one", "two", "three"] {
        let Some(line) = lines.next() else {
            panic!("{:?}", follower.wait_with_output());
        };
        let heard: Value = serde_json::from_str(&line.unwrap()).unwrap();
        assert_eq!(heard["datums"][0]["content"], text);
    }
    follower.kill().unwrap();
    follower.wait().unwrap();
}

#[cfg(unix)]
#[test]
fn a_store_that_others_could_read_is_closed_and_what_is_no_store_is_left() {
    use std::os::unix::fs::PermissionsExt;
    let place = Place::new();
    place.me();
    place.kill();
    let mode = |place: &Place| fs::metadata(place.store()).unwrap().permissions().mode() & 0o777;
    let open = |place: &Place| fs::set_permissions(place.store(), fs::Permissions::from_mode(0o644)).unwrap();
    open(&place);
    place.dna(&["about"]).unwrap();
    assert_eq!(mode(&place), 0o600);
    let letter = Place::new();
    fs::write(letter.store(), "a letter").unwrap();
    open(&letter);
    assert_eq!(cause(letter.dna(&["about"])), "damaged");
    assert_eq!(mode(&letter), 0o644);
}

#[cfg(unix)]
#[test]
fn different_paths_to_one_store_reach_one_service() {
    let place = Place::new();
    let store = place.dna(&["about"]).unwrap()["store"].clone();
    let other = tempfile::tempdir().unwrap();
    let link = other.path().join("link.dna");
    std::os::unix::fs::symlink(place.store(), &link).unwrap();
    for path in [link.as_path(), std::path::Path::new("./a.dna")] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_dna"));
        command
            .current_dir(place.folder.path())
            .arg("--store")
            .arg(path)
            .arg("about");
        assert_eq!(told(&command.output().unwrap()).unwrap()["store"], store);
    }
    assert_eq!(
        fs::read_dir(other.path()).unwrap().count(),
        1,
        "nothing was made beside the link"
    );
}

#[test]
fn text_and_numbers_are_told_apart_on_the_command_line() {
    let place = Place::new();
    let me = place.me();
    for (typed, content) in [
        ("12", json!(12)),
        ("\"12\"", json!("12")),
        ("true", json!(true)),
        ("[1]", json!("[1]")),
    ] {
        let id = place.dna(&["add", typed, "--by", &me]).unwrap()["ids"][0]
            .as_str()
            .unwrap()
            .to_owned();
        assert_eq!(place.dna(&["get", &id]).unwrap()["datums"][0]["content"], content);
    }
}

#[test]
fn an_agent_that_calls_wrongly_is_told_what_is_wrong() {
    let place = Place::new();
    let me = place.me();
    let mut agent = Agent::new(&place, &["--by", &me, "--instance", "chat"]);
    for (tool, arguments, named) in [
        ("dna_state", json!({ "thing": me, "asked": "x" }), "asked"),
        ("dna_state", json!({ "thing": me, "asked": { "tme": 1 } }), "asked.tme"),
        ("dna_state", json!({ "thing": 5 }), "thing"),
        ("dna_state", json!({}), "thing"),
        ("dna_get", json!({ "ids": [me], "wait_seconds": 3 }), "wait_seconds"),
        ("dna_get", json!({ "ids": [me, 7] }), "ids[1]"),
        (
            "dna_capture",
            json!({ "datums": [{ "content": [] }] }),
            "datums[0].content",
        ),
        ("dna_edit", json!({ "fact": me, "meaning": "typo" }), "meaning"),
    ] {
        let refused = agent.call(tool, &arguments);
        assert_eq!(refused["isError"], true, "{arguments}");
        let message = refused["structuredContent"]["message"].as_str().unwrap();
        assert!(message.contains(named), "{named}: {message}");
    }
    assert_eq!(agent.call("dna_about", &json!({}))["isError"], false);
    assert_eq!(place.dna(&["changes"]).unwrap()["changes"].as_array().unwrap().len(), 1);
    agent.process.kill().unwrap();
    agent.process.wait().unwrap();
}

#[test]
fn an_agent_whose_fixed_author_is_unknown_records_nothing() {
    let place = Place::new();
    let me = place.me();
    let nobody = me.replace(me.split('/').nth(1).unwrap(), "99999");
    let mut agent = Agent::new(&place, &["--by", &nobody]);
    let refused = agent.call("dna_capture", &json!({ "by": me, "datums": [{ "content": "x" }] }));
    assert_eq!(refused["isError"], true);
    assert!(
        refused["structuredContent"]["message"]
            .as_str()
            .unwrap()
            .contains(&nobody),
        "{refused}"
    );
    assert!(!place.texts().contains(&"x".into()));
    agent.process.kill().unwrap();
    agent.process.wait().unwrap();
}

#[test]
fn a_batch_is_answered_as_one_and_a_cancelled_call_is_not() {
    let place = Place::new();
    let me = place.me();
    let mut agent = Agent::new(&place, &[]);
    agent.ask(
        "initialize",
        &json!({ "protocolVersion": "2025-03-26", "capabilities": {} }),
    );
    agent.send(&json!([
        { "jsonrpc": "2.0", "id": 1, "method": "ping" },
        { "jsonrpc": "2.0", "method": "notifications/initialized" },
        { "jsonrpc": "2.0", "id": 2, "method": "tools/list" }
    ]));
    let heard = agent.hear();
    assert_eq!(
        (&heard[0]["id"], &heard[1]["id"], heard.as_array().unwrap().len()),
        (&json!(1), &json!(2), 2)
    );

    let wait = json!({ "name": "dna_changes", "arguments": { "after": "now", "wait_seconds": 40 } });
    agent.send(&json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": wait }));
    thread::sleep(Duration::from_millis(300));
    agent.send(&json!({ "jsonrpc": "2.0", "method": "notifications/cancelled", "params": { "requestId": 3 } }));
    thread::sleep(Duration::from_millis(100));
    place.dna(&["add", "news", "--by", &me]).unwrap();
    thread::sleep(Duration::from_millis(300));
    assert_eq!(agent.ask("ping", &json!({}))["id"], "ping");

    // The endpoint ends with its agent, also while a call waits, and answers what was already asked.
    agent.send(&json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": wait }));
    thread::sleep(Duration::from_millis(100));
    agent.send(&json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "dna_about" } }));
    let closed = Instant::now();
    drop(agent.process.stdin.take());
    assert_eq!(agent.hear()["id"], 5);
    assert!(agent.process.wait().unwrap().success());
    assert!(closed.elapsed() < Duration::from_secs(5));
}

#[test]
fn a_service_does_not_stop_before_an_erasure_is_finished() {
    let place = Place::new();
    let me = place.me();
    let secret = place.dna(&["add", "secret", "--by", &me]).unwrap()["ids"][0]
        .as_str()
        .unwrap()
        .to_owned();
    // Another program that reads the file holds up the erasure.
    let reader = rusqlite::Connection::open(place.store()).unwrap();
    reader.execute_batch("begin; select count(*) from datum").unwrap();
    assert_eq!(place.dna(&["erase", &secret, "--by", &me]).unwrap()["pending"], true);
    place.kill();
    let mut service = place.command(&["serve", "--idle-minutes", "0"]).spawn().unwrap();
    thread::sleep(Duration::from_secs(1));
    assert!(service.try_wait().unwrap().is_none(), "it still has something to erase");
    reader.execute_batch("commit").unwrap();
    drop(reader);
    let since = Instant::now();
    assert!(service.wait().unwrap().success());
    assert!(since.elapsed() < Duration::from_secs(12));
    assert_eq!(
        place.dna(&["get", &secret]).unwrap()["datums"][0]["erasure"],
        "finished"
    );
}

#[test]
fn a_command_reads_the_end_of_a_long_list() {
    let place = Place::new();
    let me = place.me();
    let set = place.dna(&["add", "--by", &me, "a set"]).unwrap()["ids"][0]
        .as_str()
        .unwrap()
        .to_owned();
    let mut ids = vec![];
    for at in ["1", "2", "3"] {
        let one = place.dna(&["add", "--by", &me, at]).unwrap()["ids"][0]
            .as_str()
            .unwrap()
            .to_owned();
        let (member, of) = (format!("member={one}"), format!("set={set}"));
        place
            .dna(&["add", "--by", &me, at, "--connect", &member, "--connect", &of])
            .unwrap();
        ids.push(one);
    }
    let read = |part: &str| {
        place
            .dna(&["members", &set, "--part", part, "--most", "2", "--instance", "chat"])
            .unwrap()
    };
    let last = read("last")["sets"][0].clone();
    assert_eq!(
        (last["members"][0]["id"].as_str(), last["members"][1]["id"].as_str()),
        (Some(&*ids[2]), Some(&*ids[1]))
    );
    let first = read(last["next"].as_str().unwrap())["sets"][0].clone();
    assert_eq!(
        (first["members"][0]["id"].as_str(), &first["next"]),
        (Some(&*ids[0]), &Value::Null)
    );

    let newest = place.dna(&["recent", "--most", "1"]).unwrap();
    assert_eq!(
        (newest["changes"][0]["datums"][0]["content"].as_i64(), &newest["more"]),
        (Some(3), &Value::Bool(true))
    );
}

/// Sends a request as a browser does, and gives the status, the head and the body.
fn browse(port: u16, line: &str, head: &[(&str, &str)], body: &str) -> (u16, String, String) {
    let mut to = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    let mut request = format!(
        "{line} HTTP/1.1\r\nconnection: close\r\ncontent-length: {}\r\n",
        body.len()
    );
    for (name, value) in head {
        request += &format!("{name}: {value}\r\n");
    }
    to.write_all(format!("{request}\r\n{body}").as_bytes()).unwrap();
    let mut told = String::new();
    to.read_to_string(&mut told).unwrap();
    let (head, body) = told.split_once("\r\n\r\n").unwrap();
    (head[9..12].parse().unwrap(), head.to_lowercase(), body.into())
}

#[test]
fn only_a_browser_that_was_let_in_sees_the_store() {
    let place = Place::new();
    place.me();
    let opened = place
        .command(&["open", "--no-browser", "http://127.0.0.1:1/#/changes?at=2026"])
        .output()
        .unwrap();
    let address = String::from_utf8(opened.stdout).unwrap().trim().to_owned();
    let (path, view) = address.split_once('#').unwrap();
    assert_eq!(view, "/changes?at=2026", "it leads back to the view (R630)");
    let door = place.door();
    let port = u16::try_from(door["port"].as_u64().unwrap()).unwrap();
    let (here, origin) = (format!("127.0.0.1:{port}"), format!("http://127.0.0.1:{port}"));
    let path = path.strip_prefix(&origin).unwrap();
    let key = door["key"].as_str().unwrap();
    let host = ("host", here.as_str());

    // A name that leads to this machine belongs to another web page. It does not use up the address.
    assert_eq!(
        browse(port, &format!("GET {path}"), &[("host", "evil.example")], "").0,
        403
    );
    let (status, head, _) = browse(port, &format!("GET {path}"), &[host], "");
    assert_eq!(status, 303);
    assert!(
        head.contains("httponly") && head.contains("samesite=strict") && !head.contains(key),
        "{head}"
    );
    let cookie = head.lines().find_map(|line| line.strip_prefix("set-cookie: ")).unwrap();
    let cookie = cookie.split(';').next().unwrap().to_owned();
    assert_eq!(
        browse(port, &format!("GET {path}"), &[host], "").0,
        403,
        "it opens once (R601)"
    );

    let me = ("cookie", cookie.as_str());
    let (status, head, page) = browse(port, "GET /", &[host, me], "");
    assert_eq!(status, 200);
    assert!(head.contains("frame-ancestors 'none'") && !page.contains(key) && !head.contains(key));
    let (status, _, closed) = browse(port, "GET /", &[host], "");
    assert!(status == 403 && closed.contains("dna open"), "{closed}");
    assert_eq!(browse(port, "GET /", &[("host", "evil.example"), me], "").0, 403);

    let ask = |head: &[(&str, &str)]| browse(port, "POST /do", head, r#"{ "do": "about" }"#).0;
    assert_eq!(ask(&[host, me, ("origin", &origin)]), 200);
    assert_eq!(ask(&[host, me]), 401, "a request that does not say where it comes from");
    assert_eq!(
        ask(&[host, me, ("origin", "http://127.0.0.1:1")]),
        401,
        "another page of this machine"
    );
    assert_eq!(ask(&[host, ("origin", &origin)]), 401);
    assert_eq!(ask(&[("host", "evil.example"), me, ("origin", &origin)]), 401);
    // The session of a browser cannot let others in, or stop the service.
    assert_eq!(
        browse(port, "POST /open", &[host, me, ("origin", &origin)], "{}").0,
        401
    );
    assert_eq!(
        browse(port, "POST /leave", &[host, me, ("origin", &origin)], "{}").0,
        401
    );
}

#[test]
fn opening_uses_the_browser_and_says_when_there_is_none() {
    let place = Place::new();
    place.me();
    let opened = place.command(&["open"]).env("BROWSER", "true").output().unwrap();
    assert!(opened.status.success() && !String::from_utf8_lossy(&opened.stdout).contains("127.0.0.1"));
    let opened = place
        .command(&["open"])
        .env("BROWSER", "false")
        .env("PATH", "")
        .output()
        .unwrap();
    assert!(opened.status.success());
    assert!(String::from_utf8_lossy(&opened.stderr).contains("No browser"));
    assert!(String::from_utf8_lossy(&opened.stdout).starts_with("http://127.0.0.1:"));
}

#[test]
fn a_command_takes_its_instance_from_the_environment() {
    let place = Place::new();
    let me = place.me();
    let capture = json!({ "by": me, "datums": [
        { "key": "ann" },
        { "key": "fact", "content": "Ann", "connects": { "subject": "#ann", "field": "name" } },
    ] });
    let made = place.dna(&["capture", &capture.to_string()]).unwrap();
    let id = |key: &str| made["keys"][key].as_str().unwrap().to_owned();
    let (ann, fact) = (id("ann"), id("fact"));
    let in_chat = |typed: &[&str]| told(&place.command(typed).env("DNA_INSTANCE", "chat").output().unwrap());
    in_chat(&["edit", &fact, "Anna", "--by", &me, "--meaning", "recorded-wrongly"]).unwrap();
    let state = in_chat(&["state", &ann]).unwrap();
    assert_eq!(state["state"][0]["facts"][0]["content"], "Anna");
    let recent = in_chat(&["recent"]).unwrap();
    assert_eq!(recent["names"][&ann], "Anna");
    // Dropping cannot be undone, so it wants the instance named.
    let dropped = place
        .command(&["drop", "--by", &me])
        .env("DNA_INSTANCE", "chat")
        .output();
    assert!(!dropped.unwrap().status.success());
}
