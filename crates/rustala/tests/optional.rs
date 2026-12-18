//! `optional of T` is Rust's `Option<T>`: `Absent` is `None`, `Present
//! content x` is `Some(x)`.
use rustala::*;

rustala! {
    declaration structure Person:
      data name content integer
      data income content money

    declaration scope Richest:
      input people content list of Person
      output first_rich content optional of Person
      output income content money

    scope Richest:
      definition first_rich equals content of p among people such that p.income >= $1,000
      definition income equals
        match first_rich with pattern
        -- Present content p : p.income
        -- Absent : $0
}

#[test]
fn present_is_some() {
    let people = vec![
        Person { name: 1.into(), income: Money::from_units(10) },
        Person { name: 2.into(), income: Money::from_units(2000) },
        Person { name: 3.into(), income: Money::from_units(3000) },
    ];
    let out = richest(&RichestIn { people }).unwrap();
    assert_eq!(out.first_rich.map(|p| p.name), Some(2.into()));
    assert_eq!(out.income, Money::from_units(2000));
}

#[test]
fn absent_is_none() {
    let out = richest(&RichestIn { people: vec![] }).unwrap();
    assert!(out.first_rich.is_none());
    assert_eq!(out.income, Money::from_units(0));
}
