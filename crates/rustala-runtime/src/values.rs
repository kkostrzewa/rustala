//! Catala's value types: `integer`, `decimal` and `money`. Dates and
//! durations are in [`crate::dates`].

use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};
use std::str::FromStr;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Signed, Zero};

/// Catala `integer`: arbitrary precision.
pub type Integer = BigInt;

/// Catala `decimal`: an exact rational number.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Decimal(pub BigRational);

impl Decimal {
    /// `30%` is `Decimal::percent(30)`.
    pub fn percent(p: impl Into<BigInt>) -> Self {
        Decimal(BigRational::new(p.into(), BigInt::from(100)))
    }
}

impl FromStr for Decimal {
    type Err = String;

    /// Parses `12`, `-0.5` or `12.345`.
    fn from_str(s: &str) -> Result<Self, String> {
        let (negative, digits) = match s.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, s),
        };
        let (whole, frac) = digits.split_once('.').unwrap_or((digits, ""));
        let all: String = format!("{whole}{frac}");
        let numerator: BigInt = all.parse().map_err(|_| format!("not a decimal: {s}"))?;
        let denominator = BigInt::from(10).pow(frac.len() as u32);
        let value = BigRational::new(numerator, denominator);
        Ok(Decimal(if negative { -value } else { value }))
    }
}

/// Digits printed after the decimal point, not counting leading zeros, as
/// Catala's `test-scope` prints decimals.
const DECIMAL_DIGITS: usize = 6;

impl fmt::Display for Decimal {
    /// Formats as Catala does: `4.0`, `0.25`, `-1.5`, and at most 6 digits
    /// after the leading zeros of the fractional part, with `…` when the
    /// number goes on: `0.142857…` for 1/7. (Catala also groups the
    /// fractional digits in threes, `0.142,857…`; Rustala does not.)
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0.is_negative() { "-" } else { "" };
        let abs = self.0.abs();
        let (numer, denom) = (abs.numer(), abs.denom());
        let whole = numer / denom;
        let mut rest = numer % denom;
        if rest.is_zero() {
            return write!(f, "{sign}{whole}.0");
        }
        let mut digits = String::new();
        let mut significant = 0;
        while !rest.is_zero() && significant < DECIMAL_DIGITS {
            rest *= 10;
            let digit = &rest / denom;
            rest = &rest % denom;
            if significant > 0 || !digit.is_zero() {
                significant += 1;
            }
            digits.push_str(&digit.to_string());
        }
        let more = if rest.is_zero() { "" } else { "…" };
        write!(f, "{sign}{whole}.{digits}{more}")
    }
}

/// Catala `money`: a whole number of cents.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money {
    cents: BigInt,
}

impl Money {
    pub fn from_cents(cents: impl Into<BigInt>) -> Self {
        Money { cents: cents.into() }
    }

    pub fn from_units(units: impl Into<BigInt>) -> Self {
        Money { cents: units.into() * 100 }
    }

    pub fn cents(&self) -> &BigInt {
        &self.cents
    }
}

impl FromStr for Money {
    type Err = String;

    /// Parses Catala money literals: `$20,000`, `$20,000.5`, `$1.25`.
    fn from_str(s: &str) -> Result<Self, String> {
        let body = s.trim().strip_prefix('$').ok_or_else(|| format!("money must start with $: {s}"))?;
        let body: String = body.chars().filter(|c| *c != ',').collect();
        let (whole, frac) = body.split_once('.').unwrap_or((&body, ""));
        if frac.len() > 2 {
            return Err(format!("money has at most 2 decimal places: {s}"));
        }
        let whole: BigInt = whole.parse().map_err(|_| format!("not money: {s}"))?;
        let frac: BigInt = if frac.is_empty() {
            BigInt::zero()
        } else {
            format!("{frac:0<2}").parse().map_err(|_| format!("not money: {s}"))?
        };
        Ok(Money::from_cents(whole * 100 + frac))
    }
}

impl fmt::Display for Money {
    /// Formats as `$12,345.67`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.cents.is_negative() { "-" } else { "" };
        let abs = self.cents.abs();
        let units = (&abs / 100u32).to_string();
        let cents = &abs % 100u32;
        let mut grouped = String::new();
        for (i, c) in units.chars().enumerate() {
            if i > 0 && (units.len() - i).is_multiple_of(3) {
                grouped.push(',');
            }
            grouped.push(c);
        }
        write!(f, "{sign}${grouped}.{cents:0>2}")
    }
}

impl Add for &Money {
    type Output = Money;
    fn add(self, rhs: &Money) -> Money {
        Money::from_cents(&self.cents + &rhs.cents)
    }
}

impl Sub for &Money {
    type Output = Money;
    fn sub(self, rhs: &Money) -> Money {
        Money::from_cents(&self.cents - &rhs.cents)
    }
}

impl Neg for &Money {
    type Output = Money;
    fn neg(self) -> Money {
        Money::from_cents(-&self.cents)
    }
}

/// `money * decimal`, rounded to the cent, halves away from zero, as
/// Catala's runtime does (`round` in `runtimes/ocaml/catala_runtime.ml`).
impl Mul<&Decimal> for &Money {
    type Output = Money;
    fn mul(self, rhs: &Decimal) -> Money {
        let exact = BigRational::from_integer(self.cents.clone()) * &rhs.0;
        Money::from_cents(exact.round().to_integer())
    }
}

impl Mul<&Money> for &Decimal {
    type Output = Money;
    fn mul(self, rhs: &Money) -> Money {
        rhs * self
    }
}

macro_rules! decimal_op {
    ($trait:ident, $method:ident, $op:tt) => {
        impl $trait for &Decimal {
            type Output = Decimal;
            fn $method(self, rhs: &Decimal) -> Decimal {
                Decimal(&self.0 $op &rhs.0)
            }
        }
    };
}

decimal_op!(Add, add, +);
decimal_op!(Sub, sub, -);
decimal_op!(Mul, mul, *);

/// Panics on a zero divisor. Code from `rustala!` calls [`crate::ops::div`]
/// instead, which returns `Error::DivisionByZero`.
impl Div for &Decimal {
    type Output = Decimal;
    fn div(self, rhs: &Decimal) -> Decimal {
        Decimal(&self.0 / &rhs.0)
    }
}

impl Neg for &Decimal {
    type Output = Decimal;
    fn neg(self) -> Decimal {
        Decimal(-&self.0)
    }
}

/// `money / money` is a decimal.
///
/// Panics on a zero divisor. Code from `rustala!` calls [`crate::ops::div`]
/// instead, which returns `Error::DivisionByZero`.
impl Div for &Money {
    type Output = Decimal;
    fn div(self, rhs: &Money) -> Decimal {
        Decimal(BigRational::new(self.cents.clone(), rhs.cents.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_prints_money() {
        let m: Money = "$20,000.5".parse().unwrap();
        assert_eq!(m, Money::from_cents(2_000_050));
        assert_eq!(m.to_string(), "$20,000.50");
        assert_eq!(Money::from_cents(-5).to_string(), "-$0.05");
    }

    #[test]
    fn money_times_decimal_rounds_half_away_from_zero() {
        let half = Decimal::percent(50);
        assert_eq!(&Money::from_cents(1) * &half, Money::from_cents(1));
        assert_eq!(&Money::from_cents(-1) * &half, Money::from_cents(-1));
        assert_eq!(&Money::from_cents(10001) * &Decimal::percent(30), Money::from_cents(3000));
    }

    #[test]
    fn prints_decimals_as_catala() {
        let d = |s: &str| s.parse::<Decimal>().unwrap().to_string();
        assert_eq!(d("4"), "4.0");
        assert_eq!(d("-1.25"), "-1.25");
        assert_eq!(d("84.648665"), "84.648665");
        assert_eq!(d("0.005"), "0.005");
        assert_eq!(Decimal(BigRational::new(1.into(), 7.into())).to_string(), "0.142857…");
        assert_eq!(Decimal(BigRational::new((-1).into(), 300.into())).to_string(), "-0.00333333…");
    }

    #[test]
    fn parses_decimals() {
        assert_eq!("0.3".parse::<Decimal>().unwrap(), Decimal::percent(30));
        assert_eq!("-1.25".parse::<Decimal>().unwrap(), Decimal(BigRational::new((-5).into(), 4.into())));
    }
}

/// Catala `code_location`: where in the source a call is written. A
/// parameter marked `#[implicit_position_argument]` receives the position of
/// each call, which the caller does not write.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CodeLocation {
    pub file: &'static str,
    pub start_line: u32,
    /// From 1, as Catala counts.
    pub start_column: u32,
    pub end_line: u32,
    /// The column just after the last character.
    pub end_column: u32,
}

impl CodeLocation {
    /// The position of a name `length` characters long, on one line.
    pub fn of_name(file: &'static str, line: u32, column: u32, length: u32) -> Self {
        CodeLocation { file, start_line: line, start_column: column, end_line: line, end_column: column + length }
    }
}

/// As Catala prints it: `file:line.start-end`, or
/// `file:line.start-endline-end` over several lines.
impl fmt::Display for CodeLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.start_line == self.end_line {
            write!(f, "{}:{}.{}-{}", self.file, self.start_line, self.start_column, self.end_column)
        } else {
            write!(f, "{}:{}.{}-{}-{}", self.file, self.start_line, self.start_column, self.end_line, self.end_column)
        }
    }
}

impl crate::ops::Equal for CodeLocation {
    fn equal(&self, other: &Self, _: crate::ops::Site) -> Result<bool, crate::Error> {
        Ok(self == other)
    }
}
