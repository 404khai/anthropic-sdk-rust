// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What an object stores besides its fields: flags, unknown fields and JSON of the wrong type.

use std::sync::LazyLock;

use serde_json::{Map, Value};

use crate::call::ResponseIds;

use super::shape::{Key, Presence, Shape};

/// The parts of an object's JSON that its fields cannot represent.
///
/// Each field and constant has one flag. What a set flag means depends on the kind of key:
///
/// - A required field or constant is missing.
/// - An optional field is null, unless it is a `Nullable`, which stores that itself.
/// - An optional constant is included when the object is serialized.
///
/// Many objects have a flag set, so the first 64 flags are stored inline to avoid an allocation.
#[derive(Clone, Default)]
pub(crate) struct Rest {
    flags: u64,
    overflow: Option<Box<Overflow>>,
}

#[derive(Clone, Default)]
struct Overflow {
    unknown_fields: Map<String, Value>,
    mismatches: Vec<(&'static str, Mismatch)>,
    /// The required constants that the caller removed with `remove_field`.
    omitted_constants: Vec<&'static str>,
    response: Option<ResponseIds>,
    /// The flags of the fields after the first 64.
    flags: Vec<usize>,
}

/// JSON that a field's type cannot represent.
#[derive(Clone, PartialEq)]
pub(super) struct Mismatch {
    pub(super) json: Value,
    pub(super) expected: Expected,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Expected {
    /// A JSON type as error messages name it, such as "a string".
    Type(&'static str),
    /// An object in the JSON, at any depth, has a `type` other than the one its struct declares.
    KnownKind,
}

impl Mismatch {
    pub(super) fn new(json: Value, expected: &'static str) -> Self {
        let expected = Expected::Type(expected);
        Self { json, expected }
    }
}

static NO_FIELDS: LazyLock<Map<String, Value>> = LazyLock::new(Map::new);

const INLINE_FLAGS: usize = u64::BITS as usize;

impl Rest {
    /// The `Rest` of a value that was constructed instead of deserialized.
    pub(crate) const NONE: Self = Self {
        flags: 0,
        overflow: None,
    };

    /// The `Rest` of an object before any field is deserialized.
    #[inline]
    pub(crate) fn absent(shape: &Shape) -> Self {
        let mut rest = Self {
            flags: shape.absent,
            overflow: None,
        };
        if shape.len() > INLINE_FLAGS {
            rest.flag_overflow(shape);
        }
        rest
    }

    #[cold]
    fn flag_overflow(&mut self, shape: &Shape) {
        self.overflow().flags = (INLINE_FLAGS..shape.len())
            .filter(|&index| shape.is_required(index))
            .collect();
    }

    fn overflow(&mut self) -> &mut Overflow {
        self.overflow.get_or_insert_default()
    }

    /// Whether nothing is stored, so that the fields alone describe the object.
    pub(super) fn is_none(&self) -> bool {
        self.flags == 0 && self.overflow.is_none()
    }

    /// Returns `false` only if every required field that has no default and cannot be null is
    /// present. To stay cheap, it always returns `true` for a type with more than 64 fields.
    pub(super) fn may_miss_required(&self, shape: &Shape) -> bool {
        self.flags & shape.required != 0 || shape.fields.len() > INLINE_FLAGS
    }

    pub(super) fn is_flagged(&self, index: usize) -> bool {
        if index < INLINE_FLAGS {
            self.flags & (1 << index) != 0
        } else {
            self.overflow
                .as_ref()
                .is_some_and(|overflow| overflow.flags.contains(&index))
        }
    }

    pub(super) fn set_flag(&mut self, index: usize, flagged: bool) {
        if index < INLINE_FLAGS {
            self.flags = self.flags & !(1 << index) | u64::from(flagged) << index;
        } else {
            let flags = &mut self.overflow().flags;
            flags.retain(|&other| other != index);
            flags.extend(flagged.then_some(index));
        }
    }

    pub(super) fn mismatches(&self) -> &[(&'static str, Mismatch)] {
        self.overflow
            .as_ref()
            .map_or(&[], |overflow| &overflow.mismatches)
    }

    pub(super) fn mismatch(&self, name: &str) -> Option<&Mismatch> {
        self.mismatches()
            .iter()
            .find(|(other, _)| *other == name)
            .map(|(_, mismatch)| mismatch)
    }

    pub(super) fn set_mismatch(&mut self, name: &'static str, mismatch: Option<Mismatch>) {
        if let Some(overflow) = &mut self.overflow {
            overflow.mismatches.retain(|(other, _)| *other != name);
        }
        if let Some(mismatch) = mismatch {
            self.overflow().mismatches.push((name, mismatch));
        }
    }

    pub(crate) fn response_ids(&self) -> Option<&ResponseIds> {
        self.overflow.as_ref()?.response.as_ref()
    }

    pub(crate) fn set_response_ids(&mut self, ids: Option<ResponseIds>) {
        self.overflow().response = ids;
    }

    pub(crate) fn unknown_fields(&self) -> &Map<String, Value> {
        self.overflow
            .as_ref()
            .map_or(&NO_FIELDS, |overflow| &overflow.unknown_fields)
    }

    pub(crate) fn unknown_fields_mut(&mut self) -> &mut Map<String, Value> {
        &mut self.overflow().unknown_fields
    }

    pub(super) fn remove_unknown_field(&mut self, name: &str) {
        if let Some(overflow) = &mut self.overflow {
            // `remove` would reorder the map.
            overflow.unknown_fields.retain(|other, _| other != name);
        }
    }

    pub(super) fn set_omitted(&mut self, constant: &'static str, omitted: bool) {
        if omitted {
            self.overflow().omitted_constants.push(constant);
        } else if let Some(overflow) = &mut self.overflow {
            overflow
                .omitted_constants
                .retain(|other| *other != constant);
        }
    }

    pub(super) fn is_omitted(&self, constant: &str) -> bool {
        self.overflow
            .as_ref()
            .is_some_and(|overflow| overflow.omitted_constants.contains(&constant))
    }

    /// Whether the unknown fields and mismatches are equal.
    pub(super) fn has_same_extras(&self, other: &Self) -> bool {
        let has_all_of = |one: &Self, other: &Self| {
            let of_other = other.mismatches();
            one.mismatches()
                .iter()
                .all(|mismatch| of_other.contains(mismatch))
        };
        self.unknown_fields() == other.unknown_fields()
            && has_all_of(self, other)
            && has_all_of(other, self)
    }

    /// Returns the string set or received for a constant, or else its declared value.
    pub(crate) fn constant<'a>(&'a self, shape: &'static Shape, name: &str) -> &'a str {
        let received = (self.unknown_fields().get(name))
            .or_else(|| Some(&self.mismatch(name)?.json))
            .and_then(Value::as_str);
        let constant = || {
            shape
                .constants
                .iter()
                .find(|constant| constant.name == name)
        };
        received
            .or_else(|| Some(constant()?.value))
            .unwrap_or_default()
    }

    /// Whether nothing has been deserialized or set.
    pub(super) fn is_absent(&self, shape: &Shape) -> bool {
        self.flags == shape.absent
            && self.overflow.as_ref().is_none_or(|overflow| {
                overflow.unknown_fields.is_empty()
                    && overflow.mismatches.is_empty()
                    && overflow.response.is_none()
            })
    }

    /// The `Rest` of a new value whose optional constant `name` is serialized.
    pub(crate) fn with_constant(shape: &Shape, name: &str) -> Self {
        Self::NONE.and_constant(shape, name)
    }

    pub(crate) fn and_constant(mut self, shape: &Shape, name: &str) -> Self {
        if let Key::Constant(index) = shape.find(name, 0) {
            self.set_flag(shape.fields.len() + index, true);
        }
        self
    }

    /// Undoes the effect of a generated type's `remove_field` method, and drops JSON that the field
    /// could not hold, so that the field's own value is serialized.
    pub(crate) fn reset(&mut self, shape: &Shape, name: &'static str) {
        if !self.is_none()
            && let Key::Field(index) = shape.find(name, 0)
        {
            self.set_mismatch(name, None);
            self.set_flag(index, false);
        }
    }

    /// Like `convert`, but drops all unknown fields, and keeps only the mismatches for which the
    /// target has a field.
    pub(crate) fn convert_known(self, from: &Shape, to: &Shape) -> Self {
        let mut converted = self.convert(from, to);
        if let Some(overflow) = &mut converted.overflow {
            overflow.unknown_fields.clear();
            overflow
                .mismatches
                .retain(|(name, _)| matches!(to.find(name, 0), Key::Field(_)));
        }
        converted
    }

    /// Converts the `Rest` into one for another type with fields of the same names. It keeps
    /// mismatches, unknown fields, and the nulls that the target type accepts.
    pub(crate) fn convert(self, from: &Shape, to: &Shape) -> Self {
        let mut converted = Self::NONE;
        if self.is_none()
            && !from.fields.iter().any(|f| f.presence == Presence::Nullable)
            && to.constants.iter().all(|c| c.required)
        {
            return converted;
        }
        for (index, field) in to.fields.iter().enumerate() {
            let Key::Field(source) = from.find(field.name, index) else {
                continue;
            };
            let is_flagged = self.is_flagged(source);
            let flagged = match (from.fields[source].presence, field.presence) {
                (Presence::Required, Presence::Required) => is_flagged,
                (Presence::Nullable, Presence::Optional) => field.accepts_null && !is_flagged,
                (Presence::Optional, Presence::Optional) => field.accepts_null && is_flagged,
                _ => false,
            };
            if flagged {
                converted.set_flag(index, true);
            }
        }
        for (index, constant) in to.constants.iter().enumerate() {
            if let Key::Constant(source) = from.find(constant.name, 0)
                && !constant.required
                && (from.constants[source].required || self.is_flagged(from.fields.len() + source))
                && !self.is_omitted(constant.name)
            {
                converted.set_flag(to.fields.len() + index, true);
            }
        }
        let Some(overflow) = self.overflow else {
            return converted;
        };
        for (name, mismatch) in overflow.mismatches {
            let is_kept = match to.find(name, 0) {
                Key::Field(index) => {
                    !mismatch.json.is_null()
                        || to.is_required(index)
                        || to.fields[index].accepts_null
                }
                Key::Constant(_) => true,
                Key::Ignored | Key::Unknown => false,
            };
            if is_kept {
                converted.set_mismatch(name, Some(mismatch));
            }
        }
        for (name, json) in overflow.unknown_fields {
            let is_kept = match to.find(&name, 0) {
                Key::Field(_) | Key::Constant(_) => true,
                Key::Unknown => !matches!(from.find(&name, 0), Key::Ignored),
                Key::Ignored => false,
            };
            if is_kept {
                converted.unknown_fields_mut().insert(name, json);
            }
        }
        converted
    }
}
