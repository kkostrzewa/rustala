//! The parts of Catala's standard library about dates and durations: the
//! functions of its `Date` and `Duration` modules (`stdlib/date_en.catala_en`
//! and `stdlib/duration_en.catala_en` in the Catala repository) that need no
//! lists or named months.
//!
//! `rustala!` turns `Date.get_year of d` into `stdlib::date::get_year(&d, site)`.
//! Every function takes its arguments by reference and the [`Site`] of the
//! call, and returns a `Result`, so that the macro calls them all the same way.

pub mod date {
    use num_bigint::BigInt;
    use num_traits::ToPrimitive;

    use crate::dates::{Date, Duration, Rounding};
    use crate::default::Error;
    use crate::ops::{Minus, Plus, Site};
    use crate::Integer;

    /// The date of a year, month (from 1) and day (from 1).
    pub fn of_year_month_day(year: &Integer, month: &Integer, day: &Integer, site: Site) -> Result<Date, Error> {
        let date = match (year.to_i64(), month.to_u8(), day.to_u8()) {
            (Some(y), Some(m), Some(d)) => Date::new(y, m, d),
            _ => None,
        };
        date.ok_or_else(|| Error::InvalidDate {
            year: year.clone(),
            month: month.clone(),
            day: day.clone(),
            file: site.file,
            line: site.line,
        })
    }

    /// The year, month (1-12) and day (1-31) of a date.
    pub fn to_year_month_day(d: &Date, _: Site) -> Result<(Integer, Integer, Integer), Error> {
        Ok((BigInt::from(d.year()), BigInt::from(d.month()), BigInt::from(d.day())))
    }

    pub fn get_year(d: &Date, _: Site) -> Result<Integer, Error> {
        Ok(BigInt::from(d.year()))
    }

    pub fn get_month(d: &Date, _: Site) -> Result<Integer, Error> {
        Ok(BigInt::from(d.month()))
    }

    pub fn get_day(d: &Date, _: Site) -> Result<Integer, Error> {
        Ok(BigInt::from(d.day()))
    }

    pub fn first_day_of_month(d: &Date, _: Site) -> Result<Date, Error> {
        Ok(d.first_day_of_month())
    }

    pub fn last_day_of_month(d: &Date, _: Site) -> Result<Date, Error> {
        Ok(d.last_day_of_month())
    }

    pub fn first_day_of_year(d: &Date, _: Site) -> Result<Date, Error> {
        Ok(Date::new(d.year(), 1, 1).expect("January 1st exists"))
    }

    pub fn last_day_of_year(d: &Date, _: Site) -> Result<Date, Error> {
        Ok(Date::new(d.year(), 12, 31).expect("December 31st exists"))
    }

    /// The earlier of two dates.
    pub fn min(d1: &Date, d2: &Date, _: Site) -> Result<Date, Error> {
        Ok(*d1.min(d2))
    }

    /// The later of two dates.
    pub fn max(d1: &Date, d2: &Date, _: Site) -> Result<Date, Error> {
        Ok(*d1.max(d2))
    }

    fn rounded(rounding: Rounding, site: Site) -> Site {
        Site { rounding, ..site }
    }

    /// `t + dt`, rounding down when the day does not exist, whatever the
    /// scope's rounding mode.
    pub fn add_round_down(t: &Date, dt: &Duration, site: Site) -> Result<Date, Error> {
        t.plus(dt, rounded(Rounding::Down, site))
    }

    pub fn add_round_up(t: &Date, dt: &Duration, site: Site) -> Result<Date, Error> {
        t.plus(dt, rounded(Rounding::Up, site))
    }

    pub fn sub_round_down(t: &Date, dt: &Duration, site: Site) -> Result<Date, Error> {
        t.minus(dt, rounded(Rounding::Down, site))
    }

    pub fn sub_round_up(t: &Date, dt: &Duration, site: Site) -> Result<Date, Error> {
        t.minus(dt, rounded(Rounding::Up, site))
    }

    /// Whether someone born on `birth_date` is at least `age` old on
    /// `at_date`, rounding the birthday down.
    pub fn is_old_enough_rounding_down(birth_date: &Date, age: &Duration, at_date: &Date, site: Site) -> Result<bool, Error> {
        Ok(*at_date >= add_round_down(birth_date, age, site)?)
    }

    pub fn is_old_enough_rounding_up(birth_date: &Date, age: &Duration, at_date: &Date, site: Site) -> Result<bool, Error> {
        Ok(*at_date >= add_round_up(birth_date, age, site)?)
    }

    /// Whether someone born on `birth_date` is strictly less than `age` old
    /// on `at_date`, rounding the birthday down.
    pub fn is_young_enough_rounding_down(birth_date: &Date, age: &Duration, at_date: &Date, site: Site) -> Result<bool, Error> {
        Ok(!is_old_enough_rounding_down(birth_date, age, at_date, site)?)
    }

    pub fn is_young_enough_rounding_up(birth_date: &Date, age: &Duration, at_date: &Date, site: Site) -> Result<bool, Error> {
        Ok(!is_old_enough_rounding_up(birth_date, age, at_date, site)?)
    }

}

pub mod duration {
    use std::cmp::Ordering;

    use crate::dates::Duration;
    use crate::default::Error;
    use crate::ops::{Compare, Site};

    /// The duration if it is positive, `0 day` otherwise. Fails, as in
    /// Catala, for a duration that mixes days with months or years.
    pub fn positive(d: &Duration, site: Site) -> Result<Duration, Error> {
        let zero = Duration::default();
        Ok(if d.compare(&zero, site)? == Ordering::Greater { *d } else { zero })
    }
}
