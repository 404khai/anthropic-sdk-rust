// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! JSON that is buffered until its target type is known.

use std::{borrow::Cow, fmt};

use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Number, Value};

/// A JSON value whose strings borrow from the input if they contain no escapes.
#[derive(Clone)]
pub(super) enum Node<'de> {
    Scalar(Scalar<'de>),
    Array(Vec<Node<'de>>),
    Object(Vec<(Cow<'de, str>, Node<'de>)>),
}

#[derive(Clone)]
pub(super) enum Scalar<'a> {
    Null,
    Bool(bool),
    Number(Number),
    String(Cow<'a, str>),
}

/// If any crate in the build enables serde_json's `arbitrary_precision` feature, `deserialize_any`
/// yields a number as a map with this key.
pub(super) const NUMBER_KEY: &str = "$serde_json::private::Number";

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum JsonType {
    Null,
    Bool,
    Number,
    String,
    Array,
    Object,
}

impl JsonType {
    pub(super) fn of(json: &Value) -> Self {
        match json {
            Value::Null => Self::Null,
            Value::Bool(_) => Self::Bool,
            Value::Number(_) => Self::Number,
            Value::String(_) => Self::String,
            Value::Array(_) => Self::Array,
            Value::Object(_) => Self::Object,
        }
    }

    /// Determines the type of valid JSON from its first character.
    pub(crate) fn of_text(json: &str) -> Self {
        match json.as_bytes().first() {
            Some(b'{') => Self::Object,
            Some(b'[') => Self::Array,
            Some(b'"') => Self::String,
            Some(b't' | b'f') => Self::Bool,
            Some(b'n') => Self::Null,
            _ => Self::Number,
        }
    }
}

impl fmt::Display for JsonType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Null => "null",
            Self::Bool => "a boolean",
            Self::Number => "a number",
            Self::String => "a string",
            Self::Array => "an array",
            Self::Object => "an object",
        })
    }
}

impl Node<'_> {
    pub(super) fn json_type(&self) -> JsonType {
        match self {
            Self::Scalar(Scalar::Null) => JsonType::Null,
            Self::Scalar(Scalar::Bool(_)) => JsonType::Bool,
            Self::Scalar(Scalar::Number(_)) => JsonType::Number,
            Self::Scalar(Scalar::String(_)) => JsonType::String,
            Self::Array(_) => JsonType::Array,
            Self::Object(_) => JsonType::Object,
        }
    }

    pub(super) fn as_str(&self) -> Option<&str> {
        match self {
            Self::Scalar(Scalar::String(text)) => Some(text),
            _ => None,
        }
    }

    pub(super) fn of(value: Value) -> Node<'static> {
        match value {
            Value::Null => Node::Scalar(Scalar::Null),
            Value::Bool(value) => Node::Scalar(Scalar::Bool(value)),
            Value::Number(value) => Node::Scalar(Scalar::Number(value)),
            Value::String(value) => Node::Scalar(Scalar::String(value.into())),
            Value::Array(items) => Node::Array(items.into_iter().map(Node::of).collect()),
            Value::Object(fields) => Node::Object(
                fields
                    .into_iter()
                    .map(|(key, value)| (key.into(), Node::of(value)))
                    .collect(),
            ),
        }
    }

    /// Searches for a key at any depth, including in every value of a key that appears twice.
    pub(super) fn has_key(&self, name: &str) -> bool {
        match self {
            Self::Scalar(_) => false,
            Self::Array(items) => items.iter().any(|item| item.has_key(name)),
            Self::Object(entries) => entries
                .iter()
                .any(|(key, node)| key == name || node.has_key(name)),
        }
    }

    pub(super) fn into_value(self) -> Value {
        match self {
            Self::Scalar(scalar) => scalar.into_value(),
            Self::Array(items) => items.into_iter().map(Self::into_value).collect(),
            Self::Object(entries) => Value::Object(
                entries
                    .into_iter()
                    .map(|(key, node)| (key.into_owned(), node.into_value()))
                    .collect(),
            ),
        }
    }
}

impl Scalar<'_> {
    /// Converts a 128-bit integer. Beyond 64 bits it becomes a float, unless serde_json's
    /// `arbitrary_precision` feature is enabled.
    pub(super) fn wide(value: impl fmt::Display) -> Self {
        value.to_string().parse().map_or(Self::Null, Self::Number)
    }

    pub(super) fn float(value: f64) -> Self {
        Number::from_f64(value).map_or(Self::Null, Self::Number)
    }

    pub(super) fn into_value(self) -> Value {
        match self {
            Self::Null => Value::Null,
            Self::Bool(value) => Value::Bool(value),
            Self::Number(value) => Value::Number(value),
            Self::String(value) => Value::String(value.into_owned()),
        }
    }
}

impl<'de> Deserialize<'de> for Node<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(NodeVisitor)
    }
}

struct NodeVisitor;

impl<'de> Visitor<'de> for NodeVisitor {
    type Value = Node<'de>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(Node::Scalar(Scalar::Null))
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(Node::Scalar(Scalar::Null))
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        Node::deserialize(deserializer)
    }

    fn visit_bool<E>(self, value: bool) -> Result<Self::Value, E> {
        Ok(Node::Scalar(Scalar::Bool(value)))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E> {
        Ok(Node::Scalar(Scalar::Number(value.into())))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E> {
        Ok(Node::Scalar(Scalar::Number(value.into())))
    }

    fn visit_i128<E>(self, value: i128) -> Result<Self::Value, E> {
        Ok(Node::Scalar(Scalar::wide(value)))
    }

    fn visit_u128<E>(self, value: u128) -> Result<Self::Value, E> {
        Ok(Node::Scalar(Scalar::wide(value)))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E> {
        Ok(Node::Scalar(Scalar::float(value)))
    }

    fn visit_borrowed_str<E>(self, value: &'de str) -> Result<Self::Value, E> {
        Ok(Node::Scalar(Scalar::String(Cow::Borrowed(value))))
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E> {
        Ok(Node::Scalar(Scalar::String(Cow::Owned(value.to_owned()))))
    }

    fn visit_string<E>(self, value: String) -> Result<Self::Value, E> {
        Ok(Node::Scalar(Scalar::String(Cow::Owned(value))))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = access.next_element()? {
            items.push(item);
        }
        Ok(Node::Array(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
        let mut entries = Vec::new();
        while let Some(Key(key)) = access.next_key()? {
            entries.push((key, access.next_value()?));
        }
        if let [(key, Node::Scalar(Scalar::String(text)))] = entries.as_slice()
            && key == NUMBER_KEY
            && let Ok(number) = text.parse()
        {
            return Ok(Node::Scalar(Scalar::Number(number)));
        }
        Ok(Node::Object(entries))
    }
}

/// An object key, borrowed from the input where possible.
pub(super) struct Key<'de>(pub(super) Cow<'de, str>);

impl<'de> Deserialize<'de> for Key<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(KeyVisitor)
    }
}

struct KeyVisitor;

impl<'de> Visitor<'de> for KeyVisitor {
    type Value = Key<'de>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a string key")
    }

    fn visit_borrowed_str<E>(self, value: &'de str) -> Result<Self::Value, E> {
        Ok(Key(Cow::Borrowed(value)))
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E> {
        Ok(Key(Cow::Owned(value.to_owned())))
    }

    fn visit_string<E>(self, value: String) -> Result<Self::Value, E> {
        Ok(Key(Cow::Owned(value)))
    }
}
