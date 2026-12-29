//! `dna field`, and what other commands say of fields (reach#R1334 to R1338). The examples of the spec are run as they stand.

use super::{Place, Told};
use serde_json::Value;

/// A store with two views, where Ada said what Tom and Ben do in `mission`, and `due` is only used in `general`.
struct World {
    place: Place,
}

impl World {
    fn new() -> Self {
        let world = World { place: Place::new() };
        world.place.run(&["init", "--by", "Ada"]).done();
        world
            .place
            .run(&["view", "add", "mission", "--by", "Ada", "--include", "Ada"])
            .done();
        world.done("general", &["datum", "add", "Zed", "due=now"]);
        for name in ["Bot", "Tom", "Ben", "Eve", "Milk"] {
            world.done("mission", &["datum", "add", name]);
        }
        world.done("mission", &["fact", "add", "Tom", "job=nurse"]);
        world.done("mission", &["fact", "add", "Ben", "job=cook"]);
        world
    }

    /// Runs a command. One that records something is said by Ada.
    fn run(&self, view: &str, typed: &[&str]) -> Told {
        let records = ["add", "change", "remove", "correct"].contains(&typed[1]);
        let by: &[&str] = if records && !typed.contains(&"--by") {
            &["--by", "Ada"]
        } else {
            &[]
        };
        let view: &[&str] = if view.is_empty() { &[] } else { &["--view", view] };
        self.place.run(&[typed, by, view].concat())
    }

    fn done(&self, view: &str, typed: &[&str]) -> String {
        self.run(view, typed).done()
    }

    fn json(&self, view: &str, typed: &[&str]) -> Value {
        serde_json::from_str(&self.done(view, &[typed, &["--format", "json"]].concat())).unwrap()
    }

    /// Runs one that is refused, and gives the message, the cause, and what is offered.
    fn refused(&self, typed: &[&str]) -> (String, String, Vec<String>) {
        let told = self.run("mission", &[typed, &["--format", "json"]].concat());
        assert_ne!(told.status, 0, "{typed:?}: {}", told.out);
        let refused: Value = serde_json::from_str(told.err.lines().last().unwrap()).unwrap();
        let text = |name: &str| refused[name].as_str().unwrap_or_default().to_owned();
        let help = refused["help"].as_array().cloned().unwrap_or_default();
        let help = help.iter().map(|one| self.plain(one.as_str().unwrap())).collect();
        (self.plain(&text("message")), text("cause"), help)
    }

    /// An answer or an offer without the store that it names, and with `x` for the mark of its identities.
    fn plain(&self, text: &str) -> String {
        let about = self.place.json(&["store", "show"]);
        let mark = about["store"].as_str().unwrap().to_owned();
        let text = text.replace(&format!("--store {} ", self.place.store().display()), "");
        text.replace(&format!("{mark}/"), "x/")
    }

    fn id(&self, view: &str, field: &str) -> String {
        let one = self.json(view, &["field", "show", field]);
        one["field"]["id"].as_str().unwrap().to_owned()
    }
}

fn offers(world: &World, text: &str) -> Vec<String> {
    let lines = text.lines().skip_while(|line| !line.starts_with("help["));
    lines.skip(1).map(|line| world.plain(line.trim())).collect()
}

fn line<'t>(text: &'t str, name: &str) -> &'t str {
    let start = format!("{name}: ");
    let found = text.lines().find_map(|line| line.strip_prefix(&start));
    found.unwrap_or_else(|| panic!("no {name} in {text}"))
}

/// reach#R1334, R1335, R584, R1332
#[test]
fn the_fields_of_a_view_are_listed_with_what_each_is_for() {
    let world = World::new();
    world.done(
        "mission",
        &[
            "field",
            "change",
            "job",
            "--description",
            "What someone does for a living",
        ],
    );
    let made = world.done(
        "mission",
        &[
            "field",
            "add",
            "works_on",
            "--description",
            "The work that someone does now",
        ],
    );
    assert!(line(&made, "field").starts_with("works_on ("), "R1336: {made}");
    assert_eq!(line(&made, "description"), "The work that someone does now", "R1336");
    let listed = world.done("mission", &["field", "list"]);
    let (job, works_on) = (world.id("mission", "job"), world.id("mission", "works_on"));
    let rows = format!(
        "fields[2]{{name,description,used,field}}:\n  job,What someone does for a living,2,{job}\n  \
         works_on,The work that someone does now,0,{works_on}\nbuilt_in[3]{{name,description,used,field}}:\n  \
         \"dna:by\",Who recorded it. DNA fills it in,null,\"dna:by\"\n"
    );
    assert!(listed.starts_with(&rows), "R1334: {listed}");
    assert_eq!(line(&listed, "not_in_view"), "1 field", "R1334");
    assert_eq!(
        offers(&world, &listed),
        ["dna field show job --view mission", "dna field list --all"],
        "R1334"
    );
    let alone = world.place.run(&["field", "--view", "mission"]).done();
    assert_eq!(alone, listed, "R584");
    let all = world.done("", &["field", "list", "--all"]);
    assert!(
        all.starts_with("fields[3]") && !all.contains("not_in_view"),
        "R1334: {all}"
    );
    assert_eq!(world.place.run(&["field", "list"]).status, 1, "R1182: it needs a view");

    let shown = world.done("mission", &["field", "show", "job"]);
    let names: Vec<&str> = shown.lines().filter_map(|line| line.split([':', '[']).next()).collect();
    assert_eq!(
        names[..10],
        [
            "field",
            "name",
            "description",
            "aliases",
            "by",
            "recorded_at",
            "reads",
            "used",
            "newest",
            "  Ben (".split('(').next().unwrap()
        ]
        .map(|one| if one == "  Ben " { names[9] } else { one }),
        "R1335: {shown}"
    );
    assert!(
        shown.contains("newest[2]{thing,value,by,fact}:\n  Ben ("),
        "R1335: {shown}"
    );
    assert_eq!(
        offers(&world, &shown),
        [
            "dna datum search job=cook --view mission",
            "dna field change job --description <text> --by <your-identity> --view mission"
        ],
        "R1335"
    );
    let outside = world.done("mission", &["field", "show", "due"]);
    assert_eq!(line(&outside, "not_in_view"), "true", "R1335, ask#R1333");
    assert!(
        offers(&world, &outside).contains(&"dna field show due --all".into()),
        "R1335"
    );
    let word = world.done("mission", &["field", "show", "dna:name"]);
    assert!(
        word.contains("built_in: true") && !word.contains("recorded_at"),
        "R1335: {word}"
    );
    assert!(!offers(&world, &word).concat().contains("field change"), "R1335");
}

/// reach#R1334
#[test]
fn a_view_in_which_nobody_made_a_field_says_so() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let world = World { place };
    let listed = world.done("general", &["field", "list"]);
    assert_eq!(line(&listed, "fields"), "0 fields that somebody made", "R1334");
    assert_eq!(
        offers(&world, &listed),
        ["dna field add <name> --description <text> --by <your-identity> --view general"],
        "R1334"
    );
}

/// reach#R1334, R581
#[test]
fn a_list_of_fields_stops_at_30_and_full_shows_all() {
    let world = World::new();
    for at in 0..30 {
        world.done("mission", &["field", "add", &format!("f{at}")]);
    }
    let listed = world.done("mission", &["field", "list"]);
    assert!(listed.starts_with("fields_count: 31\nfields[30]"), "R581: {listed}");
    let more = offers(&world, &listed);
    let more = more.iter().find(|one| one.contains("--limit all")).expect("R581");
    let full = world.place.follow(
        &format!("dna --store {} {}", world.place.store().display(), &more[4..]),
        "",
    );
    assert!(full.done().contains("fields[31]"), "R1334");
    // A program gets all of them, and with `--limit` is told that there are more.
    let json = world.json("mission", &["field", "list"]);
    assert_eq!(json["fields"].as_array().unwrap().len(), 31, "R576");
    let json = world.json("mission", &["field", "list", "--limit", "30"]);
    assert_eq!(json["fields"].as_array().unwrap().len(), 30, "R1334");
    assert_eq!(
        (&json["fields_count"], &json["more"]),
        (&31.into(), &true.into()),
        "R1334"
    );
}

/// reach#R1334, ask#R1332
#[test]
fn a_field_with_very_many_facts_says_more_than_100_or_at_least() {
    let world = World::new();
    let (job, view) = (world.id("mission", "job"), "mission");
    let tom = world.json(view, &["datum", "search", "Tom"]);
    let tom = tom["answers"][0]["datums"][0]["id"].clone();
    let ada = world.json(view, &["fact", "show", "Tom", "dna:by"]);
    let ada = ada["state"][0]["facts"][0]["connects"]["value"][0].clone();
    let put = |many: usize, starts: Option<&str>| {
        let mut connects = serde_json::json!({ "subject": tom, "field": job, "added_beside": job });
        let mut datums = vec![];
        if let Some(starts) = starts {
            datums.push(serde_json::json!({ "key": "start", "content": starts }));
            connects["starts_at"] = "#start".into();
        }
        datums.extend((0..many).map(|at| serde_json::json!({ "content": at, "connects": connects })));
        let capture = serde_json::json!({ "do": "capture", "by": ada, "view": view, "datums": datums });
        world.place.run(&["request", &capture.to_string()]).done();
    };
    put(110, None);
    let shown = world.done(view, &["field", "show", "job"]);
    assert_eq!(line(&shown, "used"), "more than 100", "R1335: {shown}");
    let listed = world.done(view, &["field", "list"]);
    assert!(listed.contains(",more than 100,"), "R1334: {listed}");
    // Those that start later do not hold, and 3 others are among the 1,000 that are looked at.
    put(997, Some("2999-01-01"));
    let shown = world.done(view, &["field", "show", "job"]);
    assert_eq!(line(&shown, "used"), "at least 3", "R1335: {shown}");
}

/// reach#R1336, facts#R1281
#[test]
fn a_name_that_does_not_fit_is_offered_as_one_that_does() {
    let world = World::new();
    let (_, cause, help) = world.refused(&["field", "add", "due date", "--description", "When it is due"]);
    assert_eq!(cause, "not-a-name", "R1336");
    assert_eq!(
        help,
        ["dna field add due_date --description 'When it is due' --by Ada --view mission"],
        "R1336"
    );
    let (_, cause, help) = world.refused(&["field", "change", "job", "--name", "paid work"]);
    assert_eq!(cause, "not-a-name", "R1337");
    assert_eq!(
        help,
        ["dna field change job --name paid_work --by Ada --view mission"],
        "R1337"
    );
}

/// reach#R1337
#[test]
fn an_older_name_is_freed_whatever_letter_case_its_alias_has() {
    let world = World::new();
    let told = world.done("mission", &["field", "change", "job", "--name", "JOB"]);
    assert!(
        !told.contains("still leads"),
        "R1337: it is the same but for letter case: {told}"
    );
    assert!(
        !told.contains("alias remove"),
        "R1337: only that alias leads to it: {told}"
    );
    let told = world.done("mission", &["field", "change", "JOB", "--name", "Profession"]);
    assert_eq!(line(&told, "note"), r#""\"JOB\" still leads to it""#, "R1337");
    let free = "dna alias remove field:job --by Ada --view mission".to_owned();
    assert!(offers(&world, &told).contains(&free), "R1337: {told}");
    world.done("mission", &["alias", "remove", "field:job"]);
    assert_eq!(world.refused(&["field", "show", "JOB"]).1, "not-named", "R1337");
    let id = world.id("mission", "profession");

    // Back to an older name in another letter case, and then all that is offered is done: the name goes on leading to it.
    world.done("mission", &["field", "change", "profession", "--name", "work"]);
    let told = world.done("mission", &["field", "change", "work", "--name", "PROFESSION"]);
    let all = offers(&world, &told);
    let removes: Vec<_> = all.iter().filter(|one| one.contains("alias remove")).collect();
    assert_eq!(
        removes,
        ["dna alias remove field:work --by Ada --view mission"],
        "R1337: {told}"
    );
    world.done("mission", &["alias", "remove", "field:work"]);
    assert_eq!(world.id("mission", "profession"), id, "R1337");
    // ask#R1332: the alias has another letter case than the name, and the list has the name.
    let listed = world.done("mission", &["field", "list"]);
    assert!(listed.contains("\n  PROFESSION,"), "R1334: {listed}");
}

/// reach#R1334, R1335, ask#R1332, R1333
#[test]
fn a_field_is_shown_by_the_name_that_one_types() {
    let world = World::new();
    world.done("mission", &["fact", "add", "job", "dna:name=Profession"]);
    let listed = world.done("mission", &["field", "list"]);
    assert!(listed.contains("\n  job,"), "R1334: {listed}");
    assert!(!listed.contains("Profession"), "R1334: {listed}");
    assert_eq!(offers(&world, &listed)[0], "dna field show job --view mission", "R1334");
    let shown = world.done("mission", &["field", "show", "job"]);
    assert_eq!(
        (line(&shown, "name"), line(&shown, "called")),
        ("job", "Profession"),
        "R1335"
    );
}

/// ask#R1330
#[test]
fn who_recorded_a_thing_is_told_of_those_that_are_asked_for_alone() {
    let world = World::new();
    world.done("mission", &["datum", "add", "Tea", "--by", "Bot"]);
    let show = |who: &str| world.done("mission", &["fact", "show", "Tea", "dna:by", "--only", who]);
    assert!(show("Bot").contains("  Bot ("), "R1330: {}", show("Bot"));
    assert!(!show("Ada").contains("  Bot ("), "R1330: {}", show("Ada"));
    let find = |who: &str| world.done("mission", &["datum", "search", "dna:by=@Bot", "--only", who]);
    assert!(find("Bot").contains(",Tea,"), "R1330: {}", find("Bot"));
    assert!(!find("Ada").contains(",Tea,"), "R1330: {}", find("Ada"));
}

/// Runs commands at one moment, each in its view, and gives how each ended.
fn at_once(world: &World, all: &[(&str, Vec<String>)]) -> Vec<Told> {
    let start = std::sync::Barrier::new(all.len());
    let run = |view: &str, typed: &[String]| {
        start.wait();
        world.run(view, &typed.iter().map(String::as_str).collect::<Vec<_>>())
    };
    std::thread::scope(|scope| {
        let all: Vec<_> = all
            .iter()
            .map(|(view, typed)| scope.spawn(|| run(view, typed)))
            .collect();
        all.into_iter().map(|one| one.join().unwrap()).collect()
    })
}

/// reach#R1336, R1337
#[test]
fn of_those_that_make_or_change_a_field_at_one_moment_nobody_makes_a_second() {
    let world = World::new();
    let words = |all: &[&str]| all.iter().map(|one| (*one).to_owned()).collect::<Vec<_>>();
    for round in 0..4 {
        let name = format!("new{round}");
        let views = ["mission", "general"].into_iter().cycle().take(8);
        let all: Vec<_> = views.map(|view| (view, words(&["field", "add", &name]))).collect();
        let told = at_once(&world, &all);
        assert_eq!(told.iter().filter(|one| one.status == 0).count(), 1, "R1336");
        assert!(
            told.iter()
                .all(|one| one.status == 0 || one.out.contains("already-there") || one.err.contains("already-there")),
            "R1336"
        );
    }
    let all: Vec<_> = (0..8)
        .map(|at| {
            let text = format!("Work {at}");
            ("mission", words(&["field", "change", "job", "--description", &text]))
        })
        .collect();
    for one in at_once(&world, &all) {
        let told = format!("{}{}", one.out, one.err);
        assert!(
            one.status == 0
                || told.contains("others recorded something about this field at the same moment")
                    && told.contains("Send the command again")
                    && told.contains("field change job --description"),
            "R1337: {told}"
        );
    }
    // Each took the place of the one before, so one holds.
    let shown = world.json("mission", &["fact", "show", "job", "dna:description"]);
    assert_eq!(
        shown["state"][0]["facts"].as_array().unwrap().len(),
        1,
        "R1337: {shown}"
    );
}

/// reach#R1338
#[test]
fn who_makes_a_field_is_led_to_those_that_are_there() {
    let world = World::new();
    let told = world.done("mission", &["fact", "add", "Eve", "occupation=nurse", "--by", "Bot"]);
    assert_eq!(
        offers(&world, &told),
        [
            "dna fact show Eve occupation --history --view mission",
            "dna field list --view mission"
        ],
        "R1338"
    );
    let told = world.done("mission", &["datum", "add", "Rust", "kind=language"]);
    assert!(
        offers(&world, &told).contains(&"dna field list --view mission".into()),
        "R1338"
    );
    let told = world.done("mission", &["fact", "add", "Ada", "job=boss"]);
    assert!(
        !offers(&world, &told).concat().contains("field list"),
        "R1338: it made none"
    );
    // The first field of a view leads nowhere.
    world
        .place
        .run(&["view", "add", "side", "--by", "Ada", "--include", "Ada"])
        .done();
    let told = world.done("side", &["fact", "add", "Ada", "x=1", "y=2"]);
    assert!(!offers(&world, &told).concat().contains("field list"), "R1338: {told}");
}

/// reach#R1336
#[test]
fn a_name_that_leads_to_a_field_makes_no_second_one_but_on_purpose() {
    let world = World::new();
    world.done(
        "mission",
        &[
            "field",
            "change",
            "job",
            "--description",
            "What someone does for a living",
        ],
    );
    let (job, due) = (
        world.plain(&world.id("mission", "job")),
        world.plain(&world.id("general", "due")),
    );
    let task = ["field", "add", "Job", "--description", "A task of the build"];
    let (message, cause, help) = world.refused(&task);
    assert_eq!(
        message,
        format!("\"Job\" is a field already: job ({job}) in mission, What someone does for a living"),
        "R1336"
    );
    assert_eq!(cause, "already-there", "R1336");
    assert_eq!(
        help,
        [
            "dna field show Job --view mission",
            "dna field change Job --description 'A task of the build' --by Ada --view mission"
        ],
        "R1336"
    );
    let loan = ["field", "add", "due", "--description", "When a loan ends"];
    let (message, _, help) = world.refused(&loan);
    assert_eq!(
        message,
        format!("\"due\" is a field already: due ({due}) in general"),
        "R1336"
    );
    assert_eq!(
        help,
        [
            "dna field show due --view mission",
            "dna field change due --description 'When a loan ends' --by Ada --view mission",
            "dna field add due --description 'When a loan ends' --another --by Ada --view mission"
        ],
        "R1336"
    );
    let another = [&loan[..], &["--another"]].concat();
    world.done("mission", &another);
    assert_ne!(world.id("mission", "due"), world.id("general", "due"), "R1336");
    let (_, cause, help) = world.refused(&another);
    assert_eq!(cause, "already-there", "R1336: one is in the view now");
    assert!(!help.concat().contains("--another"), "R1336: {help:?}");
    // In the whole store the text leads to both, and each is named by its identity.
    world
        .place
        .run(&["view", "add", "side", "--by", "Ada", "--include", "Ada"])
        .done();
    let told = world.run("side", &loan);
    assert!(
        told.err.contains("2 fields") || told.out.contains("2 fields"),
        "R1336: {}{}",
        told.out,
        told.err
    );
    let told = told.help().join("\n");
    assert_eq!(told.matches("field show").count(), 2, "R1336: {told}");
    assert!(
        told.contains("--another") && !told.contains("field change due"),
        "R1336: {told}"
    );

    for (name, cause) in [
        ("a b", "not-a-name"),
        ("dna:x", "not-a-name"),
        ("dna:name", "not-a-name"),
        (" ", "not-named"),
    ] {
        assert_eq!(world.refused(&["field", "add", name]).1, cause, "R1336: {name}");
    }
    let told = world.done("mission", &["field", "add", "text"]);
    assert!(line(&told, "note").contains("dna:text"), "R1336, R1281: {told}");
}

/// reach#R1337
#[test]
fn a_field_that_gets_another_name_stays_the_same() {
    let world = World::new();
    let id = world.id("mission", "job");
    let told = world.done(
        "mission",
        &[
            "field",
            "change",
            "job",
            "--name",
            "profession",
            "--description",
            "For a living",
        ],
    );
    assert_eq!(
        world.plain(line(&told, "field")),
        format!("profession ({})", world.plain(&id)),
        "R1337"
    );
    assert_eq!(line(&told, "note"), r#""\"job\" still leads to it""#, "R1337");
    assert_eq!(
        offers(&world, &told),
        [
            "dna field show profession --view mission",
            "dna alias remove field:job --by Ada --view mission"
        ],
        "R1337"
    );
    let shown = world.json("mission", &["field", "show", "job"]);
    assert_eq!(
        (&shown["field"]["id"], &shown["field"]["used"]),
        (&id.clone().into(), &2.into()),
        "R1337"
    );
    assert_eq!(shown["field"]["description"], "For a living", "R1337");
    // Both hold a value now, and each is changed as `fact change` does. A name that leads to it already adds no alias.
    world.done(
        "mission",
        &[
            "field",
            "change",
            "profession",
            "--name",
            "job",
            "--description",
            "Paid work",
        ],
    );
    let shown = world.json("mission", &["field", "show", &id]);
    assert_eq!(
        (&shown["field"]["name"], &shown["field"]["description"]),
        (&"job".into(), &"Paid work".into())
    );
    assert_eq!(
        shown["field"]["aliases"],
        serde_json::json!(["field:job", "field:profession"]),
        "R1337"
    );
    let past = world.json("mission", &["fact", "show", &id, "dna:description", "--history"]);
    assert!(
        past.to_string().contains("For a living"),
        "R1337: the one before stays: {past}"
    );
    // The offered command frees the older name.
    world.done("mission", &["alias", "remove", "field:profession"]);
    world.done("mission", &["field", "add", "profession"]);

    // All or nothing.
    let last = world.place.json(&["store", "show"])["last"]["id"].clone();
    for (typed, cause) in [
        (
            &["field", "change", "job", "--name", "profession", "--description", "no"][..],
            "already-there",
        ),
        (
            &["field", "change", "job", "--description", "no", "--name", "a b"],
            "not-a-name",
        ),
        (&["field", "change", "dna:name", "--description", "no"], "of-dna"),
        (&["field", "change", "nothing", "--description", "no"], "not-named"),
        (&["field", "change", "job"], "not-understood"),
    ] {
        let (_, told, help) = world.refused(typed);
        assert_eq!(told, cause, "R1337: {typed:?}");
        assert!(!help.concat().contains("--another"), "R1337: {help:?}");
    }
    assert_eq!(world.place.json(&["store", "show"])["last"]["id"], last, "R1337");
}

/// ask#R1330, reach#R1281, store#R1294
#[test]
fn who_recorded_a_thing_is_asked_with_a_field_that_takes_no_fact() {
    let world = World::new();
    let (message, cause, help) = world.refused(&["fact", "add", "Milk", "dna:by=Ben"]);
    assert_eq!(
        message,
        "the field `dna:by` takes no new fact, because DNA fills it in. Say it in a field of your own, such as `by`"
    );
    assert_eq!(cause, "takes-no-fact", "R1294");
    assert_eq!(help, ["dna fact add Milk by=Ben --by Ada --view mission"], "R1281");
    let shown = world.done("mission", &["fact", "show", "Milk", "dna:by"]);
    assert!(
        shown.starts_with("facts[1]{links_to,by,fact}:\n  Ada ("),
        "R1330: {shown}"
    );
    let found = world.done("mission", &["datum", "search", "dna:by=@Ada"]);
    assert!(found.contains("{datum,name,field,links_to}:"), "R1330: {found}");
    assert!(found.contains(",Milk,\"dna:by\",Ada ("), "R1330: {found}");
    let (_, cause, _) = world.refused(&["fact", "remove", "Milk", "dna:by"]);
    assert_eq!(cause, "no-fact", "R1330");
    let added = world.done("mission", &["fact", "add", "Milk", "by=Ben"]);
    assert!(
        line(&added, "note").contains("Ada recorded this thing"),
        "R1281: {added}"
    );
    let offered = offers(&world, &added);
    assert!(
        offered
            .iter()
            .any(|one| one.starts_with("dna fact show") && one.contains("dna:by")),
        "R1281"
    );
    let none = world.done("mission", &["datum", "search", "by=Ada"]);
    assert_eq!(
        offers(&world, &none)[0],
        "dna datum search dna:by=@Ada --view mission",
        "R1281"
    );
    let none = world.done("mission", &["datum", "search", "by=nobody"]);
    assert!(!offers(&world, &none).concat().contains("dna:by"), "R1281: {none}");
}

/// reach#R1042, R1043
#[test]
fn a_description_holds_words_and_links_to_nothing() {
    let world = World::new();
    let (_, cause, help) = world.refused(&["field", "change", "job", "--description", "@Ada"]);
    assert_eq!(cause, "no-link", "R1042");
    assert_eq!(
        help,
        ["dna field change job --description @@Ada --by Ada --view mission"],
        "R1042"
    );
    let told = world.done("mission", &["fact", "add", "job", "dna:description=Ada"]);
    assert!(!told.contains("could_link"), "R1043: {told}");
}
