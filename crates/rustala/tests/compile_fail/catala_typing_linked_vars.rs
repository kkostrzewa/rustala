// Ported from Catala tests/typing/bad/linked_vars.catala_en (Apache-2.0).
// Catala: This function has type ... which requires that <b> = <c>, while
// they are both specified as "anything".
// Catala: Incompatible types: got date, expected integer
rustala::rustala! {
  declaration many_vars content (list of anything of type a,
                                 list of anything of type b,
                                 list of anything of type c,
                                 list of anything of type d,
                                 list of anything of type c,
                                 list of anything of type b,
                                 list of anything of type e)
    depends on dummy content anything of type b
    equals ([], [], [dummy], [], [], [], [])

  declaration many_vars2 content (list of anything of type a,
                                  list of anything of type b,
                                  list of anything of type c,
                                  list of anything of type d,
                                  list of anything of type c,
                                  list of anything of type b,
                                  list of anything of type e)
    depends on dummy content anything of type b
    equals ([], [], [], [], [], [], [])

  declaration foo content list of date equals
    let vs equals many_vars2 of 0 in
    vs.3 ++ vs.4 ++ vs.2
}
fn main() {}
