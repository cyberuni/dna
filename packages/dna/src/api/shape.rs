//! Datums, recordings and answers, as they are written in JSON.

use super::{names::Names, Failure};
use crate::{
    ask::{moment, FieldState, Reading},
    datum::{Body, Content, Datum, Recording},
    follow::{Change, Kind},
};
use serde_json::{json, Map, Value};

pub fn to_content(value: &Value) -> Result<Option<Content>, Failure> {
    Ok(match value {
        Value::Null => None,
        Value::Bool(truth) => Some(Content::Truth(*truth)),
        Value::String(text) => Some(Content::Text(text.clone())),
        Value::Number(number) => match (number.as_i64(), number.as_f64()) {
            (Some(whole), _) => Some(Content::Whole(whole)),
            // A whole number too large to keep exactly is refused, never rounded.
            (None, Some(fraction)) if !number.is_u64() => Some(Content::Fraction(fraction)),
            _ => return Err(Failure::new("not-content", format!("{number} is too large"))),
        },
        _ => {
            return Err(Failure::new(
                "not-content",
                "content is a text, a number, true, false or null",
            ))
        }
    })
}

pub fn content(content: Option<&Content>) -> Value {
    match content {
        None => Value::Null,
        Some(Content::Text(text)) => text.as_str().into(),
        Some(Content::Whole(number)) => (*number).into(),
        Some(Content::Fraction(number)) => (*number).into(),
        Some(Content::Truth(truth)) => (*truth).into(),
    }
}

pub fn datum(names: &Names<'_>, datum: &Datum) -> Value {
    let mut connects: Map<String, Value> = Map::new();
    for link in &datum.links {
        let all = connects.entry(names.text(link.role)).or_insert_with(|| json!([]));
        if let Value::Array(all) = all {
            all.push(names.text(link.to).into());
        }
    }
    let mut shown = json!({ "id": names.text(datum.id), "content": content(datum.content()), "connects": connects });
    match datum.body {
        Body::Erased => shown["gone"] = "erased".into(),
        Body::Dropped => shown["gone"] = "dropped".into(),
        Body::Held(_) => {}
    }
    shown
}

pub fn recording(names: &Names<'_>, recording: &Recording) -> Value {
    json!({
        "id": names.text(recording.id),
        "at": moment::format(recording.at),
        "by": names.text(recording.by),
        "from": recording.from.map(|id| names.text(id)),
        "why": recording.why.map(|id| names.text(id)),
    })
}

pub fn field(names: &Names<'_>, state: &FieldState) -> Value {
    let mut shown = json!({ "field": names.text(state.field), "scope": state.scope.map(|id| names.text(id)) });
    match &state.reading {
        Reading::Facts(facts) => {
            let fact = |standing: &crate::ask::Standing| {
                let mut shown = datum(names, &standing.fact);
                shown["recording"] = recording(names, &standing.recording);
                shown["in_doubt"] = standing.in_doubt.into();
                shown
            };
            shown["facts"] = facts.iter().map(fact).collect::<Vec<_>>().into();
        }
        Reading::Total(total) => shown["total"] = content(Some(total)),
        Reading::NoTotal(facts) => shown["no_total_because_of"] = names.texts(facts).into(),
    }
    shown["rule_unusable"] = state.rule_unusable.into();
    shown["unplaced"] = names.texts(&state.unplaced).into();
    shown["history_dropped"] = state.history_dropped.into();
    shown
}

pub fn change(names: &Names<'_>, change: &Change) -> Value {
    let kind = match change.kind {
        Kind::Captured => "captured",
        Kind::Erased => "erased",
        Kind::Dropped => "dropped",
    };
    json!({
        "kind": kind,
        "point": names.text(change.point()),
        "recording": recording(names, &change.recording),
        "gone": names.texts(&change.gone()),
        "datums": change.datums.iter().map(|one| datum(names, one)).collect::<Vec<_>>(),
    })
}
