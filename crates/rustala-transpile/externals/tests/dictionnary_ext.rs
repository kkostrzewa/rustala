// Hand-written Rust for the external module `dictionnary_ext`, from
// crates/rustala/tests/catala_modules.rs.
use rustala::runtime::ops::{Compare, Equal, Site};
use rustala::{Error, Integer, Money};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Dictionnary(BTreeMap<Integer, Money>);

impl Equal for Dictionnary {
    fn equal(&self, other: &Self, _: Site) -> Result<bool, Error> {
        Ok(self == other)
    }
}

impl Compare for Dictionnary {
    fn compare(&self, other: &Self, _: Site) -> Result<std::cmp::Ordering, Error> {
        Ok(self.0.iter().cmp(other.0.iter()))
    }
}

pub fn empty() -> Result<Dictionnary, Error> {
    Ok(Dictionnary::default())
}

pub fn store(dict: Dictionnary, key: Integer, value: Money) -> Result<Dictionnary, Error> {
    let mut dict = dict;
    dict.0.insert(key, value);
    Ok(dict)
}

pub fn find(dict: Dictionnary, key: Integer) -> Result<Option<Money>, Error> {
    Ok(dict.0.get(&key).cloned())
}
