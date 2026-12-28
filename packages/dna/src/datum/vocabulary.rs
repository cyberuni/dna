//! The starting vocabulary: ordinary datums with the same identity in every store.
//! A number here is part of every store ever written. Add to the list, and never change or reuse one.

use super::Id;

macro_rules! vocabulary {
    ($($name:ident = $number:literal, $text:literal;)*) => {
        $(pub const $name: Id = Id::word($number);)*
        /// Every datum of the starting vocabulary, with its name.
        pub const ALL: &[(Id, &str)] = &[$(($name, $text)),*];

        /// The word with this number, for the adapter that reads identities from a file.
        pub fn numbered(number: u64) -> Option<Id> {
            match number {
                $($number => Some($name),)*
                _ => None,
            }
        }
    };
}

vocabulary! {
    SUBJECT = 1, "subject";
    FIELD = 2, "field";
    VALUE = 3, "value";
    BECAUSE = 4, "because";

    RECORDED = 10, "recorded";
    BY = 11, "by";
    FROM = 12, "from";
    WHY = 13, "why";
    // The view in which something was recorded. `view` gathers the parts of a view, and this one does not (D180).
    RECORDED_IN = 14, "recorded in view";

    STARTS_AT = 20, "starts at";
    ENDS_AT = 21, "ends at";
    FOLLOWS = 22, "follows";
    TIMELINE = 23, "timeline";

    REPLACES = 30, "replaces";
    WITHDRAWS = 31, "withdraws";
    CONFIRMS = 32, "confirms";
    // From a time on, a datum holds no longer, and nothing takes its place. It was right until then (D147).
    REMOVES = 33, "removes";

    MEMBER = 40, "member";
    SET = 41, "set";
    CLAIMED_IN = 42, "claimed in";

    ALIAS = 50, "alias";
    DUPLICATE = 51, "duplicate";
    OF = 52, "of";

    READS = 60, "reads";
    BY_RULE = 61, "by rule";
    INCLUDES = 62, "includes";
    // What a view takes out, until it includes that again (D165).
    EXCLUDES = 63, "excludes";

    VIEW = 70, "view";
    EDITS_AS = 71, "edits as";
    MAY_DROP = 72, "may drop";
    MAY_ERASE = 73, "may erase";

    OBSERVED = 80, "observed";
    VERSION = 81, "version";
    SEEN_AT = 82, "seen at";

    ERASED = 90, "erased";
    DROPPED = 91, "dropped";
    COPIED = 92, "copied";

    DERIVED_FROM = 100, "derived from";
    PART = 101, "part";
    ANSWERS = 102, "answers";

    TYPED = 110, "typed";
    TYPE = 111, "type";

    NAME = 120, "name";
    TEXT = 121, "text";

    DIRECTION = 130, "direction";

    AWAITS = 140, "awaits";
    READ_TO = 141, "read to";
    DEALT_WITH = 142, "dealt with";
    MENTIONS = 143, "mentions";
    // A fact that is one more value of its field: it begins a line of its own, and ends no value of another line (D147).
    ADDED_BESIDE = 144, "added beside";

    CURRENT = 200, "current";
    EVERY = 201, "every";
    SUM = 202, "sum";
    NEWEST_FROM_OWNER = 203, "newest from its owner";

    HAPPENED = 210, "happened";
    RECORDED_WRONGLY = 211, "recorded wrongly";

    // The view that DNA has for the records of erasures (D228).
    ERASURES = 220, "dna_log:erasures";
}

/// The name of a datum of the vocabulary.
pub fn named_as(id: Id) -> &'static str {
    ALL.iter().find(|(known, _)| *known == id).map_or("", |(_, name)| name)
}

pub fn named(text: &str) -> Option<Id> {
    ALL.iter().find(|(_, name)| *name == text).map(|(id, _)| *id)
}

#[cfg(test)]
mod tests {
    use super::{super::Kind, *};
    use std::collections::HashSet;

    #[test]
    fn each_identity_and_name_is_used_once_and_is_reserved() {
        let ids: HashSet<_> = ALL.iter().map(|(id, _)| id).collect();
        let names: HashSet<_> = ALL.iter().map(|(_, name)| name).collect();
        assert_eq!((ids.len(), names.len()), (ALL.len(), ALL.len()));
        for (id, name) in ALL {
            let Kind::Word(word) = id.kind() else {
                panic!("{name} is no word")
            };
            assert_eq!(numbered(word.number().into()), Some(*id), "{name}");
        }
        assert_eq!((numbered(0), numbered(5), numbered(u64::MAX)), (None, None, None));
        assert_eq!(named("claimed in"), Some(CLAIMED_IN));
    }
}
