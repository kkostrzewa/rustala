//! Dates and durations beyond Catala's own tests. Expected values follow
//! Catala's rules (its `dates_calc` library), worked out by hand.

use rustala::runtime::Error;
use rustala::{rustala, Date, Duration, Integer};

fn date(text: &str) -> Date {
    let parts: Vec<i64> = text.split('-').map(|p| p.parse().unwrap()).collect();
    Date::new(parts[0], parts[1] as u8, parts[2] as u8).unwrap()
}

/// The rounding mode is the scope's, whichever block sets it, and it applies
/// to the scope's functions too.
mod rounding {
    use super::*;
    rustala! {
      declaration scope Down:
        input start content date
        output next_month content date
        output previous_month content date
        output plus content date depends on d content duration

      scope Down:
        definition next_month equals start + 1 month
        definition plus of d equals start + d

      scope Down:
        date round down
        definition previous_month equals start - 1 month

      declaration scope Up:
        input start content date
        output next_month content date
        output from_down content date

      scope Up:
        date round up
        definition next_month equals start + 1 month
        definition from_down equals (output of Down with { -- start: start }).next_month

      declaration scope Unset:
        input start content date
        output next_month content date

      scope Unset:
        definition next_month equals start + 1 month
    }

    #[test]
    fn rounding_down() {
        let out = down(&DownIn { start: date("2024-01-31") }).unwrap();
        assert_eq!(out.next_month, date("2024-02-29"));
        assert_eq!(out.previous_month, date("2023-12-31"));
        assert_eq!(out.plus.call(Duration::new(1, 1, 0)).unwrap(), date("2025-02-28"));
        // Years and months first, then days: Feb 28th 2025 + 1 day.
        assert_eq!(out.plus.call(Duration::new(1, 1, 1)).unwrap(), date("2025-03-01"));
    }

    #[test]
    fn rounding_up() {
        let out = up(&UpIn { start: date("2024-01-31") }).unwrap();
        assert_eq!(out.next_month, date("2024-03-01"));
        // A called scope rounds its own way.
        assert_eq!(out.from_down, date("2024-02-29"));
    }

    #[test]
    fn no_rounding_mode() {
        assert!(matches!(unset(&UnsetIn { start: date("2024-01-31") }), Err(Error::AmbiguousDateComputation { .. })));
        // Only a day that does not exist is ambiguous.
        assert_eq!(unset(&UnsetIn { start: date("2024-01-29") }).unwrap().next_month, date("2024-02-29"));
    }
}

/// Top-level definitions have no rounding mode, as in Catala.
mod toplevel {
    use super::*;
    rustala! {
      declaration next_month content date depends on d content date equals d + 1 month

      declaration scope S:
        input start content date
        output r content date

      scope S:
        date round down
        definition r equals next_month of start
    }

    #[test]
    fn no_rounding() {
        assert_eq!(s(&SIn { start: date("2024-03-30") }).unwrap().r, date("2024-04-30"));
        assert!(matches!(s(&SIn { start: date("2024-03-31") }), Err(Error::AmbiguousDateComputation { .. })));
    }
}

/// `=` on durations, and on structures, enumerations and tuples that hold
/// them: `1 year = 12 month`, and `1 month = 30 day` is an error.
mod equality {
    use super::*;
    rustala! {
      declaration structure Period:
        data start content date
        data length content duration

      declaration enumeration Term:
        -- Open
        -- Fixed content Period

      declaration scope S:
        input a content duration
        input b content duration
        output same content boolean
        output different content boolean
        output same_period content boolean
        output same_term content boolean
        output same_tuple content boolean

      scope S:
        definition same equals a = b
        definition different equals a != b
        definition same_period equals
          Period { -- start: |2024-01-01| -- length: a } = Period { -- start: |2024-01-01| -- length: b }
        definition same_term equals
          Fixed content Period { -- start: |2024-01-01| -- length: a }
            = Fixed content Period { -- start: |2024-01-01| -- length: b }
          and Open != Fixed content Period { -- start: |2024-01-01| -- length: b }
        definition same_tuple equals (1, a) = (1, b)
    }

    fn run(a: Duration, b: Duration) -> Result<SOut, Error> {
        s(&SIn { a, b })
    }

    #[test]
    fn equal_in_other_units() {
        let out = run(Duration::new(1, 0, 0), Duration::new(0, 12, 0)).unwrap();
        assert!(out.same && !out.different && out.same_period && out.same_term && out.same_tuple);
    }

    #[test]
    fn different() {
        let out = run(Duration::new(0, 0, 3), Duration::new(0, 0, 4)).unwrap();
        assert!(!out.same && out.different && !out.same_period && !out.same_term && !out.same_tuple);
    }

    #[test]
    fn days_against_months_is_an_error() {
        assert!(matches!(run(Duration::new(0, 1, 0), Duration::new(0, 0, 30)), Err(Error::UncomparableDurations { .. })));
        // Equal numbers are equal, mixed units or not.
        assert!(run(Duration::new(0, 1, 2), Duration::new(0, 1, 2)).unwrap().same);
    }
}

/// Durations against zero, `Duration.positive`, division and negation.
mod arithmetic {
    use super::*;
    rustala! {
      declaration scope S:
        input d content duration
        output positive content duration
        output negated content duration
        output weeks content decimal
        output later content boolean

      scope S:
        definition positive equals Duration.positive of d
        definition negated equals -d
        definition weeks equals d / 7 day
        definition later equals
          let start equals |2024-01-01| in
          start + d > start
    }

    #[test]
    fn in_days() {
        let out = s(&SIn { d: Duration::new(0, 0, 14) }).unwrap();
        assert_eq!(out.positive, Duration::new(0, 0, 14));
        assert_eq!(out.negated, Duration::new(0, 0, -14));
        assert_eq!(out.weeks, "2".parse().unwrap());
        assert!(out.later);
        let out = s(&SIn { d: Duration::new(0, 0, -14) }).unwrap();
        assert_eq!(out.positive, Duration::new(0, 0, 0));
        assert!(!out.later);
    }

    #[test]
    fn in_months() {
        // `2 month` compares with `0 day`, so `Duration.positive` works; the
        // division fails.
        let err = s(&SIn { d: Duration::new(0, 2, 0) }).unwrap_err();
        assert!(matches!(err, Error::DurationsNotInDays { .. }), "{err:?}");
        let err = s(&SIn { d: Duration::new(0, 2, 3) }).unwrap_err();
        assert!(matches!(err, Error::UncomparableDurations { .. }), "{err:?}");
    }
}

/// `Date.of_year_month_day` with numbers that are not a date, and getters.
mod builtins {
    use super::*;
    rustala! {
      declaration scope S:
        input y content integer
        input m content integer
        input d content integer
        output result content date
        output parts content (integer, integer, integer)

      scope S:
        definition result equals Date.of_year_month_day of y, m, d
        definition parts equals
          let t equals Date.to_year_month_day of result in
          (t.1, t.2, Date.get_day of result)
    }

    fn run(y: i64, m: i64, d: i64) -> Result<SOut, Error> {
        s(&SIn { y: y.into(), m: m.into(), d: d.into() })
    }

    #[test]
    fn valid() {
        let out = run(2024, 2, 29).unwrap();
        assert_eq!(out.result, date("2024-02-29"));
        let parts: (Integer, Integer, Integer) = (2024.into(), 2.into(), 29.into());
        assert_eq!(out.parts, parts);
    }

    #[test]
    fn invalid() {
        for (y, m, d) in [(2023, 2, 29), (2023, 0, 1), (2023, 13, 1), (2023, 1, 0), (2023, 1, 256)] {
            let err = run(y, m, d).unwrap_err();
            assert!(matches!(err, Error::InvalidDate { .. }), "{y}-{m}-{d}: {err:?}");
        }
        assert!(run(2023, 2, 29).unwrap_err().to_string().starts_with("|2023-02-29| is not a valid date"));
    }
}

/// `=` on scope results, field by field.
mod scope_results {
    use super::*;
    rustala! {
      declaration scope Inner:
        input d content duration
        output d2 content duration

      scope Inner:
        definition d2 equals d * 2

      declaration scope S:
        output same content boolean

      scope S:
        definition same equals
          (output of Inner with { -- d: 1 year }) = (output of Inner with { -- d: 12 month })
    }

    #[test]
    fn equal() {
        assert!(s(&SIn {}).unwrap().same);
    }
}

/// The program's own enumerations hide the standard library's: an
/// unqualified `January` here is `Mois.January`, while `Date.Month.January`
/// stays the standard library's.
mod own_month {
    use super::*;
    use rustala::runtime::stdlib::date::{DayOfWeek, Month as StdMonth};
    rustala! {
      declaration enumeration Mois:
        -- January
        -- Other

      declaration scope M:
        input d content date
        output mine content Mois
        output std content Date.Month
        output std_number content integer
        output weekend content boolean

      scope M:
        definition mine equals if d < |2000-01-01| then Other else January
        definition std equals Date.Month.January
        definition std_number equals Date.month_to_integer of std
        definition weekend equals
          match Date.day_of_week of d with pattern
          -- Saturday or Sunday: true
          -- anything: false
    }

    #[test]
    fn derived() {
        let out = m(&MIn { d: date("2024-02-29") }).unwrap();
        assert_eq!(out.mine, Mois::January);
        assert_eq!(out.std, StdMonth::January);
        assert_eq!(out.std_number, Integer::from(1));
        assert!(!out.weekend);
        assert!(m(&MIn { d: date("2024-03-02") }).unwrap().weekend);
        // derived: day numbers either side of 1970 and across centuries.
        let days = [("1970-01-01", DayOfWeek::Thursday), ("1969-12-31", DayOfWeek::Wednesday), ("2000-02-29", DayOfWeek::Tuesday), ("1600-03-01", DayOfWeek::Wednesday)];
        for (d, expected) in days {
            let got = rustala::runtime::stdlib::date::day_of_week(&date(d), rustala::runtime::ops::Site::new(rustala::runtime::Rounding::Abort, "", 0)).unwrap();
            assert_eq!(got, expected, "{d}");
        }
    }
}

/// A program's own `Period` hides the standard library's eponymous
/// structure, which stays reachable as `Period.Period`.
mod own_period {
    use super::*;
    rustala! {
      declaration structure Period:
        data start content date
        data days content integer

      declaration scope P:
        output mine content Period
        output std content Period.Period
        output std_days content duration
        output months content list of Period.Period

      scope P:
        definition mine equals Period { -- start: |2024-01-01| -- days: 3 }
        definition std equals Period.Period { -- begin: |2024-01-30| -- end: |2024-03-02| }
        definition std_days equals Period.duration of std
        definition months equals Period.split_by_month of std
    }

    #[test]
    fn derived() {
        let out = p(&PIn {}).unwrap();
        assert_eq!(out.mine.days, Integer::from(3));
        assert_eq!(out.std.end, date("2024-03-02"));
        // derived: 2 + 29 + 2 days.
        assert_eq!(out.std_days, Duration::new(0, 0, 33));
        assert_eq!(out.months.len(), 3);
        assert_eq!(out.months[1].begin, date("2024-02-01"));
        assert_eq!(out.months[1].end, date("2024-02-29"));
    }
}
