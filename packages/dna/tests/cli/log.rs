//! `log`: what was done, step by step (commands#{R1370, R1371, R584, R588}).

use super::{names::Ada, Place, DNA};
use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
    sync::mpsc::{channel, Receiver},
    time::Duration,
};

/// Ada and Ben, who each did something to Ann, and a thing that is only in another view.
fn done() -> (Ada, String) {
    let ada = Ada::new();
    let ben = ada.add(&["Ben"]);
    ada.done(&["view", "change", "chat", "--include", &ben]);
    // With no view in use, so it is a part of none.
    ada.place.run(&["view", "add", "other", "--by", &ada.me]).done();
    ada.add(&["Ann", "--alias", "ann", "city=Rome"]);
    ada.done(&["fact", "correct", "Ann", "city=Oslo", "--by", "Ben"]);
    ada.done(&["datum", "add", "Hidden", "--view", "other"]);
    (ada, ben)
}

/// The cells of the table of steps, without when, who by identity, and the point.
fn table(out: &str) -> Vec<String> {
    let rows = out.lines().skip_while(|line| !line.starts_with("steps["));
    rows.skip(1)
        .take_while(|line| line.starts_with("  "))
        .map(|row| {
            let cells: Vec<&str> = row.trim().split(',').collect();
            let names = cells[1..cells.len() - 1]
                .iter()
                .map(|cell| cell.split(" (").next().unwrap());
            names.collect::<Vec<_>>().join(" ")
        })
        .collect()
}

#[test]
fn a_step_is_a_row_with_names_and_no_sentence() {
    let (ada, ben) = done();
    let out = ada.done(&["log", "--limit", "3"]);
    assert!(
        out.starts_with("steps[3]{recorded_at,by,did,about,field,value,was,point}:\n"),
        "R1370: {out}"
    );
    assert_eq!(
        table(&out),
        [
            "Ben corrected Ann city Oslo Rome",
            "Ada added Ann city Rome null",
            "Ada added Ann \"dna:alias\" ann null"
        ],
        "R1370"
    );
    assert!(out.contains(&format!(",Ben ({ben}),corrected,Ann (")), "R1370: {out}");
    // What was passed over on the way to this part is counted, and shown by the offered command.
    assert!(out.contains("\nnot_in_view: 1\n"), "R1378: {out}");
    let told = ada.run(&["log", "--limit", "3"]);
    let next = told.help().into_iter().find(|one| one.contains(" --all")).unwrap();
    let all = ada.follow(&next).done();
    assert_eq!(table(&all)[0], "Ada added Hidden null null null", "R1370: {all}");
    assert!(!all.contains("not_in_view"), "R1378: {all}");
    // A column with nothing in it is left out.
    let thing = ada.done(&["log", "--all", "--limit", "1"]);
    assert!(
        thing.starts_with("steps[1]{recorded_at,by,did,about,point}:\n"),
        "R1370: {thing}"
    );
    let text = ada.done(&["log", "--limit", "1", "--format", "text"]);
    assert!(text.starts_with("steps (1):\n  recorded_at"), "R577: {text}");
}

/// commands#R1371: a view that is none is told at once, before the first line.
#[test]
fn following_in_no_view_is_refused_at_once() {
    let ada = Ada::new();
    ada.done(&["view", "add", "old", "--by", "Ada"]);
    ada.done(&["datum", "remove", "old"]);
    for view in ["nope", "old"] {
        let told = ada.run(&["log", "--follow", "--view", view]);
        assert_eq!((told.status, told.out.as_str()), (1, ""), "R1371: {view}");
        let refused: Value = serde_json::from_str(&told.err).unwrap();
        assert!(refused["message"].is_string(), "R1371: {refused}");
    }
}

/// follow#R1378: the number stays a number, also when the question names something that the view does not have.
#[test]
fn what_is_named_and_not_in_the_view_is_told_beside_the_count() {
    let ada = Ada::new();
    ada.done(&["view", "add", "side", "--by", "Ada"]);
    let hidden = ada.json(&["datum", "add", "Hidden"])["datum"].clone();
    let id = hidden.as_str().unwrap();
    let answer = ada.json(&["log", id, "--view", "side"]);
    assert_eq!(answer["steps"].as_array().unwrap().len(), 1, "{answer}");
    assert_eq!(answer["not_in_view"], 0, "R1378: {answer}");
    assert_eq!(answer["named_not_in_view"], json!([id]), "R1378: {answer}");
    let told = ada.done(&["log", id, "--view", "side"]);
    assert!(
        told.contains(&format!("\nnamed_not_in_view[1]: Hidden ({id})")),
        "R1370: {told}"
    );
}

#[test]
fn it_shows_what_was_done_to_one_or_with_one_command_or_by_some() {
    let (ada, ben) = done();
    let of_ann = ada.json(&["log", "Ann"]);
    let steps = of_ann["steps"].as_array().unwrap();
    let did: Vec<&str> = steps.iter().map(|one| one["did"].as_str().unwrap()).collect();
    assert_eq!(did, ["corrected", "added", "added", "added"], "R1370: {of_ann}");
    assert_eq!(steps[0]["by"], ben, "R1370");
    assert_eq!(steps[0]["value"], json!({ "content": "Oslo" }), "R1370");
    assert_eq!(steps[0]["was"], json!({ "content": "Rome" }), "R1370");
    assert_eq!(ada.json(&["log", "ann"])["steps"], of_ann["steps"], "R880");

    // All that one command did has one point, and that point shows it.
    let point = steps[3]["point"].as_str().unwrap();
    let with_it = ada.json(&["log", point]);
    assert_eq!(with_it["steps"].as_array().unwrap(), &steps[1..], "R1370");

    let by_ben = ada.json(&["log", "--only", "Ben"]);
    assert_eq!(by_ben["steps"].as_array().unwrap(), &steps[..1], "R1370");
    let after = ada.json(&["log", "Ann", "--since", point]);
    assert_eq!(after["steps"].as_array().unwrap(), &steps[..1], "R1370");
    assert_eq!(after["since"], point, "R1375");
    for since in ["2020-01-01", "beginning"] {
        let all = ada.json(&["log", "Ann", "--since", since]);
        assert_eq!(all["steps"], of_ann["steps"], "R1370: {since}");
    }
    // A point stands in the place of a cursor, in both directions.
    let before = ada.json(&["log", "Ann", "--cursor", steps[0]["point"].as_str().unwrap()]);
    assert_eq!(before["steps"].as_array().unwrap(), &steps[1..], "R1375");
    let later = ada.json(&["log", "Ann", "--reverse", "--cursor", point]);
    assert_eq!(later["steps"].as_array().unwrap(), &steps[..1], "R1375");
}

#[test]
fn with_no_step_it_says_what_was_asked() {
    let (ada, _) = done();
    let last = ada.last();
    let newest = ada.json(&["log", "--limit", "1", "--all"])["steps"][0]["point"].clone();
    let newest = newest.as_str().unwrap();
    for (typed, says) in [
        (
            &["log", "Ann", "--since", newest][..],
            format!("0 steps about Ann since {newest} in chat"),
        ),
        (
            &["log", "--since", newest, "--only", "Ben"],
            format!("0 steps since {newest} in chat, of what Ben recorded"),
        ),
        (
            &["log", "--since", newest, "--all"],
            format!("0 steps since {newest} in this store"),
        ),
        (
            &["log", "--reverse", "--cursor", newest],
            format!("0 steps after {newest} in chat"),
        ),
    ] {
        let out = ada.done(typed);
        let line = out.lines().next().unwrap().replace('"', "");
        assert_eq!(line, format!("steps: {says}"), "R1370: {typed:?}");
    }
    assert_eq!(ada.last(), last, "R1370: it records nothing");
}

#[test]
fn it_needs_a_view_or_the_whole_store() {
    let (ada, _) = done();
    let told = ada.place.run(&["log"]);
    assert!(
        told.status == 1 && told.out.contains("cause: no-view"),
        "R1370: {}",
        told.out
    );
    assert!(ada.place.run(&["log", "--all"]).done().starts_with("steps["), "R1370");
    let told = ada.place.run(&["log", "--follow"]);
    assert!(
        told.status == 1 && told.out.is_empty() && told.err.contains("no-view"),
        "R1371: {}",
        told.err
    );
}

#[test]
fn dna_and_fact_alone_show_the_newest_steps() {
    let (ada, _) = done();
    let newest = ada.json(&["log", "--limit", "5"])["steps"].clone();
    let whole = ada.json(&["log", "--limit", "5", "--all"])["steps"].clone();
    for (typed, part) in [(&[][..], "/steps/steps"), (&["fact"], "/steps")] {
        assert_eq!(ada.json(typed).pointer(part), Some(&newest), "R584, R588: {typed:?}");
        let told = ada.place.run(&[typed, &["--format", "json"]].concat()).done();
        let told: Value = serde_json::from_str(&told).unwrap();
        assert_eq!(told.pointer(part), Some(&whole), "R584, R588: {typed:?}");
        let told = ada.run(typed);
        let next = told.help().into_iter().find(|one| one.contains(" log")).unwrap();
        assert!(next.ends_with(" log --view chat"), "R584, R588: {next}");
    }
    // `fact` offers what goes on with the newest fact that was given.
    let help = ada.run(&["fact"]).help();
    assert!(
        help[0].contains(" fact show ") && help[1].contains(" fact correct "),
        "{help:?}"
    );
}

/// `log --follow`, until this is dropped.
struct Following {
    running: Child,
    lines: Receiver<String>,
}

impl Following {
    fn new(ada: &Ada, set: &[(&str, &str)], typed: &[&str]) -> Self {
        let mut command = Command::new(DNA);
        Place::set(&mut command, ada.place.folder.path());
        command.env("DNA_VIEW", "chat").envs(set.iter().copied());
        command
            .arg("--store")
            .arg(ada.place.store())
            .args(["log", "--follow"])
            .args(typed);
        let mut running = command.stdout(Stdio::piped()).spawn().unwrap();
        let lines = BufReader::new(running.stdout.take().unwrap()).lines();
        let (say, heard) = channel();
        std::thread::spawn(move || lines.map_while(Result::ok).try_for_each(|line| say.send(line)));
        Following { running, lines: heard }
    }

    fn next(&self) -> String {
        let line = self.lines.recv_timeout(Duration::from_secs(20));
        line.expect("it writes a line")
    }

    fn json(&self) -> Value {
        serde_json::from_str(&self.next()).unwrap()
    }
}

impl Drop for Following {
    fn drop(&mut self) {
        let _ = self.running.kill();
        let _ = self.running.wait();
    }
}

#[test]
fn it_goes_on_with_each_step_that_fits() {
    let (ada, ben) = done();
    let last = ada.last();
    // The variable changes nothing, because programs read this.
    let all = Following::new(&ada, &[("DNA_FORMAT", "text")], &[]);
    let of_ben = Following::new(&ada, &[], &["--only", "Ben"]);
    let of_ann = Following::new(&ada, &[], &["Ann", "--since", "2020-01-01", "--format", "text"]);
    assert_eq!(all.json(), json!({ "point": last }), "R1371");
    assert_eq!(of_ben.json(), json!({ "point": last }), "R1371");
    assert_eq!(of_ann.next(), "point: beginning", "R1371");
    for did in ["added", "added", "added", "corrected"] {
        let line = of_ann.next();
        assert!(line.contains(&format!("  {did}  Ann (")), "R1371: {line}");
    }

    ada.done(&["fact", "remove", "Ann", "city"]);
    // Nobody is told of what the view does not show.
    ada.done(&["datum", "add", "Secret", "--view", "other"]);
    ada.done(&["service", "stop"]);
    ada.done(&["datum", "add", "Tom", "says=one\ntwo", "--by", "Ben"]);
    let removed = all.json();
    assert_eq!(removed["did"], "removed", "R1371: {removed}");
    assert_eq!(removed["was"], json!({ "content": "Oslo" }), "R1371: {removed}");
    for part in [
        "recorded_at",
        "by",
        "did",
        "about",
        "field",
        "value",
        "was",
        "datum",
        "point",
    ] {
        assert!(removed.get(part).is_some(), "R1371: {part}: {removed}");
    }
    assert_eq!(removed["names"][removed["about"].as_str().unwrap()], "Ann", "R1371");
    for following in [&all, &of_ben] {
        for field in [false, true] {
            let step = following.json();
            assert_eq!(step["by"], ben, "R1371: {step}");
            assert_eq!(step["field"].is_string(), field, "R1371: the earliest first: {step}");
        }
    }
    assert!(of_ann.next().contains("was: Oslo"), "R1371");
    ada.done(&["fact", "add", "Ann", "says=one\ntwo"]);
    let line = of_ann.next();
    assert!(line.ends_with("value: one\\ntwo"), "R1371: one line for a step: {line}");
}

/// commands#R1371: every step of a long history and each once, whatever is recorded meanwhile, and also when the service
/// ends without a word.
#[test]
fn it_leaves_out_no_step_and_repeats_none() {
    let ada = Ada::new();
    let many = |from: usize, many: usize| {
        let datums: Vec<Value> = (from..from + many).map(|at| json!({ "content": at })).collect();
        let request = json!({ "do": "capture", "by": ada.me, "view": "chat", "datums": datums });
        ada.json(&["request", &request.to_string()])["ids"]
            .as_array()
            .unwrap()
            .clone()
    };
    let mut made = many(0, 3000);
    let following = Following::new(&ada, &[], &["--since", "beginning", "--only", "Ada"]);
    assert_eq!(following.json(), json!({ "point": "beginning" }), "R1371");
    // While the pages of what there is are read.
    made.extend(many(3000, 150));
    let mut heard: Vec<Value> = vec![];
    let hear = |heard: &mut Vec<Value>, made: &[Value]| {
        while heard.last().is_none_or(|step| step["datum"] != *made.last().unwrap()) {
            heard.push(following.json());
        }
    };
    hear(&mut heard, &made);
    let door = std::fs::read_to_string(ada.place.store().with_extension("dna.door"));
    let door: Value = serde_json::from_str(&door.unwrap()).unwrap();
    let process = door["process"].as_u64().unwrap().to_string();
    let killed = Command::new("kill").args(["-9", &process]).status().unwrap();
    assert!(killed.success());
    made.extend(many(3150, 120));
    hear(&mut heard, &made);
    let of_notes: Vec<Value> = heard.iter().map(|step| step["datum"].clone()).collect();
    let begin = of_notes.iter().position(|one| *one == made[0]).unwrap();
    assert_eq!(of_notes[begin..], made, "R1371");
    // Whoever goes on from the point of a line that ends its change has lost nothing.
    for pair in heard.windows(2) {
        assert_eq!(pair[0]["ends_change"], pair[0]["point"] != pair[1]["point"], "R1371");
    }
}

/// commands#R577: a time as text shows it is taken where a time is typed. Any other time without a zone is in UTC.
#[test]
fn a_time_that_text_shows_can_be_typed() {
    let ada = Ada::new();
    ada.done(&["datum", "add", "Pool"]);
    let set = [("TZ", "Asia/Tokyo"), ("DNA_VIEW", "chat"), ("DNA_BY", "Ada")];
    let done = |typed: &[&str]| ada.place.run_with(&set, typed).done();
    let shown = done(&["log", "--limit", "1", "--format", "text"]);
    let row = shown.lines().nth(2).unwrap().trim();
    let time = &row[.."2026-12-28 12:39".len()];
    assert!(done(&["log", "--since", time]).contains("added,Pool"), "R577: {time}");
    // The same digits in UTC are nine hours from now.
    let told = ada.place.run_with(&set, &["log", "--since", &time.replace(' ', "T")]);
    assert_eq!(told.status, 1, "R1375: {}", told.out);
    assert!(told.out.contains("cause: later-than-now"), "R1375: {}", told.out);
    let since = "2026-01-02 08:30";
    done(&["fact", "add", "Pool", "open=true", "--since", since]);
    let facts = done(&["fact", "show", "Pool", "open", "--format", "text"]);
    assert!(facts.contains(since), "R577: {facts}");
    let facts = done(&["fact", "show", "Pool", "open"]);
    assert!(facts.contains("2026-01-01T23:30:00"), "R577: {facts}");
    let held = |at: &str| done(&["fact", "show", "Pool", "open", "--at", at]).contains("true");
    assert!(held("2026-01-02 08:30") && !held("2026-01-02 08:29"), "R577");
    assert!(held("2026-01-01T23:30") && !held("2026-01-01T23:29"), "R577");
}

/// commands#R577: a time in the hour that comes twice is read as the first of the two, and one in UTC is exact.
#[test]
fn an_hour_that_comes_twice_is_read_as_the_first() {
    let ada = Ada::new();
    ada.done(&["datum", "add", "Pool"]);
    ada.done(&["fact", "add", "Pool", "open=true", "--since", "2026-11-01T06:30Z"]);
    let set = [("TZ", "America/New_York"), ("DNA_VIEW", "chat"), ("DNA_BY", "Ada")];
    let done = |typed: &[&str]| ada.place.run_with(&set, typed).done();
    let shown = done(&["fact", "show", "Pool", "open", "--format", "text"]);
    assert!(shown.contains("2026-11-01 01:30"), "R577: {shown}");
    let held = |at: &str| done(&["fact", "show", "Pool", "open", "--at", at]).contains("true");
    assert!(!held("2026-11-01 01:30") && held("2026-11-01T06:30Z"), "R577");
}

/// commands#{R577, R1371}: nothing was recorded yet at a later time, and each command that asks so offers a next step.
#[test]
fn a_time_later_than_now_is_refused_with_a_next_step() {
    let ada = Ada::new();
    for typed in [
        &["log", "--since", "2999-01-01"][..],
        &["datum", "show", "Ada", "--recorded-by", "2999-01-01 08:30"],
    ] {
        let told = ada.run(typed);
        assert!(told.out.contains("cause: later-than-now"), "R1375: {}", told.out);
        assert!(told.help()[0].ends_with("log --all"), "{typed:?}: {}", told.out);
    }
    let told = ada.run(&["log", "--follow", "--since", "2999-01-01"]);
    let refused: Value = serde_json::from_str(&told.err).unwrap();
    assert_eq!(refused["cause"], "later-than-now", "R1371: {refused}");
    assert!(
        refused["help"][0].as_str().unwrap().ends_with("log --all"),
        "R1371: {refused}"
    );
}

/// commands#R577: a question as of a time that text shows leaves nothing out that text shows with that time.
#[test]
fn as_of_a_minute_takes_in_all_of_it() {
    let ada = Ada::new();
    ada.done(&["datum", "add", "Pool"]);
    let set = [("TZ", "Asia/Tokyo"), ("DNA_VIEW", "chat"), ("DNA_BY", "Ada")];
    let done = |typed: &[&str]| ada.place.run_with(&set, typed).done();
    // What was recorded just now, while its minute may not be over.
    let shown = done(&["log", "--limit", "1", "--format", "text"]);
    let time = &shown.lines().nth(2).unwrap().trim()[.."2026-12-28 12:39".len()];
    assert!(
        done(&["datum", "show", "Pool", "--recorded-by", time]).contains("name: Pool"),
        "R577: {time}"
    );
    // A next page asks the same, also when the minute is over by then.
    done(&["datum", "add", "Lake"]);
    ada.done(&["list", "add", "waters", "--alias", "waters"]);
    ada.done(&["list", "change", "waters", "--add", "Pool", "--add", "Lake"]);
    let shown = done(&["log", "--limit", "1", "--format", "text"]);
    let now = &shown.lines().nth(2).unwrap().trim()[.."2026-12-28 12:39".len()];
    for option in ["--recorded-by", "--at"] {
        let first = ada
            .place
            .run_with(&set, &["list", "show", "waters", "--limit", "1", option, now]);
        assert!(first.out.contains("Pool"), "R577: {}", first.out);
        let help = first.help();
        let next = help.iter().find(|line| line.contains("--cursor")).unwrap();
        let second = ada.follow(next);
        assert!(second.out.contains("Lake"), "R577, R581: {next}: {}", second.out);
    }
    // Half a minute after 08:30 here.
    done(&["fact", "add", "Pool", "open=true", "--since", "2026-01-01T23:30:30Z"]);
    let held = |at: &str| done(&["fact", "show", "Pool", "open", "--at", at]).contains("true");
    assert!(held("2026-01-02 08:30") && !held("2026-01-02 08:29"), "R577");
    for full in ["2026-01-01T23:30", "2026-01-01T23:30:29Z", "2026-01-02T08:30:29+09:00"] {
        assert!(!held(full), "R577: {full} stays as it is");
    }
}
