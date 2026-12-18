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

/// The standard library's types are ordered as Catala orders structures
/// and enumerations: field by field, and by case in declaration order.
mod ordering {
    use super::*;
    use rustala::runtime::stdlib::period::Period;
    rustala! {
      declaration scope O:
        output earlier content boolean
        output same_begin content boolean
        output latest content Period
        output sorted content list of Period
        output last_month content Date.Month
        output months_before content boolean
        output weekday_order content boolean
        output month_years content list of MonthYear

      scope O:
        definition earlier equals
          Period { -- begin: |2020-01-01| -- end: |2020-12-31| }
            < Period { -- begin: |2020-02-01| -- end: |2020-02-02| }
        definition same_begin equals
          Period { -- begin: |2020-01-01| -- end: |2020-01-31| }
            < Period { -- begin: |2020-01-01| -- end: |2020-01-02| }
        definition latest equals
          maximum of [
            Period { -- begin: |2021-01-01| -- end: |2021-01-31| };
            Period { -- begin: |2022-03-01| -- end: |2022-03-31| };
            Period { -- begin: |2020-05-01| -- end: |2020-05-31| }
          ]
        definition sorted equals
          sort [
            Period { -- begin: |2021-01-01| -- end: |2021-01-31| };
            Period { -- begin: |2020-05-01| -- end: |2020-06-30| };
            Period { -- begin: |2020-05-01| -- end: |2020-05-31| }
          ] in increasing order
        definition last_month equals maximum of [March; December; January]
        definition months_before equals Date.Month.February < Date.Month.November
        definition weekday_order equals Monday < Sunday
        definition month_years equals
          sort [
            MonthYear.from_date of |2021-01-15|;
            MonthYear.from_date of |2020-12-15|;
            MonthYear.from_date of |2020-02-15|
          ] in decreasing order
    }

    fn period(begin: (i64, u8, u8), end: (i64, u8, u8)) -> Period {
        Period {
            begin: rustala::Date::new(begin.0, begin.1, begin.2).unwrap(),
            end: rustala::Date::new(end.0, end.1, end.2).unwrap(),
        }
    }

    #[test]
    fn derived() {
        let out = o(&OIn {}).unwrap();
        assert!(out.earlier);
        assert!(!out.same_begin);
        assert_eq!(out.latest, period((2022, 3, 1), (2022, 3, 31)));
        assert_eq!(
            out.sorted,
            vec![period((2020, 5, 1), (2020, 5, 31)), period((2020, 5, 1), (2020, 6, 30)), period((2021, 1, 1), (2021, 1, 31))]
        );
        assert_eq!(out.last_month, rustala::runtime::stdlib::date::Month::December);
        assert!(out.months_before);
        assert!(out.weekday_order);
        let years: Vec<(Integer, u8)> =
            out.month_years.iter().map(|m| (m.year_number.clone(), m.month_name as u8 + 1)).collect();
        assert_eq!(years, vec![(Integer::from(2021), 1), (Integer::from(2020), 12), (Integer::from(2020), 2)]);
    }
}
