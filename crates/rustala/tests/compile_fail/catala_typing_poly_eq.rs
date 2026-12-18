// Ported from Catala tests/typing/bad/poly_eq.catala_en (Apache-2.0).
// Catala: Comparison cannot be resolved at this point: the type of the
// operands is not fully known.
rustala::rustala! {
  declaration find_in_list
    content optional of anything of type t
    depends on
      needle content anything of type t,
      haystack content list of anything of type t
    equals
      combine all elt among haystack
        in found initially Absent
        with
          if elt = needle then Present content elt
          else found
}
fn main() {}
