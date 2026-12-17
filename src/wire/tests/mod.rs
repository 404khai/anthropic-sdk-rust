// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

#![allow(dead_code, unreachable_pub, clippy::cmp_owned, clippy::nonminimal_bool)]

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use super::{
    InvalidFields, Lenient, Rest, Wire, faulty_field_names, from_value, impl_boxed_union, object,
    string_enum, union_enum,
};
use crate::{
    Date, Timestamp, Unvalidated,
    types::{UnknownValue, UnknownVariant},
};

mod derive;
mod fields;
mod problems;
mod requests;
mod unions;
mod unvalidated;

/// The JSON of a field, whether or not the type lists it.
fn field(value: &impl Wire, name: &str) -> Option<Value> {
    super::field(value.view(), name)
}

#[derive(Clone)]
struct Reply {
    count: i64,
    note: Option<String>,
    label: Option<String>,
    inner: Inner,
    light: Light,
    speed: Light,
    shapes: Vec<Shape>,
    tags: BTreeMap<String, Option<String>>,
    r#at: Timestamp,
    token: String,
    rest: Rest,
}

object! {
    reply Reply ["type" = "reply"] {
        count: required => i64,
        note: nullable => Option<String>,
        label: optional => Option<String>,
        inner: required => Unvalidated<Inner>,
        light: required => Light,
        speed: required.or("\"green\"") => Light,
        shapes: required => Vec<Unvalidated<Shape>>,
        tags: required => BTreeMap<String, Option<String>>,
        r#at: required => Timestamp,
        token: required.named("api-token").secret() => String,
    }
}

#[derive(Clone)]
struct Inner {
    n: i32,
    rest: Rest,
}

object! { both Inner { n: required => i32 } }

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Light {
    Red,
    Green,
    Unknown(UnknownValue),
}

impl Light {
    fn as_str(&self) -> &str {
        match self {
            Self::Red => "red",
            Self::Green => "green",
            Self::Unknown(value) => value.as_str(),
        }
    }

    fn known(text: &str) -> Option<Self> {
        [Self::Red, Self::Green]
            .into_iter()
            .find(|light| light.as_str() == text)
    }
}

string_enum!(Light);

#[derive(Clone, Debug, PartialEq)]
enum Shape {
    Circle(Circle),
    Nested(Nested),
    Unknown(UnknownVariant),
}

/// Stands in for the `kind` method that `union_enum` needs.
macro_rules! kind {
    ($name:ident, $tag:literal) => {
        impl $name {
            fn kind(&self) -> &str {
                crate::wire::text_field(self.view(), $tag)
            }
        }
    };
}
use kind;

impl_boxed_union!(Shape);
kind!(Shape, "type");
union_enum! { both Shape by "type" { Circle(Circle, as_circle) = "circle", Nested = "nested" } }

#[derive(Clone)]
struct Circle {
    radius: f64,
    inside: Option<Box<Shape>>,
    rest: Rest,
}

object! {
    both Circle ["type" = "circle"] { radius: required => f64, inside: optional => Option<Unvalidated<Shape>> }
}

#[derive(Clone, Debug, PartialEq)]
enum Nested {
    Dot(Dot),
    Unknown(UnknownVariant),
}

kind!(Nested, "sub");
union_enum! { both Nested by "sub" { Dot = "dot" } }

#[derive(Clone)]
struct Dot {
    rest: Rest,
}

object! { both Dot ["type" = "nested", "sub" = "dot", "extra": optional = "x"] {} }

#[derive(Clone, Debug, PartialEq)]
enum Loose {
    Light(Light),
    Text(String),
    Whole(i64),
    Number(f64),
    List(Vec<Inner>),
    Inner(Inner),
    Pair(Pair),
    Circle(Circle),
    Shape(Nested),
    Map(BTreeMap<String, bool>),
    Unknown(UnknownVariant),
}

union_enum! { both Loose { Light, Text, Whole, Number, List, Inner, Pair, Circle, Shape, Map } }

#[derive(Clone)]
struct Pair {
    n: i32,
    m: Option<i32>,
    rest: Rest,
}

object! { both Pair { n: required, m: optional } }

#[derive(Clone)]
struct Params {
    name: String,
    limit: crate::Nullable<i64>,
    shapes: Option<Vec<Shape>>,
    header: Option<String>,
    rest: Rest,
}

object! {
    request Params ["kind" = "params"] {
        name: required,
        limit: optional.or_null(),
        shapes: optional,
    }
    beside { header }
    ignoring "stream"
}

#[derive(Clone)]
struct Plain {
    flag: bool,
    small: i32,
    single: f32,
    double: f64,
    day: Date,
    numbers: Vec<i64>,
    object: Map<String, Value>,
    any: Value,
    maybe_any: Option<Value>,
    by_name: BTreeMap<String, Inner>,
    rest: Rest,
}

object! {
    both Plain {
        flag: required,
        small: required,
        single: required,
        double: required,
        day: required,
        numbers: required,
        object: required,
        any: required,
        maybe_any: optional,
        by_name: required,
    }
}

fn plain() -> Value {
    json!({
        "flag": true,
        "small": -7,
        "single": 4.4,
        "double": 0.1,
        "day": "2024-02-29",
        "numbers": [1, 2],
        "object": { "a": [1], "b": null },
        "any": [{ "c": 1 }],
        "maybe_any": [1, "two"],
        "by_name": { "a": { "n": 1 }, "b": { "n": 2 }, "c": { "n": 3 } },
    })
}

fn whole() -> Value {
    json!({
        "type": "reply",
        "count": 3,
        "note": null,
        "inner": { "n": 1 },
        "light": "red",
        "speed": "red",
        "shapes": [{ "type": "circle", "radius": 1.5 }],
        "tags": { "a": null },
        "at": "2026-01-01T00:00:00Z",
        "api-token": "t",
    })
}

fn with(key: &str, value: Option<Value>) -> Value {
    let Value::Object(mut fields) = whole() else {
        unreachable!()
    };
    fields.retain(|name, _| name != key);
    fields.extend(value.map(|value| (key.to_owned(), value)));
    fields.into()
}

/// From text and from a value, which have to agree.
fn read<T: serde::de::DeserializeOwned + PartialEq + std::fmt::Debug>(json: &Value) -> T {
    let value: T = serde_json::from_str(&json.to_string()).unwrap();
    assert_eq!(value, serde_json::from_value(json.clone()).unwrap());
    assert_eq!(
        value,
        serde_json::from_reader(json.to_string().as_bytes()).unwrap()
    );
    value
}

fn written(value: &impl serde::Serialize) -> Value {
    let text = serde_json::to_string(value).unwrap();
    let json = serde_json::to_value(value).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), json);
    assert_eq!(
        text.len(),
        json.to_string().len(),
        "a key was written twice: {text}"
    );
    json
}

/// The name of the variant that the JSON reads as, which has to write it back the same.
fn variant<T>(json: &Value) -> String
where
    T: Wire + serde::de::DeserializeOwned + serde::Serialize + PartialEq,
{
    let value: T = lenient(json);
    assert_eq!(refusal::<T>(json), problems(&value));
    assert_eq!(written(&value), *json);
    format!("{value:?}").split('(').next().unwrap().to_owned()
}

/// As `read`, with what does not fit left empty.
fn lenient<T: Wire + PartialEq>(json: &Value) -> T {
    let value: T = super::from_str(&json.to_string()).unwrap();
    let Lenient(from_value) = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(value, from_value);
    value
}

/// Why the JSON is refused; empty if it is not.
fn refusal<T: serde::de::DeserializeOwned>(json: &Value) -> String {
    let refusal = |read: serde_json::Result<T>| read.err().map(|error| error.to_string());
    let from_text = refusal(serde_json::from_str(&json.to_string()));
    let from_value = refusal(serde_json::from_value(json.clone()));
    assert_eq!(from_text, from_value);
    from_text.unwrap_or_default()
}

fn problems(value: &impl Wire) -> String {
    InvalidFields(super::invalid_fields(value.view())).to_string()
}
