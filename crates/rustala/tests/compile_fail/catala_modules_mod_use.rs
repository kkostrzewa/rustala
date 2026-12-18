// Ported from Catala tests/modules/bad/mod_def1.catala_en and mod_use.catala_en (Apache-2.0).
// Catala: Type Mod_def1.E is private and cannot be used here.
mod mod_def1 {
    rustala::rustala! {
      > Module Mod_def1

      metadata {
        declaration structure Public:
          data z content integer
      }

      declaration structure Mod_def:
        data foo content Public

      declaration enumeration E:
        -- C content integer

      declaration scope S:
        internal i content Mod_def
        context output x content integer
    }
}

mod mod_use {
    rustala::rustala! {
      > Using Mod_def1 as Mod_def

      declaration scope Test:
        output v content Mod_def.Public
        output x content Mod_def.E

      scope Test:
        definition v equals Mod_def.Public { --z: 3 }
        definition x equals Mod_def.E.C content 1
    }
}
fn main() {}
