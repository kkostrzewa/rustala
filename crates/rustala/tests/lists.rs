//! Lists beyond Catala's tests.

use rustala::runtime::Error;
use rustala::{rustala, Integer, Money};

fn ints(values: &[i64]) -> Vec<Integer> {
    values.iter().map(|&v| v.into()).collect()
}

mod operations {
    use super::*;
    rustala! {
      declaration structure Person:
        data name content integer
        data age content integer
        data income content money

      declaration scope S:
        input people content list of Person
        output by_age content list of Person
        output by_age_then_income_down content list of Person
        output oldest content Person
        output total content money
        output has_ten content boolean
        output all_adults content boolean
        output first_ages content list of integer
        output ages_of_rich content list of integer
        output sides content list of integer

      scope S:
        definition by_age equals sort all p among people in increasing order of p.age
        definition by_age_then_income_down equals
          sort all p among people in increasing order of p.age and then -p.income
        definition oldest equals content of p among people such that p.age is maximum
        definition total equals Money.sum of map each p among people to p.income
        definition has_ten equals (map each p among people to p.name) contains 10
        definition all_adults equals for all p among people we have p.age >= 18
        definition first_ages equals
          map each p among (sort all p among people in decreasing order of p.age) to p.age
        definition ages_of_rich equals
          map each p among people such that p.income > $100 to p.age
        definition sides equals
          map each (a, b, c) among ([1; 2], [10; 20], [100; 200]) to a + b + c
    }

    fn person(name: i64, age: i64, income: i64) -> Person {
        Person { name: name.into(), age: age.into(), income: Money::from_units(income) }
    }

    #[test]
    fn on_people() {
        let people = vec![person(1, 30, 50), person(2, 20, 200), person(3, 30, 300), person(10, 20, 10)];
        let out = s(&SIn { people: people.clone() }).unwrap();
        let names = |ps: &[Person]| ps.iter().map(|p| p.name.clone()).collect::<Vec<_>>();
        // A stable sort: equal ages keep their order.
        assert_eq!(names(&out.by_age), ints(&[2, 10, 1, 3]));
        assert_eq!(names(&out.by_age_then_income_down), ints(&[2, 10, 3, 1]));
        // Among equal maxima, the last one wins, as in Catala.
        assert_eq!(out.oldest.name, 3.into());
        assert_eq!(out.total, Money::from_units(560));
        assert!(out.has_ten);
        assert!(out.all_adults);
        assert_eq!(out.first_ages, ints(&[30, 30, 20, 20]));
        assert_eq!(out.ages_of_rich, ints(&[20, 30]));
        assert_eq!(out.sides, ints(&[111, 222]));
    }

    #[test]
    fn empty() {
        let err = s(&SIn { people: vec![] }).unwrap_err();
        assert!(matches!(err, Error::ListEmpty { .. }), "{err:?}");
    }
}

/// `exists` and `for all` stop at the first element that decides them;
/// `map` evaluates every element.
mod short_circuit {
    use super::*;
    rustala! {
      declaration scope S:
        input l content list of integer
        output found content boolean
        output all_small content boolean
        output inverses content list of decimal

      scope S:
        definition found equals exists x among l such that 1 / x > 0.4
        definition all_small equals for all x among l we have 1 / x < 0.4
        definition inverses equals map each x among l to 1 / x
    }

    #[test]
    fn errors() {
        let err = s(&SIn { l: ints(&[2, 0]) }).unwrap_err();
        // `found` is true at 2, and `all_small` false at 2, but `inverses` divides by 0.
        assert!(matches!(err, Error::DivisionByZero { .. }), "{err:?}");
    }
}

mod durations {
    use super::*;
    rustala! {
      declaration scope S:
        output d content duration
        output e content duration

      scope S:
        definition d equals Duration.sum of [1 day; 2 day; 3 day]
        definition e equals sum duration of []
    }

    #[test]
    fn sums() {
        let out = s(&SIn {}).unwrap();
        assert_eq!((out.d, out.e), (rustala::Duration::new(0, 0, 6), rustala::Duration::new(0, 0, 0)));
    }
}
