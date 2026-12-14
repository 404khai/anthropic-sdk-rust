// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Changes to a value through its JSON form.

use serde::de::DeserializeSeed;
use serde_json::Value;

use super::{
    EmptyObject, Object, Slot, View, Wire,
    fill::{Fit, clear},
    read::fill_or_fail,
    rest::Mismatch,
    shape::{Key, Presence},
    source::Fill,
};
use crate::call::ResponseIds;

/// Returns an empty value with the API's defaults applied, for a response type's `Default` impl.
pub(crate) fn default_value<T: EmptyObject>() -> T {
    let mut value: T = EmptyObject::empty();
    fill_with_defaults(&mut value);
    value
}

fn fill_with_defaults(object: &mut dyn Object) {
    let shape = object.shape();
    object.fields_mut(&mut |fields, rest| {
        for (index, field) in shape.fields.iter().enumerate() {
            if let Some(json) = field.default.or(field.only) {
                let mut from = serde_json::Deserializer::from_str(json);
                let filled = fill_or_fail(fields[index].slot(), &mut from);
                debug_assert!(filled.is_ok(), "{:?}", filled.err());
            }
            if let Slot::Object(inner) = fields[index].slot() {
                fill_with_defaults(inner);
            }
            // A placeholder, so that the value can be read back as a response.
            if let Slot::Union(union) = fields[index].slot()
                && let View::Unknown {
                    json: Value::Null,
                    of,
                } = union.view()
            {
                let tagged = |tag| Value::from_iter([(tag, "")]);
                union.set_unknown(of.tag.map_or_else(|| "".into(), tagged));
            }
            if shape.is_required(index) {
                rest.set_flag(index, false);
            }
        }
        for index in shape.fields.len()..shape.len() {
            rest.set_flag(index, false);
        }
    });
}

/// Sets a field by its JSON name. The value is stored in the typed field if that field can
/// represent it, and otherwise in `Rest`.
pub(super) fn set_field(object: &mut dyn Object, name: String, json: Value) {
    let shape = object.shape();
    object.with_fields_mut(|fields, rest| {
        match shape.find(&name, 0) {
            Key::Field(index) => {
                clear(fields[index].slot());
                let fit = Fill(fields[index].slot()).deserialize(json.clone());
                let is_optional = shape.fields[index].presence == Presence::Optional;
                rest.set_flag(index, is_optional && matches!(fit, Ok(Fit::Null)));
                let mismatch = if matches!(fit, Ok(Fit::Exact | Fit::Partial))
                    && !matches!(fields[index].view(), View::Timestamp(_))
                    && fields[index].view().to_value() != json
                {
                    // The typed field would serialize to different JSON, so `Rest` stores it.
                    clear(fields[index].slot());
                    Some(Mismatch::new(json, "a value of the field's type"))
                } else {
                    mismatch_of(fit, json)
                };
                rest.set_mismatch(shape.fields[index].name, mismatch);
            }
            Key::Constant(index) => {
                let constant = &shape.constants[index];
                let fit = Fill(Slot::Constant(constant.value)).deserialize(json.clone());
                rest.set_omitted(constant.name, false);
                rest.set_flag(shape.fields.len() + index, !constant.required);
                rest.set_mismatch(constant.name, mismatch_of(fit, json));
            }
            Key::Ignored | Key::Unknown => {
                rest.unknown_fields_mut().insert(name, json);
            }
        }
    });
}

fn mismatch_of(fit: serde_json::Result<Fit>, json: Value) -> Option<Mismatch> {
    match fit {
        Ok(Fit::Exact | Fit::Null | Fit::Partial) => None,
        Ok(Fit::Mismatch(mismatch)) => Some(*mismatch),
        Err(_) => Some(Mismatch::new(json, "a value of the field's type")),
    }
}

/// Removes a field, so that it is omitted from the JSON until it is set again.
pub(crate) fn remove_field(object: &mut dyn Object, name: &str) {
    let shape = object.shape();
    object.fields_mut(&mut |fields, rest| {
        rest.remove_unknown_field(name);
        match shape.find(name, 0) {
            Key::Field(index) => {
                clear(fields[index].slot());
                rest.set_mismatch(shape.fields[index].name, None);
                rest.set_flag(index, shape.is_required(index));
            }
            Key::Constant(index) => {
                let constant = &shape.constants[index];
                rest.set_mismatch(constant.name, None);
                rest.set_flag(shape.fields.len() + index, false);
                rest.set_omitted(constant.name, constant.required);
            }
            Key::Ignored | Key::Unknown => {}
        }
    });
}

/// Records the response's IDs, such as the request ID, on the top-level object.
pub(crate) fn set_response_ids(value: &mut dyn Wire, ids: impl FnOnce() -> ResponseIds) {
    if matches!(value.view(), View::Object(_)) {
        let mut slot = Some(value.slot());
        while let Some(outer) = slot {
            slot = match outer {
                Slot::Option(some) => some.value(),
                Slot::Union(union) => union.member(),
                Slot::Object(object) => {
                    return object.with_fields_mut(|_, rest| rest.set_response_ids(Some(ids())));
                }
                _ => None,
            };
        }
    }
}

pub(crate) fn response_ids(value: &dyn Wire) -> Option<&ResponseIds> {
    let View::Object(object) = value.view() else {
        return None;
    };
    object.rest().response_ids()
}
