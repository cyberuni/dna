//! Points on the real timeline. Dates are in order by themselves.

const DAY: i64 = 86_400_000_000;

/// Reads an ISO 8601 date or time as microseconds since 1970. A date is its first moment, in UTC.
pub fn parse(text: &str) -> Option<i64> {
    let (negative, rest) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let (date, time) = match rest.split_once('T') {
        Some((date, time)) => (date, Some(time)),
        None => (rest, None),
    };
    let mut parts = date.split('-');
    let year = parts.next().filter(|y| (4..=6).contains(&y.len()))?;
    let year = digits(year)? * if negative { -1 } else { 1 };
    let month = parts.next().map_or(Some(1), two)?;
    let day = parts.next().map_or(Some(1), two)?;
    if parts.next().is_some() || !(1..=12).contains(&month) || day < 1 || day > days_in(year, month)
    {
        return None;
    }
    let mut at = days(year, month, day).checked_mul(DAY)?;
    if let Some(time) = time {
        if date.split('-').count() != 3 {
            return None;
        }
        at = at.checked_add(clock(time)?)?;
    }
    Some(at)
}

/// Writes a time so that `parse` reads the same time back.
pub fn format(at: i64) -> String {
    let (days, rest) = (at.div_euclid(DAY), at.rem_euclid(DAY));
    let (year, month, day) = civil(days);
    let seconds = rest / 1_000_000;
    let sign = if year < 0 { "-" } else { "" };
    format!(
        "{sign}{:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:06}Z",
        year.abs(),
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60,
        rest % 1_000_000
    )
}

fn digits(text: &str) -> Option<i64> {
    (!text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse().ok())?
}

fn two(text: &str) -> Option<i64> {
    if text.len() == 2 {
        digits(text)
    } else {
        None
    }
}

fn clock(text: &str) -> Option<i64> {
    let (text, offset) = if let Some(text) = text.strip_suffix('Z') {
        (text, 0)
    } else if let Some(at) = text.rfind(['+', '-']) {
        let (hours, minutes) = text[at + 1..].split_once(':')?;
        let (hours, minutes) = (two(hours)?, two(minutes)?);
        if hours > 23 || minutes > 59 {
            return None;
        }
        (
            &text[..at],
            (hours * 60 + minutes) * if text[at..].starts_with('-') { -1 } else { 1 },
        )
    } else {
        (text, 0)
    };
    let mut parts = text.split(':');
    let (hour, minute) = (two(parts.next()?)?, two(parts.next()?)?);
    let (second, micros) = match parts.next() {
        None => (0, 0),
        Some(second) => match second.split_once('.') {
            None => (two(second)?, 0),
            Some((second, fraction)) => {
                digits(fraction)?;
                let six: String = fraction.chars().chain("000000".chars()).take(6).collect();
                (two(second)?, digits(&six)?)
            }
        },
    };
    if parts.next().is_some() || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    Some(((hour * 60 + minute - offset) * 60 + second) * 1_000_000 + micros)
}

fn days_in(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days since 1970-01-01 in the proleptic Gregorian calendar.
fn days(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year.rem_euclid(400);
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

fn civil(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let of_era = days.rem_euclid(146_097);
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let shifted = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    (year + era * 400 + i64::from(month <= 2), month, day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn reads_dates_and_times() {
        assert_eq!(parse("1970-01-01"), Some(0));
        assert_eq!(parse("2026-12-22T01:30:00+01:30"), parse("2026-12-22"));
        assert_eq!(parse("3000"), parse("3000-01-01T00:00:00Z"));
        assert_eq!(parse("1970-01-01T00:00:00.5Z"), Some(500_000));
        assert!(parse("-0044-03-15") < parse("0001-01-01"));
        for wrong in [
            "",
            "chapter-5",
            "2026-13-01",
            "2025-02-29",
            "2026-1-1",
            "2026-12-22T25:00",
            "2026-12T10:00",
            "12",
        ] {
            assert_eq!(parse(wrong), None, "{wrong}");
        }
    }

    proptest! {
        #[test]
        fn what_is_written_is_read_back(at in -60_000_000_000_000_000i64..200_000_000_000_000_000) {
            prop_assert_eq!(parse(&format(at)), Some(at));
        }
    }
}
