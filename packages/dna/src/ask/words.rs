//! What a word is (K55), and whether a text holds the words that a question asks for. Every part of this is a pure
//! function of the text, so that each way of holding the datums agrees.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};
use unicode_normalization::UnicodeNormalization;
use unicode_properties::{GeneralCategoryGroup, UnicodeGeneralCategory};
use unicode_script::{Script, UnicodeScript};

/// One word of a text in its one form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Word<'t> {
    pub text: &'t str,
    /// It is of a script that writes no spaces, so it is found anywhere in a word, and not only at its beginning.
    pub anywhere: bool,
}

/// What names the rule of a word. What is kept to find datums by their words is made anew when this changes, because
/// a newer table of Unicode can split a text in another way. Raise the first number when this file changes what a word is.
pub fn rule() -> String {
    format!(
        "1 {:?} {:?} {:?} {:?}",
        char::UNICODE_VERSION,
        unicode_normalization::UNICODE_VERSION,
        unicode_properties::UNICODE_VERSION,
        unicode_script::UNICODE_VERSION,
    )
}

/// The one form of a text: decomposed by compatibility, without accents, each letter as the small form of its capital
/// form wherever it stands, and composed again.
pub fn form(text: &str) -> Cow<'_, str> {
    if text.is_ascii() {
        return match text.bytes().any(|byte| byte.is_ascii_uppercase()) {
            true => Cow::Owned(text.to_ascii_lowercase()),
            false => Cow::Borrowed(text),
        };
    }
    let is_kept = |one: &char| !('\u{300}'..='\u{36f}').contains(one);
    let folded = text.nfkd().filter(is_kept).flat_map(|one| {
        // The small form first, so that the capital ß is read as ß is.
        one.to_lowercase()
            .flat_map(char::to_uppercase)
            .flat_map(char::to_lowercase)
    });
    Cow::Owned(folded.nfd().filter(is_kept).nfc().collect())
}

/// A text as it is compared without regard to letter case (R1003): decomposed (NFD), each letter as the small form of
/// the capital form of its small form by the full case mappings of Unicode, and composed again (NFC). Accents and
/// other marks are kept. The dotless ı stays itself, as in the default case folding of Unicode.
pub fn caseless(text: &str) -> Cow<'_, str> {
    if text.is_ascii() {
        return match text.bytes().any(|byte| byte.is_ascii_uppercase()) {
            true => Cow::Owned(text.to_ascii_lowercase()),
            false => Cow::Borrowed(text),
        };
    }
    let folded = text.nfd().flat_map(|one| {
        let letters = (one != 'ı').then(|| {
            one.to_lowercase()
                .flat_map(char::to_uppercase)
                .flat_map(char::to_lowercase)
        });
        let kept = (one == 'ı').then_some(one);
        letters.into_iter().flatten().chain(kept)
    });
    Cow::Owned(folded.nfd().nfc().collect())
}

enum Kind {
    /// A letter or a number, and whether its script writes no spaces.
    Letter(bool),
    Mark,
    Other,
}

fn kind(one: char) -> Kind {
    if one.is_ascii() {
        return match one.is_ascii_alphanumeric() {
            true => Kind::Letter(false),
            false => Kind::Other,
        };
    }
    match one.general_category_group() {
        GeneralCategoryGroup::Letter | GeneralCategoryGroup::Number => Kind::Letter(is_spaceless(one)),
        GeneralCategoryGroup::Mark => Kind::Mark,
        _ => Kind::Other,
    }
}

fn is_spaceless(one: char) -> bool {
    // The sign that makes a vowel long is of no script of its own.
    one == 'ー'
        || matches!(
            one.script(),
            Script::Han
                | Script::Hiragana
                | Script::Katakana
                | Script::Thai
                | Script::Lao
                | Script::Khmer
                | Script::Myanmar
        )
}

/// The words of a text that is in its one form: each longest run of letters and numbers with the marks that follow
/// them, which ends where the scripts without spaces meet others.
pub fn split(form: &str) -> impl Iterator<Item = Word<'_>> {
    let mut rest = form.char_indices();
    // Where the open word began, and of which kind it is.
    let mut open: Option<(usize, bool)> = None;
    std::iter::from_fn(move || {
        for (at, one) in rest.by_ref() {
            let ended = match kind(one) {
                Kind::Letter(anywhere) => match open {
                    Some((_, was)) if was == anywhere => continue,
                    _ => open.replace((at, anywhere)),
                },
                // A mark goes with what it follows. Alone it is no word.
                Kind::Mark => continue,
                Kind::Other => open.take(),
            };
            if let Some((from, anywhere)) = ended {
                return Some(Word {
                    text: &form[from..at],
                    anywhere,
                });
            }
        }
        open.take().map(|(from, anywhere)| Word {
            text: &form[from..],
            anywhere,
        })
    })
}

/// Up to this many words, each is looked for on its own.
const FEW: usize = 16;

/// The words that a question asks for: at least one, each once, in an order of their own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words(Vec<(String, bool)>);

impl Words {
    /// `None` when there is no word in the text.
    pub fn of(text: &str) -> Option<Self> {
        let form = form(text);
        let mut words: Vec<_> = split(&form).map(|word| (word.text.to_owned(), word.anywhere)).collect();
        words.sort_unstable();
        words.dedup();
        (!words.is_empty()).then_some(Words(words))
    }

    /// Each word as a question of its own.
    pub fn each(&self) -> impl Iterator<Item = Words> + '_ {
        self.0.iter().map(|word| Words(vec![word.clone()]))
    }

    pub fn iter(&self) -> impl Iterator<Item = Word<'_>> {
        self.0.iter().map(|(text, anywhere)| Word {
            text,
            anywhere: *anywhere,
        })
    }

    /// Whether a text holds every one of them: one of its words begins with it, or, in a script without spaces, has it
    /// anywhere.
    pub fn held_by(&self, text: &str) -> bool {
        let form = form(text);
        // A few words are looked for one by one. Each of very many would go through the whole text again.
        if self.0.len() <= FEW {
            return self.iter().all(|asked| {
                split(&form).any(|word| match asked.anywhere {
                    true => word.anywhere && word.text.contains(asked.text),
                    false => word.text.starts_with(asked.text),
                })
            });
        }
        let mut words: Vec<_> = split(&form).map(|word| word.text).collect();
        words.sort_unstable();
        // Those that may be anywhere in a word, by how many characters they have.
        let mut inside: BTreeMap<usize, HashSet<&str>> = BTreeMap::new();
        for asked in self.iter() {
            if asked.anywhere {
                inside.entry(asked.text.chars().count()).or_default().insert(asked.text);
                continue;
            }
            // The first word that is not before it begins with it, when any does.
            let at = words.partition_point(|word| *word < asked.text);
            if !words.get(at).is_some_and(|word| word.starts_with(asked.text)) {
                return false;
            }
        }
        inside.into_iter().all(|(long, mut left)| {
            for word in split(&form).filter(|word| word.anywhere) {
                let starts = word.text.char_indices().map(|(at, _)| at);
                let ends = starts.clone().chain([word.text.len()]).skip(long);
                for (from, to) in starts.zip(ends) {
                    left.remove(&word.text[from..to]);
                }
                if left.is_empty() {
                    break;
                }
            }
            left.is_empty()
        })
    }
}

/// Whether there is a word in a text.
pub fn has_word(text: &str) -> bool {
    split(&form(text)).next().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        split(&form(text)).map(|word| word.text.to_owned()).collect()
    }

    fn holds(text: &str, asked: &str) -> bool {
        Words::of(asked)
            .unwrap_or_else(|| panic!("{asked:?} has no word"))
            .held_by(text)
    }

    #[test]
    fn a_text_is_put_in_one_form() {
        for (one, other) in [
            ("CAFÉ", "cafe"),
            ("ＤＮＡ", "dna"),
            ("ｶﾌｪ", "カフェ"),
            ("ΟΔΟΣ", "οδος"),
            ("οδος", "οδοσ"),
            ("STRASSE", "straße"),
            ("STRAẞE", "straße"),
            ("Éclair", "ECLAIR"),
            ("İstanbul", "istanbul"),
            ("ﬁle", "FILE"),
        ] {
            assert_eq!(form(one), form(other), "K55: {one} and {other}");
        }
        assert_ne!(form("か"), form("が"), "K55");
        assert_eq!(form("Plain"), "plain");
    }

    #[test]
    fn a_word_is_a_run_of_letters_numbers_and_their_marks() {
        assert_eq!(words("cyberuni/dna#12"), ["cyberuni", "dna", "12"]);
        assert_eq!(words("snake_case, don't"), ["snake", "case", "don", "t"]);
        assert_eq!(words("東京DNA会議"), ["東京", "dna", "会議"]);
        assert_eq!(words("3月のコーヒー"), ["3", "月のコーヒー"]);
        assert_eq!(words("हिन्दी भाषा"), ["हिन्दी", "भाषा"]);
        for none in [
            "",
            "  ",
            "!?",
            "_",
            "🎉",
            "❤\u{fe0f}",
            "👍🏽",
            "👨\u{200d}👩\u{200d}👧",
            "\u{301}",
            "\u{fe0f}",
        ] {
            assert_eq!(words(none), Vec::<String>::new(), "K55: {none:?}");
            assert!(!has_word(none) && Words::of(none).is_none(), "K55: {none:?}");
        }
        assert_eq!(words("ok❤\u{fe0f}go"), ["ok", "go"]);
    }

    #[test]
    fn a_text_holds_a_word_that_one_of_its_words_begins_with() {
        assert!(holds("Two starters", "start"));
        assert!(holds("Two starters", "STARTERS"));
        assert!(!holds("sourdough", "dough"));
        assert!(!holds("start", "starters"));
        assert!(
            holds("the dough of a sour starter", "starter dough"),
            "K55: in any order"
        );
        assert!(!holds("the dough", "starter dough"), "K55: every word");
        assert!(holds("東京DNA会議", "DNA"), "K55");
        assert!(holds("東京DNA会議", "dna 会議"));
        assert!(holds("東京で会議室を予約した", "会議"), "K55");
        assert!(holds("東京で会議室を予約した", "室"));
        assert!(holds("東京で会議室を予約した", "会議室"));
        assert!(!holds("会議、室", "会議室"), "K55");
        assert!(holds("ΟΔΟΣ", "οδος") && holds("οδος", "ΟΔΟΣ"), "K55");
        assert!(holds("STRASSE", "straße") && holds("straße", "STRASSE"), "K55");
        assert!(holds("हिन्दी", "हि"));
        assert!(!holds("हिन्दी", "दी"), "K55: no word's start");
        assert!(holds("ภาษาไทย", "ไทย"));
        assert!(!holds("한국어", "국어"), "K55: Korean writes spaces");
    }

    /// Many words are looked for by another way than a few.
    #[test]
    fn very_many_words_are_held_the_same_and_soon() {
        let few: Vec<String> = (0..FEW + 1).map(|at| format!("w{at}x")).collect();
        let text = format!("{} 東京で会議室を予約した starters", few.join(" "));
        for (more, held) in [
            ("start 会議 室 会議室を", true),
            ("start 会室", false),
            ("tart", false),
            ("zzz", false),
            ("w1", true),
        ] {
            assert_eq!(holds(&text, &format!("{} {more}", few.join(" "))), held, "K55: {more}");
        }
        let long: Vec<String> = (0..20_000).map(|at| format!("w{at}")).collect();
        let long = long.join(" ");
        let asked = Words::of(&long).unwrap();
        let begun = std::time::Instant::now();
        assert!(asked.held_by(&long));
        assert!(begun.elapsed().as_secs() < 3, "{:?}", begun.elapsed());
    }

    #[test]
    fn a_text_is_compared_without_case() {
        for (one, other) in [
            ("Ann", "ANN"),
            ("ÉLODIE", "élodie"),
            ("é", "e\u{301}"),
            ("STRASSE", "straße"),
            ("ΟΔΟΣ", "οδοσ"),
            ("οδος", "οδοσ"),
            ("İ", "i\u{307}"),
        ] {
            assert_eq!(caseless(one), caseless(other), "R1003: {one} and {other}");
        }
        for (one, other) in [("cafe", "café"), ("ｄｎａ", "dna"), ("ı", "i")] {
            assert_ne!(caseless(one), caseless(other), "R1003: {one} and {other}");
        }
        for one in '\0'..=char::MAX {
            let text = one.to_string();
            let once = caseless(&text);
            assert_eq!(caseless(&once), once, "{one:?}");
        }
    }

    /// The form of a form is itself, so a word that is asked for again is the same word.
    #[test]
    fn a_form_stays_as_it_is() {
        for one in '\0'..=char::MAX {
            let text = one.to_string();
            let once = form(&text);
            assert_eq!(form(&once), once, "{one:?}");
        }
    }
}
