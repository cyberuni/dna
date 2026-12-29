//! What the installed program knows about its own use: the pages of the website. The build script writes them into the
//! program from their sources (D126). The help is with the commands, in `cli`.

include!(concat!(env!("OUT_DIR"), "/teach.rs"));

/// A page of the website, as plain Markdown.
pub struct Page {
    /// The path of the page on the website.
    pub topic: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    /// Without the title and the description.
    pub text: &'static str,
}

pub fn page(topic: &str) -> Option<&'static Page> {
    PAGES.iter().find(|page| page.topic == topic)
}

/// The pages whose title, description, or text hold every one of the words, in whatever case.
pub fn find(words: &[&str]) -> Vec<&'static Page> {
    holding(PAGES, words)
}

fn holding<'a>(pages: &'a [Page], words: &[&str]) -> Vec<&'a Page> {
    let words: Vec<_> = words.iter().map(|word| word.to_lowercase()).collect();
    let holds = |page: &&Page| {
        let all = [page.title, page.description, page.text].join("\n").to_lowercase();
        words.iter().all(|word| all.contains(word))
    };
    pages.iter().filter(holds).collect()
}

/// Pages of 0.1.0 that have another topic now.
const MOVED: [(&str, &str); 2] = [
    ("concepts/instances", "concepts/views"),
    ("using/dashboard", "using/gui"),
];

/// The topics whose last part is this text, or the one that a page of 0.1.0 has now.
pub fn near(given: &str) -> Vec<&'static str> {
    let is_it = |old: &str| old == given || old.rsplit('/').next() == Some(given);
    if let Some((_, now)) = MOVED.iter().find(|(old, _)| is_it(old)) {
        return vec![now];
    }
    let topics = PAGES.iter().map(|page| page.topic);
    topics.filter(|topic| topic.rsplit('/').next() == Some(given)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_found_when_its_title_description_and_text_hold_every_word_between_them() {
        let pages = [Page {
            topic: "one",
            title: "Alpha",
            description: "Bravo.",
            text: "Charlie.",
        }];
        let found = |words: &[&str]| holding(&pages, words).len();
        for held in [&["ALPHA"][..], &["bravo"], &["charlie"], &["alpha", "bravo", "charlie"]] {
            assert_eq!(found(held), 1, "R918: {held:?}");
        }
        for not_all in [&["delta"][..], &["charlie", "delta"], &["delta", "alpha"]] {
            assert_eq!(found(not_all), 0, "R918: {not_all:?}");
        }
    }
}
