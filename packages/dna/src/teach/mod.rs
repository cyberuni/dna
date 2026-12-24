//! What the installed program knows about its own use: the pages of the website, and the instructions for an agent.
//! The build script writes both into the program from their sources (D126).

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
    let words: Vec<_> = words.iter().map(|word| word.to_lowercase()).collect();
    let holds = |page: &&Page| {
        let all = [page.title, page.description, page.text].join("\n").to_lowercase();
        words.iter().all(|word| all.contains(word))
    };
    PAGES.iter().filter(holds).collect()
}

/// The topics whose last part is this text.
pub fn near(given: &str) -> Vec<&'static str> {
    let topics = PAGES.iter().map(|page| page.topic);
    topics.filter(|topic| topic.rsplit('/').next() == Some(given)).collect()
}
