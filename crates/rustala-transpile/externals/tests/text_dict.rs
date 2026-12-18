// Hand-written Rust for the external module `text_dict`, from
// crates/rustala/tests/catala_json.rs.
use rustala::runtime::ops::{Compare, Equal, Site};
use rustala::{Error};

use crate::mod_def::Mod_def;
use crate::text::Text;

#[derive(Clone, Debug, PartialEq, Default)]
#[allow(non_camel_case_types)]
pub struct Text_dict(Vec<(String, Mod_def)>);

impl Equal for Text_dict {
    fn equal(&self, other: &Self, _: Site) -> Result<bool, Error> {
        Ok(self == other)
    }
}

impl Compare for Text_dict {
    fn compare(&self, other: &Self, _: Site) -> Result<std::cmp::Ordering, Error> {
        Ok(self.0.len().cmp(&other.0.len()))
    }
}

pub fn empty() -> Result<Text_dict, Error> {
    Ok(Text_dict::default())
}

pub fn store(dict: Text_dict, key: Text, value: Mod_def) -> Result<Text_dict, Error> {
    let mut dict = dict;
    dict.0.retain(|(k, _)| *k != key.0);
    dict.0.push((key.0, value));
    Ok(dict)
}

pub fn find(dict: Text_dict, key: Text) -> Result<Option<Mod_def>, Error> {
    Ok(dict.0.iter().find(|(k, _)| *k == key.0).map(|(_, v)| v.clone()))
}
