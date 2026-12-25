//! Times and numbers as words (C7).
//!
//! Proof: the tests below.

use jiff::{Timestamp, Zoned, civil::Date, tz::TimeZone};

/// `14:20`, `yesterday 14:20`, `Mon 14:20`, `12 Dec`, `12 Dec 2025`. Takes milliseconds since 1970.
pub fn when(milliseconds: i64) -> String {
    when_from(milliseconds, &Zoned::now())
}

pub fn when_seconds(seconds: i64) -> String {
    when(seconds.saturating_mul(1000))
}

fn when_from(milliseconds: i64, now: &Zoned) -> String {
    let Ok(time) = Timestamp::from_millisecond(milliseconds) else { return String::new() };
    let time = time.to_zoned(now.time_zone().clone());
    let days = days_between(time.date(), now.date());
    let form = match days {
        0 => "%H:%M",
        1 => "yesterday %H:%M",
        2..=6 => "%a %H:%M",
        _ if time.year() == now.year() => "%-d %b",
        _ => "%-d %b %Y",
    };
    time.strftime(form).to_string()
}

fn days_between(from: Date, to: Date) -> i32 {
    from.until(to).map_or(i32::MAX, |span| span.get_days())
}

/// `Thursday, 24 December 2026` for `2026-12-24`.
pub fn day(date: &str) -> String {
    date.parse::<Date>().map_or_else(|_| date.to_owned(), |date| date.strftime("%A, %-d %B %Y").to_string())
}

/// `Thu 24 Dec` for `2026-12-24`.
pub fn short_day(date: &str) -> String {
    date.parse::<Date>().map_or_else(|_| date.to_owned(), |date| date.strftime("%a %-d %b").to_string())
}

/// The first moment of a day here, in seconds since 1970.
pub fn day_to_seconds(date: &str) -> Option<i64> {
    let start = date.trim().parse::<Date>().ok()?.to_zoned(TimeZone::system()).ok()?;
    Some(start.timestamp().as_second())
}

pub fn seconds_to_day(seconds: i64) -> String {
    let time = Timestamp::from_second(seconds).map(|time| time.to_zoned(TimeZone::system()));
    time.map_or_else(|_| String::new(), |time| time.date().to_string())
}

/// `1 file`, `3 files`.
pub fn count(number: usize, one: &str) -> String {
    if number == 1 { format!("1 {one}") } else { format!("{number} {one}s") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_says_as_much_as_is_needed() {
        let zone = TimeZone::get("Asia/Kuala_Lumpur").unwrap();
        let now: Zoned = "2026-12-24T09:00:00[Asia/Kuala_Lumpur]".parse().unwrap();
        let at = |text: &str| {
            let time = text.parse::<jiff::civil::DateTime>().unwrap().to_zoned(zone.clone()).unwrap();
            when_from(time.timestamp().as_millisecond(), &now)
        };
        assert_eq!(at("2026-12-24T00:05:00"), "00:05");
        assert_eq!(at("2026-12-23T23:59:00"), "yesterday 23:59");
        assert_eq!(at("2026-12-21T08:00:00"), "Mon 08:00");
        assert_eq!(at("2026-11-02T08:00:00"), "2 Nov");
        assert_eq!(at("2025-12-24T08:00:00"), "24 Dec 2025");
        assert_eq!(at("2026-12-25T08:00:00"), "25 Dec", "a clock that is wrong is no reason to fail");
    }

    #[test]
    fn a_day_goes_there_and_back() {
        assert_eq!(seconds_to_day(day_to_seconds("2026-12-01").unwrap()), "2026-12-01");
        assert_eq!(day_to_seconds("soon"), None);
        assert_eq!(day("2026-12-24"), "Thursday, 24 December 2026");
    }
}
