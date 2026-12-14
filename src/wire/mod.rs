// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! JSON serialization and deserialization for the generated types.
//!
//! A type exposes its value for reading as a [`View`], and for writing as a [`Slot`].
//! Deserialization, validation, serialization, `Debug` and each type's `field` method (which
//! returns the JSON of one field) are implemented once in terms of those two. This keeps thousands
//! of types cheap to compile.
//!
//! Deserialization continues past a field that is missing or has the wrong type: the field is left
//! empty ([`Wire::empty`]) and the object's [`Rest`] stores what was received. Unless
//! [validation](crate::types#validation) tolerates the field, the value is then rejected with an
//! error that lists its invalid fields, or returned if the call is
//! [lenient](crate::Call::lenient_responses). A field that was left empty is serialized
//! from `Rest`, as it was received.
//!
//! Terms used in this module:
//!
//! - A *union* is an enum with one variant for each form that the JSON can take. Each form is a
//!   *member* of the union.
//! - A *tag* is the JSON field, usually `type`, that names the member. An untagged union has none.
//! - A *constant* is a JSON field with one possible string value, such as the `type` of a union's
//!   member. The struct has no Rust field for it.
//!
//! A value is read in these steps. Start reading at `read::fill_from_str`.
//!
//! 1. `source` takes JSON from serde and `fill` puts it into the slots, guided by the type's
//!    [`Shape`], the static list of its fields. Each slot reports a `Fit`: whether it could hold
//!    the JSON.
//! 2. For a union, `union` picks the member first. JSON that arrives before the member is known is
//!    buffered as a `Node`.
//! 3. If the `Fit` is `Partial`, `check` lists the invalid fields.
//!
//! `write` serializes, compares and prints views, and `edit` sets fields by their JSON name.

mod check;
mod convert;
mod edit;
mod fields;
mod fill;
mod macros;
mod members;
mod node;
mod read;
mod rest;
mod shape;
mod source;
mod surrogates;
#[cfg(test)]
mod tests;
mod union;
mod write;

use std::{borrow::Cow, collections::BTreeMap, fmt, ops::ControlFlow};

use serde_json::{Map, Value};

pub use check::InvalidField;
pub(crate) use check::{
    InvalidFields, MAX_INVALID_FIELDS, declared_type, faulty_field_names, has_required_fields,
    invalid_fields, is_error_envelope, is_present, reported_fields,
};
#[allow(unused_imports, reason = "only helpers use them")]
pub(crate) use check::{validate, validate_known};
pub(crate) use convert::promote_unknown_fields;
pub(crate) use edit::{default_value, remove_field, response_ids, set_response_ids};
pub(crate) use fields::{fields, fields_up_to};
pub(crate) use fill::clear;
#[cfg(test)]
pub(crate) use macros::impl_boxed_union;
pub(crate) use macros::{object, string_enum, union_enum};
pub(crate) use members::{items, members};
pub(crate) use node::JsonType;
#[allow(unused_imports, reason = "only unions and schemas in requests use it")]
pub(crate) use read::try_from_value;
pub(crate) use read::{
    Decoded, Json, Lenient, deserialize_reply, deserialize_request, fill_from_str, from_slice,
    from_str, from_value, parse, refuse_reserved, refuse_reserved_in, short_name, valid_value,
};
pub(crate) use rest::Rest;
pub(crate) use shape::{Constant, Field, Shape, UnionShape};
pub(crate) use surrogates::read as with_lone_surrogates_replaced;
pub(crate) use union::accepts_array;
#[allow(
    unused_imports,
    reason = "unused if no union has a variant with several tag values"
)]
pub(crate) use write::text_field;
pub(crate) use write::{Masked, MaskedMap, Redacted, WithField, debug, field, secrets_of, widen};

use crate::{Date, Nullable, Timestamp};

/// A type with a JSON form.
pub(crate) trait Wire: fmt::Debug {
    /// Returns the empty value that stands in for a missing one.
    fn empty() -> Self
    where
        Self: Sized;
    fn view(&self) -> View<'_>;
    fn slot(&mut self) -> Slot<'_>;

    /// Whether this equals the value that `empty` returns.
    fn is_empty_value(&self) -> bool {
        self.view().is_empty_value()
    }
    /// Returns the name that identifies the type in errors.
    fn name() -> &'static str
    where
        Self: Sized,
    {
        std::any::type_name::<Self>()
    }
}

/// A borrowed view of a value's JSON form.
#[derive(Clone, Copy)]
pub(crate) enum View<'a> {
    /// An `Option` that is `None`, or a `Nullable` that is `Unset`.
    Unset,
    Null,
    Bool(bool),
    Integer(i64),
    F32(f32),
    F64(f64),
    Str(&'a str),
    Timestamp(Timestamp),
    Date(Date),
    Enum {
        value: &'a str,
        is_known: bool,
    },
    /// A value other than a string, received for an enum of strings.
    InvalidEnum(&'a Value),
    Json(&'a Value),
    JsonObject(&'a Map<String, Value>),
    List(&'a dyn List),
    Map(&'a dyn StringMap),
    Object(&'a dyn Object),
    /// JSON that a union has no variant for.
    Unknown {
        json: &'a Value,
        of: &'static UnionShape,
    },
}

impl<'a, T: Wire> From<&'a T> for View<'a> {
    fn from(value: &'a T) -> Self {
        value.view()
    }
}

impl<'a> From<&'a str> for View<'a> {
    fn from(text: &'a str) -> Self {
        Self::Str(text)
    }
}

/// Mutable access to a value's storage, which deserialization fills.
pub(crate) enum Slot<'a> {
    Bool(&'a mut bool),
    I32(&'a mut i32),
    I64(&'a mut i64),
    F32(&'a mut f32),
    F64(&'a mut f64),
    String(&'a mut String),
    StringLike(&'a mut dyn StringLike),
    Timestamp(&'a mut Timestamp),
    Date(&'a mut Date),
    Json(&'a mut Value),
    JsonObject(&'a mut Map<String, Value>),
    Option(&'a mut dyn OptionSlot),
    List(&'a mut dyn List),
    Map(&'a mut dyn StringMap),
    Object(&'a mut dyn Object),
    Union(&'a mut dyn Union),
    /// A field with one possible value, which is not stored.
    Constant(&'static str),
}

/// A struct that mirrors a JSON object.
pub(crate) trait Object: fmt::Debug {
    fn shape(&self) -> &'static Shape;
    /// Visits the fields, in the order that the [`Shape`] lists them.
    fn fields<'a>(&'a self, visit: &mut dyn FnMut(&[&'a dyn Wire], &'a Rest));
    fn fields_mut(&mut self, fill: &mut dyn FnMut(&mut [&mut dyn Wire], &mut Rest));
}

impl dyn Object + '_ {
    /// Like [`Object::fields`], but returns what `read` returns.
    fn with_fields<'a, R>(&'a self, read: impl FnOnce(&[&'a dyn Wire], &'a Rest) -> R) -> R {
        let (mut read, mut result) = (Some(read), None);
        self.fields(&mut |fields, rest| result = read.take().map(|read| read(fields, rest)));
        result.expect("`fields` calls its visitor")
    }

    /// Like [`Object::fields_mut`], but returns what `edit` returns.
    fn with_fields_mut<R>(&mut self, edit: impl FnOnce(&mut [&mut dyn Wire], &mut Rest) -> R) -> R {
        let (mut edit, mut result) = (Some(edit), None);
        self.fields_mut(&mut |fields, rest| result = edit.take().map(|edit| edit(fields, rest)));
        result.expect("`fields_mut` calls its visitor")
    }

    fn rest(&self) -> &Rest {
        self.with_fields(|_, rest| rest)
    }
}

/// A struct that is deserialized by starting from its empty value and filling in the fields.
pub(crate) trait EmptyObject: Object {
    fn empty() -> Self
    where
        Self: Sized;
}

/// An enum of the forms that a value can take.
pub(crate) trait Union: Wire {
    fn shape(&self) -> &'static UnionShape;
    /// Sets the union to the empty value of the named member, and returns its slot. Returns `None`
    /// for an unknown name.
    fn start(&mut self, member: &str) -> Option<Slot<'_>>;
    /// Returns the slot of the current member, or `None` if the union is `Unknown`.
    fn member(&mut self) -> Option<Slot<'_>>;
    fn set_unknown(&mut self, json: Value);
}

/// A type that any JSON string is read into.
pub(crate) trait StringLike: Wire {
    fn set(&mut self, text: Cow<'_, str>);
    /// Stores JSON that is not a string.
    fn keep(&mut self, json: Value);
}

pub(crate) trait OptionSlot {
    fn start(&mut self) -> Slot<'_>;
    fn value(&mut self) -> Option<Slot<'_>>;
    fn unset(&mut self);
    /// Stores a null, and returns whether the type can tell it from a missing value.
    fn set_null(&mut self) -> bool;
}

pub(crate) trait List {
    fn len(&self) -> usize;
    fn item(&self, index: usize) -> View<'_>;
    fn push_empty(&mut self) -> Slot<'_>;
    fn clear(&mut self);
}

pub(crate) trait StringMap {
    fn entries<'a>(&'a self, visit: &mut EntryVisitor<'_, 'a>) -> ControlFlow<()>;
    fn insert_empty(&mut self, key: String) -> Slot<'_>;
    fn clear(&mut self);
}

type EntryVisitor<'v, 'a> = dyn FnMut(&'a str, View<'a>) -> ControlFlow<()> + 'v;

macro_rules! impl_wire {
    ($($type:ty, $empty:expr, $slot:ident, |$value:ident| $view:expr;)*) => {$(
        impl Wire for $type {
            #[inline]
            fn empty() -> Self {
                $empty
            }

            #[inline]
            fn view(&self) -> View<'_> {
                let $value = self;
                $view
            }

            #[inline]
            fn slot(&mut self) -> Slot<'_> {
                Slot::$slot(self)
            }
        }
    )*};
}

impl_wire! {
    bool, false, Bool, |value| View::Bool(*value);
    i32, 0, I32, |value| View::Integer((*value).into());
    i64, 0, I64, |value| View::Integer(*value);
    f32, 0.0, F32, |value| View::F32(*value);
    f64, 0.0, F64, |value| View::F64(*value);
    String, String::new(), String, |value| View::Str(value);
    Timestamp, Timestamp::UNIX_EPOCH, Timestamp, |value| View::Timestamp(*value);
    Date, Date::UNIX_EPOCH, Date, |value| View::Date(*value);
    Value, Value::Null, Json, |value| View::Json(value);
    Map<String, Value>, Map::new(), JsonObject, |value| View::JsonObject(value);
}

impl<T: EmptyObject> Wire for T {
    fn empty() -> Self {
        EmptyObject::empty()
    }

    fn view(&self) -> View<'_> {
        View::Object(self)
    }

    fn slot(&mut self) -> Slot<'_> {
        Slot::Object(self)
    }
}

/// Returns the view of any struct, including one that does not implement `Wire`.
pub(crate) fn view_of<T: Object>(object: &T) -> View<'_> {
    View::Object(object)
}

impl<T: Object> Object for Box<T> {
    fn shape(&self) -> &'static Shape {
        T::shape(self)
    }

    fn fields<'a>(&'a self, visit: &mut dyn FnMut(&[&'a dyn Wire], &'a Rest)) {
        T::fields(self, visit);
    }

    fn fields_mut(&mut self, fill: &mut dyn FnMut(&mut [&mut dyn Wire], &mut Rest)) {
        T::fields_mut(self, fill);
    }
}

impl<T: EmptyObject> EmptyObject for Box<T> {
    fn empty() -> Self {
        Self::new(EmptyObject::empty())
    }
}

impl<T: Wire> Wire for Option<T> {
    fn empty() -> Self {
        None
    }

    fn view(&self) -> View<'_> {
        match self {
            Some(value) => value.view(),
            None => View::Unset,
        }
    }

    fn slot(&mut self) -> Slot<'_> {
        Slot::Option(self)
    }

    fn name() -> &'static str {
        T::name()
    }
}

impl<T: Wire> OptionSlot for Option<T> {
    fn start(&mut self) -> Slot<'_> {
        self.insert(T::empty()).slot()
    }

    fn value(&mut self) -> Option<Slot<'_>> {
        self.as_mut().map(T::slot)
    }

    fn unset(&mut self) {
        *self = None;
    }

    fn set_null(&mut self) -> bool {
        *self = None;
        false
    }
}

impl<T: Wire> Wire for Nullable<T> {
    fn empty() -> Self {
        Self::Unset
    }

    fn view(&self) -> View<'_> {
        match self {
            Self::Some(value) => value.view(),
            Self::Null => View::Null,
            Self::Unset => View::Unset,
        }
    }

    fn slot(&mut self) -> Slot<'_> {
        Slot::Option(self)
    }
}

impl<T: Wire> OptionSlot for Nullable<T> {
    fn start(&mut self) -> Slot<'_> {
        *self = Self::Unset;
        self.get_or_insert_with(T::empty).slot()
    }

    fn value(&mut self) -> Option<Slot<'_>> {
        self.as_option_mut().map(T::slot)
    }

    fn unset(&mut self) {
        *self = Self::Unset;
    }

    fn set_null(&mut self) -> bool {
        *self = Self::Null;
        true
    }
}

impl<T: Wire> Wire for Vec<T> {
    fn empty() -> Self {
        Self::new()
    }

    fn view(&self) -> View<'_> {
        View::List(self)
    }

    fn slot(&mut self) -> Slot<'_> {
        Slot::List(self)
    }
}

impl<T: Wire> List for Vec<T> {
    fn len(&self) -> usize {
        self.len()
    }

    fn item(&self, index: usize) -> View<'_> {
        self[index].view()
    }

    fn push_empty(&mut self) -> Slot<'_> {
        let index = self.len();
        self.push(T::empty());
        self[index].slot()
    }

    fn clear(&mut self) {
        *self = Self::new();
    }
}

impl<T: Wire> Wire for BTreeMap<String, T> {
    fn empty() -> Self {
        Self::new()
    }

    fn view(&self) -> View<'_> {
        View::Map(self)
    }

    fn slot(&mut self) -> Slot<'_> {
        Slot::Map(self)
    }
}

impl<T: Wire> StringMap for BTreeMap<String, T> {
    fn entries<'a>(&'a self, visit: &mut EntryVisitor<'_, 'a>) -> ControlFlow<()> {
        self.iter()
            .try_for_each(|(key, value)| visit(key, value.view()))
    }

    fn insert_empty(&mut self, key: String) -> Slot<'_> {
        self.entry(key)
            .and_modify(|value| *value = T::empty())
            .or_insert_with(T::empty)
            .slot()
    }

    fn clear(&mut self) {
        self.clear();
    }
}
