//! Catala's value types: `integer`, `decimal` and `money`.
//!
//! Dates and durations are not implemented yet. Catala's month arithmetic has
//! explicit rounding modes; copy them from the Catala reference, not from here.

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

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_integer() {
            write!(f, "{}", self.0.numer())
        } else {
            write!(f, "{}/{}", self.0.numer(), self.0.denom())
        }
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

/// `money * decimal`, rounded to the cent, halves away from zero.
///
/// TODO: check this rounding rule against the Catala reference before relying on it.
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
    fn parses_decimals() {
        assert_eq!("0.3".parse::<Decimal>().unwrap(), Decimal::percent(30));
        assert_eq!("-1.25".parse::<Decimal>().unwrap(), Decimal(BigRational::new((-5).into(), 4.into())));
    }
}
