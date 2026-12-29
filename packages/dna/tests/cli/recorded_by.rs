//! `datum remove --recorded-by` (reach#R1343), and the undo of it (reach#R1171).

use super::{Place, Told};
use serde_json::{json, Value};

struct World {
    place: Place,
    mark: String,
}

/// Every identity by the place where it came first, so that two texts can be compared whatever the numbers are.
fn numbered(text: &str) -> String {
    let (mut seen, mut told) = (vec![], String::new());
    let mut parts = text.split("x/");
    told.push_str(parts.next().unwrap());
    for part in parts {
        let end = part.find(|one: char| !one.is_ascii_digit()).unwrap_or(part.len());
        let at = seen.iter().position(|one| *one == &part[..end]).unwrap_or_else(|| {
            seen.push(&part[..end]);
            seen.len() - 1
        });
        told.push_str(&format!("x/{at}{}", &part[end..]));
    }
    told
}

impl World {
    /// The world of the example: `general` includes `mission`, where Ada, Ben and Bot are known.
    fn new() -> World {
        let place = Place::new();
        place.json(&["view", "add", "general", "--by", "Ada"]);
        let about = place.json(&["store", "show"]);
        let mark = about["store"].as_str().unwrap().to_owned();
        let world = World { place, mark };
        world.done(&["view", "add", "mission", "--by", "Ada", "--view", "general"]);
        world.done(&["view", "add", "crew", "--by", "Ada", "--view", "general"]);
        world.done(&["datum", "add", "Kim", "--view", "crew", "--by", "Ada"]);
        world.done(&["datum", "add", "Lee", "--view", "crew", "--by", "Ada"]);
        world.add("Bot", "Ada");
        world
    }

    fn run(&self, typed: &[&str]) -> Told {
        self.place.run(typed)
    }

    fn done(&self, typed: &[&str]) -> String {
        self.run(typed).done()
    }

    fn json(&self, typed: &[&str]) -> Value {
        serde_json::from_str(&self.done(&[&["--format", "json"], typed].concat())).unwrap()
    }

    fn add(&self, name: &str, by: &str) -> String {
        let added = self.json(&["datum", "add", name, "--view", "mission", "--by", by]);
        added["datum"].as_str().or(added["ids"][0].as_str()).unwrap().to_owned()
    }

    fn captured(&self, by: &str, datums: Value) -> Vec<String> {
        let shown = self.json(&["datum", "show", by, "--view", "mission"]);
        let by = shown["datum"]["id"]
            .as_str()
            .or(shown["datum"].as_str())
            .unwrap()
            .to_owned();
        let request = json!({ "do": "capture", "by": by, "view": "mission", "datums": datums }).to_string();
        let ids = self.json(&["request", &request])["ids"].clone();
        ids.as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_str().unwrap().to_owned())
            .collect()
    }

    fn plain(&self, text: &str) -> String {
        let text = text.replace(&format!("--store {} ", self.place.store().display()), "");
        text.replace(&format!("{}/", self.mark), "x/")
    }

    fn told(&self, typed: &str) -> String {
        let typed: Vec<&str> = typed.split(' ').collect();
        let told = self.run(&typed[1..]);
        self.plain(&told.out)
    }

    fn assert_shows(&self, typed: &str, expected: &str) {
        let told = self.told(typed);
        let told = told
            .split("help[")
            .next()
            .filter(|_| !expected.contains("help["))
            .unwrap_or(&told);
        assert_eq!(
            numbered(told.trim_end()),
            numbered(expected.trim_end()),
            "{typed}\n{told}"
        );
    }
}

/// reach#R1343, capture#R1339 to R1342, as the example of the spec has it.
#[test]
fn the_example_of_the_spec() {
    let world = World::new();
    let todo = world.add("todo", "Ada");
    let bread = world.add("Bread", "Ada");
    let later = world.add("later", "Bot");
    let milk = world.add("Milk", "Bot");
    let ben = world.add("Ben", "Bot");
    let eggs = [world.add("Eggs", "Bot"), world.add("Eggs", "Bot")];
    let placed = world.captured("Bot", json!([{ "connects": { "member": milk, "set": later } }]));
    world.done(&[
        "fact",
        "change",
        &todo,
        "dna:name=tasks",
        "--view",
        "mission",
        "--by",
        "Bot",
    ]);
    world.done(&["view", "change", "mission", "--include", "crew", "--by", "Bot"]);
    world.captured("Ada", json!([{ "connects": { "member": bread, "set": later } }]));
    world.done(&[
        "fact",
        "add",
        &bread,
        &format!("owner=@{ben}"),
        "--view",
        "mission",
        "--by",
        "Ada",
    ]);
    world.captured("Ada", json!([{ "connects": { "duplicate": eggs[0], "of": eggs[1] } }]));
    world.captured(
        "Ada",
        json!([{ "content": "a sum", "connects": { "subject": bread, "field": "dna:text", "derived_from": placed[0] } }]),
    );
    let first = "dna datum remove --recorded-by Bot --view mission --by Ada";
    let before = world.told("dna datum show Milk --view mission");
    world.assert_shows(
        first,
        r#"recorded_by: Bot (x/5)
view: mission (x/7)
would_remove[4]{what,count}:
  things and notes,1
  facts,2
  places on lists,1
  others,1
also_gone_from[1]{view,count}:
  general (x/1),1
also_changes[2]{kind,about,field,now,then,things}:
  inclusion,mission (x/7),"",crew (x/16),"",3
  value,tasks (x/21),"dna:name",tasks,todo,""
left_in_doubt: 1
newest[4]{datum,what}:
  crew is included in mission (x/45),other
  name of tasks (x/21) is tasks (x/43),fact
  Milk on later (x/39),place on a list
  Milk (x/33),thing
stays[4]{datum,by,why}:
  Eggs (x/37),Ada (x/3),Ada merged it
  Eggs (x/35),Ada (x/3),Ada merged it
  Ben (x/34),Ada (x/3),a fact by Ada links to it
  later (x/31),Ada (x/3),Ada put something on it
help[1]:
  dna datum remove --recorded-by Bot --yes --by Ada --view mission"#,
    );
    assert_eq!(
        world.told("dna datum show Milk --view mission"),
        before,
        "nothing was done"
    );
    let told = world.told("dna datum remove --recorded-by Bot --yes --by Ada --view mission");
    let expected = r#"removed[4]{what,count}:
  things and notes,1
  facts,2
  places on lists,1
  others,1
removal: x/60
help[1]:
  dna datum remove x/60 --by Ada --view mission"#;
    assert_eq!(numbered(told.trim_end()), numbered(expected));
    assert!(world.told("dna datum show Milk --view mission").contains("not-named"));
    let undo = told
        .lines()
        .last()
        .unwrap()
        .trim()
        .replace("x/", &format!("{}/", world.mark));
    let undone = world.told(&undo);
    assert!(undone.starts_with("brought_back: Milk ("), "R1171: {undone}");
    assert_eq!(world.told("dna datum show Milk --view mission"), before);
    world.assert_shows(
        "dna datum remove --recorded-by Bott --view mission --by Ada",
        r#"error: "\"Bott\" does not exist"
cause: not-named
help[1]:
  dna datum search Bott --view mission"#,
    );
}

/// The example of what Ben said after Bot (ask#R1344): it stays, and nothing holds beside it.
#[test]
fn what_somebody_said_after_it_stays() {
    let world = World::new();
    let (eve, _) = (world.add("Eve", "Ada"), world.add("Ben", "Ada"));
    world.done(&["fact", "add", &eve, "job=pilot", "--view", "mission", "--by", "Ada"]);
    for (value, since, by) in [
        ("cook", "2026-12-10", "Bot"),
        ("captain", "2026-12-20T09:00:00Z", "Ben"),
    ] {
        let value = format!("job={value}");
        world.done(&[
            "fact", "change", &eve, &value, "--since", since, "--view", "mission", "--by", by,
        ]);
    }
    let at = "dna fact show Eve job --at 2026-12-15 --view mission";
    assert!(world.told(at).contains("cook"));
    let done = world.told("dna datum remove --recorded-by Bot --yes --view mission --by Ada");
    assert!(done.contains("facts,1"), "{done}");
    world.assert_shows(
        "dna fact show Eve job --view mission",
        r#"facts[1]{value,since,by,fact}:
  captain,"2026-12-20T09:00:00Z",Ben (x/34),x/75"#,
    );
    world.assert_shows(
        at,
        r#"facts[1]{value,by,fact}:
  pilot,Ada (x/3),x/71"#,
    );
}

/// The last part of the examples: who recorded nothing.
#[test]
fn when_nothing_can_go_it_is_said_in_words() {
    let world = World::new();
    world.add("Ben", "Ada");
    let nothing = "removed: Ben recorded nothing in mission that can be removed";
    world.assert_shows("dna datum remove --recorded-by Ben --view mission --by Ada", nothing);
    world.assert_shows(
        "dna datum remove --recorded-by Ben --yes --view mission --by Ada",
        nothing,
    );
    // What stays is told all the same.
    let list = world.add("list", "Ben");
    world.captured(
        "Ada",
        json!([{ "connects": { "member": world.add("Bread", "Ada"), "set": list } }]),
    );
    let told = world.told("dna datum remove --recorded-by Ben --view mission --by Ada");
    assert!(
        told.starts_with(nothing) && told.contains("Ada put something on it"),
        "{told}"
    );
    assert!(!told.contains("--yes"), "{told}");
}

#[test]
fn what_it_does_not_understand() {
    let world = World::new();
    for typed in [
        "datum remove --recorded-by Bot Milk --view mission --by Ada",
        "datum remove --recorded-by Bot --all --view mission --by Ada",
        "datum remove --view mission --by Ada",
        "datum remove Milk --yes --view mission --by Ada",
    ] {
        let typed: Vec<&str> = typed.split(' ').collect();
        assert_eq!(world.run(&typed).status, 2, "{typed:?}");
    }
    let no_view = world.run(&["datum", "remove", "--recorded-by", "Bot", "--by", "Ada"]);
    assert_eq!(no_view.status, 1, "{}", no_view.out);
}

/// 30 rows are shown, with the number of all, and all of them with `--limit all`.
#[test]
fn of_many_30_are_shown() {
    let world = World::new();
    let names: Vec<Value> = (0..40).map(|at| json!({ "content": format!("thing {at}") })).collect();
    let things = world.captured("Ada", json!(names));
    let said = |text: &str| -> Value {
        things
            .iter()
            .map(|id| json!({ "content": text, "connects": { "subject": id, "field": "dna:text" } }))
            .collect()
    };
    let facts = world.captured("Ada", said("old"));
    let changed = things.iter().zip(&facts).map(
        |(id, fact)| json!({ "content": "new", "connects": { "subject": id, "field": "dna:text", "replaces": fact } }),
    );
    world.captured("Bot", changed.collect());
    let made = world.captured("Bot", json!(names));
    let about = made
        .iter()
        .map(|id| json!({ "content": "x", "connects": { "subject": id, "field": "dna:text" } }));
    world.captured("Ada", about.collect());
    let typed = "dna datum remove --recorded-by Bot --view mission --by Ada";
    let told = world.told(typed);
    for part in [
        "also_changes[30]",
        "also_changes_count: 40",
        "stays[30]",
        "stays_count: 40",
        "newest[5]",
    ] {
        assert!(told.contains(part), "{part}: {told}");
    }
    assert!(
        told.contains("  dna datum remove --recorded-by Bot --view mission --by Ada --limit all"),
        "{told}"
    );
    let full = world.told(&format!("{typed} --limit all"));
    assert!(
        full.contains("also_changes[40]") && full.contains("stays[40]") && !full.contains("_count"),
        "{full}"
    );
    let few = world.told(&format!("{typed} --limit 2"));
    assert!(
        few.contains("also_changes[2]") && few.contains("stays[2]") && few.contains("stays_count: 40"),
        "R1343: {few}"
    );
    let some = world.told(&format!("{typed} --limit 2 --format json"));
    let some: Value = serde_json::from_str(&some).unwrap();
    for part in ["changes", "stays", "goes"] {
        assert_eq!(some[part].as_array().unwrap().len(), 2, "R582: {some}");
        assert!(some[format!("{part}_count")].as_u64() > Some(2), "R582: {some}");
    }
    // `--full` is gone here too, and what takes its place asks and removes nothing.
    let gone = world.run(&[&typed.split(' ').collect::<Vec<_>>()[1..], &["--full"]].concat());
    assert_eq!(gone.status, 2, "R1369: {}", gone.out);
    assert!(
        gone.help()[0].contains("--limit all --no-truncate"),
        "R1369: {}",
        gone.out
    );
    let done = world.json(&[
        "datum",
        "remove",
        "--recorded-by",
        "Bot",
        "--yes",
        "--view",
        "mission",
        "--by",
        "Ada",
    ]);
    let undone = world.told(&format!(
        "dna datum remove {} --view mission --by Ada",
        done["removal"].as_str().unwrap()
    ));
    let back = undone.lines().next().unwrap();
    assert_eq!(back.split(" / ").count(), 30, "R1171: {undone}");
    assert!(undone.contains("brought_back_count: 40"), "R1171: {undone}");
    let offered = undone.lines().last().unwrap().split(' ').nth(5).unwrap().to_owned();
    assert!(back.contains(&offered), "it offers one that it shows: {undone}");
}

/// store#K86: a command calls a set a list.
#[test]
fn a_list_is_called_a_list() {
    let world = World::new();
    world.done(&["list", "add", "gg", "--view", "mission", "--by", "Bot"]);
    let told = world.told("dna datum remove --recorded-by Bot --view mission --by Ada");
    assert!(told.contains("gg is a list ("), "{told}");
}
