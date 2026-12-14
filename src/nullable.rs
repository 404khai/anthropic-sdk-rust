// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A request field with three states.

use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap},
    fmt,
    marker::PhantomData,
    ops::Deref,
};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Visitor};
use serde_json::{Map, Value};

use crate::{Date, Timestamp};

/// A field that can have a value, be sent as `null`, or be left out.
///
/// Setters of such fields take the value or a `Nullable<T>`. [`Null`](Self::Null) often clears a
/// stored value, and [`Unset`](Self::Unset) keeps it. An `Option` has to say which one its `None`
/// stands for, with a method of [`OptionExt`]:
///
/// ```
/// use anthropic::{Nullable, OptionExt as _};
///
/// let name: Option<&str> = None;
/// let cleared: Nullable<String> = name.or_null();
/// let kept: Nullable<String> = name.or_unset();
/// assert_eq!(cleared, Nullable::Null);
/// assert_eq!(kept, Nullable::Unset);
/// ```
///
/// A map whose values can be null takes `[("team", "search")]` or `[("old", None)]`, and for both at
/// once `[("team", Some("search".into())), ("old", None)]`.
///
/// In a struct of your own, `#[serde(default)]` reads a missing field as `Unset`, and
/// `#[serde(skip_serializing_if = "Nullable::is_unset")]` leaves `Unset` out. Without the first, a
/// missing field is an error. Without the second, `Unset` is written as `null`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Nullable<T> {
    /// The value is sent.
    Some(T),
    /// `null` is sent.
    Null,
    /// The field is left out.
    #[default]
    Unset,
}

impl<T> Nullable<T> {
    /// Converts `None` to [`Unset`](Self::Unset), and keeps the type of the value.
    pub(crate) fn some_or_unset(value: Option<T>) -> Self {
        value.map_or(Self::Unset, Self::Some)
    }

    /// Returns `true` if there is a value.
    #[must_use]
    pub const fn is_some(&self) -> bool {
        matches!(self, Self::Some(_))
    }

    /// Returns `true` if `null` is sent.
    #[must_use]
    pub const fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    /// Returns `true` if the field is left out.
    #[must_use]
    pub const fn is_unset(&self) -> bool {
        matches!(self, Self::Unset)
    }

    /// Returns the value, if there is one.
    #[must_use]
    pub fn into_option(self) -> Option<T> {
        match self {
            Self::Some(value) => Some(value),
            Self::Null | Self::Unset => None,
        }
    }

    /// Borrows the value, if there is one.
    #[must_use]
    pub const fn as_option(&self) -> Option<&T> {
        match self {
            Self::Some(value) => Some(value),
            Self::Null | Self::Unset => None,
        }
    }

    /// Mutably borrows the value, if there is one.
    #[must_use]
    pub const fn as_option_mut(&mut self) -> Option<&mut T> {
        match self {
            Self::Some(value) => Some(value),
            Self::Null | Self::Unset => None,
        }
    }

    /// Borrows the value, and keeps `Null` and `Unset`.
    #[must_use]
    pub const fn as_ref(&self) -> Nullable<&T> {
        match self {
            Self::Some(value) => Nullable::Some(value),
            Self::Null => Nullable::Null,
            Self::Unset => Nullable::Unset,
        }
    }

    /// Borrows the value as its target, such as a `&str`, and keeps `Null` and `Unset`.
    #[must_use]
    pub fn as_deref(&self) -> Nullable<&T::Target>
    where
        T: Deref,
    {
        self.as_ref().map(Deref::deref)
    }

    /// Converts the value, and keeps `Null` and `Unset`.
    pub fn map<U>(self, convert: impl FnOnce(T) -> U) -> Nullable<U> {
        match self {
            Self::Some(value) => Nullable::Some(convert(value)),
            Self::Null => Nullable::Null,
            Self::Unset => Nullable::Unset,
        }
    }

    /// Returns the value, after setting it to the result of `make` if there was none.
    pub fn get_or_insert_with(&mut self, make: impl FnOnce() -> T) -> &mut T {
        if !self.is_some() {
            *self = Self::Some(make());
        }
        match self {
            Self::Some(value) => value,
            Self::Null | Self::Unset => unreachable!("a value was just set"),
        }
    }

    /// Returns the value, after setting it to the default if there was none.
    pub fn get_or_insert_default(&mut self) -> &mut T
    where
        T: Default,
    {
        self.get_or_insert_with(T::default)
    }
}

/// Methods that convert an `Option` to a [`Nullable`] and say what its `None` stands for. They also
/// convert the value, for example from `&str` to `String`.
///
/// This trait is sealed: it cannot be implemented outside this crate.
#[expect(private_bounds, reason = "sealed")]
pub trait OptionExt<T>: sealed::Sealed {
    /// Converts `None` to [`Null`](Nullable::Null).
    #[must_use]
    fn or_null<U>(self) -> Nullable<U>
    where
        T: Into<Nullable<U>>;

    /// Converts `None` to [`Unset`](Nullable::Unset).
    #[must_use]
    fn or_unset<U>(self) -> Nullable<U>
    where
        T: Into<Nullable<U>>;
}

impl<T> OptionExt<T> for Option<T> {
    fn or_null<U>(self) -> Nullable<U>
    where
        T: Into<Nullable<U>>,
    {
        self.map_or(Nullable::Null, Into::into)
    }

    fn or_unset<U>(self) -> Nullable<U>
    where
        T: Into<Nullable<U>>,
    {
        self.map_or(Nullable::Unset, Into::into)
    }
}

/// A value for a field that can be null or left out, or a [`Nullable`].
///
/// An `Option` does not compile, since its `None` could stand for either:
///
/// ```compile_fail,E0277
/// fn set(_: impl anthropic::IntoNullable<String>) {}
/// set(None::<String>);
/// ```
///
/// Call a method of [`OptionExt`] on it. Every type that converts into a `Nullable<T>` implements
/// this trait.
#[diagnostic::on_unimplemented(
    message = "`{Self}` does not convert into a `Nullable<{T}>`",
    note = "call `or_null()` or `or_unset()` on an `Option`, to say what its `None` stands for",
    note = "both methods come with `use anthropic::OptionExt as _;`"
)]
pub trait IntoNullable<T>: Into<Nullable<T>> {}

#[diagnostic::do_not_recommend]
impl<T, V: Into<Nullable<T>>> IntoNullable<T> for V {}

impl<T> From<Nullable<T>> for Option<T> {
    fn from(value: Nullable<T>) -> Self {
        value.into_option()
    }
}

impl<'a, T> From<&'a Nullable<T>> for Option<&'a T> {
    fn from(value: &'a Nullable<T>) -> Self {
        value.as_option()
    }
}

/// `Unset` is written as `null`, unless the field is skipped.
impl<T: Serialize> Serialize for Nullable<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_newtype_struct("Nullable", &self.as_option())
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Nullable<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Present<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for Present<T> {
            type Value = Nullable<T>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a value or null")
            }

            fn visit_newtype_struct<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
            where
                D: Deserializer<'de>,
            {
                let value = Option::deserialize(deserializer)?;
                Ok(value.map_or(Nullable::Null, Nullable::Some))
            }

            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(Nullable::Null)
            }
        }

        // serde reads a missing field as `None` if it is asked for an `Option` directly.
        deserializer.deserialize_newtype_struct("Nullable", Present(PhantomData))
    }
}

// One impl for every `T` would conflict with those that let a setter take `"text"` or an enum's
// variant. The types of the API have theirs beside them.
macro_rules! from_values {
    ($($from:ty => $to:ty),* $(,)?) => {$(
        impl From<$from> for Nullable<$to> {
            #[inline]
            fn from(value: $from) -> Self {
                Self::Some(value.into())
            }
        }
    )*};
}

from_values! {
    bool => bool,
    i32 => i32,
    i64 => i64,
    f32 => f32,
    f64 => f64,
    String => String,
    &str => String,
    &String => String,
    Box<str> => String,
    Cow<'_, str> => String,
    Map<String, Value> => Map<String, Value>,
    Map<String, Value> => Value,
    Vec<Value> => Value,
    bool => Value,
    i32 => Value,
    u32 => Value,
    u64 => Value,
    i64 => Value,
    f64 => Value,
    String => Value,
    &str => Value,
}

impl From<Value> for Nullable<Value> {
    fn from(value: Value) -> Self {
        if value.is_null() {
            Self::Null
        } else {
            Self::Some(value)
        }
    }
}

impl<T: Into<Timestamp>> From<T> for Nullable<Timestamp> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

impl<T: Into<Date>> From<T> for Nullable<Date> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

impl<T, U: Into<T>> From<Vec<U>> for Nullable<Vec<T>> {
    fn from(items: Vec<U>) -> Self {
        Self::Some(items.into_iter().map(Into::into).collect())
    }
}

impl<T, U: Into<T>, const N: usize> From<[U; N]> for Nullable<Vec<T>> {
    fn from(items: [U; N]) -> Self {
        Self::Some(items.into_iter().map(Into::into).collect())
    }
}

impl<'a, T, U> From<&'a [U]> for Nullable<Vec<T>>
where
    &'a U: Into<T>,
{
    fn from(items: &'a [U]) -> Self {
        Self::Some(items.iter().map(Into::into).collect())
    }
}

impl<'a, T, U> From<&'a Vec<U>> for Nullable<Vec<T>>
where
    &'a U: Into<T>,
{
    fn from(items: &'a Vec<U>) -> Self {
        items.as_slice().into()
    }
}

impl<V> From<BTreeMap<String, V>> for Nullable<BTreeMap<String, V>> {
    fn from(entries: BTreeMap<String, V>) -> Self {
        Self::Some(entries)
    }
}

impl<V: Clone> From<&BTreeMap<String, V>> for Nullable<BTreeMap<String, V>> {
    fn from(entries: &BTreeMap<String, V>) -> Self {
        Self::Some(entries.clone())
    }
}

impl<V, S> From<HashMap<String, V, S>> for Nullable<BTreeMap<String, V>> {
    fn from(entries: HashMap<String, V, S>) -> Self {
        Self::Some(entries.into_iter().collect())
    }
}

impl<K: Into<String>, V, const N: usize> From<[(K, V); N]> for Nullable<BTreeMap<String, V>> {
    fn from(entries: [(K, V); N]) -> Self {
        let entries = entries.into_iter();
        Self::Some(entries.map(|(key, value)| (key.into(), value)).collect())
    }
}

impl<K: Into<String>, V> From<Vec<(K, V)>> for Nullable<BTreeMap<String, V>> {
    fn from(entries: Vec<(K, V)>) -> Self {
        let entries = entries.into_iter();
        Self::Some(entries.map(|(key, value)| (key.into(), value)).collect())
    }
}

impl From<BTreeMap<String, String>> for Nullable<BTreeMap<String, Option<String>>> {
    fn from(entries: BTreeMap<String, String>) -> Self {
        let entries = entries.into_iter();
        Self::Some(entries.map(|(key, value)| (key, Some(value))).collect())
    }
}

impl From<&BTreeMap<String, String>> for Nullable<BTreeMap<String, Option<String>>> {
    fn from(entries: &BTreeMap<String, String>) -> Self {
        entries.clone().into()
    }
}

impl<S> From<HashMap<String, String, S>> for Nullable<BTreeMap<String, Option<String>>> {
    fn from(entries: HashMap<String, String, S>) -> Self {
        entries.into_iter().collect::<BTreeMap<_, _>>().into()
    }
}

macro_rules! from_text_entries {
    ($($from:ty => $to:ty),* $(,)?) => {$(
        impl<K: Into<String>, const N: usize> From<[(K, $from); N]>
            for Nullable<BTreeMap<String, $to>>
        {
            fn from(entries: [(K, $from); N]) -> Self {
                entries.map(|(key, value)| (key, <$to>::from(String::from(value)))).into()
            }
        }

        impl<K: Into<String>> From<Vec<(K, $from)>> for Nullable<BTreeMap<String, $to>> {
            fn from(entries: Vec<(K, $from)>) -> Self {
                let entries = entries.into_iter();
                let entries = entries.map(|(key, value)| (key, <$to>::from(String::from(value))));
                entries.collect::<Vec<_>>().into()
            }
        }
    )*};
}

from_text_entries! {
    &str => String,
    &String => String,
    Box<str> => String,
    Cow<'_, str> => String,
    Box<str> => Option<String>,
    Cow<'_, str> => Option<String>,
    &str => Option<String>,
    &String => Option<String>,
    String => Option<String>,
}

/// A number, a `bool` or JSON, or an `Option` of it. Setters of required fields that can be null
/// accept it: `None` sends `null`. A [`Nullable`] is refused, since such a field cannot be left out:
///
/// ```compile_fail,E0277
/// fn set(_: impl anthropic::ValueOrNull<i64>) {}
/// set(anthropic::Nullable::<i64>::Unset);
/// ```
///
/// This trait is sealed: it cannot be implemented outside this crate.
pub trait ValueOrNull<T>: sealed::IntoOption<T> {}

#[diagnostic::do_not_recommend]
impl<T, V: sealed::IntoOption<T>> ValueOrNull<T> for V {}

mod sealed {
    pub(crate) trait Sealed {}

    impl<T> Sealed for Option<T> {}

    pub trait IntoOption<T> {
        fn into_option(self) -> Option<T>;
    }

    impl<T> IntoOption<T> for Option<T> {
        fn into_option(self) -> Self {
            self
        }
    }

    macro_rules! values {
        ($($value:ty),*) => {$(
            impl IntoOption<Self> for $value {
                fn into_option(self) -> Option<Self> {
                    Some(self)
                }
            }
        )*};
    }

    values!(bool, i32, i64, f32, f64, serde_json::Value);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn borrowing_keeps_null_and_unset_apart() {
        assert_eq!(Nullable::<String>::Null.as_deref(), Nullable::Null);
        assert_eq!(Nullable::<String>::Unset.as_deref(), Nullable::Unset);
        assert_eq!(Nullable::<String>::Null.as_ref(), Nullable::Null);
        assert_eq!(Nullable::<String>::Unset.as_ref(), Nullable::Unset);
        let text = Nullable::Some("a".to_owned());
        assert_eq!(text.as_deref(), Nullable::Some("a"));
    }

    #[derive(Debug, Deserialize, PartialEq, Serialize)]
    struct Patch {
        name: Nullable<String>,
        #[serde(default, skip_serializing_if = "Nullable::is_unset")]
        note: Nullable<String>,
    }

    #[derive(Deserialize)]
    struct Outer {
        #[serde(flatten)]
        patch: Patch,
    }

    #[test]
    fn an_option_says_what_none_stands_for() {
        fn sent(name: impl IntoNullable<String>) -> Nullable<String> {
            name.into()
        }
        assert_eq!(sent(Some("a").or_null()), sent("a"));
        assert_eq!(sent(Some("a").or_unset()), sent("a"));
        assert_eq!(sent(None::<&str>.or_null()), Nullable::Null);
        assert_eq!(sent(None::<&str>.or_unset()), Nullable::Unset);
        let items: Nullable<Vec<String>> = Some(["a"]).or_unset();
        assert_eq!(items, ["a"].into());
        let json: Nullable<Value> = Some(Value::Null).or_unset();
        assert_eq!(json, Nullable::Null);
    }

    #[test]
    fn a_vec_of_text_pairs_converts_like_an_array() {
        type Patch = Nullable<BTreeMap<String, Option<String>>>;
        let owned = vec![("a".to_owned(), "b".to_owned())];
        assert_eq!(Patch::from(owned), Patch::from([("a", "b")]));
        assert_eq!(Patch::from(vec![("a", "b")]), Patch::from([("a", "b")]));
        assert_eq!(Patch::from(vec![("a", None)]), Patch::from([("a", None)]));
    }

    #[test]
    fn a_missing_field_is_never_null() {
        let error = serde_json::from_str::<Patch>("{}").unwrap_err();
        assert!(error.to_string().contains("missing field"), "{error}");
        assert!(serde_json::from_value::<Outer>(json!({})).is_err());
        for json in [
            json!({ "name": null }),
            json!({ "name": "a", "note": null }),
        ] {
            let patch: Patch = serde_json::from_str(&json.to_string()).unwrap();
            assert_eq!(json!(patch), json);
            let outer: Outer = serde_json::from_value(json).unwrap();
            assert_eq!(outer.patch, patch);
        }
    }

    #[test]
    fn json_null_is_null_and_a_value_is_not_replaced() {
        assert_eq!(Nullable::from(Value::Null), Nullable::<Value>::Null);
        assert_eq!(Nullable::from(json!(1)), Nullable::Some(json!(1)));
        for (mut value, expected) in [
            (Nullable::Some(1), 1),
            (Nullable::Null, 2),
            (Nullable::Unset, 2),
        ] {
            assert_eq!(*value.get_or_insert_with(|| 2), expected);
        }
    }
}
