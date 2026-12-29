//! The views and lists that an answer shows and that were removed. For each, it offers what brings it back and what shows
//! what was in it (reach#R1314).

use super::{
    facts::command,
    links::MOST_OFFERED,
    names::{is_identity, Names},
    steps::{Steps, IDENTITY, VIEW},
    views::bring_back,
};
use serde_json::{json, Value};

/// Follows the name of a datum that was removed (reach#R1172).
pub const REMOVED: &str = " (removed)";

/// The identity in the brackets that follow, as in `mission (removed) (x/7)`.
fn in_brackets(text: &str) -> Option<&str> {
    let (id, _) = text.trim_start().strip_prefix('(')?.split_once(')')?;
    Some(id).filter(|id| is_identity(id))
}

/// What an answer shows as removed, in its order. Somebody can write such a text too, so what it leads to is looked at
/// before anything is offered.
fn shown_as_removed(value: &Value, found: &mut Vec<String>) {
    let mut put = |id: &str| {
        if !found.iter().any(|known| known == id) {
            found.push(id.to_owned());
        }
    };
    match value {
        Value::String(text) => text.split(REMOVED).skip(1).filter_map(in_brackets).for_each(&mut put),
        Value::Array(all) => all.iter().for_each(|one| shown_as_removed(one, found)),
        Value::Object(all) => {
            let is_removed = |value: &Value| value.as_str().is_some_and(|text| text.ends_with(REMOVED));
            // The name and the identity stand apart in some rows, and what an answer is about says what became of it.
            if all.get("became").is_some_and(|became| became == "removed") || all.values().any(is_removed) {
                let of = ["datum", "view", "item", "list"]
                    .iter()
                    .find_map(|part| all.get(*part)?.as_str());
                let id = of.and_then(|of| match of.rsplit_once(" (") {
                    Some((_, id)) => id.strip_suffix(')'),
                    None => Some(of),
                });
                id.filter(|id| is_identity(id)).into_iter().for_each(&mut put);
            }
            all.values().for_each(|one| shown_as_removed(one, found));
        }
        _ => {}
    }
}

/// Offers both for the first few of them. `view` is the one in use, or the one that the answer is about.
pub fn offer(names: &Names<'_>, value: &Value, view: Option<&str>, steps: &mut Steps<'_>) {
    let mut found = vec![];
    shown_as_removed(value, &mut found);
    let mut told = 0;
    for id in &found {
        if told == MOST_OFFERED {
            break;
        }
        told += usize::from(offer_one(names, id, view, (steps, true)));
    }
}

/// The same for a list whose members are shown, which is what was in it.
pub fn offer_back(names: &Names<'_>, id: &str, view: Option<&str>, steps: &mut Steps<'_>) {
    offer_one(names, id, view, (steps, false));
}

/// Whether anything was offered: only for a view or a list, and not when it was erased as a whole.
fn offer_one(names: &Names<'_>, id: &str, view: Option<&str>, (steps, and_shows): (&mut Steps<'_>, bool)) -> bool {
    let of_all = names.of_whole_store();
    let asks = match view {
        Some(view) => names.within(view),
        None => of_all,
    };
    let got = asks
        .ask(&json!({ "do": "get", "ids": [id], "view": view, "views_too": true }))
        .unwrap_or_default();
    let shown = &got["datums"][0];
    let removed_by = &shown["removed_by"];
    let Some(removal) = removed_by[0].as_str() else {
        return false;
    };
    match shown["kind"].as_str() {
        Some("view") => {
            let Some(back) = bring_back(names, id, None).into_iter().next() else {
                return false;
            };
            steps.command(&back, None);
            if and_shows {
                steps.offer(&["datum"], Some(id));
            }
            return true;
        }
        Some("list") => {}
        _ => return false,
    }
    if names.is_erased(removed_by).unwrap_or(true) {
        return false;
    }
    let view = Some(view.unwrap_or(VIEW));
    steps.command(
        &command(&["datum", "remove", removal, "--by"])
            .into_iter()
            .chain([IDENTITY.into()])
            .collect::<Vec<_>>(),
        view,
    );
    if and_shows {
        steps.offer(&["list", "show", id], view);
    }
    true
}
