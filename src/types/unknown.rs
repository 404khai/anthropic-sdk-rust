// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The payloads of `Unknown` and `Other` variants.

use std::fmt;

use serde_json::Value;

use crate::wire::{Masked, View, Wire};

/// A value of a string enum that this version of the SDK has no variant for.
///
/// Access it through the enum, with `as_str()` or `== "value"`, which keep working when a later
/// version of the SDK adds the variant.
///
/// `as_str()` is empty in a default value. It is also empty if the field was missing or was not a
/// string in a value that the SDK accepts anyway, such as the details of an error. The enclosing
/// object still has the JSON, and writes it back when it is serialized.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct UnknownValue(Option<Box<Repr>>);

#[derive(Clone, PartialEq, Eq, Hash)]
enum Repr {
    Text(String),
    Json(Value),
}

impl UnknownValue {
    pub(crate) const EMPTY: Self = Self(None);

    pub(crate) fn new(text: String) -> Self {
        Self((!text.is_empty()).then(|| Box::new(Repr::Text(text))))
    }

    pub(crate) fn non_string(json: Value) -> Self {
        Self(Some(Box::new(Repr::Json(json))))
    }

    pub(crate) fn as_str(&self) -> &str {
        match self.0.as_deref() {
            Some(Repr::Text(text)) => text,
            _ => "",
        }
    }

    pub(crate) fn view(&self, is_open: bool) -> View<'_> {
        match self.0.as_deref() {
            Some(Repr::Json(json)) => View::InvalidEnum(json),
            _ => View::Enum {
                value: self.as_str(),
                is_known: is_open,
            },
        }
    }
}

impl fmt::Debug for UnknownValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.as_deref() {
            Some(Repr::Json(json)) => Masked(json).fmt(f),
            _ => self.as_str().fmt(f),
        }
    }
}

impl fmt::Display for UnknownValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

/// A string that its enum accepts but does not list.
///
/// Make one with the enum's `from`. Read it through the enum, with `as_str()` or `== "value"`. As
/// with [`UnknownValue`], `as_str()` can be empty.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct OtherValue(pub(crate) UnknownValue);

impl fmt::Debug for OtherValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl fmt::Display for OtherValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// JSON that matches no variant of its enum in this version of the SDK, such as an object with a
/// new value in its `type` field.
///
/// Access it through the enum, with `kind()` (if the enum has that method) or
/// `serde_json::to_value(&value)`. These keep working when a later version of the SDK adds the
/// variant.
#[derive(Clone, PartialEq)]
pub struct UnknownVariant(Option<Box<Value>>);

impl UnknownVariant {
    pub(crate) const EMPTY: Self = Self(None);

    pub(crate) fn new(json: Value) -> Self {
        Self((!json.is_null()).then(|| Box::new(json)))
    }

    /// Appends `value` to the array. If `self` is neither an array nor null, it becomes the first
    /// item of a new array.
    pub(crate) fn push(&mut self, value: &dyn Wire) {
        let list = &mut **self.0.get_or_insert_default();
        let mut items = match list.take() {
            Value::Array(items) => items,
            Value::Null => Vec::new(),
            one => vec![one],
        };
        items.push(value.view().to_value());
        *list = items.into();
    }

    pub(crate) fn as_json(&self) -> &Value {
        self.0.as_deref().unwrap_or(&Value::Null)
    }

    pub(crate) fn as_object_mut(&mut self) -> Option<&mut serde_json::Map<String, Value>> {
        self.0.as_deref_mut()?.as_object_mut()
    }
}

impl fmt::Debug for UnknownVariant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Masked(self.as_json()).fmt(f)
    }
}
