// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Validation of deserialized values.

use std::{borrow::Cow, fmt, ops::ControlFlow};

use serde_json::{Map, Value};

use super::{
    Object, View, Wire,
    node::JsonType,
    rest::{Expected, Mismatch, Rest},
    shape::{Key, Presence, Shape, UnionShape},
};

/// A field that is missing, or does not have the type that the API declares.
///
/// The [path](Self::path) consists of field names, list indices and map keys. The
/// [message](Self::message) never includes the field's value.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InvalidField {
    path: String,
    message: Cow<'static, str>,
    is_missing: bool,
    /// Whether the object of a tagged union (see [`wire`](super)) has no string in its tag field,
    /// such as `type`. Such a value can still be deserialized as the `Unknown` variant.
    lacks_tag: bool,
}

impl InvalidField {
    /// Returns the path of the field, such as `content[1].text`.
    ///
    /// The path is empty if the whole value is invalid.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Returns what is wrong with the field, such as `missing`.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Returns `true` if the field is absent or null, and `false` if it is invalid in another way.
    #[must_use]
    pub fn is_missing(&self) -> bool {
        self.is_missing
    }

    pub(crate) fn new(message: impl Into<Cow<'static, str>>) -> Self {
        Self {
            path: String::new(),
            message: message.into(),
            is_missing: false,
            lacks_tag: false,
        }
    }

    pub(crate) fn unreadable() -> Self {
        Self::new(
            "the JSON contains a string or number that cannot be parsed, or is nested too deeply",
        )
    }

    fn newer_kind() -> Self {
        Self::new("a type that this version of the SDK does not know")
    }

    pub(crate) fn missing() -> Self {
        Self {
            is_missing: true,
            ..Self::new("missing")
        }
    }

    pub(crate) fn mistyped(expected: &str, found: JsonType) -> Self {
        Self {
            is_missing: found == JsonType::Null,
            ..Self::new(format!("expected {expected}, got {found}"))
        }
    }

    /// Prefixes the path with a field name or an index in brackets.
    pub(crate) fn under(mut self, step: impl fmt::Display) -> Self {
        let dot = if self.path.is_empty() || self.path.starts_with('[') {
            ""
        } else {
            "."
        };
        self.path = format!("{step}{dot}{}", self.path);
        self
    }

    pub(crate) fn error_body() -> Self {
        Self::new("the value is an API error response")
    }

    pub(crate) fn is_top_level_mismatch(&self) -> bool {
        self.path.is_empty() && !self.lacks_tag
    }
}

impl From<&Mismatch> for InvalidField {
    fn from(mismatch: &Mismatch) -> Self {
        match mismatch.expected {
            Expected::Type(expected) => Self::mistyped(expected, JsonType::of(&mismatch.json)),
            Expected::KnownKind => Self::newer_kind(),
        }
    }
}

impl fmt::Display for InvalidField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let colon = if self.path.is_empty() { "" } else { ": " };
        write!(f, "{}{colon}{}", self.path.escape_debug(), self.message)
    }
}

pub(crate) const MAX_INVALID_FIELDS: usize = 100;

/// The first [`MAX_INVALID_FIELDS`] invalid fields, in the order that the type declares them.
#[derive(Clone, Debug)]
pub(crate) struct InvalidFields(pub(crate) Vec<InvalidField>);

impl fmt::Display for InvalidFields {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const SHOWN: usize = 5;
        for (index, field) in self.0.iter().take(SHOWN).enumerate() {
            let separator = if index == 0 { "" } else { "; " };
            write!(f, "{separator}{field}")?;
        }
        match self.0.len().saturating_sub(SHOWN) {
            _ if self.0.len() >= MAX_INVALID_FIELDS => f.write_str("; and many more"),
            0 => Ok(()),
            more => write!(f, "; and {more} more"),
        }
    }
}

/// Returns the invalid fields that make a call fail unless it is lenient.
pub(crate) fn invalid_fields(view: View<'_>) -> Vec<InvalidField> {
    check(view, Level::Response).map_or_else(|invalid| invalid.0, |()| Vec::new())
}

/// Returns the invalid fields, including those that do not fail the call, for
/// [`Unvalidated::invalid_fields`](crate::Unvalidated::invalid_fields).
pub(crate) fn reported_fields(view: View<'_>) -> Vec<InvalidField> {
    check(view, Level::Report).map_or_else(|invalid| invalid.0, |()| Vec::new())
}

/// Validates a value at [`Level::Valid`], which accepts unknown enum values and union variants.
#[allow(dead_code, reason = "only helpers use it")]
pub(crate) fn validate(view: View<'_>) -> Result<(), InvalidFields> {
    check(view, Level::Valid)
}

/// Like [`validate`], but also rejects unknown values (see [`Level::Known`]). Used for a value
/// that the SDK must understand fully, because it acts on the value.
pub(crate) fn validate_known(view: View<'_>) -> Result<(), InvalidFields> {
    check(view, Level::Known)
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Level {
    /// Reports the faults that fail a call. Most are fields that deserialization left empty, which
    /// a caller could mistake for real data. A value or variant that is newer than this version is
    /// accepted as `Unknown`.
    Response,
    /// Like `Response`, but also reports invalid constants, and nested values of a type that this
    /// version does not know.
    Report,
    /// Reports required fields that are missing and fields of the wrong type. Accepts unknown
    /// enum values and union variants.
    Request,
    /// Like `Request`, but also reports missing constant fields, such as `type`.
    #[allow(dead_code, reason = "only helpers use it")]
    Valid,
    /// Like `Valid`, but also rejects unlisted values of enums that are not `open`, unknown union
    /// variants and unexpected constants, such as an unknown `type`.
    Known,
}

impl Level {
    fn is_for_responses(self) -> bool {
        matches!(self, Self::Response | Self::Report)
    }

    fn passes_newer_kinds(self) -> bool {
        matches!(self, Self::Request | Self::Valid)
    }

    fn checks_constants(self) -> bool {
        matches!(self, Self::Valid | Self::Known)
    }
}

pub(super) fn check(view: View<'_>, level: Level) -> Result<(), InvalidFields> {
    let mut walk = Walk {
        level,
        path: String::new(),
        found: Vec::new(),
    };
    walk.value(view);
    if walk.found.is_empty() {
        Ok(())
    } else {
        Err(InvalidFields(walk.found))
    }
}

struct Walk {
    level: Level,
    path: String,
    found: Vec<InvalidField>,
}

impl Walk {
    fn value(&mut self, view: View<'_>) {
        let level = self.level;
        match view {
            View::Unknown { json, of }
                if level == Level::Response && !is_invalid_union(json, of) => {}
            View::InvalidEnum(json) => {
                self.note(InvalidField::mistyped("a string", JsonType::of(json)));
            }
            View::Enum {
                is_known: false, ..
            } if level == Level::Known => self.note(InvalidField::new("not a listed value")),
            View::Unknown {
                json: Value::Array(items),
                of: UnionShape { tag: None, .. },
            } if (level == Level::Response || level.passes_newer_kinds())
                && items.iter().all(Value::is_object) => {}
            View::Unknown {
                json: Value::Null,
                of: UnionShape { tag: None, .. },
            } if level.passes_newer_kinds() => {}
            View::Unknown { json, of } if is_invalid_union(json, of) => {
                self.note(match of.tag {
                    Some(tag) => InvalidField {
                        is_missing: json.is_null(),
                        lacks_tag: json.is_object(),
                        ..InvalidField::new(format!("expected an object with a `{tag}`"))
                    },
                    None => InvalidField::new("does not match any variant"),
                });
            }
            View::Unknown { json, of } if level.is_for_responses() && has_known_tag(json, of) => {
                self.note(InvalidField::new(
                    "contains a type that this version of the SDK does not know",
                ));
            }
            View::Unknown { .. } if level == Level::Known => {
                self.note(InvalidField::new("not a known kind"));
            }
            View::List(list) => {
                for index in 0..list.len() {
                    self.at(format_args!("[{index}]"), |walk| {
                        walk.value(list.item(index));
                    });
                }
            }
            View::Map(_) => view.for_each_entry(|key, value| {
                self.field(key, |walk| walk.value(value));
            }),
            View::Object(object) => object.fields(&mut |values, rest| {
                let shape = object.shape();
                for index in 0..shape.len() {
                    self.field(shape.name(index), |walk| {
                        walk.member(shape, index, values, rest);
                    });
                }
            }),
            _ => {}
        }
    }

    /// Checks one field or constant of an object.
    fn member(&mut self, shape: &Shape, index: usize, values: &[&dyn Wire], rest: &Rest) {
        let level = self.level;
        let value = values.get(index);
        match fault(shape, index, values, rest) {
            Some(Fault::Missing) if value.is_none() && !level.checks_constants() => {}
            Some(fault)
                if level == Level::Response && is_represented(&fault, shape, index, values) => {}
            Some(Fault::OtherConstant(_))
                if level.is_for_responses() && shape.name(index) == TAG =>
            {
                self.note(InvalidField::newer_kind());
            }
            Some(Fault::Mismatch(mismatch))
                if mismatch.expected == Expected::KnownKind && level.passes_newer_kinds() => {}
            Some(Fault::Missing) => self.note(InvalidField::missing()),
            Some(Fault::Mismatch(mismatch)) => self.note(mismatch.into()),
            Some(Fault::OtherConstant(mismatch)) if level == Level::Known => {
                self.note(mismatch.into());
            }
            Some(Fault::OtherConstant(_) | Fault::InvalidUnion) | None => {
                if let Some(value) = value {
                    self.value(value.view());
                }
            }
        }
    }

    fn field(&mut self, name: &str, walk: impl FnOnce(&mut Self)) {
        let dot = if self.path.is_empty() { "" } else { "." };
        self.at(format_args!("{dot}{name}"), walk);
    }

    fn at(&mut self, step: fmt::Arguments<'_>, walk: impl FnOnce(&mut Self)) {
        let before = self.path.len();
        fmt::Write::write_fmt(&mut self.path, step).expect("writing to a String cannot fail");
        walk(self);
        self.path.truncate(before);
    }

    fn note(&mut self, invalid: InvalidField) {
        if self.found.len() < MAX_INVALID_FIELDS {
            let path = self.path.clone();
            self.found.push(InvalidField { path, ..invalid });
        }
    }
}

/// Whether a response is accepted despite this fault, which is the case if:
///
/// - an `Option` is `None` because of an unknown `type`, or
/// - a constant is null, or a constant other than `type` has an unexpected value.
fn is_represented(fault: &Fault<'_>, shape: &Shape, index: usize, views: &[&dyn Wire]) -> bool {
    match (views.get(index).map(|value| value.view()), fault) {
        (Some(View::Unset), Fault::Mismatch(mismatch)) => mismatch.expected == Expected::KnownKind,
        (Some(_), _) => false,
        (None, Fault::Mismatch(mismatch)) if mismatch.json.is_null() => true,
        (None, _) => shape.name(index) != TAG,
    }
}

fn has_known_tag(json: &Value, of: &UnionShape) -> bool {
    let kind = of.tag.and_then(|tag| json[tag].as_str());
    kind.is_some_and(|kind| of.members.contains(&kind))
}

/// Whether a response that failed validation is an error body.
pub(super) fn is_error_body(view: View<'_>) -> bool {
    match view {
        View::Unknown { json, .. } => !json["error"].is_null(),
        View::Object(object) => {
            let rest = object.rest();
            let error = rest.unknown_fields().get("error");
            rest.mismatch(TAG).is_some_and(|kind| kind.json == "error")
                || error.is_some_and(|error| !error.is_null())
        }
        _ => false,
    }
}

/// Whether a response that passed validation is an error body. An error body can pass if the
/// expected type is a union, or a struct without required fields.
pub(crate) fn is_error_envelope(view: View<'_>) -> bool {
    let is_envelope = |fields: &Map<String, Value>| {
        fields.get(TAG).is_some_and(|kind| kind == "error")
            && fields.get("error").is_some_and(|error| !error.is_null())
    };
    match view {
        View::Unknown { json, .. } => json.as_object().is_some_and(is_envelope),
        View::Object(object) => is_envelope(object.rest().unknown_fields()),
        _ => false,
    }
}

/// The name of the constant field that identifies an object's type.
const TAG: &str = "type";

/// Like [`has_unknown_type`], but checks only the nested values, not the value itself.
pub(super) fn contains_unknown_type(view: View<'_>) -> bool {
    match view {
        View::List(list) => (0..list.len()).any(|index| has_unknown_type(list.item(index))),
        View::Map(map) => {
            let found = map.entries(&mut |_, value| {
                if has_unknown_type(value) {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            });
            found.is_break()
        }
        View::Object(object) => object
            .with_fields(|fields, _| fields.iter().any(|field| has_unknown_type(field.view()))),
        _ => false,
    }
}

/// Returns the name and value of the struct's `type` constant, unless `Constant::fixed` is set.
pub(crate) fn declared_type(view: View<'_>) -> Option<(&'static str, &'static str)> {
    let View::Object(object) = view else {
        return None;
    };
    let mut constants = object.shape().constants.iter();
    let kind = constants.find(|constant| constant.name == TAG && !constant.fixed)?;
    Some((kind.name, kind.value))
}

/// Whether the value, or anything in it, has a `type` other than the one its struct declares.
pub(super) fn has_unknown_type(view: View<'_>) -> bool {
    let is_other = |object: &dyn Object| {
        let kind = object.rest().mismatch(TAG);
        kind.is_some_and(|kind| kind.json.is_string())
    };
    matches!(view, View::Object(object) if declared_type(view).is_some() && is_other(object))
        || contains_unknown_type(view)
}

enum Fault<'a> {
    Missing,
    Mismatch(&'a Mismatch),
    /// A constant has a string other than the declared one, perhaps one that the API added later.
    OtherConstant(&'a Mismatch),
    /// A union contains JSON that can be neither a known variant nor one that the API added later.
    InvalidUnion,
}

/// Returns the fault of a field or constant itself, ignoring nested values.
fn fault<'a>(
    shape: &Shape,
    index: usize,
    views: &[&dyn Wire],
    rest: &'a Rest,
) -> Option<Fault<'a>> {
    if rest.unknown_fields().contains_key(shape.name(index)) {
        return None;
    }
    let mismatch = rest.mismatch(shape.name(index));
    let Some((field, value)) = shape.fields.get(index).zip(views.get(index)) else {
        let constant = &shape.constants[index - views.len()];
        let mismatch = mismatch.filter(|mismatch| match mismatch.json {
            Value::Null => constant.required,
            _ => true,
        });
        let is_missing = constant.required && rest.is_flagged(index);
        return mismatch
            .map(|mismatch| {
                if mismatch.json.is_string() {
                    Fault::OtherConstant(mismatch)
                } else {
                    Fault::Mismatch(mismatch)
                }
            })
            .or(is_missing.then_some(Fault::Missing));
    };
    let mismatch =
        mismatch.filter(|mismatch| !(mismatch.json.is_null() && field.default.is_some()));
    let is_missing =
        field.presence == Presence::Required && field.default.is_none() && rest.is_flagged(index);
    let fault = mismatch
        .map(Fault::Mismatch)
        .or(is_missing.then_some(Fault::Missing));
    match (fault, value.view()) {
        (Some(fault), _) if field.is_untouched(*value) => Some(fault),
        (_, View::Unknown { json, of }) if is_invalid_union(json, of) => Some(Fault::InvalidUnion),
        _ => None,
    }
}

/// Like [`is_invalid_union`], for a union that is `Unknown`.
pub(super) fn is_no_variant(view: View<'_>) -> bool {
    matches!(view, View::Unknown { json, of } if is_invalid_union(json, of))
}

/// Whether the JSON cannot be a variant that the API added after this version of the SDK.
fn is_invalid_union(json: &Value, of: &UnionShape) -> bool {
    match (of.tag, json) {
        (Some(tag), json) => !json[tag].is_string(),
        (None, Value::Array(_)) => (of.accepts_array)(),
        (None, json) => !json.is_object() && !json.is_string(),
    }
}

/// Returns the names of the object's invalid fields and constants, ignoring nested values.
pub(crate) fn faulty_field_names(view: View<'_>) -> Vec<&'static str> {
    let View::Object(object) = view else {
        return Vec::new();
    };
    let shape = object.shape();
    object.with_fields(|views, rest| {
        let faulty = (0..shape.len()).filter(|&i| fault(shape, i, views, rest).is_some());
        faulty.map(|index| shape.name(index)).collect()
    })
}

/// Whether a required field has a received or assigned value, instead of being left empty.
pub(crate) fn is_present(object: &dyn Object, name: &str) -> bool {
    let shape = object.shape();
    let Key::Field(index) = shape.find(name, 0) else {
        return false;
    };
    object.with_fields(|fields, rest| {
        let is_faulty = rest.is_flagged(index) || rest.mismatch(name).is_some();
        !(is_faulty && shape.fields[index].is_untouched(fields[index])
            || matches!(fields[index].view(), View::InvalidEnum(Value::Null)))
    })
}

/// Whether every required field is present, even if its value has the wrong type.
pub(crate) fn has_required_fields(view: View<'_>) -> bool {
    faulty_field_names(view)
        .into_iter()
        .all(|name| super::field(view, name).is_some())
}

/// How well a value fits the variant it was deserialized as. Greater is better.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub(super) struct Fitness {
    is_faultless: bool,
    named: usize,
}

impl Fitness {
    pub(super) fn is_enough(self) -> bool {
        self.is_faultless || self.named > 0
    }
}

/// Rates how well the value fits the variant it was deserialized as, or returns `None` if it cannot
/// be that variant.
pub(super) fn fitness(view: View<'_>) -> Option<Fitness> {
    let object = match view {
        View::Unknown { .. } => return None,
        View::Object(object) => object,
        _ => {
            return Some(Fitness {
                is_faultless: validate_known(view).is_ok(),
                named: 0,
            });
        }
    };
    let shape = object.shape();
    object.with_fields(|views, rest| {
        let mut constants = shape.constants.iter();
        if constants.any(|constant| rest.mismatch(constant.name).is_some()) {
            return None;
        }
        let is_set = |index: usize| match views.get(index).map(|value| value.view()) {
            _ if fault(shape, index, views, rest).is_some() => false,
            Some(View::Unset) | None if !shape.is_required(index) => rest.is_flagged(index),
            _ => !shape.is_required(index) || !rest.is_flagged(index),
        };
        Some(Fitness {
            is_faultless: check(view, Level::Request).is_ok()
                && faulty_field_names(view).is_empty(),
            named: (0..shape.len()).filter(|&index| is_set(index)).count(),
        })
    })
}
