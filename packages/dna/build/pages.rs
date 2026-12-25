//! Turns the pages of the website into plain Markdown, and reads the commands in them (D126).
//!
//! The build script uses it, and the tests of the build. It needs nothing but the standard library.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

/// Where the website serves its pages.
const BASE: &str = "/dna/";
const SITE: &str = "https://cyberuni.github.io/dna/";
/// The most characters of the instructions for an agent (R925).
const LIMIT: usize = 8000;

/// A page as the program holds it.
pub struct Page {
    pub topic: String,
    pub title: String,
    pub description: String,
    pub text: String,
}

/// The home page, the ten slides, and the pages on cynapse show again what others say, or describe another program.
fn is_left_out(topic: &str) -> bool {
    topic.is_empty() || topic == "tour" || topic == "cynapse" || topic.starts_with("cynapse/")
}

struct Source {
    topic: String,
    file: String,
    is_mdx: bool,
    path: std::path::PathBuf,
}

fn sources(folder: &Path, within: &str, found: &mut Vec<Source>) -> std::io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if path.is_dir() {
            sources(&path, &format!("{within}{name}/"), found)?;
            continue;
        }
        let Some((stem, kind @ ("md" | "mdx"))) = name.rsplit_once('.') else {
            continue;
        };
        let topic = match stem {
            "index" => within.trim_end_matches('/').to_owned(),
            stem => format!("{within}{stem}"),
        };
        found.push(Source {
            topic,
            file: format!("{within}{name}"),
            is_mdx: kind == "mdx",
            path,
        });
    }
    Ok(())
}

/// What the build writes into the program.
pub struct Built {
    pub pages: Vec<Page>,
    pub instructions: String,
}

/// Everything that goes into the program, the instructions joined from their parts. When one thing cannot go in, this is
/// what cargo is told instead: errors, so that no program is built (R930).
pub fn build(content: &Path, public: &Path, parts: &[PathBuf]) -> Result<Built, Vec<String>> {
    let (held, mut wrong) = match pages(content, public) {
        Ok(held) => (held, vec![]),
        Err(wrong) => (vec![], wrong),
    };
    let mut instructions = vec![];
    for part in parts {
        match fs::read_to_string(part) {
            Ok(text) => instructions.push(text.trim().to_owned()),
            Err(error) => wrong.push(format!("{}: {error}", part.display())),
        }
    }
    let instructions = instructions.join("\n\n");
    wrong.extend(too_long(&instructions));
    // With a page that was not read, every topic would look unknown.
    if wrong.is_empty() {
        let topics: Vec<_> = held.iter().map(|page| page.topic.as_str()).collect();
        for page in &held {
            wrong.extend(unknown_topics(&page.topic, &page.text, &topics));
        }
        wrong.extend(unknown_topics("the instructions", &instructions, &topics));
    }
    match wrong.is_empty() {
        true => Ok(Built {
            pages: held,
            instructions,
        }),
        false => Err(wrong.iter().map(|why| format!("cargo::error={why}")).collect()),
    }
}

/// Every page that the program holds, in the order of the topics, or what is wrong with each page that it cannot take.
pub fn pages(content: &Path, public: &Path) -> Result<Vec<Page>, Vec<String>> {
    let mut all = vec![];
    sources(content, "", &mut all).map_err(|error| vec![format!("{}: {error}", content.display())])?;
    all.sort_by(|one, other| one.topic.cmp(&other.topic));
    let topics: Vec<&str> = all.iter().map(|one| one.topic.as_str()).collect();
    let mut pages = vec![];
    let mut wrong = vec![];
    for source in all.iter().filter(|one| !is_left_out(&one.topic)) {
        let file = &source.file;
        let text = match fs::read_to_string(&source.path) {
            Ok(text) => text.replace("\r\n", "\n"),
            Err(error) => {
                wrong.push(format!("{file}: {error}"));
                continue;
            }
        };
        let Some((head, body)) = front_matter(&text) else {
            wrong.push(format!(
                "{file}: it does not begin with front matter between lines of ---"
            ));
            continue;
        };
        let mut said = |name: &str| {
            let value = value_of(head, name);
            if value.is_none() {
                wrong.push(format!("{file}: it has no {name} of one line in its front matter"));
            }
            value.unwrap_or_default()
        };
        let (title, description) = (said("title"), said("description"));
        let mut page = Converter {
            topic: &source.topic,
            topics: &topics,
            public,
            is_mdx: source.is_mdx,
            names: HashMap::new(),
            statement_end: None,
            wrong: vec![],
        };
        let text = tidy(&page.render(body, true));
        wrong.extend(page.wrong.into_iter().map(|why| format!("{file}: {why}")));
        pages.push(Page {
            topic: source.topic.clone(),
            title,
            description,
            text,
        });
    }
    match wrong.is_empty() {
        true => Ok(pages),
        false => Err(wrong),
    }
}

fn front_matter(text: &str) -> Option<(&str, &str)> {
    let rest = text.strip_prefix("---\n")?;
    let end = rest.find("\n---\n")?;
    Some((&rest[..end], &rest[end + 5..]))
}

/// A value of one line, plain or in quotes, without a comment after it.
fn value_of(head: &str, name: &str) -> Option<String> {
    let value = head
        .lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))?
        .trim();
    let is_over = |rest: &str| rest.is_empty() || (rest.starts_with([' ', '\t']) && rest.trim_start().starts_with('#'));
    let value = match value.chars().next()? {
        '"' => {
            let end = string_end(value, 0)?;
            is_over(&value[end..]).then(|| unescaped(&value[1..end - 1]))?
        }
        '\'' => {
            // Two quotes stand for one.
            let mut end = 1;
            loop {
                end += value[end..].find('\'')?;
                if !value[end + 1..].starts_with('\'') {
                    break;
                }
                end += 2;
            }
            is_over(&value[end + 1..]).then(|| value[1..end].replace("''", "'"))?
        }
        '|' | '>' | '[' | '{' | '&' | '*' | '#' => return None,
        _ => {
            let comment = [" #", "\t#"].iter().filter_map(|mark| value.find(mark)).min();
            value[..comment.unwrap_or(value.len())].trim_end().to_owned()
        }
    };
    (!value.is_empty()).then_some(value)
}

fn unescaped(text: &str) -> String {
    let mut out = String::new();
    let mut all = text.chars();
    while let Some(one) = all.next() {
        match one {
            '\\' => match all.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => {}
            },
            one => out.push(one),
        }
    }
    out
}

/// The text of a string literal of the page's code, without any value worked out in it.
fn literal(code: &str) -> Option<String> {
    let code = code.trim();
    let quote = code.chars().next().filter(|one| matches!(one, '\'' | '"' | '`'))?;
    let end = string_end(code, 0)?;
    let inside = &code[1..end - 1];
    let is_whole = end == code.len() && code.ends_with(quote) && !(quote == '`' && inside.contains("${"));
    is_whole.then(|| unescaped(inside))
}

/// Just after the string that begins at `at`.
fn string_end(text: &str, at: usize) -> Option<usize> {
    let mut all = text[at..].char_indices();
    let (_, quote) = all.next()?;
    while let Some((here, one)) = all.next() {
        if one == '\\' {
            all.next();
        } else if one == quote {
            return Some(at + here + 1);
        }
    }
    None
}

/// Just after the brace that closes the one at `at`. Braces in strings and comments of the code do not count.
fn brace_end(text: &str, at: usize) -> Option<usize> {
    let mut depth = 0;
    let mut here = at;
    while here < text.len() {
        let rest = &text[here..];
        if rest.starts_with("/*") {
            here += rest.find("*/")? + 2;
            continue;
        }
        let one = rest.chars().next()?;
        match one {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(here + 1);
                }
            }
            '\'' | '"' | '`' => {
                here = string_end(text, here)?;
                continue;
            }
            _ => {}
        }
        here += one.len_utf8();
    }
    None
}

fn line_end(text: &str, at: usize) -> usize {
    text[at..].find('\n').map_or(text.len(), |end| at + end + 1)
}

/// The mark that opens or closes a block of code on this line.
fn fence(line: &str) -> Option<&str> {
    let line = line.trim_start();
    let mark = line.chars().next().filter(|one| matches!(one, '`' | '~'))?;
    let count = line.chars().take_while(|one| *one == mark).count();
    (count >= 3).then(|| &line[..count])
}

/// Just after the block of code that begins at `at`.
fn fence_end(text: &str, at: usize) -> usize {
    let mut here = line_end(text, at);
    let Some(open) = fence(&text[at..here]) else {
        return here;
    };
    while here < text.len() {
        let next = line_end(text, here);
        let line = text[here..next].trim();
        here = next;
        if line.starts_with(open) && line.trim_start_matches(&open[..1]).is_empty() {
            break;
        }
    }
    here
}

/// Just after the code within a sentence that begins at `at`, when it is closed in the same paragraph.
fn code_end(text: &str, at: usize) -> Option<usize> {
    let count = text[at..].chars().take_while(|one| *one == '`').count();
    let paragraph = &text[..text[at..].find("\n\n").map_or(text.len(), |end| at + end)];
    let mut here = at + count;
    while let Some(found) = paragraph[here..].find('`') {
        let from = here + found;
        let run = paragraph[from..].chars().take_while(|one| *one == '`').count();
        here = from + run;
        if run == count {
            return Some(here);
        }
    }
    None
}

/// Just after the bracket that closes the one at `at`, within the paragraph.
fn bracket_end(text: &str, at: usize, open: char, close: char) -> Option<usize> {
    let mut depth = 0;
    let mut here = at;
    while here < text.len() {
        let one = text[here..].chars().next()?;
        if one == '`' {
            if let Some(end) = code_end(text, here) {
                here = end;
                continue;
            }
        }
        if one == '\\' {
            here += 1 + text[here + 1..].chars().next()?.len_utf8();
            continue;
        }
        if text[here..].starts_with("\n\n") {
            return None;
        }
        if one == open {
            depth += 1;
        } else if one == close {
            depth -= 1;
            if depth == 0 {
                return Some(here + 1);
            }
        }
        here += one.len_utf8();
    }
    None
}

/// An element of the page's code: its name, its attributes, and where it ends.
struct Tag<'t> {
    name: &'t str,
    /// Each name with its value as it is written, quotes or braces included.
    attributes: Vec<(&'t str, &'t str)>,
    is_empty: bool,
    end: usize,
}

fn tag(text: &str, at: usize) -> Option<Tag<'_>> {
    let is_name = |one: char| one.is_alphanumeric() || "-_.:".contains(one);
    let name_end = |from: usize| {
        text[from..]
            .find(|one| !is_name(one))
            .map_or(text.len(), |end| from + end)
    };
    let mut here = name_end(at + 1);
    let name = &text[at + 1..here];
    let mut attributes = vec![];
    loop {
        here += text[here..].len() - text[here..].trim_start().len();
        let rest = &text[here..];
        if rest.starts_with("/>") || rest.starts_with('>') {
            let is_empty = rest.starts_with('/');
            let end = here + 1 + usize::from(is_empty);
            return Some(Tag {
                name,
                attributes,
                is_empty,
                end,
            });
        }
        if rest.starts_with('{') {
            here = brace_end(text, here)?;
            continue;
        }
        let end = name_end(here);
        if end == here {
            return None;
        }
        let attribute = &text[here..end];
        here = end;
        let Some(value) = text[here..].strip_prefix('=') else {
            attributes.push((attribute, ""));
            continue;
        };
        here = text.len() - value.len();
        let end = match value.chars().next()? {
            '{' => brace_end(text, here)?,
            '"' | '\'' => here + 1 + text[here + 1..].find(&value[..1])? + 1,
            _ => return None,
        };
        attributes.push((attribute, &text[here..end]));
        here = end;
    }
}

/// Where the element that begins before `at` is closed, and where what closes it ends.
fn closing(text: &str, at: usize, name: &str) -> Option<(usize, usize)> {
    let close = format!("</{name}>");
    let mut depth = 0;
    let mut here = at;
    let mut starts_line = false;
    while here < text.len() {
        let rest = &text[here..];
        if starts_line && fence(&text[here..line_end(text, here)]).is_some() {
            here = fence_end(text, here);
            continue;
        }
        let one = rest.chars().next()?;
        starts_line = one == '\n';
        if one == '`' {
            here = code_end(text, here).unwrap_or(here + 1);
            continue;
        }
        if rest.starts_with(&close) {
            if depth == 0 {
                return Some((here, here + close.len()));
            }
            depth -= 1;
        } else if one == '<' {
            if let Some(open) = tag(text, here).filter(|open| open.name == name) {
                depth += usize::from(!open.is_empty);
                here = open.end;
                continue;
            }
        }
        here += one.len_utf8();
    }
    None
}

/// Without the space that every line of it begins with, which only shows where it stands in its element.
fn dedented(text: &str) -> String {
    let lines = || text.lines().filter(|line| !line.trim().is_empty());
    let indent = |line: &str| line.len() - line.trim_start_matches([' ', '\t']).len();
    let common = lines().map(indent).min().unwrap_or(0);
    let cut: Vec<_> = text.lines().map(|line| line.get(common..).unwrap_or("")).collect();
    cut.join("\n")
}

/// One empty line at most between blocks, and none at either end. Code keeps its lines.
fn tidy(text: &str) -> String {
    let mut out: Vec<&str> = vec![];
    let mut open: Option<String> = None;
    for line in text.lines() {
        let bare = line.trim_start_matches(['>', ' ', '\t']);
        match &open {
            Some(mark) => {
                if bare.trim_end().starts_with(mark) && bare.trim_end().trim_start_matches(&mark[..1]).is_empty() {
                    open = None;
                }
                out.push(line);
            }
            None => {
                open = fence(bare).map(str::to_owned);
                let line = line.trim_end();
                if !line.is_empty() || out.last().is_some_and(|last| !last.is_empty()) {
                    out.push(line);
                }
            }
        }
    }
    while out.last().is_some_and(|last| last.is_empty()) {
        out.pop();
    }
    out.join("\n")
}

/// The last picture that was told: its words, its class, and how long the text was after it.
type Picture = (String, String, usize);

struct Converter<'a> {
    topic: &'a str,
    /// Every page of the website, held or not.
    topics: &'a [&'a str],
    public: &'a Path,
    is_mdx: bool,
    /// What the page writes once under a name. Nothing, when that is no text.
    names: HashMap<String, Option<String>>,
    /// Where the last import or export of the page ended.
    statement_end: Option<usize>,
    wrong: Vec<String>,
}

impl Converter<'_> {
    /// What the program shows of this part of a page. Only the outermost part has imports and exports.
    fn render(&mut self, text: &str, is_top: bool) -> String {
        let mut out = String::new();
        let mut picture = None;
        let mut here = 0;
        while here < text.len() {
            if here == 0 || text.as_bytes()[here - 1] == b'\n' {
                if let Some(end) = self.line(text, here, is_top, &mut out) {
                    here = end;
                    continue;
                }
            }
            let rest = &text[here..];
            let one = rest.chars().next().unwrap_or_default();
            let next = rest[one.len_utf8()..].chars().next().unwrap_or_default();
            let end = match one {
                '`' => {
                    let ticks = rest.len() - rest.trim_start_matches('`').len();
                    let end = code_end(text, here).unwrap_or(here + ticks);
                    out.push_str(&text[here..end]);
                    end
                }
                '\\' => {
                    let end = here + 1 + if next == '\0' { 0 } else { next.len_utf8() };
                    out.push_str(&text[here..end]);
                    end
                }
                '<' if rest.starts_with("<!--") => rest.find("-->").map_or(text.len(), |end| here + end + 3),
                '<' if ["<http://", "<https://", "<mailto:"]
                    .iter()
                    .any(|start| rest.starts_with(start)) =>
                {
                    let end = rest.find('>').map_or(text.len(), |end| here + end + 1);
                    out.push_str(&text[here..end]);
                    end
                }
                '<' if next.is_ascii_alphabetic() || next == '/' => self.element(text, here, &mut out, &mut picture),
                '{' if self.is_mdx => self.expression(text, here, &mut out),
                '!' if next == '[' => self.image(text, here, &mut out).unwrap_or_else(|| {
                    out.push('!');
                    here + 1
                }),
                '[' => self.link(text, here, &mut out).unwrap_or_else(|| {
                    out.push('[');
                    here + 1
                }),
                one => {
                    out.push(one);
                    here + one.len_utf8()
                }
            };
            here = end;
        }
        out
    }

    /// What only a whole line can be: code, a note, an import or an export, and a link by reference.
    fn line(&mut self, text: &str, at: usize, is_top: bool, out: &mut String) -> Option<usize> {
        let end = line_end(text, at);
        let line = &text[at..end];
        if fence(line).is_some() {
            let end = fence_end(text, at);
            out.push_str(&text[at..end]);
            return Some(end);
        }
        let bare = line.trim();
        let after_marker = bare.trim_start_matches(|one: char| one.is_ascii_digit() || "-*+.) ".contains(one));
        if after_marker.starts_with(":::") && (after_marker != bare || line.starts_with([' ', '\t'])) {
            self.wrong.push(format!("it cannot show a note in a list item: {bare}"));
        }
        if bare.starts_with(":::") {
            return Some(self.note(text, at, out));
        }
        if bare.starts_with('[') && bare.contains("]: ") {
            self.wrong.push(format!("it cannot show a link by reference: {bare}"));
        }
        let is_code = line.starts_with("import ") || line.starts_with("export ");
        // Within a paragraph, a line that begins with such a word is prose that was wrapped there.
        let may_begin = || {
            text[..at]
                .lines()
                .next_back()
                .is_none_or(|before| before.trim().is_empty())
                || self.statement_end.is_some_and(|end| end + 1 == at)
        };
        (self.is_mdx && is_top && is_code && may_begin()).then(|| {
            let end = self.statement(text, at);
            self.statement_end = Some(end);
            end
        })
    }

    /// A drawing gives way to a block of its own, which a cell of a table cannot hold.
    fn refuse_in_table(&mut self, text: &str, at: usize, end: usize) {
        let start = text[..at].rfind('\n').map_or(0, |found| found + 1);
        let after = &text[end..line_end(text, end)];
        if text[start..at].contains('|') || after.trim_start().starts_with('|') {
            let line = text[start..line_end(text, at)].trim();
            self.wrong.push(format!("it cannot show a drawing in a table: {line}"));
        }
    }

    fn statement(&mut self, text: &str, at: usize) -> usize {
        let is_import = text[at..].starts_with("import ");
        let mut depth = 0;
        let mut here = at;
        let mut strings = 0;
        let mut value = None;
        while here < text.len() {
            let one = text[here..].chars().next().unwrap_or_default();
            match one {
                '{' | '[' | '(' => depth += 1,
                '}' | ']' | ')' => depth -= 1,
                '=' if value.is_none() && depth == 0 => value = Some(here + 1),
                '\'' | '"' | '`' => {
                    strings += 1;
                    here = string_end(text, here).unwrap_or(text.len());
                    continue;
                }
                '\n' if depth <= 0 => {
                    let is_done = match value {
                        _ if is_import => strings > 0,
                        Some(from) => !text[from..here].trim().is_empty(),
                        None => true,
                    };
                    if is_done {
                        break;
                    }
                }
                _ => {}
            }
            here += one.len_utf8();
        }
        if let (false, Some(from)) = (is_import, value) {
            let name = text[at..from - 1].split_whitespace().nth(2).unwrap_or_default();
            let said = literal(text[from..here].trim().trim_end_matches(';'));
            self.names.insert(name.to_owned(), said);
        }
        here
    }

    fn note(&mut self, text: &str, at: usize, out: &mut String) -> usize {
        let end = line_end(text, at);
        let opening = text[at..end].trim();
        let kind = opening.trim_start_matches(':');
        let colons = &opening[..opening.len() - kind.len()];
        let (kind, title) = match kind.split_once('[') {
            Some((kind, title)) => (kind, title.strip_suffix(']')),
            None => (kind, None),
        };
        let mut here = end;
        let mut close = None;
        while here < text.len() {
            if fence(&text[here..line_end(text, here)]).is_some() {
                here = fence_end(text, here);
                continue;
            }
            let next = line_end(text, here);
            if text[here..next].trim() == colons {
                close = Some((here, next));
                break;
            }
            here = next;
        }
        let (Some((close, after)), true) = (close, ["note", "tip", "caution", "danger"].contains(&kind)) else {
            self.wrong
                .push(format!("it cannot show the part that begins with {opening}"));
            return end;
        };
        let mut name = kind[..1].to_uppercase() + &kind[1..];
        if let Some(title) = title {
            name = format!("{name}: {}", self.render(title, false));
        }
        let inside = tidy(&self.render(&text[end..close], false));
        out.push_str(&format!("\n> **{name}**\n>\n"));
        for line in inside.lines() {
            out.push_str(if line.is_empty() { ">" } else { "> " });
            out.push_str(line);
            out.push('\n');
        }
        out.push('\n');
        after
    }

    /// The words that a value of an attribute, or an expression in the text, writes.
    fn words(&mut self, written: &str) -> Option<String> {
        let inside = match written.strip_prefix('{') {
            Some(code) => code.strip_suffix('}').unwrap_or(code).trim(),
            None => return Some(written.get(1..written.len().saturating_sub(1))?.to_owned()),
        };
        let said = self.names.get(inside).cloned().flatten().or_else(|| literal(inside));
        if said.is_none() {
            self.wrong.push(format!(
                "it cannot show {written}, which the website works out from data"
            ));
        }
        said
    }

    fn element(&mut self, text: &str, at: usize, out: &mut String, picture: &mut Option<Picture>) -> usize {
        let Some(element) = tag(text, at).filter(|_| !text[at..].starts_with("</")) else {
            let line = text[at..line_end(text, at)].trim();
            self.wrong.push(format!("it cannot show {line}"));
            return at + 1;
        };
        let name = element.name;
        let written = |wanted: &str| element.attributes.iter().find(|(name, _)| *name == wanted);
        match name {
            "DatumGraph" | "RootedTree" | "DatumCard" | "BarChart" | "LineChart" | "RangeChart" | "Image"
                if element.is_empty =>
            {
                self.refuse_in_table(text, at, element.end);
                let written = |wanted: &str| element.attributes.iter().find(|(name, _)| *name == wanted);
                let said: Vec<_> = ["title", "subtitle", "caption", "alt"]
                    .iter()
                    .filter_map(|one| written(one))
                    .filter_map(|(_, value)| self.words(value))
                    .filter(|words| !words.is_empty())
                    .collect();
                if said.is_empty() {
                    return element.end;
                }
                let said = said.join("\n> ");
                let class = written("class").map_or("", |(_, value)| value.trim_matches(['"', '\'']));
                // The same picture for a light and for a dark screen is told once.
                let pair = ["light:sl-hidden", "dark:sl-hidden"];
                let is_second = picture.as_ref().is_some_and(|(before, other, end)| {
                    *before == said
                        && pair.contains(&class)
                        && pair.contains(&other.as_str())
                        && other != class
                        && out[*end..].trim().is_empty()
                });
                if !is_second {
                    out.push_str(&format!("\n\n> Drawing: {said}\n\n"));
                    *picture = (name == "Image").then(|| (said, class.to_owned(), out.len()));
                }
                element.end
            }
            "Deck" | "Slide" | "Tabs" | "TabItem" | "SideBySide" => {
                let label = written("label").or_else(|| written("title"));
                if let Some(label) = label.and_then(|(_, value)| self.words(value)) {
                    out.push_str(&format!("\n\n**{label}**\n\n"));
                }
                if element.is_empty {
                    return element.end;
                }
                let Some((close, after)) = closing(text, element.end, name) else {
                    self.wrong.push(format!("<{name}> is not closed"));
                    return element.end;
                };
                let inside = self.render(&dedented(&text[element.end..close]), false);
                out.push_str(&format!("\n\n{inside}\n\n"));
                after
            }
            name => {
                self.wrong.push(format!("it cannot show the element <{name}>"));
                element.end
            }
        }
    }

    fn expression(&mut self, text: &str, at: usize, out: &mut String) -> usize {
        let Some(end) = brace_end(text, at) else {
            self.wrong.push("a { is not closed".into());
            return at + 1;
        };
        let inside = text[at + 1..end - 1].trim();
        if !(inside.starts_with("/*") && inside.ends_with("*/")) {
            if let Some(said) = self.words(&text[at..end]) {
                out.push_str(&said);
            }
        }
        end
    }

    fn image(&mut self, text: &str, at: usize, out: &mut String) -> Option<usize> {
        let words = bracket_end(text, at + 1, '[', ']')?;
        if !text[words..].starts_with('(') {
            return None;
        }
        let end = bracket_end(text, words, '(', ')')?;
        self.refuse_in_table(text, at, end);
        let said = &text[at + 2..words - 1];
        if !said.is_empty() {
            out.push_str(&format!("> Drawing: {said}"));
        }
        Some(end)
    }

    fn link(&mut self, text: &str, at: usize, out: &mut String) -> Option<usize> {
        let words = bracket_end(text, at, '[', ']')?;
        if !text[words..].starts_with('(') {
            return None;
        }
        let end = bracket_end(text, words, '(', ')')?;
        let said = self.render(&text[at + 1..words - 1], false);
        let address = text[words + 1..end - 1].split_whitespace().next().unwrap_or_default();
        let shown = match self.page_at(address) {
            Address::Elsewhere => format!("[{said}]{}", &text[words..end]),
            Address::Words => said,
            Address::Page(topic) => format!("{said} (`dna docs {topic}`)"),
            Address::Nowhere => {
                self.wrong
                    .push(format!("it links to {address}, which is no page of the website"));
                said
            }
        };
        out.push_str(&shown);
        Some(end)
    }

    fn page_at(&self, address: &str) -> Address {
        let bare = address.split(['#', '?']).next().unwrap_or_default();
        if bare.is_empty() {
            return Address::Words;
        }
        let path = if let Some(path) = bare.strip_prefix(SITE).or_else(|| bare.strip_prefix(BASE)) {
            path.to_owned()
        } else if bare == BASE.trim_end_matches('/') || bare == SITE.trim_end_matches('/') {
            String::new()
        } else if bare.starts_with("//") || bare.split('/').next().is_some_and(|first| first.contains(':')) {
            return Address::Elsewhere;
        } else if bare.starts_with('/') {
            return Address::Nowhere;
        } else {
            // From the address of this page, which ends with a slash.
            let mut parts: Vec<&str> = self.topic.split('/').collect();
            for part in bare.split('/') {
                match part {
                    "." | "" => {}
                    ".." => drop(parts.pop()),
                    part => parts.push(part),
                }
            }
            parts.join("/")
        };
        let path = path.trim_matches('/');
        if path == self.topic {
            Address::Words
        } else if self.topics.contains(&path) || path.is_empty() {
            match is_left_out(path) {
                true => Address::Words,
                false => Address::Page(path.to_owned()),
            }
        } else if self.public.join(path).is_file() {
            Address::Words
        } else {
            Address::Nowhere
        }
    }
}

enum Address {
    /// Not on the website.
    Elsewhere,
    /// A file of the website, a page that the program leaves out, or a part of this page.
    Words,
    Page(String),
    Nowhere,
}

/// The commands in some Markdown: a piece of code within a sentence that starts with `dna `, and in a block what
/// starts a line or follows ` -- ` (R929).
pub fn commands(markdown: &str) -> Vec<String> {
    let mut found = vec![];
    let mut open: Option<String> = None;
    let mut started = String::new();
    for line in markdown.lines() {
        let bare = line.trim_start_matches(['>', ' ', '\t']);
        if let Some(mark) = &open {
            if bare.trim_end().starts_with(mark) && bare.trim_end().trim_start_matches(&mark[..1]).is_empty() {
                open = None;
                // A quote that is never closed makes no command that any shell reads.
                if !started.is_empty() {
                    found.push(std::mem::take(&mut started).trim_end().to_owned());
                }
                continue;
            }
            // A line that ends with a backslash goes on.
            if let Some(more) = bare.strip_suffix('\\') {
                started.push_str(more);
                started.push(' ');
                continue;
            }
            let whole = std::mem::take(&mut started) + bare;
            // A text in quotes can go on over several lines.
            if whole.starts_with("dna ") {
                match command(&whole) {
                    Some(command) => found.push(command),
                    None => started = whole.clone() + " ",
                }
            }
            for (at, _) in whole.match_indices(" -- dna ") {
                found.extend(command(&whole[at + 4..]));
            }
            continue;
        }
        if let Some(mark) = fence(bare) {
            open = Some(mark.to_owned());
            continue;
        }
        let mut here = 0;
        while let Some(at) = line[here..].find('`') {
            let from = here + at;
            let ticks = line[from..].len() - line[from..].trim_start_matches('`').len();
            let Some(end) = code_end(line, from) else {
                here = from + ticks;
                continue;
            };
            let code = line[from + ticks..end - ticks].trim();
            if code.starts_with("dna ") {
                // A table writes `\|` for a bar.
                let code = code.replace("\\|", "|");
                found.push(command(&code).unwrap_or(code));
            }
            here = end;
        }
    }
    found
}

/// The command at the start of a line of a shell, without what comes after it. Nothing, when a quote is left open.
fn command(line: &str) -> Option<String> {
    let mut quote = None;
    let mut here = 0;
    let mut end = line.len();
    while here < line.len() {
        let one = line[here..].chars().next().unwrap_or_default();
        if let Some(open) = quote {
            if one == open {
                quote = None;
            }
        } else if let Some(after) = placeholder_end(line, here) {
            here = after;
            continue;
        } else if matches!(one, '\'' | '"') {
            quote = Some(one);
        } else if "|;&<>".contains(one) || (one == '#' && line[..here].ends_with(' ')) {
            end = here;
            break;
        }
        here += one.len_utf8();
    }
    quote.is_none().then(|| line[..end].trim_end().to_owned())
}

/// Just after a placeholder such as `<datum>` or `<name or person>` that begins at `at`.
pub fn placeholder_end(text: &str, at: usize) -> Option<usize> {
    let inside = text[at..].strip_prefix('<')?;
    let end = inside.find(['<', '>', '\n'])?;
    let is_one = inside.starts_with(|one: char| one.is_alphabetic()) && inside[end..].starts_with('>');
    is_one.then_some(at + end + 2)
}

/// Each command `dna docs` here that names a topic that no page has (R930).
pub fn unknown_topics(place: &str, markdown: &str, topics: &[&str]) -> Vec<String> {
    let mut wrong = vec![];
    for command in commands(markdown) {
        let mut words = command.split_whitespace().skip(1);
        if words.next() != Some("docs") {
            continue;
        }
        let topic = words.next().unwrap_or_default().trim_matches(['"', '\'']);
        if !topic.is_empty() && !topic.starts_with(['-', '<']) && !topics.contains(&topic) {
            wrong.push(format!(
                "{place}: `{command}` names the topic {topic}, which no page that the program holds has"
            ));
        }
    }
    wrong
}

/// What is wrong with instructions that are longer than an agent is to read (R925).
pub fn too_long(instructions: &str) -> Option<String> {
    let long = instructions.chars().count();
    (long > LIMIT).then(|| format!("the instructions are {long} characters, and may be {LIMIT} at most"))
}
