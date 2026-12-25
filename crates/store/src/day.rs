//! Which day it is (R3). Firda's day starts at 6:30 in the morning, so work after midnight belongs to the evening.
//!
//! The note's id follows from the clock. Nothing has to run at 6:30, and a day without a note is an empty page.

use jiff::{SignedDuration, Timestamp, tz::TimeZone};
use workspace_api::documents::DocId;

const START: SignedDuration = SignedDuration::from_mins(6 * 60 + 30);

/// The note that is being written at `time`.
pub fn day_of(time: Timestamp, zone: &TimeZone) -> Result<DocId, String> {
    // On the wall clock and not in elapsed time, so that the day also starts at 6:30 after a clock change.
    let date = zone.to_datetime(time).saturating_sub(START).date();
    DocId::day(&date.strftime("%Y-%m-%d").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(time: &str) -> String {
        let zoned: jiff::Zoned = time.parse().unwrap();
        day_of(zoned.timestamp(), zoned.time_zone()).unwrap().to_string()
    }

    #[test]
    fn the_day_starts_at_half_past_six() {
        assert_eq!(at("2026-12-24T06:29:59+08:00[Asia/Kuala_Lumpur]"), "day-2026-12-23");
        assert_eq!(at("2026-12-24T06:30:00+08:00[Asia/Kuala_Lumpur]"), "day-2026-12-24");
        assert_eq!(at("2027-01-01T03:00:00+08:00[Asia/Kuala_Lumpur]"), "day-2026-12-31");
    }

    #[test]
    fn a_clock_change_does_not_move_it() {
        // The clocks go from 2:00 to 3:00 on this morning, so 6:30 is five and a half hours after midnight.
        assert_eq!(at("2026-03-29T06:29:00+02:00[Europe/Berlin]"), "day-2026-03-28");
        assert_eq!(at("2026-03-29T06:30:00+02:00[Europe/Berlin]"), "day-2026-03-29");
    }
}
