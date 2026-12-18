//! Catala's JSON input and output (`catala test-scope S --input {...} -F json`).
//!
//! The `rustala!` macro implements [`FromJson`] and [`ToJson`] for every
//! structure, enumeration, `ScopeIn` and `ScopeOut` it generates, so a scope
//! can be run on JSON with [`run`]:
//!
//! ```ignore
//! let output = rustala::runtime::json::run(s, r#"{"x": 1}"#)?;
//! ```
//!
//! The encoding is Catala's. Integers are written as strings (`"2"`), and
//! read from numbers or numeric strings. Decimals are written as fractions
//! (`"1/2"`, `"-3"`), and read from numbers or strings such as `"0.5"` or
//! `"1/2"`. Money is written with two decimals (`"1000.01"`), and read from
//! numbers or strings. Dates are `"2025-01-31"` (or read from
//! `{"year":..,"month":..,"day":..}`), durations
//! `{"years":..,"months":..,"days":..}` (missing parts are 0). A structure
//! is an object of its fields; an enumeration case is `"Case"`, or
//! `{"Case": content}`. An `optional` is `"Absent"` or `{"Present": x}`,
//! and is read as `Absent` from `null` or a missing field and as `Present`
//! from a bare value. Tuples and lists are arrays. Functions are written as
//! `"<function>"` and cannot be read.

use std::fmt;
use std::str::FromStr;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};
pub use serde_json::{Map, Value};

use crate::{Date, Decimal, Duration, Func, Integer, Money};

/// JSON that does not fit the scope's input type, with where it is.
#[derive(Clone, Debug, PartialEq)]
pub struct JsonError {
    /// The fields and indices leading to the bad value, outermost first.
    pub path: Vec<String>,
    pub message: String,
    /// Functions cannot be read at all, present or not.
    functional: bool,
}

impl JsonError {
    pub fn new(message: impl Into<String>) -> Self {
        JsonError { path: Vec::new(), message: message.into(), functional: false }
    }

    fn at(mut self, step: impl Into<String>) -> Self {
        self.path.insert(0, step.into());
        self
    }
}

impl fmt::Display for JsonError {
    /// As Catala: `Missing object field z`, or `At /s, missing object field x`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.path.is_empty() {
            let mut chars = self.message.chars();
            match chars.next() {
                Some(c) => write!(f, "{}{}", c.to_uppercase(), chars.as_str()),
                None => Ok(()),
            }
        } else {
            write!(f, "At /{}, {}", self.path.join("/"), self.message)
        }
    }
}

impl std::error::Error for JsonError {}

/// Why [`run`] failed: the input is not valid for the scope, or computing the
/// scope failed.
#[derive(Clone, Debug, PartialEq)]
pub enum RunError {
    /// Not JSON, or JSON that does not fit the scope's inputs.
    Input(JsonError),
    /// An error of the computation, such as a conflict.
    Scope(crate::Error),
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunError::Input(e) => write!(f, "Failed to validate JSON: {e}"),
            RunError::Scope(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for RunError {}

/// Runs scope function `scope` on a JSON object of its inputs and returns its
/// outputs as JSON, as `catala test-scope S --input {...} -F json` does.
pub fn run<I: FromJson, O: ToJson>(scope: impl Fn(&I) -> Result<O, crate::Error>, input: &str) -> Result<String, RunError> {
    let value: Value = serde_json::from_str(input).map_err(|e| RunError::Input(JsonError::new(format!("invalid JSON: {e}"))))?;
    let input = I::from_json(&value).map_err(RunError::Input)?;
    let output = scope(&input).map_err(RunError::Scope)?;
    Ok(output.to_json().to_string())
}

/// A `#[json = "..."] T` literal: the value of type `T` that `text` encodes.
pub fn literal<T: FromJson>(text: &str, site: crate::ops::Site) -> Result<T, crate::Error> {
    let invalid = |message: String| crate::Error::InvalidJson { message, file: site.file, line: site.line };
    let value: Value = serde_json::from_str(text).map_err(|e| invalid(e.to_string()))?;
    T::from_json(&value).map_err(|e| invalid(e.to_string()))
}

/// Reading a Catala value from JSON.
pub trait FromJson: Sized {
    fn from_json(value: &Value) -> Result<Self, JsonError>;
}

/// Writing a Catala value as JSON.
pub trait ToJson {
    fn to_json(&self) -> Value;
}

fn describe(value: &Value) -> String {
    let text = value.to_string();
    if text.chars().count() > 40 {
        format!("{}…", text.chars().take(40).collect::<String>())
    } else {
        text
    }
}

fn expected(what: &str, value: &Value) -> JsonError {
    JsonError::new(format!("expected {what}, found {}", describe(value)))
}

/// The object a structure, scope input or enumeration case is read from.
pub fn object<'a>(value: &'a Value, what: &str) -> Result<&'a Map<String, Value>, JsonError> {
    value.as_object().ok_or_else(|| expected(what, value))
}

/// Fields of `object` that are not in `fields` are an error, as Catala's
/// schemas say (`"additionalProperties": false`).
pub fn no_other_fields(object: &Map<String, Value>, fields: &[&str]) -> Result<(), JsonError> {
    match object.keys().find(|k| !fields.contains(&k.as_str())) {
        Some(k) => Err(JsonError::new(format!("unexpected object field {k}"))),
        None => Ok(()),
    }
}

/// A field that must be present, unless its type reads a missing value (an
/// `optional` is then `Absent`).
pub fn field<T: FromJson>(object: &Map<String, Value>, name: &str) -> Result<T, JsonError> {
    match object.get(name) {
        Some(value) => T::from_json(value).map_err(|e| e.at(name)),
        None => T::from_json(&Value::Null).map_err(|e| {
            if e.functional {
                e
            } else {
                JsonError::new(format!("missing object field {name}"))
            }
        }),
    }
}

/// A `context` variable: `None` (the scope's own definitions apply) when
/// missing or `null`.
pub fn context_field<T: FromJson>(object: &Map<String, Value>, name: &str) -> Result<Option<T>, JsonError> {
    match object.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => T::from_json(value).map(Some).map_err(|e| e.at(name)),
    }
}

/// An object of the fields, in order.
pub fn object_of(fields: Vec<(&str, Value)>) -> Value {
    Value::Object(fields.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// An enumeration case: `"Case"`, or `{"Case": content}`.
pub fn case(name: &str, content: Option<Value>) -> Value {
    match content {
        None => Value::String(name.to_string()),
        Some(content) => object_of(vec![(name, content)]),
    }
}

/// An enumeration value's case name and content (`None` for `"Case"`).
pub fn read_case<'a>(value: &'a Value, enumeration: &str) -> Result<(&'a str, Option<&'a Value>), JsonError> {
    match value {
        Value::String(name) => Ok((name, None)),
        Value::Object(o) if o.len() == 1 => {
            let (name, content) = o.iter().next().unwrap();
            Ok((name, Some(content)))
        }
        _ => Err(expected(&format!("a case of {enumeration}"), value)),
    }
}

/// The content of a case that has one.
pub fn case_content<T: FromJson>(name: &str, content: Option<&Value>) -> Result<T, JsonError> {
    match content {
        Some(content) => T::from_json(content).map_err(|e| e.at(name)),
        None => Err(JsonError::new(format!("case {name} has a content"))),
    }
}

/// A case without content, which may still be written `{"Case": null}`.
pub fn no_content(name: &str, content: Option<&Value>) -> Result<(), JsonError> {
    match content {
        None | Some(Value::Null) => Ok(()),
        Some(_) => Err(JsonError::new(format!("case {name} has no content"))),
    }
}

pub fn unknown_case(name: &str, enumeration: &str) -> JsonError {
    JsonError::new(format!("{name} is not a case of {enumeration}"))
}

impl FromJson for bool {
    fn from_json(value: &Value) -> Result<Self, JsonError> {
        value.as_bool().ok_or_else(|| expected("a boolean", value))
    }
}

impl ToJson for bool {
    fn to_json(&self) -> Value {
        Value::Bool(*self)
    }
}

/// An exact number from a JSON number or a string such as `"12"`, `"-0.5"`
/// or `"1/3"`.
fn rational(value: &Value) -> Option<BigRational> {
    let text = match value {
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.trim().to_string(),
        _ => return None,
    };
    if let Some((n, d)) = text.split_once('/') {
        let (n, d): (BigInt, BigInt) = (n.trim().parse().ok()?, d.trim().parse().ok()?);
        return (!d.is_zero()).then(|| BigRational::new(n, d));
    }
    if let Some((mantissa, exponent)) = text.split_once(['e', 'E']) {
        let m = Decimal::from_str(mantissa).ok()?.0;
        let e: i32 = exponent.parse().ok()?;
        let ten = BigRational::from_integer(BigInt::from(10));
        return Some(if e >= 0 { m * num_traits::pow(ten, e as usize) } else { m / num_traits::pow(ten, (-e) as usize) });
    }
    Decimal::from_str(&text).ok().map(|d| d.0)
}

impl FromJson for Integer {
    fn from_json(value: &Value) -> Result<Self, JsonError> {
        match rational(value) {
            Some(r) if r.is_integer() => Ok(r.to_integer()),
            // Catala's wording, from its schema (a number or a numeric string).
            None if value.is_string() => Err(JsonError::new(
                "no case matched:\n  Unexpected string instead of number\n  Unexpected string instead of numeric string",
            )),
            _ => Err(expected("an integer", value)),
        }
    }
}

impl ToJson for Integer {
    fn to_json(&self) -> Value {
        Value::String(self.to_string())
    }
}

impl FromJson for Decimal {
    fn from_json(value: &Value) -> Result<Self, JsonError> {
        rational(value).map(Decimal).ok_or_else(|| expected("a decimal", value))
    }
}

impl ToJson for Decimal {
    /// `"1/2"`, or `"-3"` for a whole number.
    fn to_json(&self) -> Value {
        let r = &self.0;
        Value::String(if r.denom().is_one() { r.numer().to_string() } else { format!("{}/{}", r.numer(), r.denom()) })
    }
}

impl FromJson for Money {
    /// Amounts with more than two decimals are rounded to the cent, halves
    /// away from zero.
    fn from_json(value: &Value) -> Result<Self, JsonError> {
        let r = rational(value).ok_or_else(|| expected("an amount of money", value))?;
        Ok(Money::from_cents((r * BigInt::from(100)).round().to_integer()))
    }
}

impl ToJson for Money {
    /// `"1000.01"`, `"-9.99"`, `"0.00"`.
    fn to_json(&self) -> Value {
        let cents = self.cents();
        let sign = if cents.is_negative() { "-" } else { "" };
        let abs: BigInt = cents.abs();
        let (units, rest): (BigInt, BigInt) = (&abs / 100, &abs % 100);
        Value::String(format!("{sign}{units}.{:02}", rest.to_u32().unwrap_or(0)))
    }
}

fn small_int(object: &Map<String, Value>, name: &str, default: Option<i64>) -> Result<i64, JsonError> {
    match object.get(name) {
        None => default.ok_or_else(|| JsonError::new(format!("missing object field {name}"))),
        Some(value) => Integer::from_json(value)
            .ok()
            .and_then(|i| i.to_i64())
            .ok_or_else(|| expected("an integer", value).at(name)),
    }
}

impl FromJson for Date {
    /// `"2025-01-31"` or `{"year": 2025, "month": 1, "day": 31}`.
    fn from_json(value: &Value) -> Result<Self, JsonError> {
        let invalid = || expected("a date", value);
        let (year, month, day) = match value {
            Value::String(s) => {
                let parts: Vec<&str> = s.splitn(3, '-').collect();
                let [y, m, d] = parts.as_slice() else { return Err(invalid()) };
                (y.parse::<i64>().map_err(|_| invalid())?, m.parse::<i64>().map_err(|_| invalid())?, d.parse::<i64>().map_err(|_| invalid())?)
            }
            Value::Object(o) => (small_int(o, "year", None)?, small_int(o, "month", None)?, small_int(o, "day", None)?),
            _ => return Err(invalid()),
        };
        let (Ok(month), Ok(day)) = (u8::try_from(month), u8::try_from(day)) else { return Err(invalid()) };
        Date::new(year, month, day).ok_or_else(|| JsonError::new(format!("{year:04}-{month:02}-{day:02} is not a date")))
    }
}

impl ToJson for Date {
    fn to_json(&self) -> Value {
        Value::String(format!("{:04}-{:02}-{:02}", self.year(), self.month(), self.day()))
    }
}

impl FromJson for Duration {
    /// `{"years": 1, "months": 2, "days": 3}`; missing parts are 0.
    fn from_json(value: &Value) -> Result<Self, JsonError> {
        let o = object(value, "a duration")?;
        no_other_fields(o, &["years", "months", "days"])?;
        Ok(Duration::new(small_int(o, "years", Some(0))?, small_int(o, "months", Some(0))?, small_int(o, "days", Some(0))?))
    }
}

impl ToJson for Duration {
    fn to_json(&self) -> Value {
        object_of(vec![
            ("years", Value::from(self.years())),
            ("months", Value::from(self.months())),
            ("days", Value::from(self.days())),
        ])
    }
}

impl<T: FromJson> FromJson for Vec<T> {
    fn from_json(value: &Value) -> Result<Self, JsonError> {
        let items = value.as_array().ok_or_else(|| expected("a list", value))?;
        items.iter().enumerate().map(|(i, v)| T::from_json(v).map_err(|e| e.at(i.to_string()))).collect()
    }
}

impl<T: ToJson> ToJson for Vec<T> {
    fn to_json(&self) -> Value {
        Value::Array(self.iter().map(ToJson::to_json).collect())
    }
}

impl<T: FromJson> FromJson for Option<T> {
    /// `null`, a missing field or `"Absent"` is `Absent`; `{"Present": x}`
    /// or a bare `x` is `Present`.
    fn from_json(value: &Value) -> Result<Self, JsonError> {
        match value {
            Value::Null => Ok(None),
            Value::String(s) if s == "Absent" => Ok(None),
            Value::Object(o) if o.len() == 1 && o.contains_key("Present") => {
                T::from_json(&o["Present"]).map(Some).map_err(|e| e.at("Present"))
            }
            Value::Object(o) if o.is_empty() => Ok(None),
            _ => T::from_json(value).map(Some),
        }
    }
}

impl<T: ToJson> ToJson for Option<T> {
    fn to_json(&self) -> Value {
        match self {
            None => Value::String("Absent".to_string()),
            Some(x) => object_of(vec![("Present", x.to_json())]),
        }
    }
}

impl<A, R> FromJson for Func<A, R> {
    fn from_json(_: &Value) -> Result<Self, JsonError> {
        let mut e = JsonError::new("Cannot convert functional values from JSON");
        e.functional = true;
        Err(e)
    }
}

impl<A, R> ToJson for Func<A, R> {
    fn to_json(&self) -> Value {
        Value::String("<function>".to_string())
    }
}

impl FromJson for () {
    fn from_json(_: &Value) -> Result<Self, JsonError> {
        Ok(())
    }
}

impl ToJson for () {
    fn to_json(&self) -> Value {
        Value::Null
    }
}

macro_rules! tuple {
    ($n:expr; $($t:ident $i:tt),+) => {
        impl<$($t: FromJson),+> FromJson for ($($t,)+) {
            fn from_json(value: &Value) -> Result<Self, JsonError> {
                match value.as_array() {
                    Some(items) if items.len() == $n => Ok(($(
                        $t::from_json(&items[$i]).map_err(|e| e.at(stringify!($i)))?,
                    )+)),
                    _ => Err(expected(concat!("an array of ", stringify!($n)), value)),
                }
            }
        }

        impl<$($t: ToJson),+> ToJson for ($($t,)+) {
            fn to_json(&self) -> Value {
                Value::Array(vec![$(self.$i.to_json()),+])
            }
        }
    };
}

tuple!(2; A 0, B 1);
tuple!(3; A 0, B 1, C 2);
tuple!(4; A 0, B 1, C 2, D 3);
tuple!(5; A 0, B 1, C 2, D 3, E 4);
tuple!(6; A 0, B 1, C 2, D 3, E 4, F 5);
tuple!(7; A 0, B 1, C 2, D 3, E 4, F 5, G 6);
tuple!(8; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7);

macro_rules! unit_enum {
    ($t:ty, $name:expr, [$($case:ident),+]) => {
        impl FromJson for $t {
            fn from_json(value: &Value) -> Result<Self, JsonError> {
                let (case, content) = read_case(value, $name)?;
                no_content(case, content)?;
                match case {
                    $(stringify!($case) => Ok(<$t>::$case),)+
                    other => Err(unknown_case(other, $name)),
                }
            }
        }

        impl ToJson for $t {
            fn to_json(&self) -> Value {
                match self {
                    $(<$t>::$case => case(stringify!($case), None),)+
                }
            }
        }
    };
}

use crate::stdlib::date::{DayOfWeek, Month};
unit_enum!(Month, "Month", [January, February, March, April, May, June, July, August, September, October, November, December]);
unit_enum!(DayOfWeek, "Day_of_week", [Monday, Tuesday, Wednesday, Thursday, Friday, Saturday, Sunday]);

impl FromJson for crate::stdlib::monthyear::MonthYear {
    fn from_json(value: &Value) -> Result<Self, JsonError> {
        let o = object(value, "an object MonthYear")?;
        no_other_fields(o, &["year_number", "month_name"])?;
        Ok(crate::stdlib::monthyear::MonthYear { year_number: field(o, "year_number")?, month_name: field(o, "month_name")? })
    }
}

impl ToJson for crate::stdlib::monthyear::MonthYear {
    fn to_json(&self) -> Value {
        object_of(vec![("year_number", self.year_number.to_json()), ("month_name", self.month_name.to_json())])
    }
}

impl FromJson for crate::stdlib::period::Period {
    fn from_json(value: &Value) -> Result<Self, JsonError> {
        let o = object(value, "an object Period")?;
        no_other_fields(o, &["begin", "end"])?;
        Ok(crate::stdlib::period::Period { begin: field(o, "begin")?, end: field(o, "end")? })
    }
}

impl ToJson for crate::stdlib::period::Period {
    fn to_json(&self) -> Value {
        object_of(vec![("begin", self.begin.to_json()), ("end", self.end.to_json())])
    }
}

impl ToJson for crate::CodeLocation {
    /// `{"file": .., "start": {"line": .., "character": ..}, "end": {..}}`, as Catala.
    fn to_json(&self) -> Value {
        let point = |line: u32, character: u32| object_of(vec![("line", Value::from(line)), ("character", Value::from(character))]);
        object_of(vec![
            ("file", Value::String(self.file.to_string())),
            ("start", point(self.start_line, self.start_column)),
            ("end", point(self.end_line, self.end_column)),
        ])
    }
}

impl FromJson for crate::CodeLocation {
    /// The file name is kept for the rest of the program's run.
    fn from_json(value: &Value) -> Result<Self, JsonError> {
        let o = object(value, "a code location")?;
        no_other_fields(o, &["file", "start", "end"])?;
        let file = match o.get("file") {
            Some(Value::String(s)) => &*Box::leak(s.clone().into_boxed_str()),
            Some(other) => return Err(expected("a file name", other).at("file")),
            None => return Err(JsonError::new("missing object field file")),
        };
        let point = |name: &str| -> Result<(u32, u32), JsonError> {
            let p = o.get(name).ok_or_else(|| JsonError::new(format!("missing object field {name}")))?;
            let p = object(p, "a position").map_err(|e| e.at(name))?;
            let get = |k: &str| small_int(p, k, None).map_err(|e| e.at(name)).and_then(|n| u32::try_from(n).map_err(|_| JsonError::new("expected a position").at(name)));
            Ok((get("line")?, get("character")?))
        };
        let ((start_line, start_column), (end_line, end_column)) = (point("start")?, point("end")?);
        Ok(crate::CodeLocation { file, start_line, start_column, end_line, end_column })
    }
}

/// The JSON schema of a type, as `catala json-schema` writes it: a schema,
/// often `{"$ref": "#/definitions/Name"}`, with the definitions it refers to
/// added to `definitions`.
pub trait JsonSchema {
    fn json_schema(definitions: &mut Map<String, Value>) -> Value;
}

/// `{"$ref": "#/definitions/name"}`, adding the definition built by `build`
/// unless it is there already (which also stops recursive types).
pub fn schema_ref(name: &str, definitions: &mut Map<String, Value>, build: impl FnOnce(&mut Map<String, Value>) -> Value) -> Value {
    if !definitions.contains_key(name) {
        definitions.insert(name.to_string(), Value::Null);
        let definition = build(definitions);
        definitions.insert(name.to_string(), definition);
    }
    serde_json::json!({ "$ref": format!("#/definitions/{name}") })
}

/// A structure's (or a scope's inputs' or outputs') definition. Catala lists
/// the required fields last first.
pub fn object_schema(fields: Vec<(&str, Value, bool)>) -> Value {
    let required: Vec<Value> = fields.iter().rev().filter(|(_, _, r)| *r).map(|(k, _, _)| Value::from(*k)).collect();
    let properties: Map<String, Value> = fields.into_iter().map(|(k, v, _)| (k.to_string(), v)).collect();
    serde_json::json!({ "type": "object", "properties": properties, "required": required, "additionalProperties": false })
}

/// An enumeration's definition: cases with a content as one-field objects,
/// runs of cases without as one string enumeration.
pub fn enum_schema(cases: Vec<(&str, Option<Value>)>) -> Value {
    let mut alternatives: Vec<Value> = Vec::new();
    let mut names: Vec<Value> = Vec::new();
    let flush = |names: &mut Vec<Value>, alternatives: &mut Vec<Value>| {
        if !names.is_empty() {
            alternatives.push(serde_json::json!({ "type": "string", "enum": std::mem::take(names) }));
        }
    };
    for (name, content) in cases {
        match content {
            None => names.push(Value::from(name)),
            Some(schema) => {
                flush(&mut names, &mut alternatives);
                alternatives.push(object_schema(vec![(name, schema, true)]));
            }
        }
    }
    flush(&mut names, &mut alternatives);
    if alternatives.len() == 1 {
        alternatives.pop().unwrap()
    } else {
        serde_json::json!({ "oneOf": alternatives })
    }
}

/// The two schemas of `catala json-schema --scope S`: of its inputs (`I`)
/// and of its outputs (`O`).
pub fn scope_schema<I: JsonSchema, O: JsonSchema>(scope: &str) -> Value {
    let one = |what: &str, description: &str, root: Value, definitions: Map<String, Value>| {
        let mut definitions: Vec<(String, Value)> = definitions.into_iter().collect();
        definitions.sort_by(|a, b| a.0.cmp(&b.0));
        serde_json::json!({
            "$schema": "http://json-schema.org/draft-04/schema#",
            "title": format!("Scope {scope} {what}"),
            "description": format!("{description} structure of scope {scope}"),
            "$ref": root["$ref"],
            "definitions": definitions.into_iter().collect::<Map<String, Value>>(),
        })
    };
    let mut d_in = Map::new();
    let r_in = I::json_schema(&mut d_in);
    let mut d_out = Map::new();
    let r_out = O::json_schema(&mut d_out);
    Value::Array(vec![one("input", "Input", r_in, d_in), one("output", "Output", r_out, d_out)])
}

fn bounded_integer() -> Value {
    serde_json::json!({ "type": "integer", "minimum": -9007199254740992.0, "maximum": 9007199254740992.0 })
}

impl JsonSchema for bool {
    fn json_schema(_: &mut Map<String, Value>) -> Value {
        serde_json::json!({ "type": "boolean" })
    }
}

impl JsonSchema for Integer {
    fn json_schema(d: &mut Map<String, Value>) -> Value {
        schema_ref("integer", d, |_| serde_json::json!({ "title": "Catala Integer", "oneOf": [bounded_integer(), { "type": "string" }] }))
    }
}

impl JsonSchema for Money {
    fn json_schema(d: &mut Map<String, Value>) -> Value {
        schema_ref("money", d, |_| {
            serde_json::json!({ "title": "Catala Money", "oneOf": [bounded_integer(), { "type": "number" }, { "type": "string" }] })
        })
    }
}

impl JsonSchema for Decimal {
    fn json_schema(d: &mut Map<String, Value>) -> Value {
        schema_ref("decimal", d, |_| serde_json::json!({ "title": "Catala Decimal", "oneOf": [{ "type": "number" }, { "type": "string" }] }))
    }
}

impl JsonSchema for Date {
    fn json_schema(d: &mut Map<String, Value>) -> Value {
        schema_ref("date", d, |_| {
            serde_json::json!({ "title": "Catala Date", "oneOf": [
                { "type": "string" },
                { "type": "object", "properties": { "year": { "type": "integer" }, "month": { "type": "integer" }, "day": { "type": "integer" } },
                  "required": ["day", "month", "year"], "additionalProperties": false }
            ] })
        })
    }
}

impl JsonSchema for Duration {
    fn json_schema(d: &mut Map<String, Value>) -> Value {
        schema_ref("duration", d, |_| {
            serde_json::json!({ "title": "Catala Duration", "type": "object",
                "properties": { "years": { "type": "integer" }, "months": { "type": "integer" }, "days": { "type": "integer" } },
                "additionalProperties": false })
        })
    }
}

impl JsonSchema for crate::CodeLocation {
    fn json_schema(_: &mut Map<String, Value>) -> Value {
        serde_json::json!({ "type": "object" })
    }
}

impl<T: JsonSchema> JsonSchema for Vec<T> {
    fn json_schema(d: &mut Map<String, Value>) -> Value {
        serde_json::json!({ "type": "array", "items": T::json_schema(d) })
    }
}

impl<T: JsonSchema> JsonSchema for Option<T> {
    fn json_schema(d: &mut Map<String, Value>) -> Value {
        serde_json::json!({ "oneOf": [
            { "type": "null" },
            { "type": "string", "enum": ["Absent"] },
            object_schema(vec![("Present", T::json_schema(d), true)]),
            T::json_schema(d)
        ] })
    }
}

impl<A, R> JsonSchema for Func<A, R> {
    fn json_schema(_: &mut Map<String, Value>) -> Value {
        serde_json::json!({ "title": "function", "not": {} })
    }
}

impl JsonSchema for () {
    fn json_schema(_: &mut Map<String, Value>) -> Value {
        serde_json::json!({ "type": "null" })
    }
}

macro_rules! tuple_schema {
    ($($t:ident),+) => {
        impl<$($t: JsonSchema),+> JsonSchema for ($($t,)+) {
            fn json_schema(d: &mut Map<String, Value>) -> Value {
                let items = vec![$($t::json_schema(d)),+];
                let n = items.len();
                serde_json::json!({ "type": "array", "items": items, "minItems": n, "maxItems": n })
            }
        }
    };
}

tuple_schema!(A, B);
tuple_schema!(A, B, C);
tuple_schema!(A, B, C, D);
tuple_schema!(A, B, C, D, E);
tuple_schema!(A, B, C, D, E, F);
tuple_schema!(A, B, C, D, E, F, G);
tuple_schema!(A, B, C, D, E, F, G, H);

impl JsonSchema for Month {
    fn json_schema(d: &mut Map<String, Value>) -> Value {
        schema_ref("Month", d, |_| {
            enum_schema(["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"].iter().map(|m| (*m, None)).collect())
        })
    }
}

impl JsonSchema for DayOfWeek {
    fn json_schema(d: &mut Map<String, Value>) -> Value {
        schema_ref("Day_of_week", d, |_| {
            enum_schema(["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"].iter().map(|m| (*m, None)).collect())
        })
    }
}

impl JsonSchema for crate::stdlib::monthyear::MonthYear {
    fn json_schema(d: &mut Map<String, Value>) -> Value {
        schema_ref("MonthYear", d, |d| {
            let fields = vec![("year_number", Integer::json_schema(d), true), ("month_name", Month::json_schema(d), true)];
            object_schema(fields)
        })
    }
}

impl JsonSchema for crate::stdlib::period::Period {
    fn json_schema(d: &mut Map<String, Value>) -> Value {
        schema_ref("Period", d, |d| {
            let fields = vec![("begin", Date::json_schema(d), true), ("end", Date::json_schema(d), true)];
            object_schema(fields)
        })
    }
}
