// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The entry points for deserializing.

use serde::de::{Deserialize, DeserializeOwned, DeserializeSeed, Deserializer, Error};
use serde_json::Value;

use crate::{error::ParseJsonError, unvalidated::JsonSlice};

use super::{
    Slot, Wire,
    check::{self, InvalidField, InvalidFields, Level},
    fill::{Fit, clear},
    node::Node,
    source::Fill,
    surrogates,
};

/// Deserializes and validates a value of a response type. Called by its `Deserialize` impl.
pub(crate) fn deserialize_reply<'de, T: Wire, D: Deserializer<'de>>(
    from: D,
) -> Result<T, D::Error> {
    let mut value = T::empty();
    if let Fit::Partial = fill_or_fail(value.slot(), from)? {
        check::check(value.view(), Level::Response).map_err(D::Error::custom)?;
    }
    Ok(value)
}

/// Like [`deserialize_reply`], but for a request type (see [`Level::Request`]).
pub(crate) fn deserialize_request<'de, T: Wire, D: Deserializer<'de>>(
    from: D,
) -> Result<T, D::Error> {
    let value: T = deserialize(from)?;
    check::check(value.view(), Level::Request).map_err(D::Error::custom)?;
    Ok(value)
}

/// The outcome of deserializing a response.
pub(crate) enum Decoded {
    Complete,
    /// Invalid fields that do not fail the call, such as a constant that is null.
    Tolerated(Vec<InvalidField>),
    /// Invalid fields that were left empty. They fail the call unless `lenient_responses` is set.
    Partial(Vec<InvalidField>),
    /// The JSON as a whole cannot be deserialized as the type, or is an error body.
    Mismatch(InvalidField),
}

impl Decoded {
    pub(crate) fn into_result(
        self,
        is_lenient: bool,
        name: &str,
        request_id: impl FnOnce() -> Option<String>,
    ) -> Result<(), Vec<InvalidField>> {
        match self {
            Self::Complete => Ok(()),
            Self::Tolerated(tolerated) => {
                let name = short_name(name);
                let fields = InvalidFields(tolerated);
                let request_id = request_id();
                tracing::info!(
                    target: "anthropic",
                    r#type = name,
                    %fields,
                    request_id,
                    "invalid fields of a response were accepted"
                );
                Ok(())
            }
            Self::Partial(invalid) if is_lenient => {
                let name = short_name(name);
                let fields = InvalidFields(invalid);
                let request_id = request_id();
                tracing::info!(
                    target: "anthropic",
                    r#type = name,
                    %fields,
                    request_id,
                    "invalid fields of a response were left empty"
                );
                Ok(())
            }
            Self::Partial(invalid) => Err(invalid),
            Self::Mismatch(invalid) => Err(vec![invalid]),
        }
    }
}

/// Strips the module path from a type name.
pub(crate) fn short_name(name: &str) -> &str {
    let path = name.split('<').next().unwrap_or(name);
    &name[path.rfind("::").map_or(0, |at| at + 2)..]
}

/// Fills an empty value from a response body. Returns an error only for malformed JSON.
pub(crate) fn fill_from_str(value: &mut dyn Wire, json: &str) -> serde_json::Result<Decoded> {
    fill_from_text(value, json).or_else(|error| {
        let json = surrogates::replace_lone_surrogates(json).ok_or(error)?;
        clear(value.slot());
        fill_from_text(value, &json)
    })
}

fn fill_from_text(value: &mut dyn Wire, json: &str) -> serde_json::Result<Decoded> {
    let mut from = serde_json::Deserializer::from_str(json);
    // An `Option` that cannot represent the JSON becomes `None`, and its parent stores the JSON.
    // At the top level there is no parent, so the inner value is filled directly.
    let slot = match value.slot() {
        Slot::Option(some) if json.trim() != "null" => some.start(),
        slot => slot,
    };
    let fit = Fill(slot).deserialize(&mut from)?;
    from.end()?;
    Ok(decoded(&fit, value))
}

fn decoded(fit: &Fit, value: &dyn Wire) -> Decoded {
    let invalid = match fit {
        Fit::Exact | Fit::Null => return Decoded::Complete,
        Fit::Partial => check::invalid_fields(value.view()),
        Fit::Mismatch(mismatch) => {
            return Decoded::Mismatch(InvalidField::from(&**mismatch));
        }
    };
    if !invalid.is_empty() && check::is_error_body(value.view()) {
        return Decoded::Mismatch(InvalidField::error_body());
    }
    if !invalid.is_empty() {
        return Decoded::Partial(invalid);
    }
    let tolerated = check::reported_fields(value.view());
    if tolerated.is_empty() {
        Decoded::Complete
    } else {
        Decoded::Tolerated(tolerated)
    }
}

/// Deserializes leniently: invalid fields are left empty, and lone surrogates are replaced.
pub(crate) fn from_str<T: Wire>(json: &str) -> serde_json::Result<T> {
    surrogates::read(json, |json| {
        let mut from = serde_json::Deserializer::from_str(json);
        let value = deserialize(&mut from)?;
        from.end()?;
        Ok(value)
    })
}

/// Deserializes `T` leniently.
pub(crate) struct Lenient<T>(pub(crate) T);

impl<'de, T: Wire> Deserialize<'de> for Lenient<T> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        deserialize(from).map(Self)
    }
}

/// Like [`from_str`], but rejects lone surrogates instead of replacing them.
pub(crate) fn from_slice<T: Wire>(json: &[u8]) -> serde_json::Result<T> {
    let mut from = serde_json::Deserializer::from_slice(json);
    let value = deserialize(&mut from)?;
    from.end()?;
    Ok(value)
}

/// A `Value` that keeps serde_json's reserved keys (see [`refuse_reserved`]) as data.
pub(crate) struct Json(pub(crate) Value);

impl<'de> Deserialize<'de> for Json {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        deserialize(from).map(Self)
    }
}

/// Deserializes a caller's type. The type may contain a `Value`, so serde_json's reserved keys are
/// rejected (see [`refuse_reserved`]).
pub(crate) fn parse<T: DeserializeOwned>(json: &str) -> serde_json::Result<T> {
    surrogates::read(json, |json| {
        refuse_reserved_in(json)?;
        serde_json::from_str(json)
    })
}

pub(crate) fn refuse_reserved_in(json: &str) -> serde_json::Result<()> {
    // The reserved key contains `RawValue`, which can also be written with `\u` escapes.
    if json.contains("RawValue") || json.contains("\\u00") {
        refuse_reserved(&mut serde_json::Deserializer::from_str(json))?;
    }
    Ok(())
}

/// Rejects JSON that contains a key reserved by serde_json. This crate's own types keep such a key
/// as data, but a caller's type never receives it.
pub(crate) fn refuse_reserved<'de, D: Deserializer<'de>>(json: D) -> Result<(), D::Error> {
    const KEY: &str = "$serde_json::private::RawValue";
    if Node::deserialize(json)?.has_key(KEY) {
        return Err(Error::custom(format_args!(
            "serde_json reserves the key `{KEY}`"
        )));
    }
    Ok(())
}

/// Deserializes JSON that has to fit the type, without unknown variants or values.
#[allow(dead_code, reason = "only unions and schemas in requests use it")]
pub(crate) fn try_from_value<T: Wire>(json: &Value) -> Result<T, ParseJsonError> {
    let mut value = T::empty();
    let invalid = match Fill(value.slot()).deserialize(json) {
        Ok(Fit::Mismatch(mismatch)) => vec![InvalidField::from(&*mismatch)],
        Ok(_) => match check::validate_known(value.view()) {
            Ok(()) => return Ok(value),
            Err(invalid) => invalid.0,
        },
        Err(_) => vec![InvalidField::new("could not be read")],
    };
    let text = JsonSlice::new(json.to_string(), None);
    Err(ParseJsonError::invalid(T::name(), invalid, text))
}

/// Deserializes JSON by the rules for a response. Returns `None` if they refuse it, or for null.
pub(crate) fn valid_value<T: Wire>(json: &Value) -> Option<T> {
    if json.is_null() {
        return None;
    }
    let mut value = T::empty();
    match Fill(value.slot()).deserialize(json) {
        Ok(Fit::Mismatch(_)) | Err(_) => None,
        Ok(_) => check::check(value.view(), Level::Response)
            .is_ok()
            .then_some(value),
    }
}

/// Deserializes leniently, without returning an error. A union accepts any JSON. A struct stays
/// empty if the JSON is not an object, or is the object that serde_json uses in place of a number.
pub(crate) fn from_value<T: Wire>(json: Value) -> T {
    let mut value = T::empty();
    drop(fill_or_fail(value.slot(), json));
    value
}

fn deserialize<'de, T: Wire, D: Deserializer<'de>>(from: D) -> Result<T, D::Error> {
    let mut value = T::empty();
    fill_or_fail(value.slot(), from)?;
    Ok(value)
}

pub(super) fn fill_or_fail<'de, D: Deserializer<'de>>(
    slot: Slot<'_>,
    from: D,
) -> Result<Fit, D::Error> {
    match Fill(slot).deserialize(from)? {
        Fit::Mismatch(mismatch) => Err(D::Error::custom(InvalidField::from(&*mismatch))),
        fit => Ok(fit),
    }
}
