// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The last step of a generated conversion between two structs, such as a `From` impl.

use super::{
    Object, Slot, View,
    edit::set_field,
    shape::{Key, Presence},
};

/// Moves extra fields, such as those carried over from the source type, into the typed fields of the
/// same name.
pub(crate) fn promote_unknown_fields<T: Object>(mut value: T) -> T {
    promote(&mut value);
    value
}

fn promote(object: &mut dyn Object) {
    let shape = object.shape();
    let mut named = Vec::new();
    object.fields_mut(&mut |fields, rest| {
        for (index, field) in shape.fields.iter().enumerate() {
            // The flag for a null field (see `Rest`) only applies while the field is `None`. A
            // `Nullable` stores the null itself.
            if field.presence == Presence::Optional && rest.is_flagged(index) {
                let is_kept = matches!(fields[index].view(), View::Unset)
                    && match fields[index].slot() {
                        Slot::Option(slot) if rest.mismatch(field.name).is_none() => {
                            !slot.set_null()
                        }
                        _ => false,
                    };
                rest.set_flag(index, is_kept);
            }
        }
        if rest.unknown_fields().is_empty() {
            return;
        }
        let unknown = std::mem::take(rest.unknown_fields_mut());
        for (name, json) in unknown {
            if let Key::Field(_) | Key::Constant(_) = shape.find(&name, 0) {
                named.push((name, json));
            } else {
                rest.unknown_fields_mut().insert(name, json);
            }
        }
    });
    for (name, json) in named {
        set_field(object, name, json);
    }
}
