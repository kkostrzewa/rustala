//! The parts of Catala's standard library that Rustala supports: the
//! functions and enumerations of its `Date` and `Duration` modules
//! (`stdlib/date_en.catala_en` and `stdlib/duration_en.catala_en` in the
//! Catala repository), its `MonthYear` and `Period` modules with their
//! structures, the `sum` of each number type, and the `List` functions.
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

    /// Catala orders an enumeration's values by case, in declaration order.
    impl crate::ops::Compare for Month {
        fn compare(&self, other: &Self, _: Site) -> Result<std::cmp::Ordering, Error> {
            Ok(self.cmp(other))
        }
    }

    impl crate::ops::Compare for DayOfWeek {
        fn compare(&self, other: &Self, _: Site) -> Result<std::cmp::Ordering, Error> {
            Ok(self.cmp(other))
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

/// Catala's `MonthYear` module (`stdlib/monthyear_en.catala_en`): a month of
/// a given year.
pub mod monthyear {
    use num_bigint::BigInt;

    use super::date::{self, Month};
    use crate::dates::Date;
    use crate::default::Error;
    use crate::ops::{Equal, Site};
    use crate::Integer;

    /// Catala's `MonthYear.MonthYear`.
    #[derive(Clone, Debug, PartialEq)]
    pub struct MonthYear {
        pub year_number: Integer,
        pub month_name: Month,
    }

    /// Catala orders a structure field by field, in declaration order.
    impl crate::ops::Compare for MonthYear {
        fn compare(&self, other: &Self, site: Site) -> Result<std::cmp::Ordering, Error> {
            Ok(self.year_number.compare(&other.year_number, site)?.then(self.month_name.compare(&other.month_name, site)?))
        }
    }

    impl Equal for MonthYear {
        fn equal(&self, other: &Self, site: Site) -> Result<bool, Error> {
            Ok(self.year_number.equal(&other.year_number, site)? && self.month_name.equal(&other.month_name, site)?)
        }
    }

    /// The month and year of a date.
    pub fn from_date(d: &Date, site: Site) -> Result<MonthYear, Error> {
        Ok(MonthYear {
            year_number: BigInt::from(d.year()),
            month_name: date::integer_to_month(&BigInt::from(d.month()), site)?,
        })
    }

    pub fn first_day_of_month(m: &MonthYear, site: Site) -> Result<Date, Error> {
        let month = date::month_to_integer(&m.month_name, site)?;
        date::of_year_month_day(&m.year_number, &month, &BigInt::from(1), site)
    }

    pub fn last_day_of_month(m: &MonthYear, site: Site) -> Result<Date, Error> {
        Ok(first_day_of_month(m, site)?.last_day_of_month())
    }

    /// Whether `d` comes before the month.
    pub fn is_before_the_month(m: &MonthYear, d: &Date, site: Site) -> Result<bool, Error> {
        Ok(*d < first_day_of_month(m, site)?)
    }

    /// Whether `d` comes after the month.
    pub fn is_after_the_month(m: &MonthYear, d: &Date, site: Site) -> Result<bool, Error> {
        Ok(*d > last_day_of_month(m, site)?)
    }

    pub fn is_in_the_month(m: &MonthYear, d: &Date, site: Site) -> Result<bool, Error> {
        Ok(is_before_or_during_month(m, d, site)? && is_during_or_after_month(m, d, site)?)
    }

    pub fn is_before_or_during_month(m: &MonthYear, d: &Date, site: Site) -> Result<bool, Error> {
        Ok(*d <= last_day_of_month(m, site)?)
    }

    pub fn is_during_or_after_month(m: &MonthYear, d: &Date, site: Site) -> Result<bool, Error> {
        Ok(*d >= first_day_of_month(m, site)?)
    }
}

/// Catala's `Period` module (`stdlib/period_en.catala_en` and the OCaml
/// `period_internal.ml` behind it): periods of days, both ends included.
pub mod period {
    use num_bigint::BigInt;

    use super::date::{self, Month};
    use crate::dates::{Date, Duration};
    use crate::default::Error;
    use crate::ops::{Equal, Minus, Plus, Site};
    use crate::Integer;

    /// Catala's `Period.Period`: from `begin` to `end`, both included.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Period {
        pub begin: Date,
        pub end: Date,
    }

    /// Catala orders a structure field by field: `begin`, then `end`.
    impl crate::ops::Compare for Period {
        fn compare(&self, other: &Self, site: Site) -> Result<std::cmp::Ordering, Error> {
            Ok(self.begin.compare(&other.begin, site)?.then(self.end.compare(&other.end, site)?))
        }
    }

    impl Equal for Period {
        fn equal(&self, other: &Self, _: Site) -> Result<bool, Error> {
            Ok(self == other)
        }
    }

    fn one_day() -> Duration {
        Duration::new(0, 0, 1)
    }

    /// The whole month `pmonth` of year `pyear`.
    pub fn of_month_and_year(pmonth: &Month, pyear: &Integer, site: Site) -> Result<Period, Error> {
        let month = date::month_to_integer(pmonth, site)?;
        let begin = date::of_year_month_day(pyear, &month, &BigInt::from(1), site)?;
        Ok(Period { begin, end: begin.last_day_of_month() })
    }

    /// The whole year `pyear`.
    pub fn of_year(pyear: &Integer, site: Site) -> Result<Period, Error> {
        Ok(Period {
            begin: date::of_year_month_day(pyear, &BigInt::from(1), &BigInt::from(1), site)?,
            end: date::of_year_month_day(pyear, &BigInt::from(12), &BigInt::from(31), site)?,
        })
    }

    /// Whether the period ends no earlier than it begins.
    pub fn valid(p: &Period, _: Site) -> Result<bool, Error> {
        Ok(p.end >= p.begin)
    }

    /// The number of days in the period, as a duration: `1 day + end - begin`.
    pub fn duration(p: &Period, site: Site) -> Result<Duration, Error> {
        p.end.plus(&one_day(), site)?.minus(&p.begin, site)
    }

    /// Whether `p2` begins the day after `p1` ends.
    pub fn are_adjacent(p1: &Period, p2: &Period, site: Site) -> Result<bool, Error> {
        Ok(p1.end == p2.begin.minus(&one_day(), site)?)
    }

    /// The smallest period that covers both.
    pub fn join(p1: &Period, p2: &Period, _: Site) -> Result<Period, Error> {
        Ok(Period { begin: p1.begin.min(p2.begin), end: p1.end.max(p2.end) })
    }

    /// The days both periods have, if any.
    pub fn intersection(p1: &Period, p2: &Period, site: Site) -> Result<Option<Period>, Error> {
        let p = Period { begin: p1.begin.max(p2.begin), end: p1.end.min(p2.end) };
        Ok(if valid(&p, site)? { Some(p) } else { None })
    }

    pub fn overlaps(p1: &Period, p2: &Period, site: Site) -> Result<bool, Error> {
        Ok(intersection(p1, p2, site)?.is_some())
    }

    /// Whether `long` covers all of `short`.
    pub fn covers(long: &Period, short: &Period, _: Site) -> Result<bool, Error> {
        Ok(long.begin <= short.begin && short.end <= long.end)
    }

    pub fn is_contained(p: &Period, d: &Date, _: Site) -> Result<bool, Error> {
        Ok(p.begin <= *d && *d <= p.end)
    }

    pub fn is_before(p: &Period, d: &Date, _: Site) -> Result<bool, Error> {
        Ok(*d < p.begin)
    }

    pub fn is_after(p: &Period, d: &Date, _: Site) -> Result<bool, Error> {
        Ok(*d > p.end)
    }

    /// The first period of the list that contains `d`.
    pub fn find_period(l: &[Period], d: &Date, site: Site) -> Result<Option<Period>, Error> {
        for p in l {
            if is_contained(p, d, site)? {
                return Ok(Some(p.clone()));
            }
        }
        Ok(None)
    }

    /// The list sorted by the periods' beginnings, keeping the order of
    /// periods that begin the same day.
    pub fn sort_by_date<T: Clone>(l: &[(Period, T)], _: Site) -> Result<Vec<(Period, T)>, Error> {
        let mut sorted = l.to_vec();
        sorted.sort_by_key(|(p, _)| p.begin);
        Ok(sorted)
    }

    /// Splits the period at each change of `next(start)`, as Catala's
    /// `period_internal.ml` does: empty when the period is a single day or
    /// less, and the last piece ends on `stop`.
    fn split(
        mut start: Date,
        stop: Date,
        next: impl Fn(Date) -> Result<Date, Error>,
        site: Site,
    ) -> Result<Vec<Period>, Error> {
        let mut out = Vec::new();
        loop {
            let following = next(start)?;
            if following < stop {
                out.push(Period { begin: start, end: following.minus(&one_day(), site)? });
                start = following;
            } else {
                if start < stop {
                    out.push(Period { begin: start, end: stop });
                }
                return Ok(out);
            }
        }
    }

    /// The period cut at the beginning of each month.
    pub fn split_by_month(p: &Period, site: Site) -> Result<Vec<Period>, Error> {
        split(p.begin, p.end, |d| d.first_day_of_month().plus(&Duration::new(0, 1, 0), site), site)
    }

    /// The period cut at the beginning of each year that starts in
    /// `starting_month`.
    pub fn split_by_year(starting_month: &Month, p: &Period, site: Site) -> Result<Vec<Period>, Error> {
        let start_month = *starting_month as u8 + 1;
        let next = |d: Date| {
            let year = if d.month() < start_month { d.year() - 1 } else { d.year() };
            let first = Date::new(year, start_month, 1).expect("the first day of a month exists");
            first.plus(&Duration::new(1, 0, 0), site)
        };
        split(p.begin, p.end, next, site)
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

    /// The smaller of the two.
    pub fn min(a: &Integer, b: &Integer, _: Site) -> Result<Integer, Error> {
        Ok(if a > b { b.clone() } else { a.clone() })
    }

    /// The bigger of the two.
    pub fn max(a: &Integer, b: &Integer, _: Site) -> Result<Integer, Error> {
        Ok(if a > b { a.clone() } else { b.clone() })
    }

    /// `n`, capped at `max_value`.
    pub fn ceiling(n: &Integer, max_value: &Integer, site: Site) -> Result<Integer, Error> {
        min(n, max_value, site)
    }

    /// `n`, at least `min_value`.
    pub fn floor(n: &Integer, min_value: &Integer, site: Site) -> Result<Integer, Error> {
        max(n, min_value, site)
    }

    /// `n` if it is positive, `0` otherwise.
    pub fn positive(n: &Integer, site: Site) -> Result<Integer, Error> {
        floor(n, &Integer::from(0), site)
    }

    /// The sum of the list, `0` for an empty list.
    pub fn sum(l: &[Integer], site: Site) -> Result<Integer, Error> {
        crate::list::sum(l, Integer::from(0), site)
    }
}

/// `Decimal`, from `stdlib/decimal_en.catala_en`. Each function follows
/// Catala's definition, so the edge cases are Catala's.
pub mod decimal {
    use num_bigint::BigInt;
    use num_rational::BigRational;
    use num_traits::{Signed, ToPrimitive, Zero};

    use crate::default::Error;
    use crate::ops::{round, Site};
    use crate::{Decimal, Integer};

    fn dec(n: i64, d: i64) -> Decimal {
        Decimal(BigRational::new(BigInt::from(n), BigInt::from(d)))
    }

    /// The smaller of the two.
    pub fn min(a: &Decimal, b: &Decimal, _: Site) -> Result<Decimal, Error> {
        Ok(if a.0 > b.0 { b.clone() } else { a.clone() })
    }

    /// The bigger of the two.
    pub fn max(a: &Decimal, b: &Decimal, _: Site) -> Result<Decimal, Error> {
        Ok(if a.0 > b.0 { a.clone() } else { b.clone() })
    }

    /// `d`, capped at `max_value`.
    pub fn ceiling(d: &Decimal, max_value: &Decimal, site: Site) -> Result<Decimal, Error> {
        min(d, max_value, site)
    }

    /// `d`, at least `min_value`.
    pub fn floor(d: &Decimal, min_value: &Decimal, site: Site) -> Result<Decimal, Error> {
        max(d, min_value, site)
    }

    /// `d` if it is positive, `0.0` otherwise.
    pub fn positive(d: &Decimal, site: Site) -> Result<Decimal, Error> {
        floor(d, &dec(0, 1), site)
    }

    /// `d` without its decimal digits: `7.61` gives `7.0`, `-7.61` gives `-7.0`.
    pub fn truncate(d: &Decimal, _: Site) -> Result<Decimal, Error> {
        Ok(if d.0.is_zero() {
            dec(0, 1)
        } else if d.0.is_positive() {
            round(&Decimal(&d.0 - dec(1, 2).0))
        } else {
            round(&Decimal(&d.0 + dec(1, 2).0))
        })
    }

    /// The next integer up: `4.34` gives `5.0`, `-4.34` gives `-4.0`.
    pub fn round_by_excess(d: &Decimal, site: Site) -> Result<Decimal, Error> {
        Ok(if !d.0.is_negative() {
            if truncate(d, site)?.0 == d.0 {
                d.clone()
            } else {
                truncate(&Decimal(&d.0 + dec(1, 1).0), site)?
            }
        } else {
            round(&Decimal(&d.0 + dec(1, 2).0))
        })
    }

    /// The next integer down: `3.78` gives `3.0`, `-3.78` gives `-4.0`.
    pub fn round_by_default(d: &Decimal, site: Site) -> Result<Decimal, Error> {
        Ok(if d.0.is_positive() {
            truncate(d, site)?
        } else if truncate(d, site)?.0 == d.0 {
            d.clone()
        } else {
            truncate(&Decimal(&d.0 - dec(1, 1).0), site)?
        })
    }

    /// `d` rounded to `nth_decimal` digits after the point (before it when
    /// negative), halves away from zero, as Catala's `decimal_internal.ml`.
    pub fn round_to_decimal(d: &Decimal, nth_decimal: &Integer, site: Site) -> Result<Decimal, Error> {
        let n = nth_decimal.to_u32().or_else(|| (-nth_decimal).to_u32()).ok_or(Error::Overflow { file: site.file, line: site.line })?;
        let pow = BigRational::from_integer(BigInt::from(10).pow(n));
        Ok(if nth_decimal.is_zero() {
            round(d)
        } else if nth_decimal.is_positive() {
            Decimal(round(&Decimal(&d.0 * &pow)).0 / pow)
        } else {
            Decimal(round(&Decimal(&d.0 / &pow)).0 * pow)
        })
    }

    /// The sum of the list, `0.0` for an empty list.
    pub fn sum(l: &[Decimal], site: Site) -> Result<Decimal, Error> {
        crate::list::sum(l, Decimal::percent(0), site)
    }
}

/// `Money`, from `stdlib/money_en.catala_en`. Each function follows
/// Catala's definition, so the edge cases are Catala's.
pub mod money {
    use num_bigint::BigInt;
    use num_traits::{Signed, ToPrimitive, Zero};

    use crate::default::Error;
    use crate::ops::{round, Site};
    use crate::{Integer, Money};

    fn cents(c: i64) -> Money {
        Money::from_cents(c)
    }

    /// The smaller of the two.
    pub fn min(a: &Money, b: &Money, _: Site) -> Result<Money, Error> {
        Ok(if a.cents() > b.cents() { b.clone() } else { a.clone() })
    }

    /// The bigger of the two.
    pub fn max(a: &Money, b: &Money, _: Site) -> Result<Money, Error> {
        Ok(if a.cents() > b.cents() { a.clone() } else { b.clone() })
    }

    /// `m`, capped at `max_value`.
    pub fn ceiling(m: &Money, max_value: &Money, site: Site) -> Result<Money, Error> {
        min(m, max_value, site)
    }

    /// `m`, at least `min_value`.
    pub fn floor(m: &Money, min_value: &Money, site: Site) -> Result<Money, Error> {
        max(m, min_value, site)
    }

    /// `m` if it is positive, `$0` otherwise.
    pub fn positive(m: &Money, site: Site) -> Result<Money, Error> {
        floor(m, &cents(0), site)
    }

    /// `m` without its cents: `$7.61` gives `$7`, `-$7.61` gives `-$7`.
    pub fn truncate(m: &Money, _: Site) -> Result<Money, Error> {
        Ok(if m.cents().is_zero() {
            cents(0)
        } else if m.cents().is_positive() {
            round(&(m - &cents(50)))
        } else {
            round(&(m + &cents(50)))
        })
    }

    /// The next whole unit up: `$4.34` gives `$5`, `-$4.34` gives `-$4`.
    pub fn round_by_excess(m: &Money, _: Site) -> Result<Money, Error> {
        Ok(if !m.cents().is_negative() { round(&(m + &cents(49))) } else { round(&(m + &cents(50))) })
    }

    /// The next whole unit down: `$3.78` gives `$3`, `-$3.78` gives `-$4`.
    pub fn round_by_default(m: &Money, _: Site) -> Result<Money, Error> {
        Ok(if m.cents().is_positive() { round(&(m - &cents(50))) } else { round(&(m - &cents(49))) })
    }

    /// `m` rounded to `nth_decimal` digits after the point (before it when
    /// negative), as Catala's `money_internal.ml`: unchanged from 2 on, and
    /// for negative `nth_decimal` the cents are first divided, truncating,
    /// then rounded to a whole unit.
    pub fn round_to_decimal(m: &Money, nth_decimal: &Integer, site: Site) -> Result<Money, Error> {
        let n = nth_decimal.to_i64().ok_or(Error::Overflow { file: site.file, line: site.line })?;
        let money_round = |c: BigInt| round(&Money::from_cents(c)).cents().clone();
        let ten = BigInt::from(10);
        Ok(if n >= 2 {
            m.clone()
        } else if n == 1 {
            Money::from_cents(money_round(m.cents() * &ten) / &ten)
        } else {
            let exponent = u32::try_from(-n).map_err(|_| Error::Overflow { file: site.file, line: site.line })?;
            let pow = ten.pow(exponent);
            Money::from_cents(money_round(m.cents() / &pow) * pow)
        })
    }

    /// The sum of the list, `$0` for an empty list.
    pub fn sum(l: &[Money], site: Site) -> Result<Money, Error> {
        crate::list::sum(l, Money::from_cents(0), site)
    }

    /// How much `m` exceeds `reference`, `$0` if it does not.
    pub fn in_excess(m: &Money, reference: &Money, site: Site) -> Result<Money, Error> {
        max(&cents(0), &(m - reference), site)
    }

    /// How much `m` falls short of `reference`, `$0` if it does not.
    pub fn in_default(m: &Money, reference: &Money, site: Site) -> Result<Money, Error> {
        max(&cents(0), &(reference - m), site)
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
