//! Every command and option that is gone and takes a name, with one that leads to nothing, to two, and to one, and with an
//! identity that the store does not hold (commands#R1369). A gone command or option that takes a name gets a row here.

use super::{
    gone::{offers, said},
    names::Ada,
    Told, DNA,
};
use serde_json::{json, Value};
use std::process::Command;

/// What is typed, with `X` for the name | what is offered when `X` leads to nothing or to two | a name that leads to one |
/// what is offered for that one. `;` parts two offers.
const LED: &str = r##"
set show X | list show <list> | todo | list show X
set show todo --after X | list show todo --after <item> | Milk | list show todo --after X
set show todo --field X | list show todo --field <field> | job | list show todo --field X
set show todo --without X | list show --help | job | list show todo --without X
set show todo --without-field X | list show --help | job | list show todo --without X
set show todo --only X | list show todo --only <datum> | Dee | list show todo --only X
set show todo --scope X | list show todo --scope <datum> | Dee | list show todo --scope X
set show todo --voice X | list show todo --only <datum> | Dee | list show todo --only X
set show todo --instance X | list show todo --view <view> | side | list show todo --view X
set add X Eve | list change <list> --add Eve --by Ada | todo | list change X --add Eve --by Ada
set add todo Eve --by X | list change todo --add Eve --by <your-identity> | Dee | list change todo --add Eve --by X
set add todo Eve --view X | list change todo --add Eve --by Ada --view <view> | side | list change todo --add Eve --by Ada --view X
set create new --by X | list add new --by <your-identity> | Dee | list add new --by X
set move X --from todo --to other | list move <item> --from todo --to other --by Ada | Ben | list move X --from todo --to other --by Ada
set move Ben --from X --to other | list move Ben --from <list> --to other --by Ada | todo | list move Ben --from X --to other --by Ada
set move Ben --from todo --to X | list move Ben --from todo --to <list> --by Ada | other | list move Ben --from todo --to X --by Ada
set move Ben --from todo --to other --by X | list move Ben --from todo --to other --by <your-identity> | Dee | list move Ben --from todo --to other --by X
set remove X Ben | list change <list> --remove Ben --by Ada | todo | list change X --remove Ben --by Ada
set remove todo X | list change todo --remove <item> --by Ada | Ben | list change todo --remove X --by Ada
change recent --view X | log --view <view> | side | log --view X
inbox --by X | datum search 'dna:awaits=@<datum>' ; gui | Dee | datum search dna:awaits=@X ; gui
inbox --view X | datum search dna:awaits=@Ada --view <view> ; gui | side | datum search dna:awaits=@Ada --view X ; gui
inbox --voice X | datum search dna:awaits=@Ada ; gui | Dee | datum search dna:awaits=@Ada ; gui
thread read X | list show <list> | todo | list show X
thread read todo --after X | list show todo --after <item> | Milk | list show todo --after X
thread read todo --only X | list show todo --only <datum> | Dee | list show todo --only X
thread read todo --scope X | list show todo --scope <datum> | Dee | list show todo --scope X
thread post X hello | datum add <name> dna:text=hello --by Ada ; list change <list> --add <datum> --by Ada | todo | datum add <name> dna:text=hello --by Ada ; list change X --add <datum> --by Ada
thread post todo hello --by X | datum add <name> dna:text=hello --by <your-identity> ; list change todo --add <datum> --by <your-identity> | Dee | datum add <name> dna:text=hello --by X ; list change todo --add <datum> --by X
thread post todo hello --awaits X | datum add <name> dna:text=hello 'dna:awaits=@<datum>' --by Ada ; list change todo --add <datum> --by Ada | Dee | datum add <name> dna:text=hello dna:awaits=@X --by Ada ; list change todo --add <datum> --by Ada
thread post todo hello --answers X | request '{"do":"capture","by":"Ada","datums":[{"key":"it","connects":{"answers":"<datum>"}},{"connects":{"subject":"#it","field":"dna:text"},"content":"hello"},{"connects":{"member":"#it","set":"todo"}}],"view":"chat"}' | Dee | request '{"do":"capture","by":"Ada","datums":[{"key":"it","connects":{"answers":"X"}},{"connects":{"subject":"#it","field":"dna:text"},"content":"hello"},{"connects":{"member":"#it","set":"todo"}}],"view":"chat"}'
thread post todo hello --claimed-in X | request '{"do":"capture","by":"Ada","datums":[{"key":"it","connects":{"claimed_in":"<datum>"}},{"connects":{"subject":"#it","field":"dna:text","claimed_in":"<datum>"},"content":"hello"},{"connects":{"member":"#it","set":"todo"}}],"view":"chat"}' | Dee | request '{"do":"capture","by":"Ada","datums":[{"key":"it","connects":{"claimed_in":"X"}},{"connects":{"subject":"#it","field":"dna:text","claimed_in":"X"},"content":"hello"},{"connects":{"member":"#it","set":"todo"}}],"view":"chat"}'
thread post X hello --direction | request '{"do":"capture","by":"Ada","datums":[{"key":"it"},{"connects":{"subject":"#it","field":"dna:text"},"content":"hello"},{"connects":{"typed":"#it","type":"dna:direction"}},{"connects":{"member":"#it","set":"<datum>"}}],"view":"chat"}' | todo | request '{"do":"capture","by":"Ada","datums":[{"key":"it"},{"connects":{"subject":"#it","field":"dna:text"},"content":"hello"},{"connects":{"typed":"#it","type":"dna:direction"}},{"connects":{"member":"#it","set":"X"}}],"view":"chat"}'
thread post todo hello --direction --awaits X | request '{"do":"capture","by":"Ada","datums":[{"key":"it"},{"connects":{"subject":"#it","field":"dna:text"},"content":"hello"},{"connects":{"subject":"#it","field":"dna:awaits","value":"<datum>"}},{"connects":{"typed":"#it","type":"dna:direction"}},{"connects":{"member":"#it","set":"todo"}}],"view":"chat"}' | Dee | request '{"do":"capture","by":"Ada","datums":[{"key":"it"},{"connects":{"subject":"#it","field":"dna:text"},"content":"hello"},{"connects":{"subject":"#it","field":"dna:awaits","value":"X"}},{"connects":{"typed":"#it","type":"dna:direction"}},{"connects":{"member":"#it","set":"todo"}}],"view":"chat"}'
thread list --only X | request '{"do":"threads","asked":{"view":"chat","only":["<datum>"]}}' | Dee | request '{"do":"threads","asked":{"view":"chat","only":["X"]}}'
thread list --instance X | request '{"do":"threads","asked":{"view":"<view>"}}' | side | request '{"do":"threads","asked":{"view":"X"}}'
answer keep txt --from X | datum add --help | Dee | datum add txt --derived-from X --by Ada
answer keep txt --from Cid --by X | datum add --help | Dee | datum add txt --derived-from Cid --by X
answer keep txt --from Cid --replaces X | datum add txt --derived-from Cid --by Ada | FACT | datum add txt --derived-from Cid --by Ada ; fact change X txt --derived-from Cid --by Ada
answer list X | datum search --help | Dee | datum search --derived-from X
answer list --only X | datum search --stale --only <datum> | Dee | datum search --stale --only X
answer check X | datum show --help | Dee | datum show X
answer check Ben X | datum show Ben | Dee | datum show Ben ; datum show X
datum get X | datum show --help | Dee | datum show X
datum get Ben X | datum show Ben | Dee | datum show Ben ; datum show X
datum connections X | datum show --help | Dee | datum show X
datum connections Ben --only X | datum show Ben --only <datum> | Dee | datum show Ben --only X
datum find Ben --only X | datum search Ben --only <datum> | Dee | datum search Ben --only X
datum add x --connect member=X | datum add x 'dna:member=@<datum>' --by Ada | Dee | datum add x dna:member=@X --by Ada
datum add x --connect subject=X | datum add x 'about=@<datum>' --by Ada | Dee | datum add x about=@X --by Ada
datum add x --connect subject=Cid --connect member=X | datum add x about=@Cid 'dna:member=@<datum>' --by Ada | Dee | datum add x about=@Cid dna:member=@X --by Ada
datum add x --connect alias=X | datum add x 'dna:alias=@<datum>' --by Ada | Dee | datum add x dna:alias=@X --by Ada
datum add --name x txt --connect member=X | datum add x dna:text=txt 'dna:member=@<datum>' --by Ada | Dee | datum add x dna:text=txt dna:member=@X --by Ada
datum add --name x txt --derived-from X | datum add x dna:text=txt --derived-from <datum> --by Ada | Dee | datum add x dna:text=txt --derived-from X --by Ada
datum add --name x --by X | datum add x --by <your-identity> | Dee | datum add x --by X
fact history X job | fact show --help | Cid | fact show X job --history
fact history Ben X | fact show --help | job | fact show Ben X --history
datum show X --field job | fact show --help | Cid | fact show X job
datum show Ben --field X | fact show --help | job | fact show Ben X
fact edit X new | fact change --help ; fact correct --help | FACT | fact change --help ; fact correct --help
fact edit X new --meaning happened | fact change --help | FACT | fact change --help
fact edit X new --meaning recorded-wrongly | fact correct --help | FACT | fact correct --help
fact edit --fact X new --meaning happened | fact change --help | FACT | fact change X new --by Ada
fact edit X job new --meaning happened | fact change --help | Cid | fact change X job=new --by Ada
fact edit Ben job @X --meaning happened | fact change Ben 'job=@<datum>' --by Ada | Dee | fact change Ben job=@X --by Ada
fact withdraw X | fact remove --help | FACT | fact remove --help
fact withdraw --fact X | fact remove --help | FACT | fact remove X --by Ada
fact withdraw Ben X | fact remove --help | job | fact remove Ben X --by Ada
fact add X job new | fact add --help | Dee | fact add X job=new --by Ada
fact add Ben friend @X | fact add Ben 'friend=@<datum>' --by Ada | Dee | fact add Ben friend=@X --by Ada
fact add Ben friend=@X --starts 2026-01-01 | fact add Ben 'friend=@<datum>' --since 2026-01-01 --by Ada | Dee | fact add Ben friend=@X --since 2026-01-01 --by Ada
fact add X friend=new --starts 2026-01-01 | fact add --help | Dee | fact add X friend=new --since 2026-01-01 --by Ada
fact add Ben friend=new --starts 2026-01-01 --because X | fact add --help | Dee | fact add Ben friend=new --since 2026-01-01 --because X --by Ada
fact add Ben friend=new --starts 2026-01-01 --derived-from X | fact add --help | Dee | fact add Ben friend=new --since 2026-01-01 --derived-from X --by Ada
fact add Ben friend=new --starts 2026-01-01 --by X | fact add --help | Dee | fact add Ben friend=new --since 2026-01-01 --by X
fact change --fact X new | fact change --help | FACT | fact change X new --by Ada
fact correct --fact X new | fact correct --help | FACT | fact correct X new --by Ada
fact remove --fact X | fact remove --help | FACT | fact remove X --by Ada
fact change Ben job=@X --starts 2026-01-01 | fact change Ben 'job=@<datum>' --since 2026-01-01 --by Ada | Dee | fact change Ben job=@X --since 2026-01-01 --by Ada
fact change X job=new --starts 2026-01-01 | fact change --help | Cid | fact change X job=new --since 2026-01-01 --by Ada
fact correct Ben job=@X --starts 2026-01-01 | fact correct Ben 'job=@<datum>' --since 2026-01-01 --by Ada | Dee | fact correct Ben job=@X --since 2026-01-01 --by Ada
datum --before X | datum --cursor <datum> | Dee | datum --cursor X
log --most 3 --only X | log --only <datum> --limit 3 | Dee | log --only X --limit 3
datum search friend=@X --corrected-too | datum search --help | Dee | datum search friend=@X --history
datum search friend=@X --part last | datum search --help | Dee | datum search friend=@X --limit all
datum search friend=@X --full | datum search --help | Dee | datum search friend=@X --limit all --no-truncate
datum search --derived-from X --corrected-too | datum search --help | Dee | datum search --derived-from X --history
datum show X --full | datum show --help | Dee | datum show X --limit all --no-truncate
datum show X --most 3 | datum show --help | Dee | datum show X --limit 3
datum show Ben --instance X | datum show Ben --view <view> | side | datum show Ben --view X
datum show Ben --voice X | datum show Ben --only <datum> | Dee | datum show Ben --only X
fact show X --full | fact show --help | Dee | fact show X --limit all --no-truncate
fact show Ben X --full | fact show --help | job | fact show Ben X --limit all --no-truncate
list show X --full | list show --help | todo | list show X --limit all --no-truncate
list show todo --without-field X | list show --help | job | list show todo --without X
list show todo --after X --full | list show --help | Milk | list show todo --after X --limit all --no-truncate
list change X --add Ben --instance chat | list change --help | other | list change X --add Ben
list change todo --remove X --instance chat | list change --help | Ben | list change todo --remove X
alias add X a2 --instance chat | alias add --help | Dee | alias add X a2
view show X --full | view show --help | side | view show X --limit all --no-truncate
view add new --voice X | view add new --include <datum> | Dee | view add new --include X
view change X --voice Ben | view change --help | side | view change X --include Ben
view change chat --voice X | view change chat --include <datum> | Dee | view change chat --include X
instance set-up new --voice X | view add new --include <datum> --by Ada | Dee | view add new --include X --by Ada
instance add-voice X | view change chat --include <datum> --by Ada | Dee | view change chat --include X --by Ada
instance add-voice Ben --instance X | view change <view> --include Ben --by Ada | side | view change X --include Ben --by Ada
datum remove X --instance chat | datum remove --help | Dee | datum remove X
datum erase X --instance chat | datum erase --help | Dee | datum erase X
datum remove --recorded-by X --full | datum remove --help | Dee | datum remove --recorded-by X --limit all --no-truncate
fact remove X --instance chat | fact remove --help | FACT | fact remove X
field show X --full | field show --help | job | field show X --no-truncate
log --instance X | log --view <view> | side | log --view X
gui X --instance chat | gui --help | Dee | gui X
datum add x --connect member=Ben --view X | datum add x dna:member=@Ben --by Ada --view <view> | side | datum add x dna:member=@Ben --by Ada --view X
datum add x --connect member=Ben --by X | datum add x dna:member=@Ben --by <your-identity> | Dee | datum add x dna:member=@Ben --by X
datum add x --connect member=Ben --derived-from X | datum add x dna:member=@Ben --derived-from <datum> --by Ada | Dee | datum add x dna:member=@Ben --derived-from X --by Ada
datum add x friend=@X --connect member=Ben | datum add x 'friend=@<datum>' dna:member=@Ben --by Ada | Dee | datum add x friend=@X dna:member=@Ben --by Ada
datum add x --connect friend=X | datum add x 'friend=@<datum>' --by Ada | Dee | datum add x friend=@X --by Ada
fact add Ben friend=new --starts 2026-01-01 --view X | fact add Ben friend=new --since 2026-01-01 --by Ada --view <view> | side | fact add Ben friend=new --since 2026-01-01 --by Ada --view X
fact change Ben job=new --starts 2026-01-01 --view X | fact change Ben job=new --since 2026-01-01 --by Ada --view <view> | side | fact change --help
fact change Ben job=new --starts 2026-01-01 --by X | fact change --help | Dee | fact change Ben job=new --since 2026-01-01 --by X
fact correct Ben job=new --starts X | fact correct --help | 2026-01-01 | fact correct Ben job=new --since X --by Ada
fact add Ben job=new --starts X | fact add --help | 2026-01-01 | fact add Ben job=new --since X --by Ada
fact add X --starts 2026-01-01 | fact add --help | Dee | fact add X '<field>=<value>' --since 2026-01-01 --by Ada
fact add Ben job=a b --starts 2026-01-01 --by X | fact add --help | Dee | fact add Ben 'job=a b' --since 2026-01-01 --by X
fact add Ben job new --view X | fact add Ben job=new --by Ada --view <view> | side | fact add Ben job=new --by Ada --view X
fact add Ben member @X | fact add Ben 'dna:member=@<datum>' --by Ada | Dee | fact add Ben dna:member=@X --by Ada
fact add Ben member=@X --starts 2026-01-01 | fact add Ben 'dna:member=@<datum>' --since 2026-01-01 --by Ada | Dee | fact add Ben dna:member=@X --since 2026-01-01 --by Ada
fact change Ben member=@X --starts 2026-01-01 | fact add Ben 'dna:member=@<datum>' --since 2026-01-01 --by Ada | Dee | fact add Ben dna:member=@X --since 2026-01-01 --by Ada
fact correct Ben member=@X --starts 2026-01-01 | fact add Ben 'dna:member=@<datum>' --since 2026-01-01 --by Ada | Dee | fact add Ben dna:member=@X --since 2026-01-01 --by Ada
fact edit Ben member @X --meaning happened | fact add Ben 'dna:member=@<datum>' --by Ada | Dee | fact add Ben dna:member=@X --by Ada
fact change Ben member=@X --meaning happened | fact add Ben 'dna:member=@<datum>' --by Ada | Dee | fact add Ben dna:member=@X --by Ada
fact change Ben job=@X --meaning happened | fact change Ben 'job=@<datum>' --by Ada | Dee | fact change Ben job=@X --by Ada
datum add x y member=@X | datum add 'x y' 'dna:member=@<datum>' --by Ada | Dee | datum add 'x y' dna:member=@X --by Ada
datum add x --connect member=Ben friend=@X | datum add x 'friend=@<datum>' dna:member=@Ben --by Ada | Dee | datum add x friend=@X dna:member=@Ben --by Ada
"##;

/// Those of which the new command makes something also when the name leads to nothing: a new thing, a new field, a text, or
/// the words of a search. What is typed | the offers for nothing | for two | a name that leads to one | the offers for it.
const KEPT: &str = r##"
set add todo X | list change todo --add X --by Ada | list change todo --add <item> --by Ada | Dee | list change todo --add X --by Ada
set add todo --name X | list change todo --add X --by Ada | list change todo --add <item> --by Ada | Dee | list change todo --add X --by Ada
set add todo X --alias a1 | datum add X --alias a1 --by Ada ; list change todo --add a1 --by Ada | datum add <item> --alias a1 --by Ada ; list change todo --add a1 --by Ada | Dee | datum add X --alias a1 --by Ada ; list change todo --add a1 --by Ada
set create X | list add X --by Ada | list add X --by Ada | Dee | list add X --by Ada
datum find X | datum search X | datum search X | Dee | datum search X
datum add --name X txt | datum add X dna:text=txt --by Ada | datum add X dna:text=txt --by Ada | Dee | datum add X dna:text=txt --by Ada
datum add --name x friend=@X | datum add x dna:text=friend=@X --by Ada | datum add x dna:text=friend=@X --by Ada | Dee | datum add x dna:text=friend=@X --by Ada
fact edit Ben X new --meaning happened | fact add Ben X=new --by Ada | fact change --help | job | fact change Ben X=new --by Ada
fact add Ben X new | fact add Ben X=new --by Ada | fact add --help | job | fact add Ben X=new --by Ada
datum search X --corrected-too | datum search X --history | datum search X --history | Dee | datum search X --history
list change todo --add X --instance chat | list change todo --add X | list change --help | Dee | list change todo --add X
view add X --voice Ada | view add X --include Ada | view add X --include Ada | Dee | view add X --include Ada
instance set-up X | view add X --by Ada | view add X --by Ada | Dee | view add X --by Ada
datum add --name x @X --connect member=@X | datum add x dna:text=@@X 'dna:member=@<datum>' --by Ada | datum add x dna:text=@@X 'dna:member=@<datum>' --by Ada | Dee | datum add x dna:text=@@X 'dna:member=@<datum>' --by Ada
"##;

/// What leaves out a name that leads to nothing, because the rest does something without it.
const LEFT_OUT: [&str; 4] = [
    "inbox --voice X",
    "answer keep txt --from Cid --replaces X",
    "answer check Ben X",
    "datum get Ben X",
];

fn columns(table: &str) -> impl Iterator<Item = Vec<&str>> {
    let rows = table.lines().filter(|line| !line.is_empty());
    rows.map(|line| line.split(" | ").collect())
}

struct Asked {
    ada: Ada,
    /// The identities that a request can have, each with what the tables call it.
    ids: Vec<(String, &'static str)>,
    fact: String,
    /// An identity of this store that nothing has.
    unheld: String,
}

impl Asked {
    fn new() -> Self {
        let ada = Ada::new();
        for typed in [
            &["datum", "add", "Ben", "job=cook"][..],
            &["datum", "add", "Cid", "job=cook"],
            &["datum", "add", "Dup"],
            &["datum", "add", "Dup"],
            &["datum", "add", "Dee"],
            &["list", "add", "todo"],
            &["list", "add", "other"],
            &["list", "change", "todo", "--add", "Ben", "--add", "Milk"],
            &["field", "add", "friend"],
            &["view", "add", "side"],
            &["view", "add", "third"],
            // Neither is in the view in use, so the name leads to both.
            &["field", "add", "twin", "--view", "side"],
            &["field", "add", "twin", "--another", "--view", "third"],
        ] {
            ada.done(typed);
        }
        let ids = ["Ada", "Ben", "Cid", "Dee", "todo", "other"];
        let ids = ids.map(|name| {
            let id = ada.json(&["datum", "show", name])["datum"].as_str().unwrap().to_owned();
            (id, name)
        });
        let fact = ada.json(&["fact", "show", "Ben", "job"]);
        let fact = fact["facts"][0]["fact"]
            .as_str()
            .or(fact["fact"].as_str())
            .unwrap()
            .to_owned();
        let (store, _) = fact.split_once('/').unwrap();
        Asked {
            unheld: format!("{store}/999999"),
            ids: ids.into(),
            fact,
            ada,
        }
    }

    /// Runs a command with this name in the place of the `X`.
    fn run(&self, typed: &str, name: &str) -> Told {
        let words: Vec<String> = typed.split(' ').map(|word| word.replace('X', name)).collect();
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        self.ada
            .place
            .run_with(&[("DNA_VIEW", "chat"), ("DNA_BY", "Ada")], &words)
    }

    /// What a refusal offers, as the tables have it.
    fn offered(&self, told: &Told) -> String {
        let all = offers(told);
        // The help is offered without the store.
        let all = all.iter().map(|one| one.strip_prefix("dna ").unwrap_or(one));
        let mut all = all.collect::<Vec<_>>().join(" ; ");
        for (id, name) in &self.ids {
            all = all.replace(&format!("\"{id}\""), &format!("\"{name}\""));
            all = all.replace(&format!(" {id} "), &format!(" {name} "));
        }
        all
    }

    /// Every text of the store, in the order in which they were recorded.
    fn texts(&self) -> Vec<String> {
        fn texts(of: &Value, all: &mut Vec<String>) {
            match of {
                Value::Array(many) => many.iter().for_each(|one| texts(one, all)),
                Value::Object(parts) => {
                    all.extend(parts.get("content").and_then(Value::as_str).map(Into::into));
                    parts.values().for_each(|one| texts(one, all));
                }
                _ => {}
            }
        }
        let asked = json!({ "do": "changes", "most": 10000, "within": 10000 });
        let mut all = vec![];
        texts(&self.ada.json(&["request", &asked.to_string()]), &mut all);
        all
    }
}

/// Why a name leads to no one thing, in the words of a refusal.
fn is_why(message: &str, name: &str) -> bool {
    ["does not exist", "leads to 2 ", "is no"]
        .iter()
        .any(|why| message.contains(&format!("\\\"{name}\\\" {why}")))
}

fn two_of(typed: &str, one: &str) -> &'static str {
    // A field that is there has its own kind of name.
    match one {
        "job" => "twin",
        _ if typed.is_empty() => "",
        _ => "Dup",
    }
}

#[test]
fn a_name_that_leads_to_nothing_is_told_and_never_offered_as_a_text() {
    let asked = Asked::new();
    let last = asked.ada.last();
    let mut all: Vec<String> = vec![];
    let mut wrong = vec![];
    for row in columns(LED) {
        let [typed, open, one, offered] = row[..] else {
            panic!("{row:?}")
        };
        let one = if one == "FACT" { &asked.fact } else { one };
        for (name, wanted) in [
            ("nope", open.to_owned()),
            (two_of(typed, one), open.to_owned()),
            (&asked.unheld, open.to_owned()),
            ("zzzzzzzz/5", open.to_owned()),
            (one, offered.replace('X', one)),
        ] {
            let told = asked.run(typed, name);
            let got = asked.offered(&told);
            let leads = name == one;
            if told.status != 2 || got != wanted {
                wrong.push(format!("{typed}: {name}: {}: {got}, not {wanted}", told.status));
            }
            if is_why(said(&told), name) == leads {
                wrong.push(format!("{typed}: {name}: {}", said(&told)));
            }
            let is_open = got.contains('<') || got.contains("--help") || LEFT_OUT.contains(&typed);
            if !leads && (!is_open || got.contains(name) || got.contains("@@")) {
                wrong.push(format!("{typed}: {name}: offers {got}"));
            }
            all.extend(told.help());
        }
    }
    assert!(wrong.is_empty(), "R1369:\n{}", wrong.join("\n"));
    assert_eq!(asked.ada.last(), last, "R1369: nothing was recorded");

    let before = asked.texts().len();
    // Each offer does what it says: no text is recorded where a link was meant.
    all.retain(|line| !line.contains("--help") && !line.contains(" gui"));
    // What takes something away comes last, so that the others still find it.
    all.sort_by_key(|line| {
        (
            ["remove", "erase", "move"].iter().any(|verb| line.contains(verb)),
            line.clone(),
        )
    });
    all.dedup();
    let mut done = 0;
    for line in &all {
        // As it stands, where the shell takes it: a placeholder is only a text to it when it is quoted.
        if !line.split('\'').step_by(2).any(|bare| bare.contains('<')) {
            let mut shell = Command::new("sh");
            super::Place::set(&mut shell, asked.ada.place.folder.path());
            shell.args(["-c", &line.replacen("dna", &format!("\"{DNA}\""), 1)]);
            let told = super::Place::told(shell);
            assert!(!line.contains('<') || told.status != 0, "R1369: {line}: {}", told.out);
        }
        done += usize::from(asked.ada.place.follow_in("chat", line, &asked.ada.me).status == 0);
    }
    assert!(done > 40, "R583: {done} of {}", all.len());
    let names = ["nope", "Dup", "twin", "Ben", "Cid", "Dee", "side", "job"];
    let texts = asked.texts().split_off(before);
    assert!(texts.iter().any(|text| text == "hello"), "{texts:?}");
    for text in texts {
        assert!(
            !text.starts_with('@') && !text.contains('<') && !names.contains(&text.as_str()),
            "R1369: {text:?} was recorded as a text"
        );
    }
}

#[test]
fn a_name_that_leads_to_nothing_stays_where_the_new_command_makes_something_of_it() {
    let asked = Asked::new();
    let last = asked.ada.last();
    let mut wrong = vec![];
    for row in columns(KEPT) {
        let [typed, nothing, two, one, offered] = row[..] else {
            panic!("{row:?}")
        };
        for (name, wanted) in [
            ("nope", nothing),
            (two_of(typed, one), two),
            // An identity never names a new thing.
            (&asked.unheld, two),
            ("zzzzzzzz/5", two),
            (one, offered),
        ] {
            let told = asked.run(typed, name);
            let got = asked.offered(&told);
            if told.status != 2 || got != wanted.replace('X', name) {
                wrong.push(format!("{typed}: {name}: {}: {got}, not {wanted}", told.status));
            }
            if got.contains("=@@") && !typed.contains(" @X") {
                wrong.push(format!("{typed}: {name}: a link is offered as a text: {got}"));
            }
            // What is not offered as it was typed is told.
            if !wanted.contains('X') && !is_why(said(&told), name) {
                wrong.push(format!("{typed}: {name}: {}", said(&told)));
            }
        }
    }
    assert!(wrong.is_empty(), "R1369:\n{}", wrong.join("\n"));
    assert_eq!(asked.ada.last(), last, "R1369: nothing was recorded");
}

/// Two `@` begin a text, so what has such a name is linked to by its identity.
#[test]
fn a_link_to_a_name_that_begins_with_an_at_is_offered_by_identity() {
    let ada = Ada::new();
    let odd = ada.add(&["@odd"]);
    let told = ada.run(&["datum", "add", "x", "--connect", "member=@odd"]);
    assert_eq!(offers(&told), [format!("datum add x dna:member=@{odd} --by Ada")]);
    ada.follow_all(&told);
    // With a view that nobody made, the reason is that.
    let told = ada.place.run(&[
        "datum",
        "add",
        "x",
        "--connect",
        "member=@odd",
        "--by",
        "Ada",
        "--view",
        "nowhere",
    ]);
    assert!(is_why(said(&told), "nowhere"), "R1369: {}", told.out);
}

/// What the store holds is taken by its identity as every command takes it, also when it is removed, erased, or only in
/// another view, and nothing is said of that.
#[test]
fn what_is_held_is_offered_by_its_identity() {
    let ada = Ada::new();
    ada.done(&["view", "add", "side"]);
    let [removed, erased] = ["Gone", "Lost"].map(|name| ada.add(&[name]));
    ada.done(&["datum", "remove", &removed]);
    ada.done(&["datum", "erase", &erased, "--yes"]);
    let elsewhere = ada.json(&["datum", "add", "Far", "--view", "side"])["datum"]
        .as_str()
        .unwrap()
        .to_owned();
    for id in [removed, erased, elsewhere] {
        for (typed, offered) in [
            ("datum add x --connect member=X", "datum add x dna:member=@X --by Ada"),
            ("datum add x --connect friend=X", "datum add x friend=@X --by Ada"),
            (
                "thread post X hello",
                "datum add <name> dna:text=hello --by Ada ; list change X --add <datum> --by Ada",
            ),
            ("inbox --by X", "datum search dna:awaits=@X ; gui"),
            ("datum get X", "datum show X"),
        ] {
            let typed: Vec<String> = typed.split(' ').map(|word| word.replace('X', &id)).collect();
            let typed: Vec<&str> = typed.iter().map(String::as_str).collect();
            let told = ada.place.run_with(&[("DNA_VIEW", "chat"), ("DNA_BY", "Ada")], &typed);
            assert_eq!(offers(&told).join(" ; "), offered.replace('X', &id), "R1369: {typed:?}");
            for part in ["Besides", "side", "Gone", "Lost", "Far"] {
                assert!(!said(&told).contains(part), "R1369: {part}: {}", told.out);
            }
        }
    }
}

/// What cannot be read, or cannot link, is said and never dropped without a word.
#[test]
fn what_is_left_out_of_an_offer_is_said() {
    let ada = Ada::new();
    ada.done(&["datum", "add", "Ben"]);
    ada.done(&["list", "add", "todo"]);
    for (typed, offered, why) in [
        (
            &["datum", "add", "x", "--connect", "Dee", "--connect", "member=Ben"][..],
            "datum add x dna:member=@Ben --by Ada",
            "Dee\\\" is no <role>=<datum>",
        ),
        (
            &["datum", "add", "x", "--connect", "=Ben"],
            "datum add x --by Ada",
            "=Ben\\\" is no <role>=<datum>",
        ),
        // It could only be offered as a text.
        (
            &["datum", "add", "x", "--connect", "text=Ben"],
            "datum add --help",
            "`dna:text` holds words",
        ),
        (
            &["thread", "post", "todo", "hi", "--unless", "no json"],
            "request '{",
            "no json\\\" is no JSON",
        ),
    ] {
        let told = ada.run(typed);
        let got = offers(&told).join(" ; ");
        assert!(
            got.starts_with(offered) && !got.contains("@@"),
            "R1369: {typed:?}: {got}"
        );
        assert!(said(&told).contains(why), "R1369: {typed:?}: {}", told.out);
    }
}
