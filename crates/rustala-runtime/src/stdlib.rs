//! The parts of Catala's standard library that Rustala supports: the
//! functions of its `Date` and `Duration` modules (`stdlib/date_en.catala_en`
//! and `stdlib/duration_en.catala_en` in the Catala repository) that need no
//! named months, the `sum` of each number type, and the `List` functions
//! that need no `optional`.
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

    pub fn min(a: &Integer, b: &Integer, _: Site) -> Result<Integer, Error> {
        Ok(if a <= b { a } else { b }.clone())
    }

    pub fn max(a: &Integer, b: &Integer, _: Site) -> Result<Integer, Error> {
        Ok(if a >= b { a } else { b }.clone())
    }

    /// `n`, capped at `max_value`.
    pub fn ceiling(n: &Integer, max_value: &Integer, site: Site) -> Result<Integer, Error> {
        min(n, max_value, site)
    }

    /// `n`, never below `min_value`.
    pub fn floor(n: &Integer, min_value: &Integer, site: Site) -> Result<Integer, Error> {
        max(n, min_value, site)
    }

    /// `n` if it is positive, `0` otherwise.
    pub fn positive(n: &Integer, site: Site) -> Result<Integer, Error> {
        floor(n, &Integer::from(0), site)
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

    fn of(units: i64, hundredths: i64) -> Decimal {
        Decimal(num_rational::BigRational::new((units * 100 + hundredths).into(), 100.into()))
    }

    fn round(d: &Decimal) -> Decimal {
        crate::ops::round(d)
    }

    pub fn min(a: &Decimal, b: &Decimal, _: Site) -> Result<Decimal, Error> {
        Ok(if a > b { b } else { a }.clone())
    }

    pub fn max(a: &Decimal, b: &Decimal, _: Site) -> Result<Decimal, Error> {
        Ok(if a > b { a } else { b }.clone())
    }

    /// `d`, capped at `max_value`.
    pub fn ceiling(d: &Decimal, max_value: &Decimal, site: Site) -> Result<Decimal, Error> {
        min(d, max_value, site)
    }

    /// `d`, never below `min_value`.
    pub fn floor(d: &Decimal, min_value: &Decimal, site: Site) -> Result<Decimal, Error> {
        max(d, min_value, site)
    }

    /// `d` if it is positive, `0.0` otherwise.
    pub fn positive(d: &Decimal, site: Site) -> Result<Decimal, Error> {
        floor(d, &of(0, 0), site)
    }

    /// `d` without its decimal digits, as Catala defines it:
    /// `round of (d - 0.5)` for a positive `d`.
    pub fn truncate(d: &Decimal, _: Site) -> Result<Decimal, Error> {
        let zero = of(0, 0);
        Ok(if *d == zero {
            zero
        } else if *d > zero {
            round(&Decimal(&d.0 - of(0, 50).0))
        } else {
            round(&Decimal(&d.0 + of(0, 50).0))
        })
    }

    /// The next integer up, or `d` itself if it is whole.
    pub fn round_by_excess(d: &Decimal, site: Site) -> Result<Decimal, Error> {
        if *d >= of(0, 0) {
            if truncate(d, site)? == *d {
                Ok(d.clone())
            } else {
                truncate(&Decimal(&d.0 + of(1, 0).0), site)
            }
        } else {
            Ok(round(&Decimal(&d.0 + of(0, 50).0)))
        }
    }

    /// The next integer down, or `d` itself if it is whole.
    pub fn round_by_default(d: &Decimal, site: Site) -> Result<Decimal, Error> {
        if *d > of(0, 0) {
            truncate(d, site)
        } else if truncate(d, site)? == *d {
            Ok(d.clone())
        } else {
            truncate(&Decimal(&d.0 - of(1, 0).0), site)
        }
    }

    /// `d` rounded to `nth_decimal` digits after the point, halves away from
    /// zero; a negative `nth_decimal` rounds to tens, hundreds...
    pub fn round_to_decimal(d: &Decimal, nth_decimal: &crate::Integer, site: Site) -> Result<Decimal, Error> {
        use num_traits::{Signed, ToPrimitive};
        let n = nth_decimal.abs().to_u32().ok_or(Error::Overflow { file: site.file, line: site.line })?;
        let pow = num_rational::BigRational::from_integer(num_bigint::BigInt::from(10).pow(n));
        Ok(if nth_decimal.is_negative() {
            Decimal(round(&Decimal(&d.0 / &pow)).0 * pow)
        } else {
            Decimal(round(&Decimal(&d.0 * &pow)).0 / pow)
        })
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

    fn cents(c: i64) -> Money {
        Money::from_cents(c)
    }

    fn plus(m: &Money, c: i64) -> Money {
        Money::from_cents(m.cents() + c)
    }

    fn round(m: &Money) -> Money {
        crate::ops::round(m)
    }

    pub fn min(a: &Money, b: &Money, _: Site) -> Result<Money, Error> {
        Ok(if a > b { b } else { a }.clone())
    }

    pub fn max(a: &Money, b: &Money, _: Site) -> Result<Money, Error> {
        Ok(if a > b { a } else { b }.clone())
    }

    /// `m`, capped at `max_value`.
    pub fn ceiling(m: &Money, max_value: &Money, site: Site) -> Result<Money, Error> {
        min(m, max_value, site)
    }

    /// `m`, never below `min_value`.
    pub fn floor(m: &Money, min_value: &Money, site: Site) -> Result<Money, Error> {
        max(m, min_value, site)
    }

    /// `m` if it is positive, `$0` otherwise.
    pub fn positive(m: &Money, site: Site) -> Result<Money, Error> {
        floor(m, &cents(0), site)
    }

    /// `m` without its cents, as Catala defines it: `round of (m - $0.5)`
    /// for a positive `m`.
    pub fn truncate(m: &Money, _: Site) -> Result<Money, Error> {
        Ok(if *m == cents(0) {
            cents(0)
        } else if *m > cents(0) {
            round(&plus(m, -50))
        } else {
            round(&plus(m, 50))
        })
    }

    /// The next whole unit up: `round of (m + $0.49)` for a positive `m`.
    pub fn round_by_excess(m: &Money, _: Site) -> Result<Money, Error> {
        Ok(if *m >= cents(0) { round(&plus(m, 49)) } else { round(&plus(m, 50)) })
    }

    /// The next whole unit down: `round of (m - $0.5)` for a positive `m`.
    pub fn round_by_default(m: &Money, _: Site) -> Result<Money, Error> {
        Ok(if *m > cents(0) { round(&plus(m, -50)) } else { round(&plus(m, -49)) })
    }

    /// `m` rounded to `nth_decimal` digits after the point (at most 2), as
    /// Catala's runtime does it: for a negative `nth_decimal`, the cents are
    /// first divided by `10^-nth_decimal`, truncating, then rounded.
    pub fn round_to_decimal(m: &Money, nth_decimal: &crate::Integer, site: Site) -> Result<Money, Error> {
        use num_traits::ToPrimitive;
        let n = nth_decimal.to_i64().ok_or(Error::Overflow { file: site.file, line: site.line })?;
        let ten = num_bigint::BigInt::from(10);
        Ok(if n >= 2 {
            m.clone()
        } else if n == 1 {
            Money::from_cents(round(&Money::from_cents(m.cents() * &ten)).cents() / &ten)
        } else {
            let pow = ten.pow((-n).to_u32().ok_or(Error::Overflow { file: site.file, line: site.line })?);
            Money::from_cents(round(&Money::from_cents(m.cents() / &pow)).cents() * pow)
        })
    }

    /// How much `m` exceeds `reference`, or `$0`.
    pub fn in_excess(m: &Money, reference: &Money, site: Site) -> Result<Money, Error> {
        max(&cents(0), &Money::from_cents(m.cents() - reference.cents()), site)
    }

    /// How much `m` falls short of `reference`, or `$0`.
    pub fn in_default(m: &Money, reference: &Money, site: Site) -> Result<Money, Error> {
        max(&cents(0), &Money::from_cents(reference.cents() - m.cents()), site)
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
