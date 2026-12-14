// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Fills each [`Slot`] from JSON, in a single pass where possible.

use std::borrow::Cow;

use serde_json::{Map, Value};

use super::{
    List, Object, Slot, StringMap, Union, View, Wire, check,
    node::{JsonType, Node, Scalar},
    rest::{Expected, Mismatch, Rest},
    shape::{Key, Shape},
    source::fill_node,
    union::{fill_by_shape, fill_union, sole_member},
};
use crate::{Date, Timestamp};

/// The outcome of filling a slot.
pub(super) enum Fit {
    Exact,
    /// An `Option` received null, which it cannot distinguish from a missing field.
    Null,
    /// The slot is filled, but something in it may be invalid, so the value must be validated.
    Partial,
    /// The slot cannot represent the JSON, and is left empty.
    Mismatch(Box<Mismatch>),
}

impl Fit {
    fn mismatch(json: Value, slot: Slot<'_>) -> Self {
        if let Slot::StringLike(slot) = slot {
            slot.keep(json);
            return Self::Partial;
        }
        Self::Mismatch(Box::new(Mismatch::new(json, expected(&slot))))
    }

    pub(super) fn partial_if(is_partial: bool) -> Self {
        if is_partial {
            Self::Partial
        } else {
            Self::Exact
        }
    }

    /// Returns `Mismatch`, so that an `Option` field stays `None`, if an object at any depth has a
    /// `type` other than the one its struct declares. Otherwise returns `Partial`.
    fn unless_unknown_type(value: View<'_>) -> Self {
        if check::has_unknown_type(value) {
            Self::Mismatch(Box::new(Mismatch {
                json: value.to_value(),
                expected: Expected::KnownKind,
            }))
        } else {
            Self::Partial
        }
    }

    /// Sets the union to `Unknown` if the chosen variant cannot represent the JSON.
    pub(super) fn of_union(self, union: &mut dyn Union) -> Self {
        match self {
            Self::Mismatch(mismatch) => {
                union.set_unknown(mismatch.json);
                return Self::partial_if(check::is_no_variant(union.view()));
            }
            Self::Partial if check::contains_unknown_type(union.view()) => {
                union.set_unknown(union.view().to_value());
                return self;
            }
            Self::Partial => return self,
            Self::Exact | Self::Null => {}
        }
        Self::Exact
    }
}

fn expected(slot: &Slot<'_>) -> &'static str {
    match slot {
        Slot::Bool(_) => "a boolean",
        Slot::I32(_) => "a 32-bit integer",
        Slot::I64(_) => "an integer",
        Slot::F32(_) | Slot::F64(_) => "a number",
        Slot::String(_) | Slot::StringLike(_) => "a string",
        Slot::Timestamp(_) => "a date and time such as 2026-11-01T00:00:00Z",
        Slot::Date(_) => "a date such as 2026-11-01",
        Slot::List(_) => "an array",
        Slot::JsonObject(_) | Slot::Map(_) | Slot::Object(_) => "an object",
        Slot::Constant(_) => "the constant of its type",
        Slot::Json(_) | Slot::Option(_) | Slot::Union(_) => "a value",
    }
}

/// The deserializer failed. [`Source`](super::source) stores the error.
pub(super) struct Aborted;

pub(super) type ReadResult<T> = Result<T, Aborted>;

/// The remaining items of an array.
pub(super) trait Items<'de> {
    fn fill(&mut self, list: &mut dyn List) -> ReadResult<Option<Fit>>;
    fn node(&mut self) -> ReadResult<Option<Node<'de>>>;
    fn value(&mut self) -> ReadResult<Option<Value>>;
}

/// The remaining entries of an object. After `key`, call `fill`, `node` or `value` for the value.
pub(super) trait Entries<'de> {
    fn key(&mut self) -> ReadResult<Option<Cow<'de, str>>>;
    fn fill(&mut self, slot: Slot<'_>) -> ReadResult<Fit>;
    fn node(&mut self) -> ReadResult<Node<'de>>;
    fn value(&mut self) -> ReadResult<Value>;
}

pub(super) fn fill_scalar(slot: Slot<'_>, value: Scalar<'_>) -> Fit {
    match (slot, value) {
        (Slot::String(slot), Scalar::String(text)) => *slot = text.into_owned(),
        (Slot::StringLike(slot), Scalar::String(text)) => slot.set(text),
        (Slot::Timestamp(slot), Scalar::String(text)) => match text.parse() {
            Ok(time) => *slot = time,
            Err(_) => return Fit::mismatch(text.into(), Slot::Timestamp(slot)),
        },
        (Slot::Date(slot), Scalar::String(text)) => match text.parse() {
            Ok(date) => *slot = date,
            Err(_) => return Fit::mismatch(text.into(), Slot::Date(slot)),
        },
        (Slot::Constant(constant), Scalar::String(text)) if text == constant => {}
        (Slot::Bool(slot), Scalar::Bool(value)) => *slot = value,
        (Slot::Json(slot), value) => *slot = value.into_value(),
        (Slot::Option(slot), Scalar::Null) => {
            if !slot.set_null() {
                return Fit::Null;
            }
        }
        (Slot::Option(slot), value) => {
            let fit = fill_scalar(slot.start(), value);
            if let Fit::Mismatch(_) = fit {
                slot.unset();
            }
            return fit;
        }
        (Slot::Union(slot), value) => return fill_by_shape(slot, Node::Scalar(value)),
        (mut slot, Scalar::Number(value)) => {
            if fill_number(&mut slot, &value).is_none() {
                return Fit::mismatch(Value::Number(value), slot);
            }
        }
        (slot, value) => return Fit::mismatch(value.into_value(), slot),
    }
    Fit::Exact
}

fn fill_number(slot: &mut Slot<'_>, value: &serde_json::Number) -> Option<()> {
    match slot {
        Slot::I64(slot) => **slot = integer(value)?,
        Slot::I32(slot) => **slot = integer(value)?.try_into().ok()?,
        Slot::F64(slot) => **slot = value.as_f64()?,
        #[allow(clippy::cast_possible_truncation)] // as serde deserializes an f32
        Slot::F32(slot) => {
            let narrow = value.as_f64()? as f32;
            **slot = narrow.is_finite().then_some(narrow)?;
        }
        _ => return None,
    }
    Some(())
}

/// Also accepts a float with no fractional part, because some servers write the integer 3 as 3.0.
#[allow(clippy::cast_possible_truncation)] // a whole number that is exact in an f64
fn integer(value: &serde_json::Number) -> Option<i64> {
    const EXACT: f64 = 9_007_199_254_740_992.0;
    let whole = || {
        value
            .as_f64()
            .filter(|n| value.is_f64() && n.fract() == 0.0 && n.abs() <= EXACT)
    };
    value.as_i64().or_else(|| whole().map(|n| n as i64))
}

pub(super) fn fill_array(slot: Slot<'_>, items: &mut dyn Items<'_>) -> ReadResult<Fit> {
    match slot {
        Slot::List(list) => return fill_list(list, items),
        Slot::Option(slot) => {
            let mut fit = fill_array(slot.start(), items)?;
            if let (Fit::Partial, Some(Slot::List(list))) = (&fit, slot.value()) {
                fit = Fit::unless_unknown_type(View::List(list));
            }
            if let Fit::Mismatch(_) = fit {
                slot.unset();
            }
            return Ok(fit);
        }
        Slot::Json(slot) => *slot = rest_of_array(Vec::new(), items)?,
        Slot::Union(union) => {
            if let Some(slot) = sole_member(union, JsonType::Array).and_then(|m| union.start(m)) {
                return Ok(fill_array(slot, items)?.of_union(union));
            }
            let mut nodes = Vec::new();
            while let Some(node) = items.node()? {
                nodes.push(node);
            }
            return Ok(fill_by_shape(union, Node::Array(nodes)));
        }
        slot => return Ok(Fit::mismatch(rest_of_array(Vec::new(), items)?, slot)),
    }
    Ok(Fit::Exact)
}

pub(super) fn fill_entries(slot: Slot<'_>, entries: &mut dyn Entries<'_>) -> ReadResult<Fit> {
    match slot {
        Slot::Object(object) => return fill_struct(object, entries),
        Slot::Union(union) => return fill_union(union, entries),
        Slot::Option(slot) => {
            let mut fit = fill_entries(slot.start(), entries)?;
            match (&fit, slot.value()) {
                (Fit::Partial, Some(Slot::Object(object))) => {
                    fit = Fit::unless_unknown_type(View::Object(object));
                }
                (Fit::Partial, Some(Slot::Map(map))) => {
                    fit = Fit::unless_unknown_type(View::Map(map));
                }
                _ => {}
            }
            if let Fit::Mismatch(_) = fit {
                slot.unset();
            }
            return Ok(fit);
        }
        Slot::Map(map) => return fill_map(map, entries),
        Slot::JsonObject(slot) => *slot = rest_of_object(Map::new(), entries)?,
        Slot::Json(slot) => *slot = rest_of_object(Map::new(), entries)?.into(),
        slot => {
            return Ok(Fit::mismatch(
                rest_of_object(Map::new(), entries)?.into(),
                slot,
            ));
        }
    }
    Ok(Fit::Exact)
}

fn rest_of_array(mut read: Vec<Value>, items: &mut dyn Items<'_>) -> ReadResult<Value> {
    while let Some(value) = items.value()? {
        read.push(value);
    }
    Ok(Value::Array(read))
}

pub(super) fn rest_of_object(
    mut read: Map<String, Value>,
    entries: &mut dyn Entries<'_>,
) -> ReadResult<Map<String, Value>> {
    while let Some(key) = entries.key()? {
        read.insert(key.into_owned(), entries.value()?);
    }
    Ok(read)
}

/// Fills a list. One mismatched item makes the whole list a mismatch.
fn fill_list(list: &mut dyn List, items: &mut dyn Items<'_>) -> ReadResult<Fit> {
    let mut is_partial = false;
    while let Some(fit) = items.fill(list)? {
        is_partial |= matches!(fit, Fit::Partial);
        if let Fit::Mismatch(mut mismatch) = fit {
            let mut read: Vec<_> = (0..list.len() - 1)
                .map(|i| list.item(i).to_value())
                .collect();
            read.push(mismatch.json);
            list.clear();
            *mismatch = Mismatch::new(rest_of_array(read, items)?, "an array of valid items");
            return Ok(Fit::Mismatch(mismatch));
        }
    }
    Ok(Fit::partial_if(is_partial))
}

fn fill_map(map: &mut dyn StringMap, entries: &mut dyn Entries<'_>) -> ReadResult<Fit> {
    let mut is_partial = false;
    while let Some(key) = entries.key()? {
        let fit = entries.fill(map.insert_empty(key.clone().into_owned()))?;
        is_partial |= matches!(fit, Fit::Partial);
        if let Fit::Mismatch(mut mismatch) = fit {
            let mut read = Map::new();
            View::Map(map).for_each_entry(|key, value| {
                read.insert(key.to_owned(), value.to_value());
            });
            read.insert(key.into_owned(), mismatch.json);
            map.clear();
            let json = rest_of_object(read, entries)?.into();
            *mismatch = Mismatch::new(json, "an object of valid values");
            return Ok(Fit::Mismatch(mismatch));
        }
    }
    Ok(Fit::partial_if(is_partial))
}

fn fill_struct(object: &mut dyn Object, entries: &mut dyn Entries<'_>) -> ReadResult<Fit> {
    let shape = object.shape();
    object.with_fields_mut(|slots, rest| fill_fields(shape, slots, rest, entries))
}

fn fill_fields(
    shape: &'static Shape,
    slots: &mut [&mut dyn Wire],
    rest: &mut Rest,
    entries: &mut dyn Entries<'_>,
) -> ReadResult<Fit> {
    let mut is_partial = false;
    let mut seen = 0_u64;
    let mut next = 0;
    while let Some(key) = entries.key()? {
        let index = match shape.find(&key, next) {
            Key::Field(index) => {
                next = index + 1;
                index
            }
            Key::Constant(index) => slots.len() + index,
            Key::Ignored => {
                entries.value()?;
                continue;
            }
            Key::Unknown => {
                let value = entries.value()?;
                rest.unknown_fields_mut().insert(key.into_owned(), value);
                continue;
            }
        };
        // If a key appears more than once, the last value wins.
        let bit = u32::try_from(index)
            .ok()
            .and_then(|index| 1_u64.checked_shl(index));
        if bit.is_none_or(|bit| seen & bit != 0) {
            if let Some(field) = slots.get_mut(index) {
                clear(field.slot());
            }
            rest.set_mismatch(shape.name(index), None);
        }
        seen |= bit.unwrap_or(0);
        let fit = match index.checked_sub(slots.len()) {
            Some(constant) => entries.fill(Slot::Constant(shape.constants[constant].value))?,
            None => entries.fill(slots[index].slot())?,
        };
        let is_flagged = matches!(fit, Fit::Null) || index >= slots.len();
        rest.set_flag(index, is_flagged && !shape.is_required(index));
        is_partial |= matches!(fit, Fit::Partial | Fit::Mismatch(_));
        if let Fit::Mismatch(mismatch) = fit {
            rest.set_mismatch(shape.name(index), Some(*mismatch));
        }
    }
    fill_defaults(shape, slots, rest);
    Ok(Fit::partial_if(is_partial || rest.may_miss_required(shape)))
}

fn fill_defaults(shape: &Shape, slots: &mut [&mut dyn Wire], rest: &mut Rest) {
    if !shape.has_defaults {
        return;
    }
    for (index, field) in shape.fields.iter().enumerate() {
        if field.default.is_some()
            && let View::InvalidEnum(Value::Null)
            | View::Unknown {
                json: Value::Null, ..
            } = slots[index].view()
            && !rest.is_flagged(index)
        {
            rest.set_mismatch(field.name, Some(Mismatch::new(Value::Null, "a value")));
        }
        let is_null = || {
            rest.mismatch(field.name)
                .is_some_and(|it| it.json.is_null())
        };
        if let Some(default) = field.default
            && (rest.is_flagged(index) || is_null())
            && let Ok(default) = serde_json::from_str(default)
        {
            fill_node(slots[index].slot(), default);
        }
    }
}

pub(crate) fn clear(slot: Slot<'_>) {
    match slot {
        Slot::Bool(slot) => *slot = false,
        Slot::I32(slot) => *slot = 0,
        Slot::I64(slot) => *slot = 0,
        Slot::F32(slot) => *slot = 0.0,
        Slot::F64(slot) => *slot = 0.0,
        Slot::String(slot) => slot.clear(),
        Slot::StringLike(slot) => slot.set("".into()),
        Slot::Timestamp(slot) => *slot = Timestamp::UNIX_EPOCH,
        Slot::Date(slot) => *slot = Date::UNIX_EPOCH,
        Slot::Json(slot) => *slot = Value::Null,
        Slot::JsonObject(slot) => slot.clear(),
        Slot::Option(slot) => slot.unset(),
        Slot::List(slot) => slot.clear(),
        Slot::Map(slot) => slot.clear(),
        Slot::Union(slot) => slot.set_unknown(Value::Null),
        Slot::Constant(_) => {}
        Slot::Object(object) => {
            let shape = object.shape();
            object.fields_mut(&mut |slots, rest| {
                for field in slots {
                    clear(field.slot());
                }
                *rest = Rest::absent(shape);
            });
        }
    }
}
