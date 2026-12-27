//! An answer in the words for whoever reads it. Programs get it as DNA answers it (reach#R1178).

use serde_json::Value;

/// These hold names that somebody chose, such as of a role, and no parts of an answer.
const NAMED_BY_USERS: [&str; 3] = ["connects", "keys", "names"];

/// Calls the time of each recording `recorded_at`, which an answer to a program has as `at`.
pub fn for_a_reader(answer: Value) -> Value {
    match answer {
        Value::Array(all) => all.into_iter().map(for_a_reader).collect(),
        Value::Object(parts) => parts
            .into_iter()
            .map(|(name, part)| match name.as_str() {
                "at" => ("recorded_at".to_owned(), part),
                one if NAMED_BY_USERS.contains(&one) => (name, part),
                _ => (name, for_a_reader(part)),
            })
            .collect(),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::for_a_reader;
    use serde_json::json;

    #[test]
    fn only_the_time_of_a_recording_gets_the_other_word() {
        // R1178: a role, a key or an identity that is called `at` is no time.
        let told = json!({
            "at": "2026", "keys": { "at": "x/1" }, "names": { "at": "b" },
            "datums": [{ "id": "x/2", "recording": { "at": "2025", "by": "x/3" }, "connects": { "at": ["x/4"] } }],
        });
        let read = json!({
            "recorded_at": "2026", "keys": { "at": "x/1" }, "names": { "at": "b" },
            "datums": [{ "id": "x/2", "recording": { "recorded_at": "2025", "by": "x/3" }, "connects": { "at": ["x/4"] } }],
        });
        assert_eq!(for_a_reader(told).to_string(), read.to_string());
    }
}
