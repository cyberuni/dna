//! The starting vocabulary: ordinary datums with the same identity in every store.
//! A number here is part of every store ever written. Add to the list, and never change or reuse one.

use super::Id;

macro_rules! vocabulary {
    ($($name:ident = $number:literal, $text:literal;)* @log $log:ident = $log_number:literal, $log_text:literal;) => {
        $(pub const $name: Id = Id::word($number);)*
        /// The view that DNA has for the records of erasures (D228).
        pub const $log: Id = Id::word($log_number);

        /// Every datum of the starting vocabulary, with its name (K74).
        pub const ALL: &[(Id, &str)] = &[
            $(($name, concat!("dna:", $text)),)*
            ($log, concat!("dna_log:", $log_text)),
        ];

        /// The same without the prefix, as a role, a reading rule, and what an edit means are written.
        const PLAIN: &[(Id, &str)] = &[$(($name, $text),)* ($log, $log_text)];

        /// The word with this number, for the adapter that reads identities from a file.
        pub fn numbered(number: u64) -> Option<Id> {
            match number {
                $($number => Some($name),)*
                $log_number => Some($log),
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
    RECORDED_IN = 14, "recorded_in";

    STARTS_AT = 20, "starts_at";
    ENDS_AT = 21, "ends_at";
    FOLLOWS = 22, "follows";
    TIMELINE = 23, "timeline";

    REPLACES = 30, "replaces";
    WITHDRAWS = 31, "withdraws";
    CONFIRMS = 32, "confirms";
    // From a time on, a datum holds no longer, and nothing takes its place. It was right until then (D147).
    REMOVES = 33, "removes";

    MEMBER = 40, "member";
    SET = 41, "set";
    CLAIMED_IN = 42, "claimed_in";

    ALIAS = 50, "alias";
    DUPLICATE = 51, "duplicate";
    OF = 52, "of";

    READS = 60, "reads";
    BY_RULE = 61, "by_rule";
    INCLUDES = 62, "includes";
    // What a view takes out, until it includes that again (D165).
    EXCLUDES = 63, "excludes";

    VIEW = 70, "view";
    EDITS_AS = 71, "edits_as";
    MAY_DROP = 72, "may_drop";
    MAY_ERASE = 73, "may_erase";

    OBSERVED = 80, "observed";
    VERSION = 81, "version";
    SEEN_AT = 82, "seen_at";

    ERASED = 90, "erased";
    DROPPED = 91, "dropped";
    COPIED = 92, "copied";

    DERIVED_FROM = 100, "derived_from";
    PART = 101, "part";
    ANSWERS = 102, "answers";

    TYPED = 110, "typed";
    TYPE = 111, "type";

    NAME = 120, "name";
    TEXT = 121, "text";
    // What something is or is for, such as a field (D276).
    DESCRIPTION = 122, "description";

    DIRECTION = 130, "direction";

    AWAITS = 140, "awaits";
    READ_TO = 141, "read_to";
    DEALT_WITH = 142, "dealt_with";
    MENTIONS = 143, "mentions";
    // A fact that is one more value of its field: it begins a line of its own, and ends no value of another line (D147).
    ADDED_BESIDE = 144, "added_beside";

    CURRENT = 200, "current";
    EVERY = 201, "every";
    SUM = 202, "sum";
    NEWEST_FROM_OWNER = 203, "newest_from_its_owner";

    HAPPENED = 210, "happened";
    RECORDED_WRONGLY = 211, "recorded_wrongly";

    @log ERASURES = 220, "erasures";
}

/// The name of a datum of the vocabulary, such as `dna:from`.
pub fn named_as(id: Id) -> &'static str {
    name_in(ALL, id)
}

/// The word that has this name.
pub fn named(text: &str) -> Option<Id> {
    word_in(ALL, text)
}

/// A word where only words of DNA can stand, such as the role `from`.
pub fn plain(id: Id) -> &'static str {
    name_in(PLAIN, id)
}

/// The word that is written so where only words of DNA can stand.
pub fn plainly(text: &str) -> Option<Id> {
    word_in(PLAIN, text).filter(|word| *word != ERASURES)
}

fn name_in(all: &[(Id, &'static str)], id: Id) -> &'static str {
    all.iter().find(|(known, _)| *known == id).map_or("", |(_, name)| name)
}

fn word_in(all: &[(Id, &str)], text: &str) -> Option<Id> {
    all.iter().find(|(_, name)| *name == text).map(|(id, _)| *id)
}

/// Whether a text begins as only the names of DNA do, `dna:` or `dna_log:` (store#R1279). A name has no space before its
/// first colon and something other than a space after it, so a title such as "DNA: The Secret of Life" is free.
pub fn is_reserved(text: &str) -> bool {
    let Some((before, after)) = text.split_once(':') else {
        return false;
    };
    let before = before.to_lowercase();
    (before == "dna" || before.starts_with("dna_"))
        && !before.contains(char::is_whitespace)
        && after.chars().next().is_some_and(|first| !first.is_whitespace())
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
            assert!(is_reserved(name), "store#R1279: {name}");
        }
        assert_eq!((numbered(0), numbered(5), numbered(u64::MAX)), (None, None, None));
        assert_eq!(named("dna:claimed_in"), Some(CLAIMED_IN));
        assert_eq!((named("claimed_in"), plainly("claimed_in")), (None, Some(CLAIMED_IN)));
        assert_eq!(
            (plain(CLAIMED_IN), named_as(ERASURES)),
            ("claimed_in", "dna_log:erasures")
        );
    }

    #[test]
    fn only_a_name_in_the_form_of_a_name_of_dna_is_reserved() {
        for text in ["dna:name", "DNA:Name", "dna_x:y", "dna_log:erasures", "dna:"] {
            assert_eq!(is_reserved(text), text != "dna:", "store#R1279: {text}");
        }
        for text in [
            "DNA: The Secret of Life",
            "dna_notes",
            "a dna:name",
            "dna x:y",
            "dnax:y",
            "from",
            "name",
            "",
        ] {
            assert!(!is_reserved(text), "store#R1279: {text}");
        }
    }
}
