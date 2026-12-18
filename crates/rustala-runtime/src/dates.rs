//! Catala `date` and `duration`.
//!
//! The rules are those of Catala's `dates_calc` library
//! (`runtimes/ocaml/dates_calc/dates_calc.ml` in the Catala repository):
//!
//! - A date is a valid day of the proleptic Gregorian calendar.
//! - A duration is a number of years, a number of months and a number of
//!   days, kept apart: `1 month` is not `30 day`.
//! - Adding a duration to a date adds the years and months first, then the
//!   days. If the years and months land on a day the month does not have
//!   (`|2000-01-31| + 1 month`), the result depends on the scope's rounding
//!   mode: `date round down` gives the month's last day, `date round up` the
//!   next month's first day, and with neither the computation is an error.
//! - Subtracting two dates gives a number of days.
//! - Two durations compare only when both are in days, or both are in years
//!   and months (a year being 12 months); otherwise comparing them is an
//!   error, since `30 day < 1 month` has no good answer.

use std::cmp::Ordering;
use std::fmt;

/// What `date + duration` does when the result's day does not exist in its
/// month: Catala's `date round down`, `date round up`, or neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounding {
    /// `date round down`: the last day of the month.
    Down,
    /// `date round up`: the first day of the next month.
    Up,
    /// No rounding mode: the computation is ambiguous, so it fails.
    Abort,
}

/// Why a date computation failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateFailure {
    /// The result's day does not exist and no rounding mode is set.
    Ambiguous,
    /// The durations mix days with months or years.
    Uncomparable,
    /// The numbers do not fit the machine integers dates are stored in.
    Overflow,
}

/// Catala `date`: a valid day of the Gregorian calendar.
///
/// The derived order is the calendar's: year, then month, then day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i64,
    month: u8,
    day: u8,
}

/// Catala `duration`: years, months and days, kept apart.
///
/// The derived `PartialEq` compares the three numbers, so `12 month` is not
/// `1 year` for it; Catala's `=`, which says they are equal, is
/// [`crate::ops::Equal`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Duration {
    years: i64,
    months: i64,
    days: i64,
}

pub fn is_leap_year(year: i64) -> bool {
    year % 400 == 0 || (year % 4 == 0 && year % 100 != 0)
}

/// Days in `month` (1 to 12) of `year`.
pub fn days_in_month(year: i64, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => panic!("rustala: month {month} out of range"),
    }
}

/// Days since 1970-01-01 (Howard Hinnant's `days_from_civil`).
fn day_number(year: i64, month: u8, day: u8) -> i128 {
    let (month, day) = (month as i128, day as i128);
    let year = year as i128 - if month <= 2 { 1 } else { 0 };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let shifted_month = (month + 9) % 12;
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The inverse of [`day_number`] (Howard Hinnant's `civil_from_days`).
fn from_day_number(n: i128) -> Option<Date> {
    let n = n + 719_468;
    let era = n.div_euclid(146_097);
    let day_of_era = n - era * 146_097;
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = year_of_era + era * 400 + if month <= 2 { 1 } else { 0 };
    Some(Date { year: i64::try_from(year).ok()?, month: month as u8, day: day as u8 })
}

impl Date {
    /// The date, if it exists in the calendar.
    pub fn new(year: i64, month: u8, day: u8) -> Option<Date> {
        ((1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month)).then_some(Date { year, month, day })
    }

    pub fn year(&self) -> i64 {
        self.year
    }

    pub fn month(&self) -> u8 {
        self.month
    }

    pub fn day(&self) -> u8 {
        self.day
    }

    pub fn first_day_of_month(&self) -> Date {
        Date { day: 1, ..*self }
    }

    /// The day of the week, from 0 for Monday to 6 for Sunday.
    pub fn weekday(&self) -> u8 {
        // 1970-01-01 was a Thursday.
        (day_number(self.year, self.month, self.day) + 3).rem_euclid(7) as u8
    }

    pub fn last_day_of_month(&self) -> Date {
        Date { day: days_in_month(self.year, self.month), ..*self }
    }

    /// `self + duration`, rounded as `rounding` says when the years and
    /// months land on a day that does not exist.
    pub fn add(&self, duration: &Duration, rounding: Rounding) -> Result<Date, DateFailure> {
        // Years and months together, then a single rounding, so that adding
        // n years and m months is adding 12n + m months, as in Catala.
        let months = self.year as i128 * 12 + (self.month as i128 - 1) + duration.years as i128 * 12 + duration.months as i128;
        let year = i64::try_from(months.div_euclid(12)).map_err(|_| DateFailure::Overflow)?;
        let month = (months.rem_euclid(12) + 1) as u8;
        let shifted = match Date::new(year, month, self.day) {
            Some(date) => date,
            None => match rounding {
                Rounding::Abort => return Err(DateFailure::Ambiguous),
                Rounding::Down => Date { year, month, day: days_in_month(year, month) },
                Rounding::Up => {
                    let next = Date { year, month, day: 1 }.add(&Duration::new(0, 1, 0), Rounding::Abort)?;
                    Date { day: 1, ..next }
                }
            },
        };
        from_day_number(day_number(shifted.year, shifted.month, shifted.day) + duration.days as i128).ok_or(DateFailure::Overflow)
    }

    /// `self - other`, in days.
    pub fn sub(&self, other: &Date) -> Result<Duration, DateFailure> {
        let days = day_number(self.year, self.month, self.day) - day_number(other.year, other.month, other.day);
        Ok(Duration::new(0, 0, i64::try_from(days).map_err(|_| DateFailure::Overflow)?))
    }
}

/// `2019-01-31`, as ISO 8601 writes it. Catala prints it between bars.
impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.year < 0 {
            write!(f, "-{:04}-{:02}-{:02}", -(self.year as i128), self.month, self.day)
        } else {
            write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
        }
    }
}

impl Duration {
    pub fn new(years: i64, months: i64, days: i64) -> Self {
        Duration { years, months, days }
    }

    pub fn years(&self) -> i64 {
        self.years
    }

    pub fn months(&self) -> i64 {
        self.months
    }

    pub fn days(&self) -> i64 {
        self.days
    }

    pub fn checked_add(&self, other: &Duration) -> Option<Duration> {
        Some(Duration {
            years: self.years.checked_add(other.years)?,
            months: self.months.checked_add(other.months)?,
            days: self.days.checked_add(other.days)?,
        })
    }

    pub fn checked_neg(&self) -> Option<Duration> {
        Some(Duration { years: self.years.checked_neg()?, months: self.months.checked_neg()?, days: self.days.checked_neg()? })
    }

    pub fn checked_mul(&self, factor: i64) -> Option<Duration> {
        Some(Duration {
            years: self.years.checked_mul(factor)?,
            months: self.months.checked_mul(factor)?,
            days: self.days.checked_mul(factor)?,
        })
    }

    /// The number of days, if the duration has no years or months.
    pub fn in_days(&self) -> Option<i64> {
        (self.years == 0 && self.months == 0).then_some(self.days)
    }

    /// Catala's order on durations: by days when both are in days, by months
    /// (a year being 12 months) when neither has days, and otherwise none.
    pub fn checked_cmp(&self, other: &Duration) -> Result<Ordering, DateFailure> {
        if self.days == 0 && other.days == 0 {
            let a = self.years as i128 * 12 + self.months as i128;
            let b = other.years as i128 * 12 + other.months as i128;
            Ok(a.cmp(&b))
        } else if let (Some(a), Some(b)) = (self.in_days(), other.in_days()) {
            Ok(a.cmp(&b))
        } else {
            Err(DateFailure::Uncomparable)
        }
    }

    /// Catala's `=`: the same numbers, or durations that [`Self::checked_cmp`]
    /// finds equal (`1 year = 12 month`).
    pub fn checked_eq(&self, other: &Duration) -> Result<bool, DateFailure> {
        Ok(self == other || self.checked_cmp(other)? == Ordering::Equal)
    }
}

/// Formats like Catala: `[5937 days]`, `[1 year, 2 months]`, `[0 day]`.
impl fmt::Display for Duration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parts = [(self.years, "year"), (self.months, "month"), (self.days, "day")];
        // Leading zeros go, but a zero duration keeps its last part.
        let first = parts.iter().position(|(n, _)| *n != 0).unwrap_or(2);
        let shown: Vec<String> = parts[first..]
            .iter()
            .enumerate()
            .filter(|(i, (n, _))| *i == 0 || *n != 0)
            .map(|(_, (n, unit))| format!("{n} {unit}{}", if n.unsigned_abs() > 1 { "s" } else { "" }))
            .collect();
        write!(f, "[{}]", shown.join(", "))
    }
}

impl std::ops::Neg for &Duration {
    type Output = Duration;
    /// Panics only for `i64::MIN` components, which no literal can write.
    fn neg(self) -> Duration {
        self.checked_neg().expect("rustala: duration overflow")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Date {
        let parts: Vec<i64> = s.split('-').map(|p| p.parse().unwrap()).collect();
        Date::new(parts[0], parts[1] as u8, parts[2] as u8).unwrap()
    }

    #[test]
    fn validity() {
        assert!(Date::new(2000, 2, 29).is_some());
        assert!(Date::new(1900, 2, 29).is_none());
        assert!(Date::new(2023, 4, 31).is_none());
        assert!(Date::new(2023, 13, 1).is_none());
        assert!(Date::new(2023, 1, 0).is_none());
    }

    #[test]
    fn day_numbers_round_trip() {
        for n in -800_000..800_000 {
            let date = from_day_number(n).unwrap();
            assert_eq!(day_number(date.year, date.month, date.day), n);
        }
        assert_eq!(day_number(1970, 1, 1), 0);
    }

    #[test]
    fn subtraction_counts_days() {
        assert_eq!(d("2019-01-01").sub(&d("2002-09-30")), Ok(Duration::new(0, 0, 5937)));
        assert_eq!(d("2002-09-30").sub(&d("2019-01-01")), Ok(Duration::new(0, 0, -5937)));
    }

    #[test]
    fn adding_months_rounds_as_asked() {
        let month = Duration::new(0, 1, 0);
        assert_eq!(d("2026-05-31").add(&month, Rounding::Down), Ok(d("2026-06-30")));
        assert_eq!(d("2026-05-31").add(&month, Rounding::Up), Ok(d("2026-07-01")));
        assert_eq!(d("2026-05-31").add(&month, Rounding::Abort), Err(DateFailure::Ambiguous));
        assert_eq!(d("2025-12-31").add(&Duration::new(0, 2, 0), Rounding::Up), Ok(d("2026-03-01")));
        assert_eq!(d("2018-05-31").add(&-&month, Rounding::Up), Ok(d("2018-05-01")));
        let year = Duration::new(1, 0, 0);
        assert_eq!(d("2000-02-29").add(&year, Rounding::Down), Ok(d("2001-02-28")));
        assert_eq!(d("2000-02-29").add(&-&year, Rounding::Up), Ok(d("1999-03-01")));
        // Years and months are added together before rounding.
        assert_eq!(d("2000-01-31").add(&Duration::new(1, 1, 0), Rounding::Abort), Err(DateFailure::Ambiguous));
        assert_eq!(d("2000-01-31").add(&Duration::new(1, 2, 0), Rounding::Abort), Ok(d("2001-03-31")));
        // Then the days.
        assert_eq!(d("2000-01-31").add(&Duration::new(0, 1, 1), Rounding::Down), Ok(d("2000-03-01")));
        assert_eq!(d("1970-01-01").add(&Duration::new(0, 0, 99), Rounding::Abort), Ok(d("1970-04-10")));
    }

    #[test]
    fn comparing_durations() {
        let days = |n| Duration::new(0, 0, n);
        assert_eq!(days(3).checked_cmp(&days(5)), Ok(Ordering::Less));
        assert_eq!(Duration::new(1, 0, 0).checked_cmp(&Duration::new(0, 12, 0)), Ok(Ordering::Equal));
        assert_eq!(Duration::new(0, 1, 0).checked_cmp(&days(2)), Err(DateFailure::Uncomparable));
        assert_eq!(Duration::new(0, 1, 0).checked_cmp(&days(0)), Ok(Ordering::Greater));
        assert_eq!(Duration::new(1, 0, 0).checked_eq(&Duration::new(0, 12, 0)), Ok(true));
        assert_eq!(Duration::new(0, 1, 0).checked_eq(&days(30)), Err(DateFailure::Uncomparable));
        assert_eq!(Duration::new(0, 1, 2).checked_eq(&Duration::new(0, 1, 2)), Ok(true));
    }

    #[test]
    fn printing() {
        assert_eq!(d("2019-01-01").to_string(), "2019-01-01");
        assert_eq!(Duration::new(0, 0, 5937).to_string(), "[5937 days]");
        assert_eq!(Duration::new(0, 6, 0).to_string(), "[6 months]");
        assert_eq!(Duration::new(0, 0, -13).to_string(), "[-13 days]");
        assert_eq!(Duration::new(1, 0, 1).to_string(), "[1 year, 1 day]");
        assert_eq!(Duration::default().to_string(), "[0 day]");
    }
}
