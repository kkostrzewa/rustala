//! `code_location` and `#[implicit_position_argument]`. Catala passes the
//! position of each call to such a parameter. Rustala does the same, with the
//! Rust file and the line and column of the function's name (Catala's
//! `start.column-end.column`, from 1).
//!
//! Source: https://github.com/CatalaLang/catala (Apache-2.0), commit
//! a7142e887b2e3d72ea75768249263248944abc54.

use rustala::runtime::CodeLocation;
use rustala::{rustala, Integer};

/// The position of the `n`th line of this file that contains `needle`, as
/// Catala reports a call: from the start of `needle` to its end.
fn position_of(needle: &str, occurrence: usize) -> (u32, u32, u32) {
    let source = include_str!("catala_locations.rs");
    let (line, text) = source
        .lines()
        .enumerate()
        .filter(|(_, l)| l.contains(needle) && !l.contains("position_of") && !l.trim_start().starts_with("//"))
        .nth(occurrence)
        .expect("the needle is in the file");
    let column = text.find(needle).unwrap() as u32 + 1;
    (line as u32 + 1, column, column + needle.len() as u32)
}

fn at(loc: &CodeLocation) -> (u32, u32, u32) {
    assert_eq!(loc.start_line, loc.end_line);
    (loc.start_line, loc.start_column, loc.end_column)
}

/// tests/attributes/good/implicit_pos.catala_en. Catala:
/// `x = 33`, `y` is the position of `here` in `here of 0`, and `z` is the
/// position of `here` in `here of 101010`, with 44.
mod implicit_pos {
    use super::*;
    rustala! {
      declaration need_position content integer
        depends on #[implicit_position_argument]
                   pos content code_location,
                   foo content integer
      equals foo

      declaration here content code_location
        depends on dummy_arg content integer,
                   #[implicit_position_argument]
                   pos content code_location
        equals pos

      declaration explicit_pos content (integer, code_location)
        depends on pos content code_location,
          foo content integer
      equals (foo, pos)

      declaration scope S:
        output x content integer
        output y content code_location
        output z content (code_location, integer)

      scope S:
        definition x equals
          need_position of 33

        definition y equals here of 0

        definition z equals
          let pos equals here of 101010 in
          let pos44 equals (pos, 44) in
          let (xx, pos) equals explicit_pos of pos44 in
          (pos, xx)
    }

    #[test]
    fn catala() {
        let out = s(&SIn {}).unwrap();
        assert_eq!(out.x, Integer::from(33));
        assert_eq!(at(&out.y), position_of("here of 0", 0).then_columns(4));
        assert_eq!(at(&out.z.0), position_of("here of 101010", 0).then_columns(4));
        assert_eq!(out.z.1, Integer::from(44));
        assert!(out.y.file.ends_with("catala_locations.rs"));
        // As Catala prints it.
        let (line, column, end) = at(&out.y);
        assert_eq!(out.y.to_string(), format!("{}:{line}.{column}-{end}", out.y.file));
    }
}

/// tests/json/good/locations.catala_en (Catala prints the result as JSON;
/// this checks the position).
mod json_locations {
    use super::*;
    rustala! {
      declaration f
        content code_location
        depends on
          #[implicit_position_argument]
          pos content code_location,
          x content integer
        equals
          pos

      declaration scope S:
        output r content code_location

      scope S:
        definition r equals f of 3
    }

    #[test]
    fn catala() {
        let out = s(&SIn {}).unwrap();
        assert_eq!(at(&out.r), position_of("f of 3", 0).then_columns(1));
    }
}

/// The start of a match and the length of the function name: `(line,
/// column, column + length)`.
trait ThenColumns {
    fn then_columns(self, length: u32) -> (u32, u32, u32);
}

impl ThenColumns for (u32, u32, u32) {
    fn then_columns(self, length: u32) -> (u32, u32, u32) {
        (self.0, self.1, self.1 + length)
    }
}
