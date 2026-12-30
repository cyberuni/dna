//! The tools an agent sees. Each one is a request of the same name.

use crate::service::renamed;
use serde_json::{json, Value};

pub enum Place {
    /// With the other settings of a question.
    Settings,
    Request,
    None,
}

/// The request that a tool sends.
pub fn action(tool: &str) -> Option<&'static str> {
    let action = tool.strip_prefix("dna_")?;
    ACTIONS.iter().find(|known| known.replace('-', "_") == action).copied()
}

const ACTIONS: &[&str] = &[
    "about",
    "views",
    "view",
    "new-view",
    "change-view",
    "capture",
    "post",
    "threads",
    "edit",
    "remove",
    "removed",
    "get",
    "state",
    "members",
    "lists",
    "change-list",
    "alias",
    "named",
    "aliases",
    "fields",
    "words",
    "search",
    "connecting",
    "steps",
    "fresh",
    "derived",
    "changes",
    "newest",
    "recent",
    "erase",
    "drop",
];

/// Whether a tool takes content away for good.
fn cannot_be_undone(action: &str) -> bool {
    matches!(action, "erase" | "drop")
}

/// Whether a call only tells what it would do until it says that it is meant (reach#R1283).
pub fn asks_first(action: &str, request: &Value) -> bool {
    cannot_be_undone(action) || action == "remove" && !request["recorded_by"].is_null()
}

pub fn has_author(action: &str) -> bool {
    matches!(
        action,
        "capture" | "post" | "edit" | "remove" | "erase" | "new-view" | "change-view" | "change-list" | "drop"
    )
}

pub fn place_of_view(action: &str) -> Place {
    match action {
        "state" | "members" | "lists" | "threads" | "alias" | "named" | "aliases" | "fields" | "words" | "search"
        | "connecting" | "steps" | "fresh" | "derived" | "newest" | "removed" => Place::Settings,
        "capture" | "post" | "new-view" | "edit" | "remove" | "erase" | "drop" | "get" | "changes" | "recent"
        | "change-list" => Place::Request,
        _ => Place::None,
    }
}

/// Whether the request says apart which view is only fixed for the agent.
pub fn tells_what_is_fixed(action: &str) -> bool {
    ["capture", "erase", "remove"].contains(&action)
}

/// Whether the request is done in a store that has no view.
pub fn needs_no_view(action: &str) -> bool {
    ["capture", "post", "new-view"].contains(&action)
}

/// The view of a request that only records.
fn recorded_in() -> Value {
    text("The view in use, by name or identity, in which this is recorded")
}

fn any_case() -> Value {
    json!({ "type": "boolean", "description": "Do not regard letter case in the text" })
}

fn text(about: &str) -> Value {
    json!({ "type": "string", "description": about })
}

fn texts(about: &str) -> Value {
    json!({ "type": "array", "items": { "type": "string" }, "description": about })
}

fn asked() -> Value {
    json!({
        "type": "object",
        "description": "How to read. Leave out what you do not need.",
        "additionalProperties": false,
        "properties": {
            "view": text("The name or identity of the view in use"),
            "recorded_by": text("Answer from what was recorded by then: a time such as 2026-03-01, or a point from an earlier answer"),
            "at": text("What held in the world then: a date, or a point on a timeline, such as a chapter"),
            "scopes": {
                "type": "array",
                "items": { "type": ["string", "null"] },
                "description": "Scopes to read, such as a story. null stands for facts in no scope, which is the default"
            },
            "only": {
                "description": "Give only what these recorded: a list of identities. Without it, or with \"every\", what anybody recorded",
                "anyOf": [{ "type": "string" }, { "type": "array", "items": { "type": "string" } }]
            }
        }
    })
}

/// The settings of a question that can be about the whole store.
fn asked_of_all() -> Value {
    let mut asked = asked();
    asked["properties"]["all"] = json!({ "type": "boolean", "description": "Also what is in no view that you see, for those that `not_in_view` counts" });
    asked
}

/// The settings of a question about kept answers, which takes no world time.
fn asked_untimed() -> Value {
    let mut asked = asked();
    if let Some(settings) = asked["properties"].as_object_mut() {
        settings.remove("at");
    }
    asked
}

/// The settings of a question for the newest things, which takes no scope either.
fn asked_now() -> Value {
    let mut asked = asked_untimed();
    if let Some(settings) = asked["properties"].as_object_mut() {
        settings.remove("scopes");
    }
    asked
}

fn part() -> Value {
    json!({
        "type": "object",
        "description": "Give only a part of a long list. Without it, the whole list is given.",
        "additionalProperties": false,
        "properties": {
            "from": text("\"first\", \"last\" to read back from the end, or the `next` of the part before"),
            "most": { "type": "integer", "minimum": 1, "description": "At most this many. 100 by default" }
        }
    })
}

/// A question for words is always answered in parts.
fn kind(description: &str) -> Value {
    json!({ "enum": ["fact", "membership", "held", "other"], "description": description })
}

fn part_of_words() -> Value {
    let mut part = part();
    part["description"] =
        "The matches come in parts, of at most 100 without this. Go on with the `next` of an answer.".into();
    part
}

fn without() -> Value {
    json!({
        "type": "array",
        "description": "Leave out what something else is attached to. {\"role\":\"answers\"} leaves out what has an answer. {\"role\":\"subject\",\"connects\":[{\"role\":\"field\",\"to\":\"<field>\"}]} leaves out what has a fact in that field, such as dealt with. {\"role\":\"recorded\",\"connects\":[{\"role\":\"by\",\"to\":\"<you>\"}]} leaves out what you captured. {\"role\":\"answers\",\"step\":\"subject\",\"author\":\"value\"} leaves out the waits that the person waited for has answered",
        "items": {
            "type": "object",
            "additionalProperties": false,
            "properties": {
                "role": text("The role in which some datum connects it"),
                "connects": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "properties": { "to": text("An identity that the same datum connects too"), "role": text("Only in this role") },
                        "required": ["to"]
                    }
                },
                "step": text("Look at what the member or match itself connects in this role, in place of itself"),
                "author": text("Count only what was captured by one that the member or match itself connects in this role, also with a step, or by a datum merged with such a one"),
                "content": content("Count only a fact with this value. It goes with a datum in the role `field`")
            },
            "required": ["role"]
        }
    })
}

fn content(about: &str) -> Value {
    json!({ "type": ["string", "number", "boolean", "null"], "description": about })
}

fn tool(name: &str, title: &str, about: &str, required: &[&str], properties: Value, hints: Value) -> Value {
    json!({
        "name": name,
        "title": title,
        "description": about,
        "inputSchema": { "type": "object", "properties": properties, "required": required, "additionalProperties": false },
        "annotations": hints,
    })
}

fn unless() -> Value {
    json!({
        "type": "array",
        "description": "Questions that must find nothing. When one finds something, nothing is captured, and you are told what was found. Use it to claim, register or answer something only when nobody has yet. Each is written as one of: {\"do\":\"alias\",\"alias\":\"acme/shop#12\"}, which with \"any_case\":true also finds an alias that differs only by case, and with \"but\":{\"alias\":\"<text>\",\"of\":\"<identity>\"} does not count that one alias of that datum, {\"do\":\"connecting\",\"connects\":[{\"role\":\"answers\",\"to\":\"<message>\"}]}, {\"do\":\"state\",\"thing\":\"<identity>\",\"field\":\"<field>\"}. Each may have `asked`. Only those that count are seen: with \"asked\":{\"only\":\"every\"} everyone is",
        "items": { "type": "object" }
    })
}

pub fn all() -> Vec<Value> {
    let reads = || json!({ "readOnlyHint": true, "openWorldHint": false });
    let adds =
        || json!({ "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false });
    let destroys =
        || json!({ "readOnlyHint": false, "destructiveHint": true, "idempotentHint": true, "openWorldHint": false });
    let by = || text("Who says it: an identity. Not needed when this connection already knows who you are");
    vec![
        tool("dna_about", "About this store", "Show the store and the last thing recorded.", &[], json!({}), reads()),
        tool("dna_views", "List views", "List the views, with what each includes.", &[], json!({
            "built_in_too": { "type": "boolean", "description": "Also the view of erasures, which shows what was erased, when and by whom" }
        }), reads()),
        tool(
            "dna_view",
            "Show a view",
            "Show one view: what it includes, since when and by whom, what was taken out, and how it reads each field.",
            &["view"],
            json!({ "view": text("The view, by name or identity") }),
            reads(),
        ),
        tool(
            "dna_new_view",
            "Set up a view",
            "Set up a new view. It shows what is recorded in it and what it includes. A store needs one before anything can \
             be recorded or asked. A name or an alias that a view of the store has for something means that. Only the \
             one who sets it up can be new.",
            &["name"],
            json!({
                "name": text("What to call it"),
                "by": text("Who sets it up: an identity, a name or an alias, or a name for a new person"),
                "include": texts("What the view includes from the start, such as another view, a list, a thing or a person: identities, names or aliases. Each has to exist, but for the text of `by`"),
                "reads": { "type": "object", "description": "Field to reading rule: current, every, or sum" },
                "edits": { "type": "object", "description": "Field to what an ordinary edit means: happened or recorded_wrongly" },
                "may_drop": texts("Fields whose replaced facts may be dropped"),
                "part_of": text("A view that includes the new one from the start, by name or identity"),
                "any_case": any_case(),
                "view": text("The view in use, by name or identity. It changes nothing: the new view is recorded in itself")
            }),
            adds(),
        ),
        tool(
            "dna_change_view",
            "Change what a view includes",
            "Include and exclude, all or nothing. What is included is seen in the view, with what is said about it. What is excluded is not seen there any more. It stays in the store, and in other views.",
            &["view"],
            json!({
                "view": text("The view to change, by name or identity"),
                "by": text("Who changes it: an identity, a name or an alias"),
                "include": texts("What is to come in: identities, names or aliases. Each has to exist: for a new person or thing, record it in this view"),
                "exclude": texts("What is to be seen there no longer: identities, names or aliases"),
                "any_case": any_case()
            }),
            adds(),
        ),
        tool(
            "dna_capture",
            "Capture datums",
            "Capture new datums, all or none. Use it to add things, facts, messages, members and connections. \
             Give a datum a `key` to connect others of the same capture to it as `#key`. Example, a titled note: \
             [{\"key\":\"note\"},{\"content\":\"Launch plan\",\"connects\":{\"subject\":\"#note\",\"field\":\"<identity of the title field>\"}}]. \
             A fact takes the place of the one that you said before in the same field. To say one more value, so that the \
             others go on, connect the field as `added_beside` too. To change a value, use dna_edit. To say that a fact \
             holds no longer, with nothing in its place, capture {\"connects\":{\"removes\":\"<fact>\",\"starts_at\":\"#recording\"}}. \
             When you keep something you worked out, such as a summary, connect what you read in the role `derived_from`, \
             so dna_fresh can tell when it is stale. Name the facts that you used. A thing or a set can be named too, but \
             then each new fact about the thing, or new member, makes it stale. For one field of a thing, or what \
             connects it in one role, name a datum such as {\"key\":\"read\",\"connects\":{\"of\":\"<thing>\",\"part\":\"<field or role>\"}}. \
             Before you start to read, take the `last.id` of dna_about, and connect it in the role `seen_at`, so a change \
             made while you were thinking is noticed.",
            &["datums"],
            json!({
                "datums": {
                    "type": "array",
                    "minItems": 1,
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "properties": {
                            "key": text("A name inside this capture, but not `recording`"),
                            "content": content("What it says"),
                            "connects": {
                                "type": "object",
                                "description": "Role to an identity, `#key`, or a list of them. A role is a word such as subject, without a prefix, or an identity. Elsewhere a word of DNA has its prefix, such as `dna:name`",
                                "additionalProperties": { "anyOf": [{ "type": "string" }, { "type": "array", "items": { "type": "string" } }] }
                            }
                        }
                    }
                },
                "by": by(),
                "from": text("Where it comes from: an identity"),
                "why": text("Why it is captured: the identity of what led to it"),
                "unless": unless(),
                "view": recorded_in()
            }),
            adds(),
        ),
        tool(
            "dna_post",
            "Post a message",
            "Post a message at the end of a thread. A thread is any set, such as a datum you captured for it.",
            &["thread", "text"],
            json!({
                "thread": text("The identity of the thread"),
                "text": text("What the message says"),
                "direction": { "type": "boolean", "description": "Say true when agents are to act on it" },
                "answers": text("The identity of the message it answers"),
                "awaits": texts("The people it waits for, by identity, such as when you ask something. It then shows in the inbox of each until that person answers it, or deals with it"),
                "claimed_in": text("The story or supposition it belongs to"),
                "by": text("Who says it: an identity, a name or an alias, or a name for a new person. Not needed when this connection already knows who you are"),
                "from": text("Where it comes from: an identity"),
                "why": text("Why it is posted: the identity of what led to it"),
                "unless": unless(),
                "view": recorded_in()
            }),
            adds(),
        ),
        tool(
            "dna_threads",
            "List threads",
            "List the threads, the one with the newest message first.",
            &[],
            json!({ "most": { "type": "integer", "minimum": 1, "description": "At most this many. 100 by default" }, "asked": asked() }),
            reads(),
        ),
        tool(
            "dna_edit",
            "Edit a fact",
            "Give a fact a new value. The old one stays, and can be asked for as of its time.",
            &["fact"],
            json!({
                "fact": text("The identity of the fact to edit, from dna_state"),
                "content": content("The new value"),
                "value": text("The new value when it is a datum: its identity"),
                "meaning": { "type": "string", "enum": ["happened", "recorded_wrongly"], "description": "Did the world change, or was it a mistake" },
                "starts": text("When it happened: a date, or a point on a timeline"),
                "view": text("The view in use"),
                "by": by(),
                "from": text("Where it comes from: an identity"),
                "why": text("Why: the identity of what led to it"),
                "derived_from": texts("What the new value was derived from. Without it, what happened is derived from what holds now in the place of the old sources. The answer tells of others as `sources_moved` and `sources_left_out`. A source that no longer holds is refused"),
                "also": { "type": "array", "description": "Further facts to edit with the same meaning: all or none", "items": {
                    "type": "object",
                    "properties": { "fact": text("The identity of the fact"), "content": content("The new value"), "value": text("The new value when it is a datum: its identity") },
                    "required": ["fact"],
                    "additionalProperties": false
                } }
            }),
            adds(),
        ),
        tool("dna_get", "Show datums", "Show datums as they were captured.", &["ids"], json!({ "ids": texts("Identities"), "view": text("The view to read names in"), "views_too": { "type": "boolean", "description": "Tell which views include each, what kind it is, and whether `view` takes it out" } }), reads()),
        tool(
            "dna_state",
            "What holds for a thing",
            "Give the facts that hold for a thing, by field.",
            &["thing"],
            json!({
                "thing": text("Its identity"),
                "field": text("Only this field"),
                "others_too": { "type": "boolean", "description": "Also give, under `others`, the facts that do not hold, and what became of each" },
                "scopes_too": { "type": "boolean", "description": "Also name, as `also_holds_in`, the other scopes in which a fact about it holds" },
                "asked": asked()
            }),
            reads(),
        ),
        tool(
            "dna_members",
            "Members of a set",
            "List the members of a set in order, such as the messages of a thread, with the fields you name.",
            &["set"],
            json!({ "set": text("Its identity"), "fields": texts("Fields to give for each member"), "without": without(), "after": text("Begin after this member, such as the last message you read"), "part": part(), "asked": asked() }),
            reads(),
        ),
        tool(
            "dna_lists",
            "The lists there are",
            "Give the lists, the one recorded last first: its name, how many items it has, up to 1000, and who made it.",
            &[],
            json!({ "part": part(), "asked": asked() }),
            reads(),
        ),
        tool(
            "dna_change_list",
            "Make or change a list",
            "Make a list with `name`, or change the one in `list`: put items on it with `add`, take some off with `remove`, \
             give some another place with `move`, or bring them from the list in `from` with `add`. All or nothing. Items \
             are identities; give a new one as {\"new\": \"its name\"}. What is taken off stays, and is only not on the list.",
            &["view"],
            json!({
                "list": text("The list to change: an identity"),
                "name": text("The name of a new list"),
                "aliases": texts("Aliases of a new list"),
                "add": { "type": "array", "items": {}, "description": "What goes on the list, in this order: identities, or {\"new\": \"name\"}" },
                "remove": texts("Items to take off"),
                "move": texts("Items that get another place, given in `place`"),
                "from": text("The list that what `add` names leaves"),
                "place": { "description": "Where it goes: \"first\", \"last\", {\"before\": id} or {\"after\": id}. Left out, `add` puts it at the end" },
                "by": by(),
                "view": text("The view in use"),
                "only_tell": { "type": "boolean", "description": "Record nothing, and answer what would be done" }
            }),
            adds(),
        ),
        tool(
            "dna_alias",
            "Find by alias",
            "Find a datum by its alias in another place, such as acme/shop#12.",
            &["alias"],
            json!({ "alias": text("The alias, exactly"), "any_case": any_case(), "asked": asked() }),
            reads(),
        ),
        tool(
            "dna_named",
            "Find by name",
            "Find the datums whose field `dna:name` holds exactly this text, letter case included unless `any_case` is true.",
            &["name"],
            json!({ "name": text("The name, exactly"), "any_case": any_case(), "asked": asked() }),
            reads(),
        ),
        tool(
            "dna_aliases",
            "List aliases",
            "List the aliases that lead somewhere, each with its datum and the datum that connects the two. To remove one, capture a datum that `withdraws` that connection.",
            &[],
            json!({ "alias": text("Only this alias, exactly"), "any_case": any_case(), "of": text("Only those of this datum, by identity, and of all merged with it"), "without_fields": { "type": "boolean", "description": "Leave out the aliases that begin with `field:`, and count them" }, "part": part(), "asked": asked() }),
            reads(),
        ),
        tool(
            "dna_fields",
            "List fields",
            "List the fields that there are: what each is called, what it is for, and how many facts are in it. Look here \
             before you make a field. DNA's own that are used are apart, under `built_in`. With `field`, all about that one, \
             with the newest facts in it.",
            &[],
            json!({ "field": text("Only this field: its identity, or a word such as dna:name"), "after": text("Go on after this field, the `next` of the part before"), "most": { "type": "integer", "minimum": 1, "maximum": 1000, "description": "At most this many. 100 without it" }, "asked": asked_of_all() }),
            reads(),
        ),
        tool(
            "dna_search",
            "Search",
            "Find the things and notes that fit all that you give: words that they say or are called, facts that hold for \
             them, and what they were derived from. Each comes once, with the datums that fitted, those that are \
             called so first, and then the newest. `stale` finds what was derived from something that changed since.",
            &[],
            json!({
                "words": text("Words, such as: nurse rome. Each has to fit, in any order. A word also finds longer words that begin with it, and a number finds that number"),
                "facts": { "type": "array", "description": "Facts that have to hold", "items": {
                    "type": "object",
                    "properties": { "field": text("The identity of the field, or `dna:alias`"), "content": content("What it holds"), "value": text("What it holds when it is a datum: its identity") },
                    "required": ["field"],
                    "additionalProperties": false
                } },
                "derived_from": texts("Only what was derived from each of these, directly or through others"),
                "stale": { "type": "boolean", "description": "Only what is stale. `because` says why. `unsure` lists those of which DNA cannot tell, whose state is `unknown`" },
                "history_too": { "type": "boolean", "description": "Also by what was corrected or removed, what ended, and what starts later" },
                "most": { "type": "integer", "minimum": 1, "description": "At most this many in each scope. 30 by default, and 1000 at most. `count` says how many there are" },
                "asked": asked()
            }),
            reads(),
        ),
        tool(
            "dna_words",
            "Find by words",
            "Find each datum whose own text holds every one of these words, the one recorded last first. To find things and notes, use dna_search. A word also finds longer words that begin with it. A match with `only_as_alias` does not stand as itself here, and only the alias is told: `connections` has what connects it, and nothing else of it is told.",
            &["words"],
            json!({
                "words": text("The words, such as: sourdough starter"),
                "corrected_too": { "type": "boolean", "description": "Also give what was corrected or removed" },
                "listed_only": { "type": "boolean", "description": "Give only the matches that list a datum: see `leads_to`" },
                "part": part_of_words(),
                "asked": asked()
            }),
            reads(),
        ),
        tool(
            "dna_connecting",
            "What connects this",
            "Find the datums that connect all of the given ones, such as the replies to a message.",
            &["connects"],
            json!({
                "connects": {
                    "type": "array",
                    "minItems": 1,
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "properties": { "to": text("An identity"), "role": text("Only in this role") },
                        "required": ["to"]
                    }
                },
                "corrected_too": { "type": "boolean", "description": "Also give what was corrected or removed" },
                "ended_too": { "type": "boolean", "description": "With `corrected_too`: also what ran out by its own end" },
                "without": without(),
                "kind": kind("Only the datums of this kind"),
                "not_kind": kind("Leave out the datums of this kind, such as `fact`, to get the notes about a thing. Not with `kind`"),
                "merged_too": { "type": "boolean", "description": "Also what connects a datum that was merged with this one. For a `part` of what connects one datum" },
                "after": text("Only what was recorded after this datum"),
                "part": part(),
                "count_to": { "type": "integer", "minimum": 1, "description": "Also count all the matches, and look at no more than so many datums. For one datum in one role" },
                "asked": asked()
            }),
            reads(),
        ),
        tool(
            "dna_steps",
            "Follow connections",
            "Follow connections from a datum, step by step, and give what is reached.",
            &["from", "ways"],
            json!({
                "from": text("Where to start: an identity"),
                "ways": {
                    "type": "array",
                    "minItems": 1,
                    "description": "Ways to go: {\"role\": R} to what a datum connects as R, {\"field\": F} to the value of F, {\"pair\": [A, B]} from A to B through a datum that connects both, such as [\"member\", \"set\"]",
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "properties": {
                            "role": { "type": "string" },
                            "field": { "type": "string" },
                            "pair": { "type": "array", "items": { "type": "string" }, "minItems": 2, "maxItems": 2 }
                        }
                    }
                },
                "steps": { "type": "integer", "minimum": 1, "description": "At most this many steps" },
                "most": { "type": "integer", "minimum": 1, "description": "At most this many datums" },
                "asked": asked()
            }),
            reads(),
        ),
        tool(
            "dna_fresh",
            "Does an answer still stand",
            "Tell whether a text that was derived from others, such as a summary, is fresh, stale or unknown, and which source \
             makes it so. Use it before you rely on one. It needs a datum that names what it was `derived_from`. Unknown \
             means that DNA is unsure, so look for yourself.",
            &["answers"],
            json!({ "answers": texts("The identities of the texts"), "asked": asked_untimed() }),
            reads(),
        ),
        tool(
            "dna_derived",
            "What a change reaches",
            "Find the texts that were derived from something, directly or through others, and whether each still \
             stands. Without `from`, all of them, such as to list what is stale.",
            &[],
            json!({
                "from": texts("What changed: a thing, a fact, or all datums of a change from dna_changes"),
                "states": { "type": "array", "items": { "type": "string", "enum": ["fresh", "stale", "unknown"] }, "description": "Only these. All by default" },
                "after": text("The `next` of the part before. When there is a `next`, go on, also when a part is empty"),
                "most": { "type": "integer", "minimum": 1, "description": "At most this many. 100 by default" },
                "asked": asked_untimed()
            }),
            reads(),
        ),
        tool(
            "dna_changes",
            "What changed",
            "Give what was recorded after a point, in order. Keep the `point` of the answer for the next call.",
            &[],
            json!({
                "after": text("A point from an earlier answer, \"now\", or \"beginning\", which is the default"),
                "most": { "type": "integer", "minimum": 1 },
                "wait_seconds": { "type": "integer", "minimum": 0, "description": "Wait this long for a change when there is none, 60 at most" },
                "view": text("The view to read names in")
            }),
            reads(),
        ),
        tool(
            "dna_newest",
            "Newest things and notes",
            "Give the things and notes that were recorded last, the latest first. What only says something of another datum, such as a fact or a membership, is none. Use it to see what a store is about, or what was added lately.",
            &[],
            json!({
                "before": text("Go on before this one: the `next` of the part before. With `oldest_first` it goes on after it"),
                "oldest_first": { "type": "boolean", "description": "Begin with the one recorded first" },
                "most": { "type": "integer", "minimum": 1, "description": "At most this many. 100 by default" },
                "fields": texts("Fields to give the state of for each, such as `dna:name` and `dna:text`"),
                "asked": asked_now()
            }),
            reads(),
        ),
        tool(
            "dna_recent",
            "What was recorded last",
            "Give the newest changes, the latest first. To go further back, give the `point` of the answer as `before`.",
            &[],
            json!({
                "before": text("Only what was recorded before this point"),
                "most": { "type": "integer", "minimum": 1, "description": "At most this many. 100 by default" },
                "view": text("The view to read names in")
            }),
            reads(),
        ),
        tool(
            "dna_removed",
            "What is removed",
            "Give what is removed, the one removed last first: each removal with what it removes. To bring something back, \
             give its `removal` to dna_remove.",
            &[],
            json!({
                "before": text("Go on before this removal: the `next` of the part before"),
                "most": { "type": "integer", "minimum": 1, "description": "At most this many. 100 by default" },
                "asked": asked_now()
            }),
            reads(),
        ),
        tool(
            "dna_remove",
            "Remove, or bring back",
            "Take a thing, a note, a fact, a list or a view away from now on. Nothing is deleted: it is in no search and no \
             list any more, no alias or name leads to it, and its identity still shows it. What links to it stays. The \
             answer has the identity of the removal under `removal`. Give that as `datum` to bring back what it took away. \
             The first view of a store, such as `general`, is a built-in view and cannot be removed. With `recorded_by` in \
             place of `datum`, take back all that one person recorded in the view, but for what somebody else built on. Do so \
             only when a person asks for it. Without `yes`, nothing is removed then, and the answer tells what would go, what \
             stays, and what else would change: tell the person that first.",
            &[],
            json!({
                "datum": text("The identity of what to remove, or of the removal to take back"),
                "recorded_by": text("In place of `datum`: the identity of the person whose recordings in the view to take back"),
                "yes": { "type": "boolean", "description": "With `recorded_by`: remove it. Without this, the answer only tells what would be removed" },
                "only_tell": { "type": "boolean", "description": "Remove nothing, and answer what would be removed" },
                "by": by(),
                "why": text("Why: an identity"),
                "view": text("The view in use")
            }),
            adds(),
        ),
        tool(
            "dna_erase",
            "Erase for good",
            "Erase the content of datums for good. It cannot be undone. Use it only when a person asks for it; to correct something, use dna_edit, and to take something away, dna_remove. With `what` as `whole`, all about each datum goes: its name, its aliases, and its facts, also old ones. Without `yes`, nothing is erased, and the answer tells what would go: tell the person that first. Without `what`, what is attached stays, and the answer names under `left` what can still be read. The words of a message are attached to it: give `fields` as [\"dna:text\"] to erase them too. When the answer names `copies`, or says `copied_from_another`, tell the person: those stores may still hold the content.",
            &["datums"],
            json!({
                "datums": texts("Identities to erase"),
                "fields": texts("Erase the facts about the datums in these fields too, in every version, such as `dna:text`"),
                "what": { "type": "string", "enum": ["whole", "only-fields"], "description": "`whole`: all about each datum. `only-fields`: only the facts in `fields`" },
                "yes": { "type": "boolean", "description": "Erase it. Without this, the answer only tells what would be erased" },
                "by": by(),
                "why": text("Why: an identity"),
                "view": text("The view in use, in which each datum to erase has to be, unless it is named by its identity. The record of an erasure is in the view of erasures, `dna_log:erasures`")
            }),
            destroys(),
        ),
        tool(
            "dna_drop",
            "Drop replaced facts",
            "Drop the content of replaced facts that nothing depends on, for good. Only for fields whose schema allows it. Use it only when a person asks for it. Without `yes`, nothing is dropped, and the answer tells what would go: tell the person that first.",
            &[],
            json!({
                "yes": { "type": "boolean", "description": "Drop it. Without this, the answer only tells what would be dropped" },
                "by": by(),
                "view": text("The view in use")
            }),
            destroys(),
        ),
    ]
}

/// Checks the arguments of a call against what its tool says, and names the first one that is wrong.
pub fn check(tool: &str, arguments: &Value) -> Result<(), String> {
    let known = all().into_iter().find(|known| known["name"] == tool);
    known.map_or(Ok(()), |known| fits(&known["inputSchema"], arguments, ""))
}

fn fits(schema: &Value, value: &Value, at: &str) -> Result<(), String> {
    let here = if at.is_empty() { "the arguments" } else { at };
    if let Some(ways) = schema["anyOf"].as_array() {
        // The way of the same type says best what is wrong.
        let way = ways.iter().find(|way| is_a(&way["type"], value));
        return way.map_or_else(|| Err(format!("{here} has the wrong type")), |way| fits(way, value, at));
    }
    if !is_a(&schema["type"], value) {
        return Err(format!("{here} must be of type {}", schema["type"]));
    }
    if schema["enum"].as_array().is_some_and(|known| !known.contains(value)) {
        return Err(format!("{here} must be one of {}", schema["enum"]));
    }
    if value
        .as_i64()
        .zip(schema["minimum"].as_i64())
        .is_some_and(|(value, least)| value < least)
    {
        return Err(format!("{here} must be at least {}", schema["minimum"]));
    }
    match value {
        Value::Array(all) if !schema["items"].is_null() => {
            let each = |(place, one)| fits(&schema["items"], one, &format!("{at}[{place}]"));
            all.iter().enumerate().try_for_each(each)
        }
        Value::Object(all) => {
            let path = |name: &str| {
                if at.is_empty() {
                    name.to_owned()
                } else {
                    format!("{at}.{name}")
                }
            };
            for name in schema["required"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                if !all.contains_key(name) {
                    return Err(format!("{} is missing", path(name)));
                }
            }
            for (name, one) in all {
                match (schema["properties"].get(name), &schema["additionalProperties"]) {
                    (Some(known), _) => fits(known, one, &path(name))?,
                    (None, Value::Bool(false)) => {
                        let of_new_view = schema["properties"].get("include").is_some();
                        return Err(match renamed::part(name, of_new_view) {
                            Some(new) => format!("{} is not known here: `{name}` is now `{new}`", path(name)),
                            None => format!("{} is not known here", path(name)),
                        });
                    }
                    (None, any @ Value::Object(_)) => fits(any, one, &path(name))?,
                    _ => {}
                }
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn is_a(kind: &Value, value: &Value) -> bool {
    match kind {
        Value::Array(kinds) => kinds.iter().any(|kind| is_a(kind, value)),
        Value::String(kind) => match kind.as_str() {
            "string" => value.is_string(),
            "integer" => value.is_i64() || value.is_u64(),
            "number" => value.is_number(),
            "boolean" => value.is_boolean(),
            "array" => value.is_array(),
            "object" => value.is_object(),
            _ => value.is_null(),
        },
        _ => true,
    }
}
