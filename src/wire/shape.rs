// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Static descriptions of the generated types.

/// Describes the JSON object that a struct mirrors.
#[derive(PartialEq)]
pub(crate) struct Shape {
    pub(super) fields: &'static [Field],
    pub(super) constants: &'static [Constant],
    /// A key that is dropped on deserialization.
    pub(super) ignored: Option<&'static str>,
    /// The value of `Rest::flags` when deserialization starts. The bit of every required field and
    /// constant is set, which marks it as missing until its key is read.
    pub(super) absent: u64,
    /// A bitmask of the required fields that have no default and cannot be null.
    pub(super) required: u64,
    pub(super) has_defaults: bool,
    /// Whether callers construct values of this type. If so, equality compares the serialized form.
    pub(super) is_sent: bool,
}

#[derive(PartialEq)]
pub(crate) struct Field {
    pub(crate) name: &'static str,
    pub(super) rust_name: &'static str,
    pub(super) presence: Presence,
    /// The JSON value that a required field gets if it is missing or null.
    pub(crate) default: Option<&'static str>,
    /// The JSON text of the only non-null value that the field allows.
    pub(super) only: Option<&'static str>,
    /// Whether `Debug` hides the value.
    pub(super) secret: bool,
    /// Whether the value is base64 data. If so, `Debug` prints only its size.
    pub(super) base64: bool,
    /// Whether an optional field may be null.
    pub(super) accepts_null: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Presence {
    Required,
    /// Required, and may be null.
    Nullable,
    Optional,
}

/// A field with one possible value.
#[derive(PartialEq)]
pub(crate) struct Constant {
    pub(super) name: &'static str,
    pub(super) value: &'static str,
    pub(super) required: bool,
    /// Matters only for the constant named `type`. If `false`, a string other than `self.value`
    /// turns an enclosing union into `Unknown`, or an enclosing `Option` into `None`. If `true`,
    /// such a string makes a response invalid.
    pub(super) fixed: bool,
}

/// What an object key refers to.
pub(super) enum Key {
    Field(usize),
    Constant(usize),
    Ignored,
    Unknown,
}

impl Shape {
    pub(crate) const fn new(fields: &'static [Field], constants: &'static [Constant]) -> Self {
        let mut shape = Self {
            fields,
            constants,
            ignored: None,
            absent: 0,
            required: 0,
            has_defaults: false,
            is_sent: false,
        };
        let mut index = 0;
        while index < fields.len() + constants.len() {
            if index < u64::BITS as usize && shape.is_required(index) {
                shape.absent |= 1 << index;
            }
            if index < fields.len() && fields[index].default.is_some() {
                shape.has_defaults = true;
            } else if index < fields.len()
                && index < u64::BITS as usize
                && matches!(fields[index].presence, Presence::Required)
            {
                shape.required |= 1 << index;
            }
            index += 1;
        }
        shape
    }

    /// Sets `is_sent` unless `role` is `reply`, which marks a type that only appears in responses.
    /// The role is the first word of the `object!` input.
    pub(crate) const fn role(self, role: &str) -> Self {
        let is_sent = !matches!(role.as_bytes(), b"reply");
        Self { is_sent, ..self }
    }

    pub(crate) const fn ignoring(self, key: &'static str) -> Self {
        Self {
            ignored: Some(key),
            ..self
        }
    }

    /// Returns the number of fields and constants. Constants are indexed after the fields.
    pub(super) const fn len(&self) -> usize {
        self.fields.len() + self.constants.len()
    }

    pub(super) const fn is_required(&self, index: usize) -> bool {
        if index < self.fields.len() {
            !matches!(self.fields[index].presence, Presence::Optional)
        } else {
            self.constants[index - self.fields.len()].required
        }
    }

    pub(super) fn name(&self, index: usize) -> &'static str {
        match index.checked_sub(self.fields.len()) {
            Some(constant) => self.constants[constant].name,
            None => self.fields[index].name,
        }
    }

    /// Returns the field names, for tests that check that a helper covers every field.
    #[cfg(test)]
    pub(crate) fn field_names(&self) -> impl Iterator<Item = &'static str> {
        self.fields.iter().map(|field| field.name)
    }

    /// Looks a field up by its Rust name.
    pub(crate) fn field(&self, rust_name: &str) -> &'static Field {
        let found = self
            .fields
            .iter()
            .find(|field| field.rust_name == unraw(rust_name));
        found.expect("the field is declared in the struct's shape")
    }

    /// Whether `name` is a field or a constant.
    pub(crate) fn declares(&self, name: &str) -> bool {
        matches!(self.find(name, 0), Key::Field(_) | Key::Constant(_))
    }

    /// Returns what `key` refers to. The search starts at index `guess`, since keys tend to arrive
    /// in declaration order.
    pub(super) fn find(&self, key: &str, guess: usize) -> Key {
        let (before, after) = self.fields.split_at(guess.min(self.fields.len()));
        if let Some(index) = after.iter().position(|field| field.name == key) {
            Key::Field(before.len() + index)
        } else if let Some(index) = before.iter().position(|field| field.name == key) {
            Key::Field(index)
        } else if let Some(index) = self.constants.iter().position(|c| c.name == key) {
            Key::Constant(index)
        } else if self.ignored == Some(key) {
            Key::Ignored
        } else {
            Key::Unknown
        }
    }
}

impl Field {
    const fn new(name: &'static str, presence: Presence) -> Self {
        Self {
            name: unraw(name),
            rust_name: unraw(name),
            presence,
            default: None,
            only: None,
            secret: false,
            base64: false,
            accepts_null: false,
        }
    }

    pub(crate) const fn required(name: &'static str) -> Self {
        Self::new(name, Presence::Required)
    }

    pub(crate) const fn nullable(name: &'static str) -> Self {
        Self::new(name, Presence::Nullable)
    }

    pub(crate) const fn optional(name: &'static str) -> Self {
        Self::new(name, Presence::Optional)
    }

    #[allow(dead_code, reason = "for JSON names that are not snake case")]
    pub(crate) const fn named(self, name: &'static str) -> Self {
        Self { name, ..self }
    }

    pub(crate) const fn or(self, default: &'static str) -> Self {
        Self {
            default: Some(default),
            ..self
        }
    }

    #[allow(dead_code, reason = "for constants that are not strings")]
    pub(crate) const fn only(self, value: &'static str) -> Self {
        Self {
            only: Some(value),
            ..self
        }
    }

    pub(crate) const fn or_null(self) -> Self {
        Self {
            accepts_null: true,
            ..self
        }
    }

    pub(crate) const fn secret(self) -> Self {
        Self {
            secret: true,
            ..self
        }
    }

    pub(crate) const fn base64(self) -> Self {
        Self {
            base64: true,
            ..self
        }
    }
}

impl Constant {
    pub(crate) const fn required(name: &'static str, value: &'static str) -> Self {
        Self {
            name,
            value,
            required: true,
            fixed: false,
        }
    }

    pub(crate) const fn fixed(self) -> Self {
        Self {
            fixed: true,
            ..self
        }
    }

    pub(crate) const fn optional(self) -> Self {
        Self {
            required: false,
            ..self
        }
    }
}

/// A union's members, and how they are told apart.
pub(crate) struct UnionShape {
    /// The field that names the member, or `None` for an untagged union.
    pub(crate) tag: Option<&'static str>,
    pub(crate) members: &'static [&'static str],
    pub(crate) accepts_array: fn() -> bool,
}

/// Strips the `r#` of a raw identifier.
pub(super) const fn unraw(name: &str) -> &str {
    match name.as_bytes() {
        [b'r', b'#', ..] => name.split_at(2).1,
        _ => name,
    }
}
