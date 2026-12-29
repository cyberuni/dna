//! Writes a value as TOON, or as text for a person.

use super::steps::ERASURES;
use jiff::{civil::DateTime, tz::TimeZone, SignedDuration, Timestamp};
use serde_json::{Map, Value};

/// How text shows a time.
const CLOCK: &str = "%Y-%m-%d %H:%M";

/// From the begin of a minute to its last moment that DNA can tell from the next.
const MINUTE_BUT_ONE: SignedDuration = SignedDuration::from_micros(59_999_999);

/// The moment at which a minute begins that was typed in the form in which text shows a time, by the clock here.
fn minute(text: &str) -> Option<Timestamp> {
    let is_so = text.len() >= "2026-12-28 12:39".len() && text.contains(' ');
    let read = DateTime::strptime(CLOCK, text).ok().filter(|_| is_so)?;
    Some(read.to_zoned_datetime(TimeZone::system()).ok()?.timestamp())
}

/// A date or a time as it was typed. The form in which text shows a time becomes the one that the service reads, in UTC, at
/// the begin of that minute (commands#R577). Anything else stays as it is.
#[allow(clippy::unnecessary_wraps)]
pub fn moment(text: &str) -> Result<String, String> {
    Ok(minute(text).map_or_else(|| text.to_owned(), |time| time.to_string()))
}

/// The same for a question as of a time. It takes in the whole minute, so that it leaves out nothing that text shows with
/// that time (commands#R577).
#[allow(clippy::unnecessary_wraps)]
pub fn moment_as_of(text: &str) -> Result<String, String> {
    let last = minute(text).and_then(|time| time.checked_add(MINUTE_BUT_ONE).ok());
    Ok(last.map_or_else(|| text.to_owned(), |time| time.to_string()))
}

/// The options that ask as of a time.
const AS_OF: [&str; 2] = ["--at", "--recorded-by"];

/// The words that were typed, with the time now in the place of a minute that is not over in an option that asks as of a
/// time. Each command that is offered has it in full then, so a next page asks the same also when the minute is over.
/// `None` when there is none.
pub fn as_of_now(words: &[String]) -> Option<Vec<String>> {
    let now = Timestamp::now();
    let is_open = |text: &str| {
        let last = minute(text).and_then(|time| Some((time, time.checked_add(MINUTE_BUT_ONE).ok()?)));
        last.is_some_and(|(time, last)| time <= now && now < last)
    };
    let end = words.iter().position(|word| word == "--").unwrap_or(words.len());
    let mut told = words.to_vec();
    for at in 0..end {
        let is_after_one = at > 0 && AS_OF.contains(&words[at - 1].as_str());
        match words[at].split_once('=') {
            Some((flag, text)) if AS_OF.contains(&flag) && is_open(text) => told[at] = format!("{flag}={now}"),
            _ if is_after_one && is_open(&words[at]) => told[at] = now.to_string(),
            _ => {}
        }
    }
    (told != words).then_some(told)
}

/// A value as TOON: a list of things with the same plain parts is a table, and a single thing is `name: value` lines.
pub fn toon(value: &Value) -> Vec<String> {
    match value {
        Value::Object(all) => all.iter().flat_map(|(name, one)| toon_named(name, one)).collect(),
        Value::Array(_) => toon_named("", value),
        plain => vec![scalar(plain)],
    }
}

fn toon_named(name: &str, value: &Value) -> Vec<String> {
    let name = key(name);
    match value {
        Value::Object(all) => {
            let mut lines = vec![format!("{name}:")];
            lines.extend(toon(value).into_iter().map(indent));
            if all.is_empty() {
                lines[0] = format!("{name}: {{}}");
            }
            lines
        }
        // The aliases of one datum, which is one line in both forms.
        Value::Array(all) if name == "aliases" && !all.is_empty() && all.iter().all(Value::is_string) => {
            let row: Vec<_> = all.iter().map(scalar).collect();
            vec![format!("{name}: {}", row.join(", "))]
        }
        Value::Array(all) if all.iter().all(is_plain) => {
            let row: Vec<_> = all.iter().map(scalar).collect();
            let row = row.join(",");
            let space = if row.is_empty() { "" } else { " " };
            vec![format!("{name}[{}]:{space}{row}", all.len())]
        }
        Value::Array(all) => match columns(all) {
            Some(columns) => {
                let heads: Vec<_> = columns.iter().map(|one| key(one)).collect();
                let mut lines = vec![format!("{name}[{}]{{{}}}:", all.len(), heads.join(","))];
                lines.extend(all.iter().map(|item| {
                    let row: Vec<_> = columns.iter().map(|column| scalar(&item[column.as_str()])).collect();
                    indent(row.join(","))
                }));
                lines
            }
            None => {
                let mut lines = vec![format!("{name}[{}]:", all.len())];
                lines.extend(all.iter().flat_map(|item| list_item(toon(item))).map(indent));
                lines
            }
        },
        plain => vec![format!("{name}: {}", scalar(plain))],
    }
}

fn list_item(lines: Vec<String>) -> Vec<String> {
    let mark = |(at, line): (usize, String)| if at == 0 { format!("- {line}") } else { indent(line) };
    lines.into_iter().enumerate().map(mark).collect()
}

fn indent(line: String) -> String {
    format!("  {line}")
}

fn is_plain(value: &Value) -> bool {
    !value.is_object() && !value.is_array()
}

/// The parts that every thing of a list has, when each of them is plain.
fn columns(all: &[Value]) -> Option<Vec<String>> {
    let first: &Map<_, _> = all.first()?.as_object()?;
    let columns: Vec<String> = first.keys().cloned().collect();
    let fits = |item: &Value| {
        item.as_object().is_some_and(|item| {
            item.len() == columns.len() && columns.iter().all(|one| item.get(one).is_some_and(is_plain))
        })
    };
    (!columns.is_empty() && all.iter().all(fits)).then_some(columns)
}

fn key(name: &str) -> String {
    let is_bare = name
        .chars()
        .all(|one| one.is_ascii_alphanumeric() || matches!(one, '_' | '.' | '/' | '-' | ' '));
    if is_bare {
        name.into()
    } else {
        quoted(name)
    }
}

fn scalar(value: &Value) -> String {
    match value {
        Value::String(text) if reads_as_text(text) => text.clone(),
        Value::String(text) => quoted(text),
        other => other.to_string(),
    }
}

/// Whether a text can stand without quotes, and still be read as that text.
fn reads_as_text(text: &str) -> bool {
    !text.is_empty()
        && text.trim() == text
        && !matches!(text, "true" | "false" | "null")
        && text.parse::<f64>().is_err()
        && !text.starts_with('-')
        && !text
            .chars()
            .any(|one| one.is_control() || matches!(one, ',' | ':' | '"' | '\\' | '[' | ']' | '{' | '}'))
}

fn quoted(text: &str) -> String {
    format!("\"{}\"", escaped(&text.replace('\\', "\\\\").replace('"', "\\\"")))
}

/// Nothing that somebody wrote can move the cursor of a terminal, or start a line of its own.
fn escaped(text: &str) -> String {
    let mut written = String::with_capacity(text.len());
    for one in text.chars() {
        match one {
            '\n' => written.push_str("\\n"),
            '\r' => written.push_str("\\r"),
            '\t' => written.push_str("\\t"),
            one if one.is_control() => written.push_str(&format!("\\u{:04x}", u32::from(one))),
            one => written.push(one),
        }
    }
    written
}

/// The same parts for a person: the columns of a list are aligned under a line that names them. `fields` are the columns
/// of lists that somebody named, which can be called like a part of DNA.
pub fn text(value: &Value, fields: &[String]) -> Vec<String> {
    parts(value, &[], fields)
}

/// `here` are the names among these parts that somebody gave, and `rows` those in the lists below them.
fn parts(value: &Value, here: &[String], rows: &[String]) -> Vec<String> {
    match value {
        Value::Object(all) => all
            .iter()
            .flat_map(|(name, one)| text_named(name, one, here, rows))
            .collect(),
        Value::Array(_) => text_named("", value, here, rows),
        plain => vec![word(plain)],
    }
}

fn text_named(name: &str, value: &Value, here: &[String], rows: &[String]) -> Vec<String> {
    let name = escaped(name);
    match value {
        Value::Object(all) if all.is_empty() => vec![format!("{name}: none")],
        Value::Object(_) => {
            let mut lines = vec![format!("{name}:")];
            lines.extend(parts(value, here, rows).into_iter().map(indent));
            lines
        }
        Value::Array(all) if all.is_empty() => vec![format!("{name}: none")],
        Value::Array(all) if name == "aliases" && all.iter().all(Value::is_string) => {
            let row: Vec<_> = all.iter().map(word).collect();
            vec![format!("{name}: {}", row.join(", "))]
        }
        Value::Array(all) if all.iter().all(is_plain) => {
            let row: Vec<_> = all.iter().map(word).collect();
            vec![format!("{name} ({}): {}", all.len(), row.join(", "))]
        }
        Value::Array(all) => {
            // The view of erasures is a part of every store, and not counted (reach#R1311).
            let count = all.iter().filter(|one| one["id"] != ERASURES).count();
            let mut lines = vec![format!("{name} ({count}):")];
            match columns(all) {
                Some(columns) => lines.extend(table(&columns, all, rows).into_iter().map(indent)),
                None => lines.extend(
                    all.iter()
                        .flat_map(|item| list_item(parts(item, rows, rows)))
                        .map(indent),
                ),
            }
            lines
        }
        // A text of several lines goes on below its name.
        Value::String(said) if said.contains('\n') => {
            let mut lines = vec![format!("{name}:")];
            lines.extend(said.split('\n').map(|line| indent(escaped(line))));
            lines
        }
        plain => vec![format!("{name}: {}", word_of(&name, plain, here))],
    }
}

fn word(value: &Value) -> String {
    match value {
        Value::String(text) => escaped(text),
        Value::Null => "-".into(),
        other => other.to_string(),
    }
}

/// The parts of an answer that say when something was.
const TIMES: [&str; 6] = ["at", "excluded_at", "recorded_at", "removed_at", "since", "until"];

/// The value of a part with this name. A time that DNA wrote is shown as the clock of the person has it, to the minute
/// (commands#R577). A date that somebody gave says no more than that, and stays, and so does the value of a field.
pub fn word_of(name: &str, value: &Value, fields: &[String]) -> String {
    let is_time = TIMES.contains(&name) && !fields.iter().any(|field| field == name);
    let time = value.as_str().filter(|_| is_time).and_then(|text| {
        let time: Timestamp = text.parse().ok()?;
        Some(time.to_zoned_datetime(TimeZone::system()).strftime(CLOCK).to_string())
    });
    time.unwrap_or_else(|| word(value))
}

fn table(columns: &[String], all: &[Value], fields: &[String]) -> Vec<String> {
    let mut rows = vec![columns.to_vec()];
    rows.extend(all.iter().map(|item| {
        columns
            .iter()
            .map(|one| word_of(one, &item[one.as_str()], fields))
            .collect()
    }));
    let widths: Vec<usize> = (0..columns.len())
        .map(|at| rows.iter().map(|row| row[at].chars().count()).max().unwrap_or(0))
        .collect();
    rows.into_iter()
        .map(|row| {
            let cells: Vec<_> = row
                .iter()
                .zip(&widths)
                .map(|(cell, width)| format!("{cell:width$}"))
                .collect();
            cells.join("  ").trim_end().to_owned()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_list_of_alike_things_is_a_table_and_a_text_reads_as_it_was() {
        let value = json!({ "items": [{ "id": "a/1", "says": "one, two\nthree" }, { "id": "a/2", "says": "12" }] });
        assert_eq!(
            toon(&value),
            ["items[2]{id,says}:", "  a/1,\"one, two\\nthree\"", "  a/2,\"12\""],
            "R577"
        );
        assert_eq!(
            text(&value, &[]),
            ["items (2):", "  id   says", "  a/1  one, two\\nthree", "  a/2  12"],
            "R577"
        );
    }

    #[test]
    fn things_with_parts_of_their_own_are_items() {
        let value = json!({ "items": [{ "id": "a/1", "connects": { "of": ["a/2"] }, "gone": null }] });
        assert_eq!(
            toon(&value),
            [
                "items[1]:",
                "  - id: a/1",
                "    connects:",
                "      of[1]: a/2",
                "    gone: null"
            ]
        );
    }
}
