// Hand-written Rust for the external module `prorata_external`, from
// crates/rustala/tests/catala_modules.rs.
use rustala::runtime::ops::{add, div, mul, sub, Site};
use rustala::runtime::Rounding;
use rustala::{Error, Money};

fn site() -> Site {
    Site::new(Rounding::Abort, file!(), line!())
}

fn total(weights: &[Money]) -> Result<Money, Error> {
    weights.iter().try_fold(Money::from_cents(0), |acc, w| add(&acc, w, site()))
}

pub fn prorata(amount: Money, weights: Vec<Money>) -> Result<Vec<Money>, Error> {
    let w_total = total(&weights)?;
    let mut rem = amount.clone();
    let mut out = Vec::new();
    for w in &weights {
        let r = mul(&amount, &div(w, &w_total, site())?, site())?;
        rem = sub(&rem, &r, site())?;
        out.push(r);
    }
    if let Some(last) = out.last_mut() {
        *last = add(last, &rem, site())?;
    }
    Ok(out)
}

pub fn prorata2(amount: Money, weights: Vec<Money>) -> Result<Vec<Money>, Error> {
    let (mut rem_amount, mut rem_weights) = (amount, total(&weights)?);
    let mut out = Vec::new();
    for w in &weights {
        let r = mul(&rem_amount, &div(w, &rem_weights, site())?, site())?;
        rem_amount = sub(&rem_amount, &r, site())?;
        rem_weights = sub(&rem_weights, w, site())?;
        out.push(r);
    }
    Ok(out)
}
