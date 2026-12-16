//! Proleptic Gregorian calendar arithmetic counted in days from 1970-01-01.
//!
//! The `pub(crate)` functions accept any input: out-of-range values yield
//! `None` or are clamped, as documented, so callers parsing external data
//! cannot panic here. The private helpers assume valid input.

const EPOCH_YEAR: i64 = 1970;

/// Last year accepted by [`days_from_date`] (every four-digit year).
const MAX_YEAR: i64 = 9999;

/// Day count of the last day of `MAX_YEAR` (9999-12-31).
const MAX_DAYS: i64 = days_before_year(MAX_YEAR + 1) - 1;

const fn is_leap(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

const fn days_in_year(year: i64) -> i64 {
    if is_leap(year) { 366 } else { 365 }
}

const fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days from 1970-01-01 to January 1 of `year` (`year >= EPOCH_YEAR`).
const fn days_before_year(year: i64) -> i64 {
    let mut days = 0;
    let mut y = EPOCH_YEAR;
    while y < year {
        days += days_in_year(y);
        y += 1;
    }
    days
}

/// Days from January 1 to the first day of `month` (1..=12) in `year`.
fn days_before_month(year: i64, month: i64) -> i64 {
    (1..month).map(|m| days_in_month(year, m)).sum()
}

/// Days from 1970-01-01 to the first day of `month` in `year`.
///
/// `None` unless `1970 <= year <= 9999` and `1 <= month <= 12`.
fn days_before(year: i64, month: i64) -> Option<i64> {
    if (EPOCH_YEAR..=MAX_YEAR).contains(&year) && (1..=12).contains(&month) {
        Some(days_before_year(year) + days_before_month(year, month))
    } else {
        None
    }
}

/// Days from 1970-01-01 to `year`-`month`-`day`.
///
/// `None` unless the date exists and `1970 <= year <= 9999`.
pub(crate) fn days_from_date(year: i64, month: i64, day: i64) -> Option<i64> {
    let start = days_before(year, month)?;
    (1..=days_in_month(year, month))
        .contains(&day)
        .then_some(start + day - 1)
}

/// (year, month, day of month) of day `days` after 1970-01-01, for
/// `0 <= days <= MAX_DAYS`. Loops once per year, so callers must range-check.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    debug_assert!((0..=MAX_DAYS).contains(&days), "day {days} out of range");
    let mut year = EPOCH_YEAR;
    let mut remaining = days;
    loop {
        let len = days_in_year(year);
        if remaining < len {
            break;
        }
        remaining -= len;
        year += 1;
    }
    let mut month = 1;
    loop {
        let len = days_in_month(year, month);
        if remaining < len {
            break;
        }
        remaining -= len;
        month += 1;
    }
    (year, month, remaining + 1)
}

/// (year, month, day of month) of day `days` after 1970-01-01.
///
/// `None` unless `0 <= days <= MAX_DAYS`. Only tests need the inverse today.
#[cfg(test)]
pub(crate) fn date_of_day(days: i64) -> Option<(i64, i64, i64)> {
    (0..=MAX_DAYS)
        .contains(&days)
        .then(|| civil_from_days(days))
}

/// Day count of the first day of the month containing day `days`, after
/// clamping `days` to `0..=MAX_DAYS`.
pub(crate) fn month_start_of_day(days: i64) -> i64 {
    let days = days.clamp(0, MAX_DAYS);
    let (_, _, day) = civil_from_days(days);
    days - (day - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_days_before_known_dates() {
        assert_eq!(days_before(1970, 1), Some(0));
        assert_eq!(days_before(1970, 3), Some(59));
        assert_eq!(days_before(2000, 3), Some(11_017)); // 2000 is a leap year
        assert_eq!(days_before(2026, 3), Some(20_513));
    }

    #[test]
    fn test_days_before_rejects_invalid() {
        assert_eq!(days_before(2026, 0), None);
        assert_eq!(days_before(2026, 13), None);
        assert_eq!(days_before(1969, 12), None);
        assert_eq!(days_before(MAX_YEAR + 1, 1), None);
    }

    #[test]
    fn test_days_from_date_validates_day() {
        assert_eq!(days_from_date(2000, 2, 29), Some(11_016));
        assert_eq!(days_from_date(2001, 2, 29), None);
        assert_eq!(days_from_date(2026, 4, 31), None);
        assert_eq!(days_from_date(2026, 1, 0), None);
        assert_eq!(days_from_date(1969, 12, 31), None);
    }

    #[test]
    fn test_date_of_day_known_dates() {
        assert_eq!(date_of_day(0), Some((1970, 1, 1)));
        assert_eq!(date_of_day(30), Some((1970, 1, 31)));
        assert_eq!(date_of_day(31), Some((1970, 2, 1)));
        assert_eq!(date_of_day(11_016), Some((2000, 2, 29)));
        assert_eq!(date_of_day(11_017), Some((2000, 3, 1)));
        assert_eq!(date_of_day(MAX_DAYS), Some((MAX_YEAR, 12, 31)));
        // 400-year rule: 2100 and 2200 are not leap years, 2400 is.
        assert_eq!(days_from_date(2100, 2, 29), None);
        assert_eq!(days_from_date(2200, 2, 29), None);
        assert!(days_from_date(2400, 2, 29).is_some());
        assert_eq!(date_of_day(-1), None);
        assert_eq!(date_of_day(MAX_DAYS + 1), None);
    }

    #[test]
    fn test_month_start_of_day_floors_and_clamps() {
        assert_eq!(month_start_of_day(0), 0);
        assert_eq!(month_start_of_day(11_016), 10_988); // 2000-02-29 -> 2000-02-01
        assert_eq!(month_start_of_day(-5), 0);
        assert_eq!(month_start_of_day(i64::MAX), month_start_of_day(MAX_DAYS));
    }

    /// Every day from 1970 through 2100 round-trips through `date_of_day` and
    /// `days_from_date`, and `month_start_of_day` finds its month's first day.
    #[test]
    fn test_every_day_round_trips() {
        let end = days_before(2101, 1).unwrap();
        for days in 0..end {
            let (year, month, day) = date_of_day(days).unwrap();
            assert!((1..=days_in_month(year, month)).contains(&day));
            assert_eq!(days_from_date(year, month, day), Some(days));
            assert_eq!(month_start_of_day(days), days - (day - 1));
        }
    }
}
