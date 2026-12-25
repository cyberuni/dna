//! What the build of the program makes of the pages of the website, and when it makes no program (D126).

use std::{fs, path::Path};

#[allow(dead_code)]
#[path = "../build/pages.rs"]
mod pages;

/// A website with these pages, and one file that it serves.
fn site(files: &[(&str, &str)]) -> tempfile::TempDir {
    let site = tempfile::tempdir().unwrap();
    for (name, text) in files {
        let file = site.path().join("src/content/docs").join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    fs::create_dir_all(site.path().join("public")).unwrap();
    fs::write(site.path().join("public/install.sh"), "").unwrap();
    site
}

fn page(body: &str) -> String {
    format!("---\ntitle: A title\ndescription: \"What it is, in \\\"short\\\".\"\n---\n\n{body}\n")
}

fn built(site: &Path) -> Result<Vec<pages::Page>, Vec<String>> {
    pages::pages(&site.join("src/content/docs"), &site.join("public"))
}

/// What the program shows of a page with this body.
fn shown(body: &str) -> String {
    let body = page(body);
    let site = site(&[
        ("one.mdx", &body),
        ("group/two.md", &page("Two.")),
        ("index.mdx", &page("<Home />")),
    ]);
    let all = built(site.path()).unwrap();
    all.into_iter().find(|one| one.topic == "one").unwrap().text
}

/// What the build says when it cannot take a page with this body.
fn refused(body: &str) -> String {
    let body = page(body);
    let site = site(&[("one.mdx", &body), ("two.md", &page("Two."))]);
    let why = built(site.path()).err().expect(&body).join("\n");
    assert!(why.contains("one.mdx"), "R930: {why}");
    why
}

#[test]
fn every_page_is_held_but_the_home_page_the_slides_and_cynapse() {
    let files = [
        ("index.mdx", page("<Home />")),
        ("tour.mdx", page("<Tour />")),
        ("cynapse/index.mdx", page("<C />")),
        ("cynapse/agents.mdx", page("<C />")),
        ("start.mdx", page("Start.")),
        ("concepts/datum.mdx", page("Datum.")),
        ("open-questions.md", page("Open.")),
    ];
    let files: Vec<_> = files.iter().map(|(name, text)| (*name, text.as_str())).collect();
    let site = site(&files);
    let all = built(site.path()).unwrap();
    let topics: Vec<_> = all.iter().map(|one| one.topic.as_str()).collect();
    assert_eq!(topics, ["concepts/datum", "open-questions", "start"], "R927, R913");
    assert_eq!(all[0].title, "A title", "R914");
    assert_eq!(all[0].description, "What it is, in \"short\".", "R914");
    assert_eq!(all[0].text, "Datum.", "R914");
}

#[test]
fn what_a_page_writes_as_text_is_kept() {
    let body = "## Head\n\nA paragraph with `<name>` and `{x}`, and a < b.\n\n- one\n- two\n\n> Quoted.\n\n\
                | A | B |\n| --- | --- |\n| 1 | `a \\| b` |\n\n```json\n{ \"a\": \"<you>\" }\n\n\nimport x\n```";
    assert_eq!(shown(body), body, "R915");
}

#[test]
fn what_only_tells_the_website_how_to_build_the_page_is_left_out() {
    let body = "import A from '../A.astro'\nimport {\n\tb,\n\tc,\n} from '../../lib/b'\n\n\
                export const data = [\n\t{ a: '}' },\n]\n\nBefore. {/* a comment } */}\n\n<!-- another -->\n\nAfter.";
    assert_eq!(shown(body), "Before.\n\nAfter.", "R915");
}

#[test]
fn a_note_keeps_its_title_and_text() {
    assert_eq!(shown(":::note\nPlain.\n:::"), "> **Note**\n>\n> Plain.", "R915");
    assert_eq!(
        shown(":::caution[Mind this]\nOne.\n\n```sh\ndna open\n```\n:::"),
        "> **Caution: Mind this**\n>\n> One.\n>\n> ```sh\n> dna open\n> ```",
        "R915"
    );
}

#[test]
fn a_part_that_arranges_text_keeps_the_text_and_each_label_and_title() {
    let body = "<Deck label=\"A deck\">\n<Slide title=\"Step 1\">\n\nOne.\n\n</Slide>\n<Slide title='Step 2'>\n\n\
                Two.\n\n</Slide>\n</Deck>\n\n<Tabs>\n\t<TabItem label=\"Here\">\n\t\tThree.\n\n\t\t```sh\n\t\t  dna open\n\
                \t\t```\n\t</TabItem>\n</Tabs>\n\n<SideBySide>\n\tFour.\n</SideBySide>";
    assert_eq!(
        shown(body),
        "**A deck**\n\n**Step 1**\n\nOne.\n\n**Step 2**\n\nTwo.\n\n**Here**\n\nThree.\n\n```sh\n  dna open\n```\n\nFour.",
        "R915"
    );
}

#[test]
fn a_drawing_gives_way_to_the_words_that_the_page_writes_for_it() {
    assert_eq!(
        shown("<DatumGraph graph={g} caption=\"What is known.\" />"),
        "> Drawing: What is known.",
        "R916"
    );
    assert_eq!(
        shown("<RangeChart\n\ttitle=\"Fast\"\n\tsubtitle={'In ms.'}\n\tof=\"no\"\n\trows={[{ a: '/>' }]}\n/>"),
        "> Drawing: Fast\n> In ms.",
        "R916"
    );
    assert_eq!(
        shown("Before.\n\n<RootedTree graph={library} root=\"ada\" />\n\nAfter."),
        "Before.\n\nAfter.",
        "R916"
    );
    assert_eq!(shown("![A cat](./cat.png)"), "> Drawing: A cat", "R916");
}

#[test]
fn a_picture_for_light_and_dark_is_told_once_and_a_name_counts_as_written() {
    let body = "export const shows = 'A thread\\'s page.'\n\n\
                <Image class=\"light:sl-hidden\" src={dark} alt={shows} />\n\
                <Image class=\"dark:sl-hidden\" src={light} alt={shows} />\n\n\
                <Image src={other} alt={shows} />\n\nAgain: {shows}";
    assert_eq!(
        shown(body),
        "> Drawing: A thread's page.\n\n> Drawing: A thread's page.\n\nAgain: A thread's page.",
        "R916"
    );
}

#[test]
fn a_link_names_the_command_for_its_page_or_keeps_its_words_or_address() {
    let body = "[Two](/dna/group/two/), [`part`](/dna/group/two/#a), [here](#a), [me](/dna/one/#b), [home](/dna/), \
                [script](/dna/install.sh), [out](https://example.com/x_(y)), [full](https://cyberuni.github.io/dna/group/two/), \
                [near](../group/two/), [mail](mailto:a@b.c) and <https://example.com>.";
    assert_eq!(
        shown(body),
        "Two (`dna docs group/two`), `part` (`dna docs group/two`), here, me, home, script, \
         [out](https://example.com/x_(y)), full (`dna docs group/two`), near (`dna docs group/two`), \
         [mail](mailto:a@b.c) and <https://example.com>.",
        "R917"
    );
}

#[test]
fn an_import_is_taken_only_after_an_empty_line_or_another_statement() {
    let body =
        "Say what you\nimport from a file, or what you\nexport to one.\n\nimport A from 'a'\nimport B from 'b'\n\
                export const c = 'see'\n\nWe {c}.";
    assert_eq!(
        shown(body),
        "Say what you\nimport from a file, or what you\nexport to one.\n\nWe see.",
        "R915"
    );
}

#[test]
fn a_comment_after_a_value_of_the_front_matter_is_left_out() {
    for (written, value) in [
        ("Plain, in C#. # why", "Plain, in C#."),
        ("\"Quoted # kept\" # why", "Quoted # kept"),
        ("'It''s # kept'\t# why", "It's # kept"),
        ("C# and more", "C# and more"),
    ] {
        let text = format!("---\ntitle: T\ndescription: {written}\n---\n\nText.\n");
        let site = site(&[("one.md", &text)]);
        assert_eq!(built(site.path()).unwrap()[0].description, value, "R914: {written}");
    }
}

#[test]
fn a_page_that_cannot_be_shown_ends_the_build() {
    for (body, told) in [
        ("<Unknown />", "Unknown"),
        ("<br />", "br"),
        ("<Deck label={name}>\n</Deck>", "name"),
        ("<DatumGraph caption={`${count} datums`} />", "count"),
        ("We have {count} pages.", "count"),
        ("export const n = 1\n\nWe have {n} pages.", "{n}"),
        ("<Slide title=\"x\">", "Slide"),
        ("[gone](/dna/gone/)", "/dna/gone/"),
        ("[gone](/group/two/)", "/group/two/"),
        ("[by name][two]\n\n[two]: /dna/two/", "reference"),
        (":::unknown\nx\n:::", "unknown"),
        ("| A |\n| --- |\n| <DatumGraph caption=\"x\" /> |", "table"),
        ("A | B\n--- | ---\n<DatumGraph graph={g} /> | b", "table"),
        ("| ![A cat](./cat.png) |", "table"),
        ("- One.\n\n  :::note\n  Two.\n  :::", "list item"),
        ("1. :::note\n   Two.\n   :::", "list item"),
    ] {
        let why = refused(body);
        assert!(why.contains(told), "R930: {body}: {why}");
    }
    let without = site(&[("one.mdx", "---\ntitle: A\n---\n\nText.\n")]);
    let why = built(without.path()).err().unwrap().join("\n");
    assert!(why.contains("description"), "R930: {why}");
}

#[test]
fn a_command_is_what_starts_with_dna_up_to_where_a_shell_ends_it() {
    let text = "Run `dna open`, not `cargo run`, or `dna datum get <datum>...`.\n\n| `dna docs a \\| b` |\n\n\
                ```sh\n  dna thread post <thread> \"a | b\" --by $ME # why\nclaude mcp add dna -- dna mcp\n\
                dna datum capture <<END\n{ }\nEND\ndna store show > out; dna open\ndna fact add a b \\\n  c\n\
                ADA=$(dna x)\ndna do '{ \"a\": 1,\n  \"b\": 2 }'\n```\n\n> ```sh\n> dna service status && echo\n> ```";
    assert_eq!(
        pages::commands(text),
        [
            "dna open",
            "dna datum get <datum>...",
            "dna docs a",
            "dna thread post <thread> \"a | b\" --by $ME",
            "dna mcp",
            "dna datum capture",
            "dna store show",
            "dna fact add a b  c",
            "dna do '{ \"a\": 1, \"b\": 2 }'",
            "dna service status",
        ],
        "R929"
    );
}

#[test]
fn a_topic_that_no_page_has_or_instructions_over_the_limit_end_the_build() {
    let topics = ["start"];
    let fine = "`dna docs start`, `dna docs`, `dna docs <topic>`, `dna docs --find x`";
    assert!(pages::unknown_topics("a page", fine, &topics).is_empty(), "R930");
    let why = pages::unknown_topics("a page", "`dna docs gone`", &topics).join("\n");
    assert!(why.contains("a page") && why.contains("gone"), "R930: {why}");
    assert!(pages::too_long(&"é".repeat(8000)).is_none(), "R925");
    let why = pages::too_long(&"a".repeat(8001)).unwrap();
    assert!(why.contains("8001") && why.contains("8000"), "R930: {why}");
}

#[test]
fn the_build_gives_the_program_what_it_holds_or_tells_cargo_errors() {
    let told = |body: &str, instructions: &str| {
        let body = page(body);
        let site = site(&[("start.mdx", &body)]);
        let parts = [site.path().join("rules.md"), site.path().join("skill.md")];
        fs::write(&parts[0], "Rules.\n").unwrap();
        fs::write(&parts[1], instructions).unwrap();
        let content = site.path().join("src/content/docs");
        pages::build(&content, &site.path().join("public"), &parts)
    };
    let built = told("Read `dna docs start`.", "\nSkill.\n").ok().unwrap();
    assert_eq!(built.instructions, "Rules.\n\nSkill.", "R924");
    assert_eq!(built.pages.len(), 1, "R928");

    let long = "a".repeat(8000);
    for (body, instructions, why) in [
        ("<Gone />", "Fine.", "Gone"),
        ("Fine.", long.as_str(), "8000"),
        ("`dna docs gone`", "Fine.", "gone"),
        ("Fine.", "`dna docs lost`", "lost"),
    ] {
        let lines = told(body, instructions).err().expect(why);
        assert!(
            lines.iter().all(|line| line.starts_with("cargo::error=")),
            "R930: {lines:?}"
        );
        assert!(lines.join("\n").contains(why), "R930: {why}: {lines:?}");
    }
}
