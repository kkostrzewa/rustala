// Hand-written Rust for the external module `logarithme`, from
// crates/rustala/tests/example_dotation_globale_fonctionnement.rs.
// Hand-written in Rust after catala-examples'
// dotation_globale_fonctionnement/ocaml/logarithme.ml: the base-10
// logarithm by Taylor series in exact rationals, as there.
use rustala::runtime::ops::{add, decimal_of, div, mul, sub, Compare, Site};
use rustala::runtime::Rounding;
use rustala::{Decimal, Error, Integer};

fn site() -> Site {
    Site::new(Rounding::Abort, file!(), line!())
}

fn int(n: i64) -> Decimal {
    decimal_of(&Integer::from(n))
}

const NUMBER_OF_TAYLOR_SERIES_TERMS: i64 = 500;

fn ln_approx_between_1_and_2(x: &Decimal) -> Result<Decimal, Error> {
    let mut acc = int(0);
    let mut power_acc = int(1);
    let x_minus_one = sub(x, &int(1), site())?;
    for k in 1..=NUMBER_OF_TAYLOR_SERIES_TERMS {
        power_acc = mul(&power_acc, &x_minus_one, site())?;
        let new_term = div(&power_acc, &int(k), site())?;
        acc = if k % 2 == 0 { sub(&acc, &new_term, site())? } else { add(&acc, &new_term, site())? };
    }
    Ok(acc)
}

fn ln_approx(x: &Decimal) -> Result<Decimal, Error> {
    let mut small_x = x.clone();
    let mut log_2_of_x = 0;
    while small_x.compare(&int(2), site())?.is_ge() {
        small_x = div(&small_x, &int(2), site())?;
        log_2_of_x += 1;
    }
    let ln_2: Decimal = "0.693147180559945309417232121458176568075500134360255254120680009493393621969694715605863326996418687"
        .parse()
        .unwrap();
    add(&mul(&int(log_2_of_x), &ln_2, site())?, &ln_approx_between_1_and_2(&small_x)?, site())
}

#[allow(non_snake_case)]
pub fn base_10_précision_cent_millionième(x: Decimal) -> Result<Decimal, Error> {
    if x.compare(&int(1), site())?.is_lt() {
        return Err(Error::AssertionFailed {
            message: Some("La fonction de logarithme n'accepte que des valeurs supérieures à 1."),
            file: file!(),
            line: line!(),
        });
    }
    div(&ln_approx(&x)?, &ln_approx(&int(10))?, site())
}
