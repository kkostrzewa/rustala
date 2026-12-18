//! Experimental type inference: type variables that nothing in the program
//! determines are fixed to `()`, as Catala's values of an undetermined type
//! behave the same whatever their type.

use rustala::rustala;

// tests/array/good/sort2.catala_en, verbatim.
mod sort2 {
    use super::*;
    rustala! {
        #[test]
        declaration scope Tsort1:
          output o1 content list of (optional of money, integer)
          output o2 content list of (optional of money, integer)
          output o3 content list of (optional of money, integer)
          output o4 content list of (optional of money, integer)
          output o5 content list of (optional of money, integer)

        scope Tsort1:
          definition o1 equals
            sort [(Absent, 4); (Absent, 2); (Absent, 3)] in increasing order
          definition o2 equals
            sort all (a, n) among [(Absent, 4); (Absent, 2); (Absent, 3)] in increasing order of a
          definition o3 equals
            sort all (a, n) among [(Absent, 4); (Absent, 2); (Absent, 3)] in increasing order of n
          definition o4 equals
            sort all (a, n) among [(Absent, 4); (Absent, 2); (Absent, 3)] in increasing order of []
          definition o5 equals
            let bla equals
              sort all (a, n) among [(Absent, 4); (Absent, 2); (Absent, 3)] in increasing order of a
            in
            []
    }
}

#[test]
fn sort2() {
    let out = sort2::tsort1(&sort2::Tsort1In {}).unwrap();
    let ns = |l: &[(Option<rustala::Money>, rustala::Integer)]| l.iter().map(|(a, n)| (a.is_none(), n.to_string())).collect::<Vec<_>>();
    let t = |v: &[i32]| v.iter().map(|n| (true, n.to_string())).collect::<Vec<_>>();
    assert_eq!(ns(&out.o1), t(&[2, 3, 4]));
    assert_eq!(ns(&out.o2), t(&[4, 2, 3]));
    assert_eq!(ns(&out.o3), t(&[2, 3, 4]));
    assert_eq!(ns(&out.o4), t(&[4, 2, 3]));
    assert!(out.o5.is_empty());
}

mod read {
    use super::*;
    rustala! {
        declaration two content (list of anything of type a, list of anything of type b)
          depends on dummy content integer
          equals ([], [])

        declaration n content integer equals
          let vs equals two of 0 in
          number of vs.1

        declaration m content boolean equals
          let (x, y) equals two of 0 in
          x = [] and number of y = 0

        declaration absent content boolean equals
          let z equals Absent in
          z = Absent
    }
}

#[test]
fn undetermined_reads() {
    assert_eq!(read::n().unwrap().to_string(), "0");
    assert!(read::m().unwrap());
    assert!(read::absent().unwrap());
}
