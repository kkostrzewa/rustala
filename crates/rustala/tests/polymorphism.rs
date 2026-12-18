//! Polymorphic top-level definitions (`anything of type t`) beyond Catala's tests.

use rustala::{rustala, Integer, Money};

mod generic {
    use super::*;
    rustala! {
      declaration structure Person:
        data name content integer
        data income content money

      declaration enumeration Answer:
        -- Yes
        -- No content integer

      declaration last content anything of type t
        depends on l content list of anything of type t, default content anything of type t
        equals if number of l = 0 then default
          // among equal minima, content of gives the last
          else (content of x among l such that 0 is minimum)

      declaration swap content (anything of type b, anything of type a)
        depends on p content (anything of type a, anything of type b)
        equals (p.2, p.1)

      declaration keep content list of anything of type t
        depends on l content list of (boolean, anything of type t)
        equals map each (k, x) among l such that k to x

      declaration last_kept content anything of type t
        depends on l content list of (boolean, anything of type t), default content anything of type t
        equals last of ((keep of l), default)

      declaration scope S:
        input people content list of Person
        output richest content Person
        output swapped content (money, integer)
        output answer content Answer
        output kept content list of integer
        output picked content integer depends on i content integer

      scope S:
        definition richest equals
          last of (sort all p among people in increasing order of p.income,
                    Person { -- name: 0 -- income: $0 })
        definition swapped equals swap of (1, $2)
        definition answer equals last_kept of ([(false, Yes); (true, No content 3)], Yes)
        definition kept equals keep of [(true, 1); (false, 2); (true, 3)]
        definition picked of i equals last of ([i], 0)
    }

    #[test]
    fn instantiated_at_several_types() {
        let people = vec![
            Person { name: 1.into(), income: Money::from_cents(100) },
            Person { name: 2.into(), income: Money::from_cents(300) },
        ];
        let out = s(&SIn { people }).unwrap();
        assert_eq!(out.richest.name, 2.into());
        assert_eq!(out.swapped, (Money::from_cents(200), 1.into()));
        assert!(matches!(out.answer, Answer::No(n) if n == 3.into()));
        assert_eq!(out.kept, vec![Integer::from(1), 3.into()]);
        assert_eq!(out.picked.call(5.into()).unwrap(), 5.into());
        assert_eq!(s(&SIn { people: vec![] }).unwrap().richest.name, 0.into());
    }

    #[test]
    fn callable_from_rust() {
        assert_eq!(swap((true, "x")).unwrap(), ("x", true));
        assert!(last(Vec::<bool>::new(), true).unwrap());
        assert!(matches!(last_kept(vec![(false, 1u8)], 2u8), Ok(2)));
    }
}
