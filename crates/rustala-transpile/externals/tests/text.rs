// Hand-written Rust for the external module `text`, from
// crates/rustala/tests/catala_json.rs.
use rustala::runtime::json::{FromJson, JsonError, ToJson, Value};
use rustala::runtime::ops::{Compare, Equal, Site};
use rustala::{Error, Integer};

/// A string.
#[derive(Clone, Debug, PartialEq)]
pub struct Text(pub String);

impl Equal for Text {
    fn equal(&self, other: &Self, _: Site) -> Result<bool, Error> {
        Ok(self == other)
    }
}

impl Compare for Text {
    fn compare(&self, other: &Self, _: Site) -> Result<std::cmp::Ordering, Error> {
        Ok(self.0.cmp(&other.0))
    }
}

impl FromJson for Text {
    fn from_json(value: &Value) -> Result<Self, JsonError> {
        value.as_str().map(|s| Text(s.to_string())).ok_or_else(|| JsonError::new("expected a string"))
    }
}

impl ToJson for Text {
    fn to_json(&self) -> Value {
        Value::String(self.0.clone())
    }
}

pub fn foo() -> Result<Text, Error> {
    Ok(Text("foo\\".to_string()))
}

pub fn bar() -> Result<Text, Error> {
    Ok(Text("bąr".to_string()))
}

pub fn fortytwo() -> Result<Text, Error> {
    Ok(Text("42".to_string()))
}

pub fn of_int(x: Integer) -> Result<Text, Error> {
    Ok(Text(x.to_string()))
}
