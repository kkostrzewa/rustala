use rustala::{rustala, Integer, Money};

/// tests/enum/good/match_params.catala_en, scopes `S3` and `S4`. S4 tests
/// `Absent with pattern Absent`, whose option type nothing constrains.
mod match_params_optional {
    use super::*;


    rustala! {
      declaration scope S3:
        internal opt0 content optional of integer
        internal opt1 content optional of integer
        internal opt2 content optional of (money, integer)
        output r0 content (integer, integer)
        output r1 content (integer, integer)
        output r2 content (integer, integer)
        output r3 content (money, integer)

      declaration scope S4:
        output o1 content list of boolean

      scope S3:
        definition opt0 equals Absent
        definition opt1 equals Present content 86
        definition opt2 equals Present content ($14.14, 86)

        definition r0 equals (
          (match opt0 with pattern
           -- Absent: 0
           -- Present content x: x),
          (match opt0 with pattern
           -- Absent: 0
           -- Present: 1)
        )
        definition r1 equals (
          (match opt1 with pattern
           -- Absent: 0
           -- Present content x: x),
          (match opt1 with pattern
           -- Absent: 0
           -- Present: 1)
        )
        definition r2 equals (
          (match opt2 with pattern
           -- Absent: 0
           -- Present content x: x.2),
          (match opt2 with pattern
           -- Absent: 0
           -- Present content (x, y): integer of x + y)
        )
        definition r3 equals
          match opt2 with pattern
          -- Absent: ($99, 99)
          -- Present content pair: pair
      scope S4:
        definition o1 equals [
          Absent with pattern Absent;
          Absent with pattern Present;
          (Present content 3) with pattern Absent;
          (Present content 3) with pattern Present;
          (Present content 3) with pattern Present content x;
          (Present content 3) with pattern Present content x and x = 3;
          (Present content (3, $12)) with pattern Absent;
          (Present content (3, $12)) with pattern Present;
          (Present content (3, $12)) with pattern Present content x;
          (Present content (3, $12)) with pattern Present content x and x.2 = $12;
          (Present content (3, $12)) with pattern Present content (x, y) and x = 3 and y = $12;
          (Present content (3, $12)) with pattern Present content (x, y) and x = 3 and y = $1000
        ]
    }

    #[test]
    fn scope_s3() {
        let out = s3(&S3In {}).unwrap();
        assert_eq!(out.r0, (Integer::from(0), Integer::from(0)));
        assert_eq!(out.r1, (Integer::from(86), Integer::from(1)));
        assert_eq!(out.r2, (Integer::from(86), Integer::from(100)));
        assert_eq!(out.r3, (Money::from_cents(1414), Integer::from(86)));
    }

    #[test]
    fn scope_s4() {
        let expected = [true, false, false, true, true, true, false, true, true, true, true, false];
        assert_eq!(s4(&S4In {}).unwrap().o1, expected.to_vec());
    }
}
