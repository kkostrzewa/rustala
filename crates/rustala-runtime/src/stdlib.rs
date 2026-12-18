//! The parts of Catala's standard library that Rustala supports: the
//! functions and enumerations of its `Date` and `Duration` modules
//! (`stdlib/date_en.catala_en` and `stdlib/duration_en.catala_en` in the
//! Catala repository), the `sum` of each number type, and the `List`
//! functions that need no `optional`.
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

    /// Catala's `Date.Month`.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub enum Month {
        January,
        February,
        March,
        April,
        May,
        June,
        July,
        August,
        September,
        October,
        November,
        December,
    }

    const MONTHS: [Month; 12] = [
        Month::January,
        Month::February,
        Month::March,
        Month::April,
        Month::May,
        Month::June,
        Month::July,
        Month::August,
        Month::September,
        Month::October,
        Month::November,
        Month::December,
    ];

    /// Catala's `Date.Day_of_week`.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub enum DayOfWeek {
        Monday,
        Tuesday,
        Wednesday,
        Thursday,
        Friday,
        Saturday,
        Sunday,
    }

    const DAYS: [DayOfWeek; 7] = [
        DayOfWeek::Monday,
        DayOfWeek::Tuesday,
        DayOfWeek::Wednesday,
        DayOfWeek::Thursday,
        DayOfWeek::Friday,
        DayOfWeek::Saturday,
        DayOfWeek::Sunday,
    ];

    impl std::fmt::Display for Month {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{self:?}")
        }
    }

    impl std::fmt::Display for DayOfWeek {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{self:?}")
        }
    }

    impl crate::ops::Equal for Month {
        fn equal(&self, other: &Self, _: Site) -> Result<bool, Error> {
            Ok(self == other)
        }
    }

    impl crate::ops::Equal for DayOfWeek {
        fn equal(&self, other: &Self, _: Site) -> Result<bool, Error> {
            Ok(self == other)
        }
    }

    /// The number of a month, from 1 for January to 12 for December.
    pub fn month_to_integer(m: &Month, _: Site) -> Result<Integer, Error> {
        Ok(BigInt::from(*m as u8 + 1))
    }

    /// The month of a number from 1 to 12. Fails otherwise, with the error
    /// Catala raises: the invalid date `|-1-1-1|`.
    pub fn integer_to_month(i: &Integer, site: Site) -> Result<Month, Error> {
        match i.to_usize() {
            Some(n @ 1..=12) => Ok(MONTHS[n - 1]),
            _ => {
                let minus_one = BigInt::from(-1);
                Err(Error::InvalidDate {
                    year: minus_one.clone(),
                    month: minus_one.clone(),
                    day: minus_one,
                    file: site.file,
                    line: site.line,
                })
            }
        }
    }

    /// The day of the week of a date.
    pub fn day_of_week(d: &Date, _: Site) -> Result<DayOfWeek, Error> {
        Ok(DAYS[d.weekday() as usize])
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

    /// The sum of the list, `0 day` for an empty list.
    pub fn sum(l: &[Duration], site: Site) -> Result<Duration, Error> {
        crate::list::sum(l, Duration::default(), site)
    }
}

/// `Integer.sum`, from `stdlib/integer_en.catala_en`.
pub mod integer {
    use crate::default::Error;
    use crate::ops::Site;
    use crate::Integer;

    /// The sum of the list, `0` for an empty list.
    pub fn sum(l: &[Integer], site: Site) -> Result<Integer, Error> {
        crate::list::sum(l, Integer::from(0), site)
    }
}

/// `Decimal.sum`, from `stdlib/decimal_en.catala_en`.
pub mod decimal {
    use crate::default::Error;
    use crate::ops::Site;
    use crate::Decimal;

    /// The sum of the list, `0.0` for an empty list.
    pub fn sum(l: &[Decimal], site: Site) -> Result<Decimal, Error> {
        crate::list::sum(l, Decimal::percent(0), site)
    }
}

/// `Money.sum`, from `stdlib/money_en.catala_en`.
pub mod money {
    use crate::default::Error;
    use crate::ops::Site;
    use crate::Money;

    /// The sum of the list, `$0` for an empty list.
    pub fn sum(l: &[Money], site: Site) -> Result<Money, Error> {
        crate::list::sum(l, Money::from_cents(0), site)
    }
}

/// The functions of Catala's `List` module (`stdlib/list_en.catala_en`).
pub mod list {
    use num_bigint::BigInt;
    use num_traits::ToPrimitive;

    use crate::default::Error;
    use crate::ops::Site;
    use crate::Integer;

    /// The integers from `begin` to `end`, both included; empty if `end < begin`.
    pub fn sequence(begin: &Integer, end: &Integer, _: Site) -> Result<Vec<Integer>, Error> {
        let mut out = Vec::new();
        let mut i = begin.clone();
        while &i <= end {
            out.push(i.clone());
            i += 1;
        }
        Ok(out)
    }

    /// The list without its element at `index` (from 1); unchanged if the
    /// index is outside the list.
    pub fn remove_nth_element<T: Clone>(l: &[T], index: &Integer, _: Site) -> Result<Vec<T>, Error> {
        let mut out = l.to_vec();
        if let Some(i) = index.to_usize().filter(|i| (1..=l.len()).contains(i)) {
            out.remove(i - 1);
        }
        Ok(out)
    }

    /// The list without its first element; an empty list is unchanged.
    pub fn remove_first_element<T: Clone>(l: &[T], site: Site) -> Result<Vec<T>, Error> {
        remove_nth_element(l, &BigInt::from(1), site)
    }

    /// The list without its last element; an empty list is unchanged.
    pub fn remove_last_element<T: Clone>(l: &[T], site: Site) -> Result<Vec<T>, Error> {
        remove_nth_element(l, &BigInt::from(l.len()), site)
    }

    /// The element at `index` (from 1), or `None` outside the list.
    pub fn nth_element<T: Clone>(l: &[T], index: &Integer, _: Site) -> Result<Option<T>, Error> {
        Ok(index.to_usize().filter(|i| (1..=l.len()).contains(i)).map(|i| l[i - 1].clone()))
    }

    /// The first element, or `None` for an empty list.
    pub fn first_element<T: Clone>(l: &[T], _: Site) -> Result<Option<T>, Error> {
        Ok(l.first().cloned())
    }

    /// The last element, or `None` for an empty list.
    pub fn last_element<T: Clone>(l: &[T], _: Site) -> Result<Option<T>, Error> {
        Ok(l.last().cloned())
    }

    /// The list in reverse order.
    pub fn reverse<T: Clone>(l: &[T], _: Site) -> Result<Vec<T>, Error> {
        Ok(l.iter().rev().cloned().collect())
    }
}
