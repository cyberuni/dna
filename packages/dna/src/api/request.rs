//! The requests, as they are written in JSON.

use serde::{de::Error, Deserialize};
use serde_json::Value;
use std::{collections::BTreeMap, num::NonZeroUsize};

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "do", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Request {
    /// What this store is.
    About {},
    /// Whether the store is whole.
    Check {},
    Views(AskedViews),
    /// All about one view: whom it includes and since when, whom it included, and how it reads.
    View {
        view: String,
        /// Gives only the identity, for which nothing that the view says is read.
        #[serde(default)]
        only_identity: bool,
    },
    NewView(AskedView),
    /// Includes and excludes, in one capture or not at all.
    ChangeView(AskedChange),
    Capture(NewCapture),
    Post(NewPost),
    Edit(AskedEdit),
    /// Takes a datum away from now on, or brings it back when it is a removal.
    Remove(AskedRemove),
    /// Datums as they were captured.
    Get {
        ids: Vec<String>,
        /// The view to read names in.
        view: Option<String>,
        /// Without a view: reads names, and what became of each, as anybody recorded it.
        only: Option<AskedEvery>,
        /// Gives only the names of the datums.
        #[serde(default)]
        only_names: bool,
        /// Tells for each datum that replaced another what it takes over in these roles. For a question with a view.
        #[serde(default)]
        takes_over: Vec<String>,
        /// Tells for each datum which views include it, and whether the view takes it out, with who said so and when.
        #[serde(default)]
        views_too: bool,
    },
    /// What holds for a thing.
    State {
        thing: String,
        field: Option<String>,
        /// Gives also the facts of the field that do not hold, with what became of each.
        #[serde(default)]
        others_too: bool,
        /// Gives of those only the ones that start later and still stand.
        #[serde(default)]
        planned_too: bool,
        /// Gives only these of the facts, whether or not they hold. For a question with `others_too`.
        only: Option<Vec<String>>,
        /// Gives no more facts than so many, of the first fields, and tells how many there are.
        most: Option<NonZeroUsize>,
        /// Goes on to the next field only while it has counted fewer than so many. For a question with `most`.
        count_to: Option<NonZeroUsize>,
        /// Tells for each fact that replaced another what it takes over in these roles. A fact can have been corrected
        /// any number of times, so the answer has it only where it is asked for.
        #[serde(default)]
        takes_over: Vec<String>,
        /// Tells also in which other scopes a fact about the thing holds.
        #[serde(default)]
        scopes_too: bool,
        #[serde(default)]
        asked: Asked,
    },
    Members {
        set: String,
        /// Fields to give the state of, for each member.
        #[serde(default)]
        fields: Vec<String>,
        /// What leaves a member out.
        #[serde(default)]
        without: Vec<AskedWithout>,
        /// Begin after this member.
        after: Option<String>,
        part: Option<AskedPart>,
        /// Also say how many there are in all, whatever the part and `after`.
        #[serde(default)]
        count: bool,
        #[serde(default)]
        asked: Asked,
    },
    /// The lists, the one recorded last first.
    Lists {
        part: Option<AskedPart>,
        #[serde(default)]
        asked: Asked,
    },
    /// What was done, step by step, the one recorded last first.
    Log(AskedLog),
    /// Makes a list, or changes what is on one, in one capture or not at all.
    ChangeList(AskedListChange),
    /// The points of the timeline that a scope has of its own, in order.
    Timeline {
        scope: String,
        #[serde(default)]
        asked: Asked,
    },
    /// The threads, the one that gained a member last first.
    Threads {
        most: Option<NonZeroUsize>,
        #[serde(default)]
        asked: Asked,
    },
    Alias {
        alias: String,
        /// Letter case is not regarded.
        #[serde(default)]
        any_case: bool,
        #[serde(default)]
        asked: Asked,
    },
    /// The aliases that lead somewhere: all, those with one text, or those of one datum.
    Aliases {
        #[serde(default)]
        alias: Option<String>,
        #[serde(default)]
        of: Option<String>,
        /// The text of `alias` is compared without regard to letter case.
        #[serde(default)]
        any_case: bool,
        /// Leaves out the aliases whose text begins with `field:`, which DNA makes for fields, and says how many.
        #[serde(default)]
        without_fields: bool,
        /// With a part, each alias of a datum is given once.
        part: Option<AskedPart>,
        #[serde(default)]
        asked: Asked,
    },
    /// The fields, in the order of their names, or all about one.
    Fields {
        #[serde(default)]
        field: Option<String>,
        /// Go on after this field, the `next` of the part before.
        after: Option<String>,
        most: Option<NonZeroUsize>,
        /// Only count them, and stop at this number.
        count_to: Option<NonZeroUsize>,
        #[serde(default)]
        asked: Asked,
    },
    /// The datums whose field `name` holds exactly this text.
    Named {
        name: String,
        /// Letter case is not regarded.
        #[serde(default)]
        any_case: bool,
        /// Gives a thing without a name too, when its own content is this text.
        #[serde(default)]
        or_content: bool,
        #[serde(default)]
        asked: Asked,
    },
    /// The datums that say some words.
    Words {
        words: String,
        #[serde(default)]
        corrected_too: bool,
        /// Gives only the matches that list a datum, so that a part lists as many as are asked.
        #[serde(default)]
        listed_only: bool,
        /// Without it, at most 100 for each scope.
        part: Option<AskedPart>,
        #[serde(default)]
        asked: Asked,
    },
    /// The things and notes that fit everything that is asked for.
    Search {
        words: Option<String>,
        #[serde(default)]
        facts: Vec<AskedFact>,
        /// Worked out from every one of these.
        #[serde(default)]
        derived_from: Vec<String>,
        /// The answer then also has those of which DNA cannot tell, as `unsure`.
        #[serde(default)]
        stale: bool,
        /// Also by what was corrected or removed, what ended, and what starts later.
        #[serde(default)]
        history_too: bool,
        most: Option<NonZeroUsize>,
        #[serde(default)]
        asked: Asked,
    },
    Connecting {
        connects: Vec<Connects>,
        #[serde(default)]
        corrected_too: bool,
        /// What leaves a match out.
        #[serde(default)]
        without: Vec<AskedWithout>,
        /// Gives only what is of this kind, such as the facts whose value is a datum.
        kind: Option<AskedKind>,
        /// Leaves out what is of this kind, such as the facts about a thing where its notes are asked for.
        not_kind: Option<AskedKind>,
        /// Gives also what connects a datum that was merged with the one that is named.
        #[serde(default)]
        merged_too: bool,
        /// With `corrected_too`, gives also what ran out by its own end.
        #[serde(default)]
        ended_too: bool,
        /// Only what was recorded after this datum.
        after: Option<String>,
        part: Option<AskedPart>,
        /// Also counts the matches, all that there are and not only those of the part, but looks at no more than so many
        /// datums. It is for a question about one datum in one role.
        count_to: Option<NonZeroUsize>,
        #[serde(default)]
        asked: Asked,
    },
    Steps {
        from: String,
        ways: Vec<AskedWay>,
        steps: Option<NonZeroUsize>,
        most: Option<NonZeroUsize>,
        #[serde(default)]
        asked: Asked,
    },
    /// What holds now in the place of each datum: itself, or what took its place.
    Holding {
        datums: Vec<String>,
        #[serde(default)]
        asked: Asked,
    },
    /// Whether kept answers still stand.
    Fresh {
        answers: Vec<String>,
        #[serde(default)]
        asked: Asked,
    },
    /// The kept answers that something was derived into, or all of them.
    Derived {
        /// What changed, such as the datums of a change. Without it, every kept answer is looked at.
        from: Option<Vec<String>>,
        /// `"fresh"`, `"stale"` and `"unknown"`, or some of them. Without it, all.
        #[serde(default)]
        states: Vec<AskedState>,
        /// Go on after this one, the `next` of the part before.
        after: Option<String>,
        most: Option<NonZeroUsize>,
        #[serde(default)]
        asked: Asked,
    },
    /// The things and notes that were recorded last, the newest first. What only says something of another datum, such
    /// as a fact, a membership or an alias, is none.
    Newest {
        /// Go on before this one, the `next` of the part before. With `oldest_first` it goes on after it.
        before: Option<String>,
        /// Begin with the one recorded first.
        #[serde(default)]
        oldest_first: bool,
        most: Option<NonZeroUsize>,
        /// Fields to give the state of, for each.
        #[serde(default)]
        fields: Vec<String>,
        /// Without a view, it gives also what does not count or hold, and no state.
        #[serde(default)]
        asked: Asked,
    },
    /// What is removed, the one removed last first.
    Removed {
        /// Go on before this removal, the `next` of the part before.
        before: Option<String>,
        most: Option<NonZeroUsize>,
        #[serde(default)]
        asked: Asked,
    },
    /// The newest changes first, or those before a point.
    Recent {
        before: Option<String>,
        most: Option<NonZeroUsize>,
        /// At most this many datums of each change. `count` tells how many it has.
        within: Option<usize>,
        view: Option<String>,
    },
    Changes {
        after: Option<String>,
        most: Option<NonZeroUsize>,
        /// At most this many datums of each change. `count` tells how many it has.
        within: Option<usize>,
        view: Option<String>,
    },
    Erase(AskedErase),
    Copy(AskedCopy),
    Drop(AskedDrop),
}

impl Request {
    pub fn changes_the_store(&self) -> bool {
        use Request::{Capture, ChangeList, ChangeView, Copy, Drop, Edit, Erase, NewView, Post, Remove};
        match self {
            ChangeList(asked) => !asked.only_tell,
            Erase(asked) => !asked.only_tell,
            Drop(asked) => !asked.only_tell,
            Remove(asked) => !asked.only_tell,
            NewView(asked) => !asked.only_tell,
            ChangeView(asked) => !asked.only_tell,
            Capture(_) | Post(_) | Edit(_) | Copy(_) => true,
            _ => false,
        }
    }
}

/// A field with what it is to hold: `content`, or the datum that is its `value`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedFact {
    pub field: String,
    #[serde(default)]
    pub content: Value,
    pub value: Option<String>,
}

/// What a datum that connects others is, by all that it connects.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AskedKind {
    /// It names a thing and a field.
    Fact,
    /// It names a member and a set.
    Membership,
    /// DNA holds something together with it, such as an alias, a merge, a view or a removal.
    Held,
    /// Anything else, such as a note.
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AskedEvery {
    Every,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AskedState {
    Fresh,
    Stale,
    Unknown,
}

#[derive(Clone, Debug)]
pub enum OneOrMany {
    One(String),
    Many(Vec<String>),
}

/// Written out, because what serde derives here does not say what is wrong.
impl<'de> Deserialize<'de> for OneOrMany {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let one = |value: Value| match value.as_object().and_then(|parts| parts.keys().next()) {
            // The client reads the first words, and says that a newer DNA may have the part.
            Some(part) => Err(D::Error::custom(format!(
                "unknown field `{part}`, expected a string or a list of strings"
            ))),
            None => String::deserialize(value).map_err(D::Error::custom),
        };
        Ok(match Value::deserialize(from)? {
            Value::Array(all) => OneOrMany::Many(all.into_iter().map(one).collect::<Result<_, _>>()?),
            value => OneOrMany::One(one(value)?),
        })
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedLog {
    /// A datum, for what was done to it, or a point, for all that was done in that change.
    pub about: Option<String>,
    /// Only what was recorded from this date on, or after this point.
    pub since: Option<String>,
    /// The other way round, also from a point.
    #[serde(default)]
    pub oldest_first: bool,
    /// 100 steps without it. `from` can be a point too, for what comes beyond that change.
    pub part: Option<AskedPart>,
    #[serde(default)]
    pub asked: Asked,
}

/// Which part of a long list to give. Without it, the whole list is given.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedPart {
    /// `"first"`, `"last"`, or the `next` of the part before.
    pub from: Option<String>,
    pub most: Option<NonZeroUsize>,
}

/// The view in use, and the settings of a question. What is left out has its default.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asked {
    /// The name or the identity of a view.
    pub view: Option<String>,
    /// A time, or the identity of a recording.
    pub recorded_by: Option<String>,
    /// A date, or the identity of a point on a timeline.
    pub at: Option<String>,
    /// `null` in the list stands for the facts that belong to no scope.
    pub scopes: Option<Vec<Option<String>>>,
    /// Everything in the store is seen, and the view only says how a field is read.
    #[serde(default)]
    pub all: bool,
    /// The identities of those of whom only what they recorded is given. `"every"` alone is another way to say `all`.
    pub only: Option<OneOrMany>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedView {
    pub name: String,
    pub by: Option<String>,
    #[serde(default)]
    pub include: Vec<String>,
    /// Field to reading rule.
    #[serde(default)]
    pub reads: BTreeMap<String, String>,
    /// Field to what an ordinary edit of it means.
    #[serde(default)]
    pub edits: BTreeMap<String, String>,
    #[serde(default)]
    pub may_drop: Vec<String>,
    /// The view in use, which has to be there. It changes nothing: a new view is recorded in itself.
    pub view: Option<String>,
    /// The view that the new one becomes a part of. That is a second recording, in this one, and both are kept or none.
    pub part_of: Option<String>,
    /// Gives each new datum its name in the field `name` too, by a recording of its own in the new view.
    #[serde(default)]
    pub name_new: bool,
    /// A name that nobody has exactly is looked for again without regard to letter case.
    #[serde(default)]
    pub any_case: bool,
    /// Records nothing, and is refused where the same request without it would be.
    #[serde(default)]
    pub only_tell: bool,
}

/// Which views to list. Without any of these, all of them, the one that was set up first first.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedViews {
    /// Gives no more than so many, and tells how many there are.
    pub most: Option<NonZeroUsize>,
    #[serde(default)]
    pub newest_first: bool,
    /// Gives also the view of erasures, which is part of every store that has a view. It comes last, and is not counted.
    #[serde(default)]
    pub built_in_too: bool,
}

/// A change of whom a view includes.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedChange {
    pub view: String,
    pub by: Option<String>,
    #[serde(default)]
    pub include: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
    /// The same as for a new view.
    #[serde(default)]
    pub any_case: bool,
    /// Records nothing, and is refused where the same request without it would be.
    #[serde(default)]
    pub only_tell: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewCapture {
    #[serde(default)]
    pub datums: Vec<AskedDatum>,
    pub by: Option<String>,
    pub from: Option<String>,
    pub why: Option<String>,
    /// The view in which it is recorded. Without one, R1200 of the store says which one it is.
    pub view: Option<String>,
    /// The view that is only fixed for the way into DNA (R24, R1200). It gives way to a view that the capture sets up.
    pub fixed_view: Option<String>,
    #[serde(default)]
    pub unless: Vec<AskedUnless>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedBut {
    pub alias: String,
    pub of: String,
}

/// A question that must find nothing, or nothing is captured. It is written as the request that asks it.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "do", rename_all = "kebab-case", deny_unknown_fields)]
pub enum AskedUnless {
    Alias {
        alias: String,
        #[serde(default)]
        any_case: bool,
        /// An alias that does not count, for the one datum that the same capture takes it from.
        but: Option<AskedBut>,
        #[serde(default)]
        asked: Asked,
    },
    Connecting {
        connects: Vec<Connects>,
        #[serde(default)]
        without: Vec<AskedWithout>,
        after: Option<String>,
        #[serde(default)]
        asked: Asked,
    },
    State {
        thing: String,
        field: Option<String>,
        #[serde(default)]
        asked: Asked,
    },
}

/// A new list, or a change of what is on one. Lists and items are named by identity.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedListChange {
    /// The list that is changed, or that gains what `add` names. Without it, `name` makes a new one.
    pub list: Option<String>,
    /// What a new list is called.
    pub name: Option<String>,
    /// The aliases of a new list.
    #[serde(default)]
    pub aliases: Vec<String>,
    /// What is put on the list, in this order.
    #[serde(default)]
    pub add: Vec<AskedItem>,
    /// What is taken off.
    #[serde(default)]
    pub remove: Vec<String>,
    /// The list that what `add` names leaves.
    pub from: Option<String>,
    /// What is on the list and gets another place on it.
    #[serde(default, rename = "move")]
    pub moved: Vec<String>,
    /// Where what `add` or `move` names goes. Without it, `add` puts it at the end.
    pub place: Option<AskedPlace>,
    pub by: Option<String>,
    pub view: Option<String>,
    /// Records nothing, and is refused where the same request without it would be.
    #[serde(default)]
    pub only_tell: bool,
}

/// One that a list gains: an identity, or the name of a new thing.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum AskedItem {
    Held(String),
    New(AskedNew),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedNew {
    pub new: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum AskedPlace {
    First,
    Last,
    Before(String),
    After(String),
}

/// A message at the end of a thread.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewPost {
    pub thread: String,
    pub text: String,
    /// Agents are to act on it.
    #[serde(default)]
    pub direction: bool,
    /// The message it answers.
    pub answers: Option<String>,
    /// The people it waits for, each an author the store holds.
    #[serde(default)]
    pub awaits: Vec<String>,
    pub claimed_in: Option<String>,
    /// An identity, a name or an alias, or the name of a new person when nobody has it.
    pub by: Option<String>,
    pub from: Option<String>,
    pub why: Option<String>,
    /// The view in which it is recorded. Without one it is the only one that is there, if any.
    pub view: Option<String>,
    #[serde(default)]
    pub unless: Vec<AskedUnless>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedDatum {
    /// A name for this datum inside the capture. Others refer to it as `#key`. It is not `recording`.
    pub key: Option<String>,
    #[serde(default)]
    pub content: Value,
    /// Role to one datum or several, in the order they are written.
    #[serde(default, deserialize_with = "in_order")]
    pub connects: Vec<(String, OneOrMany)>,
}

fn in_order<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Vec<(String, OneOrMany)>, D::Error> {
    let connects = serde_json::Map::<String, Value>::deserialize(from)?;
    let one = |(role, to)| match OneOrMany::deserialize(to) {
        Ok(to) => Ok((role, to)),
        Err(why) => Err(D::Error::custom(format!("{why}, in `connects`, for the role `{role}`"))),
    };
    connects.into_iter().map(one).collect()
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedEdit {
    pub fact: String,
    pub content: Option<Value>,
    pub value: Option<String>,
    /// `"happened"` or `"recorded_wrongly"`.
    pub meaning: Option<String>,
    /// A date, or the identity of a point on a timeline.
    pub starts: Option<String>,
    pub view: Option<String>,
    pub by: Option<String>,
    pub from: Option<String>,
    pub why: Option<String>,
    /// What the new fact was worked out from. Without it, what happened keeps the sources of the fact before.
    pub derived_from: Option<Vec<String>>,
    /// More facts that are edited in the same capture, with the same meaning and start: all are kept, or none.
    #[serde(default)]
    pub also: Vec<AskedAlso>,
    /// Further datums that the same capture makes, as `capture` takes them: all are kept, or none.
    #[serde(default)]
    pub datums: Vec<AskedDatum>,
    #[serde(default)]
    pub unless: Vec<AskedUnless>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedAlso {
    pub fact: String,
    pub content: Option<Value>,
    pub value: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Connects {
    pub role: Option<String>,
    pub to: String,
}

/// Leaves out what some datum connects in `role`, when that datum also connects all of `connects`, and, when
/// `author` is given, was captured by one that the member or match itself connects in that role.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedWithout {
    pub role: String,
    #[serde(default)]
    pub connects: Vec<Connects>,
    /// Look at what the member or match connects in this role, in place of itself.
    pub step: Option<String>,
    /// Count only what was captured by one that the member or match itself connects in this role, or by one merged
    /// with such a one.
    pub author: Option<String>,
    /// Count only a fact that has this value, as a search finds it. It goes with a datum in the role `field`.
    pub content: Option<Value>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(try_from = "WrittenWay")]
pub enum AskedWay {
    Role(String),
    Field(String),
    Pair(String, String),
}

/// A way as it is written, so that a part that is not known is named.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenWay {
    role: Option<String>,
    field: Option<String>,
    pair: Option<(String, String)>,
}

impl TryFrom<WrittenWay> for AskedWay {
    type Error = &'static str;

    fn try_from(way: WrittenWay) -> Result<Self, Self::Error> {
        match (way.role, way.field, way.pair) {
            (Some(role), None, None) => Ok(AskedWay::Role(role)),
            (None, Some(field), None) => Ok(AskedWay::Field(field)),
            (None, None, Some((one, other))) => Ok(AskedWay::Pair(one, other)),
            _ => Err("each of `ways` has one of `role`, `field` and `pair`"),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedRemove {
    pub datum: Option<String>,
    /// Takes back what this person recorded in the view, in place of a datum (capture#R1339).
    pub recorded_by: Option<String>,
    /// Removes nothing, and answers what the removal would name, or why it would be refused.
    #[serde(default)]
    pub only_tell: bool,
    pub by: Option<String>,
    pub why: Option<String>,
    pub view: Option<String>,
    /// The view that is only fixed for the way into DNA (R24, R1200). It is not removed (capture#R1137).
    pub fixed_view: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedErase {
    pub datums: Vec<String>,
    /// Facts about the datums in these fields go too, such as `text` for the words of a message.
    #[serde(default)]
    pub fields: Vec<String>,
    /// How much goes. Without it, the content of the datums, and the facts in `fields`.
    pub what: Option<AskedWhat>,
    /// Erases nothing, and answers what would be erased.
    #[serde(default)]
    pub only_tell: bool,
    pub by: Option<String>,
    pub why: Option<String>,
    pub view: Option<String>,
    /// The view that is only fixed for the way into DNA (R24, R1200). The erasure is not recorded in it.
    pub fixed_view: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AskedWhat {
    /// Everything about each datum: its content, its facts, also old ones, and its aliases.
    Whole,
    /// Only the facts in `fields`.
    OnlyFields,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedDrop {
    /// Drops nothing, and answers what would be dropped.
    #[serde(default)]
    pub only_tell: bool,
    pub view: Option<String>,
    pub by: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedCopy {
    /// The full path of the file to make.
    pub place: String,
    pub by: Option<String>,
    pub why: Option<String>,
}
