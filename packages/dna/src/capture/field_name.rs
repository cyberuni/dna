//! The name of a field (store#K75), and what a new one may be (store#R1293). Commands, requests, and raw captures all ask
//! here.

use super::CaptureRefusal;
use crate::{
    ask::{words::caseless, Network, Refusal},
    datum::{vocabulary as v, Content, Datum, Id},
};

pub use crate::ask::fields::field_named_by;

/// The words in which nobody records a new fact (store#R1294): what a thing is, which a later DNA settles, and who recorded
/// it, which DNA fills in itself.
pub const TAKES_NO_FACT: [Id; 2] = [v::TYPE, v::BY];

/// What the name of a new field is (store#K75).
pub const A_FIELD_NAME: &str = "A name has the letters A to Z, digits, `_`, and `-`, and begins with a letter";

/// What is wrong with a text as the name of a new field, or `None` when it fits.
pub fn why_no_field_name(name: &str) -> Option<String> {
    let first = name.chars().next();
    let is_fit = |one: &char| one.is_ascii_alphanumeric() || matches!(one, '_' | '-');
    let why = match (first, name.chars().find(|one| !is_fit(one))) {
        (None, _) => return Some("nothing follows `field:`, so it names no field".to_owned()),
        (Some(first), _) if !first.is_ascii_alphabetic() => "it does not begin with a letter from A to Z".to_owned(),
        (_, Some(one)) if one.is_whitespace() => "it holds a space".to_owned(),
        (_, Some(one)) => format!("it holds {one:?}"),
        (_, None) => return None,
    };
    Some(format!("{name:?} cannot be the name of a new field: {why}"))
}

/// Refuses datums that would give a field a new name that does not fit, say something in a field that takes no new fact, or
/// allow an erasure with `may_erase` (store#R1294). `next` is the first of them.
pub(super) fn check<N: Network + ?Sized>(network: &N, next: Id, datums: &[Datum]) -> Result<(), CaptureRefusal> {
    let text_of = |id: Id| -> Result<Option<String>, Refusal> {
        let held = match datums.iter().find(|datum| datum.id == id) {
            Some(datum) => Some(datum.clone()),
            None => network.find(id)?,
        };
        Ok(match held.as_ref().and_then(Datum::content) {
            Some(Content::Text(text)) => Some(text.clone()),
            _ => None,
        })
    };
    for (at, datum) in datums.iter().enumerate() {
        if let Some(field) = TAKES_NO_FACT
            .into_iter()
            .find(|field| datum.connects(Some(v::FIELD), *field))
        {
            return Err(CaptureRefusal::TakesNoFact(at, field));
        }
        // It has no effect any more, and neither has what takes the place of one that an older DNA recorded.
        let mut before = datum.all(v::REPLACES).chain(datum.all(v::FOLLOWS));
        let allows = |one: Datum| one.all(v::MAY_ERASE).next().is_some();
        let is_after = before.try_fold(false, |is, one| {
            Ok::<_, Refusal>(is || network.find(one)?.is_some_and(allows))
        })?;
        if is_after || datum.all(v::MAY_ERASE).next().is_some() {
            return Err(CaptureRefusal::MayErase(at));
        }
        for alias in datum.all(v::ALIAS) {
            let Some(alias) = text_of(alias)? else { continue };
            let Some((name, why)) = field_named_by(&alias).and_then(|name| Some((name, why_no_field_name(name)?)))
            else {
                continue;
            };
            for of in datum.all(v::OF) {
                if of >= next || !had_name(network, of, name, &text_of)? {
                    return Err(CaptureRefusal::NoFieldName(format!("{why}. {A_FIELD_NAME}")));
                }
            }
        }
    }
    Ok(())
}

/// Whether some alias gave a field this name before, whether or not that alias is still in effect.
fn had_name<N: Network + ?Sized>(
    network: &N,
    field: Id,
    name: &str,
    text_of: &dyn Fn(Id) -> Result<Option<String>, Refusal>,
) -> Result<bool, Refusal> {
    for (_, id) in network.attached(field, Some(v::OF))? {
        let Some(datum) = network.find(id)? else { continue };
        for alias in datum.all(v::ALIAS) {
            let text = text_of(alias)?;
            let known = text.as_deref().and_then(field_named_by);
            if known.is_some_and(|known| caseless(known) == caseless(name)) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// store#K75
    #[test]
    fn an_alias_names_a_field_in_whatever_letter_case() {
        for (alias, name) in [
            ("field:due_date", Some("due_date")),
            ("Field:Due", Some("Due")),
            ("FIELD:", Some("")),
            ("field:github:state", Some("github:state")),
            ("field", None),
            (" field:x", None),
            ("my field:x", None),
        ] {
            assert_eq!(field_named_by(alias), name, "K75: {alias}");
        }
    }

    /// store#K75, store#R1293
    #[test]
    fn a_name_that_fits_has_letters_digits_and_two_signs() {
        for name in ["a", "Z", "due_date", "due-date", "b2", "a__--9", &"long".repeat(200)] {
            assert_eq!(why_no_field_name(name), None, "K75: {name}");
        }
        for (name, said) in [
            ("", "nothing follows"),
            ("2nd", "does not begin with a letter"),
            ("_a", "does not begin with a letter"),
            (" a", "does not begin with a letter"),
            ("été", "does not begin with a letter"),
            ("due date", "a space"),
            ("due\tdate", "a space"),
            ("github:state", "':'"),
            ("a/b c", "'/'"),
            ("naïve", "'ï'"),
            ("prio<", "'<'"),
        ] {
            let why = why_no_field_name(name).unwrap();
            assert!(why.contains(said), "R1293: {why}");
        }
    }
}
