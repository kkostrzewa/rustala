//! Functions of Catala's `Integer`, `Decimal` and `Money` modules beyond
//! Catala's own tests. Expected values follow Catala's definitions in
//! `stdlib/*_en.catala_en`, worked out by hand.

use rustala::{rustala, Decimal, Integer, Money};

mod numbers {
    use super::*;
    rustala! {
      declaration scope N:
        input i content integer
        input d content decimal
        input m content money
        output i_min content integer
        output i_max content integer
        output i_ceiling content integer
        output i_floor content integer
        output i_positive content integer
        output d_min content decimal
        output d_positive content decimal
        output d_truncate content decimal
        output d_excess content decimal
        output d_default content decimal
        output d_to_1 content decimal
        output d_to_minus_1 content decimal
        output m_positive content money
        output m_min content money
        output m_max content money
        output m_to_minus_1 content money

      scope N:
        definition i_min equals Integer.min of i, 3
        definition i_max equals Integer.max of i, 3
        definition i_ceiling equals Integer.ceiling of i, 3
        definition i_floor equals Integer.floor of i, 3
        definition i_positive equals Integer.positive of i
        definition d_min equals Decimal.min of d, 0.0
        definition d_positive equals Decimal.positive of d
        definition d_truncate equals Decimal.truncate of d
        definition d_excess equals Decimal.round_by_excess of d
        definition d_default equals Decimal.round_by_default of d
        definition d_to_1 equals Decimal.round_to_decimal of d, 1
        definition d_to_minus_1 equals Decimal.round_to_decimal of d, -1
        definition m_positive equals Money.positive of m
        definition m_min equals Money.min of m, $0
        definition m_max equals Money.max of m, $0
        definition m_to_minus_1 equals Money.round_to_decimal of m, -1
    }

    fn dec(s: &str) -> Decimal {
        s.parse().unwrap()
    }

    fn money(cents: i64) -> Money {
        Money::from_cents(cents)
    }

    #[test]
    fn negative() {
        let out = n(&NIn { i: Integer::from(-5), d: dec("-12.25"), m: money(-1499) }).unwrap();
        assert_eq!(out.i_min, Integer::from(-5));
        assert_eq!(out.i_max, Integer::from(3));
        assert_eq!(out.i_ceiling, Integer::from(-5));
        assert_eq!(out.i_floor, Integer::from(3));
        assert_eq!(out.i_positive, Integer::from(0));
        assert_eq!(out.d_min, dec("-12.25"));
        assert_eq!(out.d_positive, dec("0"));
        assert_eq!(out.d_truncate, dec("-12"));
        assert_eq!(out.d_excess, dec("-12"));
        assert_eq!(out.d_default, dec("-13"));
        // Halves away from zero: -122.5 rounds to -123.
        assert_eq!(out.d_to_1, dec("-12.3"));
        assert_eq!(out.d_to_minus_1, dec("-10"));
        assert_eq!(out.m_positive, money(0));
        assert_eq!(out.m_min, money(-1499));
        assert_eq!(out.m_max, money(0));
        // -1499 cents / 10 truncates to -149 cents, which rounds to -$1, times 10.
        assert_eq!(out.m_to_minus_1, money(-1000));
    }

    #[test]
    fn positive() {
        let out = n(&NIn { i: Integer::from(7), d: dec("12.5"), m: money(1500) }).unwrap();
        assert_eq!(out.i_ceiling, Integer::from(3));
        assert_eq!(out.i_positive, Integer::from(7));
        assert_eq!(out.d_truncate, dec("12"));
        assert_eq!(out.d_excess, dec("13"));
        assert_eq!(out.d_default, dec("12"));
        assert_eq!(out.d_to_1, dec("12.5"));
        assert_eq!(out.d_to_minus_1, dec("10"));
        assert_eq!(out.m_positive, money(1500));
        // 1500 cents / 10 = 150 cents, which rounds to $2, times 10.
        assert_eq!(out.m_to_minus_1, money(2000));
    }
}
