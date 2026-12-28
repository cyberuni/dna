//! What each word of the starting vocabulary is for, as DNA tells it (D276). A text can be made better at any time, because no
//! store holds it.

use super::{vocabulary as v, Id};

/// What a word of DNA is for.
pub fn described(word: Id) -> &'static str {
    match word {
        v::SUBJECT => "The thing that a fact is about",
        v::FIELD => "What kind of fact it is",
        v::VALUE => "The datum that a fact gives as its value",
        v::BECAUSE => "What a fact gives as its cause",
        v::RECORDED => "What was recorded together",
        v::BY => "Who recorded it. DNA fills it in",
        v::FROM => "Whose word it is, when somebody else recorded it",
        v::WHY => "Why something was recorded",
        v::RECORDED_IN => "The view in which something was recorded",
        v::STARTS_AT => "From when on something holds",
        v::ENDS_AT => "Until when something holds",
        v::FOLLOWS => "What this came after, because the world changed",
        v::TIMELINE => "The points of a story, in order",
        v::REPLACES => "What this corrects and stands in the place of",
        v::WITHDRAWS => "What was never right and is taken back",
        v::CONFIRMS => "What somebody says is still so",
        v::REMOVES => "What holds no longer, with nothing in its place",
        v::MEMBER => "What is put on a list",
        v::SET => "The list that something is put on",
        v::CLAIMED_IN => "The story or the supposition in which something is said",
        v::ALIAS => "A text by which a thing is found",
        v::DUPLICATE => "What turned out to be the same as another thing",
        v::OF => "The thing that an alias leads to, or that a duplicate is the same as",
        v::READS => "The field for which a view has a rule",
        v::BY_RULE => "The rule by which a view reads a field",
        v::INCLUDES => "What a view has in it",
        v::EXCLUDES => "What a view takes out",
        v::VIEW => "The view that something is said of",
        v::EDITS_AS => "What an edit of a field means in a view",
        v::MAY_DROP => "Who may drop history in a view",
        v::MAY_ERASE => "Who could erase in an older DNA. It has no effect any more",
        v::OBSERVED => "What a source gave when it was read",
        v::VERSION => "Which version of a source was read",
        v::SEEN_AT => "As of when a source was read",
        v::ERASED => "What was erased",
        v::DROPPED => "What was dropped from the history",
        v::COPIED => "A copy that was made of the store",
        v::DERIVED_FROM => "What a text was worked out from",
        v::PART => "The part of a source that was used",
        v::ANSWERS => "The message that this one answers",
        v::TYPED => "The thing of which it is said what it is",
        v::TYPE => "What a thing is. It takes no new fact yet",
        v::NAME => "What a thing is called",
        v::TEXT => "What a message or a note says",
        v::DESCRIPTION => "What something is or is for",
        v::DIRECTION => "A message that asks agents to act",
        v::AWAITS => "Whose answer a message waits for",
        v::READ_TO => "How far somebody has read",
        v::DEALT_WITH => "That something which waited is dealt with",
        v::MENTIONS => "Whom a message refers to",
        v::ADDED_BESIDE => "That a fact is one more value of its field",
        v::CURRENT => "The rule by which the last value holds",
        v::EVERY => "The rule by which each value holds",
        v::SUM => "The rule by which the values are added up",
        v::NEWEST_FROM_OWNER => "A rule that no view can use yet",
        v::HAPPENED => "An edit that says that the world changed",
        v::RECORDED_WRONGLY => "An edit that says that it was never so",
        v::ERASURES => "The view with the records of what was erased",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ask#R1332
    #[test]
    fn dna_describes_each_of_its_words() {
        let mut known = std::collections::HashSet::new();
        for (word, name) in v::ALL {
            let said = described(*word);
            assert!(
                !said.is_empty() && !said.contains('—') && !said.ends_with('.'),
                "R1332: {name}"
            );
            assert!(known.insert(said), "R1332: {name}: {said}");
        }
    }
}
