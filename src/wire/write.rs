// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Serialization, equality and `Debug` of views.

use std::{fmt, ops::ControlFlow};

use serde::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};
use serde_json::{Map, Value};

use super::{
    EntryVisitor, Object, View, Wire,
    rest::Rest,
    shape::{Field, Presence, Shape, unraw},
};
use crate::{Date, Timestamp};

impl Serialize for View<'_> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        match *self {
            Self::Unset | Self::Null => to.serialize_none(),
            Self::Bool(value) => to.serialize_bool(value),
            Self::Integer(value) => to.serialize_i64(value),
            Self::F32(value) => to.serialize_f64(widen(value)),
            Self::F64(value) => to.serialize_f64(value),
            Self::Str(text) | Self::Enum { value: text, .. } => to.serialize_str(text),
            Self::Timestamp(time) => to.collect_str(&time),
            Self::Date(date) => to.collect_str(&date),
            Self::Json(json) | Self::InvalidEnum(json) | Self::Unknown { json, .. } => {
                json.serialize(to)
            }
            Self::JsonObject(json) => json.serialize(to),
            Self::List(list) => {
                let mut items = to.serialize_seq(Some(list.len()))?;
                for index in 0..list.len() {
                    items.serialize_element(&list.item(index))?;
                }
                items.end()
            }
            Self::Map(_) | Self::Object(_) => {
                let mut map = to.serialize_map(None)?;
                self.try_for_each_entry(|key, value| map.serialize_entry(key, &value))?;
                map.end()
            }
        }
    }
}

/// Serializes an object with one field overridden.
pub(crate) struct WithField<'a, V>(
    pub(crate) &'a dyn Object,
    pub(crate) &'static str,
    pub(crate) V,
);

impl<V: Serialize> Serialize for WithField<'_, V> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let Self(object, name, given) = self;
        let mut map = to.serialize_map(None)?;
        View::Object(*object).try_for_each_entry(|key, value| {
            if key == *name {
                return Ok(());
            }
            map.serialize_entry(key, &value)
        })?;
        map.serialize_entry(name, given)?;
        map.end()
    }
}

impl<'a> View<'a> {
    pub(crate) fn to_value(self) -> Value {
        match self {
            Self::Unset | Self::Null => Value::Null,
            Self::Bool(value) => value.into(),
            Self::Integer(value) => value.into(),
            Self::F32(value) => widen(value).into(),
            Self::F64(value) => value.into(),
            Self::Str(text) | Self::Enum { value: text, .. } => text.into(),
            Self::Timestamp(time) => time.to_string().into(),
            Self::Date(date) => date.to_string().into(),
            Self::Json(json) | Self::InvalidEnum(json) | Self::Unknown { json, .. } => json.clone(),
            Self::JsonObject(json) => json.clone().into(),
            Self::List(list) => (0..list.len())
                .map(|index| list.item(index).to_value())
                .collect(),
            Self::Map(_) | Self::Object(_) => {
                let mut map = Map::new();
                self.for_each_entry(|key, value| {
                    map.insert(key.to_owned(), value.to_value());
                });
                map.into()
            }
        }
    }

    pub(crate) fn for_each_entry(self, mut visit: impl FnMut(&'a str, Self)) {
        _ = self.visit_entries(&mut |key, value| {
            visit(key, value);
            ControlFlow::Continue(())
        });
    }

    fn try_for_each_entry<E>(
        self,
        mut visit: impl FnMut(&'a str, Self) -> Result<(), E>,
    ) -> Result<(), E> {
        let mut result = Ok(());
        _ = self.visit_entries(&mut |key, value| {
            result = visit(key, value);
            if result.is_ok() {
                ControlFlow::Continue(())
            } else {
                ControlFlow::Break(())
            }
        });
        result
    }

    /// Visits the entries of the JSON form. A value that is not an object has none.
    fn visit_entries(self, visit: &mut EntryVisitor<'_, 'a>) -> ControlFlow<()> {
        match self {
            Self::Object(object) => object
                .with_fields(|values, rest| visit_members(object.shape(), values, rest, visit)),
            Self::Map(map) => map.entries(visit),
            Self::JsonObject(map)
            | Self::Json(Value::Object(map))
            | Self::Unknown {
                json: Value::Object(map),
                ..
            } => map
                .iter()
                .try_for_each(|(key, value)| visit(key, Self::Json(value))),
            _ => ControlFlow::Continue(()),
        }
    }

    pub(super) fn is_empty_value(self) -> bool {
        match self {
            Self::Unset => true,
            Self::Null => false,
            Self::Bool(value) => !value,
            Self::Integer(value) => value == 0,
            Self::F32(value) => value == 0.0,
            Self::F64(value) => value == 0.0,
            Self::Str(text) | Self::Enum { value: text, .. } => text.is_empty(),
            Self::Timestamp(time) => time == Timestamp::UNIX_EPOCH,
            Self::Date(date) => date == Date::UNIX_EPOCH,
            Self::Json(json) | Self::InvalidEnum(json) | Self::Unknown { json, .. } => {
                json.is_null()
            }
            Self::JsonObject(json) => json.is_empty(),
            Self::List(list) => list.len() == 0,
            Self::Map(map) => map
                .entries(&mut |_, _| ControlFlow::Break(()))
                .is_continue(),
            Self::Object(object) => object.with_fields(|fields, rest| {
                rest.is_absent(object.shape()) && fields.iter().all(|field| field.is_empty_value())
            }),
        }
    }
}

impl Field {
    /// Whether the field still has its empty value (zero, `""`, `None` and so on) or its default.
    pub(super) fn is_untouched(&self, value: &dyn Wire) -> bool {
        match (self.presence, self.default) {
            (Presence::Required, None) => value.is_empty_value(),
            (Presence::Required, Some(default)) => {
                value.is_empty_value()
                    || serde_json::from_str(default)
                        .is_ok_and(|json: Value| json == value.view().to_value())
            }
            (Presence::Nullable | Presence::Optional, _) => matches!(value.view(), View::Unset),
        }
    }
}

fn visit_members<'a>(
    shape: &'static Shape,
    values: &[&'a dyn Wire],
    rest: &'a Rest,
    visit: &mut EntryVisitor<'_, 'a>,
) -> ControlFlow<()> {
    let extra = rest.unknown_fields();
    for (index, constant) in shape.constants.iter().enumerate() {
        if let Some(json) = extra.get(constant.name) {
            visit(constant.name, View::Json(json))?;
            continue;
        }
        if rest.is_omitted(constant.name) {
            continue;
        }
        if let Some(mismatch) = rest.mismatch(constant.name) {
            visit(constant.name, View::Json(&mismatch.json))?;
        } else if constant.required || rest.is_flagged(values.len() + index) {
            visit(constant.name, View::Str(constant.value))?;
        }
    }
    for (index, (field, value)) in shape.fields.iter().zip(values).enumerate() {
        if let Some(json) = extra.get(field.name) {
            visit(field.name, View::Json(json))?;
        } else if let Some(view) = serialized_view(field, index, *value, rest) {
            visit(field.name, view)?;
        }
    }
    extra
        .iter()
        .filter(|(key, _)| !shape.declares(key))
        .try_for_each(|(key, json)| visit(key, View::Json(json)))
}

/// Returns what is serialized for a field, if anything.
fn serialized_view<'a>(
    field: &Field,
    index: usize,
    value: &'a dyn Wire,
    rest: &'a Rest,
) -> Option<View<'a>> {
    let is_optional = field.presence == Presence::Optional;
    if !rest.is_none() {
        let mismatch = rest.mismatch(field.name);
        if (mismatch.is_some() || rest.is_flagged(index)) && field.is_untouched(value) {
            return match mismatch {
                Some(mismatch) => Some(View::Json(&mismatch.json)),
                None => is_optional.then_some(View::Null),
            };
        }
    }
    let view = value.view();
    (!is_optional || !matches!(view, View::Unset)).then_some(view)
}

/// Returns the JSON of the field `name`.
pub(crate) fn field(view: View<'_>, name: &str) -> Option<Value> {
    view.try_for_each_entry(|key, value| {
        if key == name {
            Err(value.to_value())
        } else {
            Ok(())
        }
    })
    .err()
}

/// Returns the value of a string field, or `""` if the field is absent or not a string.
#[allow(
    dead_code,
    reason = "unused if no union has a variant with several tag values"
)]
pub(crate) fn text_field<'a>(view: View<'a>, name: &str) -> &'a str {
    let mut found = "";
    view.for_each_entry(|key, value| match value {
        View::Str(text) | View::Enum { value: text, .. } if key == name => found = text,
        View::Json(Value::String(text)) if key == name => found = text,
        _ => {}
    });
    found
}

/// Whether two objects are equal. In a response type, a null `Option` field equals an absent one.
/// Values of a type that callers construct (`is_sent`) are equal if they serialize the same.
fn equal(one: &dyn Object, other: &dyn Object) -> bool {
    one.with_fields(|fields, rest| {
        other.with_fields(|other_fields, other_rest| {
            let fields_equal = || {
                let mut pairs = fields.iter().zip(other_fields);
                pairs.all(|(one, other)| one.view() == other.view())
            };
            if rest.is_none() && other_rest.is_none() {
                fields_equal()
            } else if !one.shape().is_sent {
                fields_equal() && rest.has_same_extras(other_rest)
            } else {
                let by_name = |object| {
                    let mut entries = entries_of(View::Object(object));
                    entries.sort_by_key(|(name, _)| *name);
                    entries
                };
                by_name(one) == by_name(other)
            }
        })
    })
}

impl PartialEq for View<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (*self, *other) {
            (View::Unset, View::Unset) | (View::Null, View::Null) => true,
            (View::Bool(one), View::Bool(other)) => one == other,
            (View::Integer(one), View::Integer(other)) => one == other,
            (View::F32(one), View::F32(other)) => one == other,
            (View::F64(one), View::F64(other)) => one == other,
            (View::Str(one), View::Str(other))
            | (View::Enum { value: one, .. }, View::Enum { value: other, .. }) => one == other,
            (View::Timestamp(one), View::Timestamp(other)) => one == other,
            (View::Date(one), View::Date(other)) => one == other,
            (View::Json(one), View::Json(other))
            | (View::InvalidEnum(one), View::InvalidEnum(other))
            | (View::Unknown { json: one, .. }, View::Unknown { json: other, .. }) => one == other,
            (View::JsonObject(one), View::JsonObject(other)) => one == other,
            (View::List(one), View::List(other)) => {
                one.len() == other.len() && (0..one.len()).all(|i| one.item(i) == other.item(i))
            }
            (View::Map(_), View::Map(_)) => entries_of(*self) == entries_of(*other),
            (View::Object(one), View::Object(other)) => {
                (std::ptr::eq(one.shape(), other.shape()) || one.shape() == other.shape())
                    && equal(one, other)
            }
            (View::Unset, _) | (_, View::Unset) => false,
            (one, other) => one.to_value() == other.to_value(),
        }
    }
}

fn entries_of(view: View<'_>) -> Vec<(&str, View<'_>)> {
    let mut entries = Vec::new();
    view.for_each_entry(|key, value| entries.push((key, value)));
    entries
}

/// Formats a struct for `Debug`, skipping unset optional fields. `beside` contains the fields that
/// are not in the JSON, such as header and query parameters.
pub(crate) fn debug(
    f: &mut fmt::Formatter<'_>,
    name: &str,
    beside: &[(&str, Option<&dyn fmt::Debug>)],
    object: &dyn Object,
) -> fmt::Result {
    /// Free-form fields in which a key such as `token` does not name a credential.
    const SHOWN_WHOLE: [&str; 4] = ["input", "input_schema", "properties", "schema"];
    let mut debug = f.debug_struct(name);
    let shape = object.shape();
    object.fields(&mut |views, rest| {
        for (index, (field, value)) in shape.fields.iter().zip(views).enumerate() {
            let name = field.rust_name;
            match value.view() {
                View::Unset if field.presence == Presence::Optional => {
                    match serialized_view(field, index, *value, rest) {
                        Some(View::Null) => debug.field(name, &format_args!("null")),
                        _ => continue,
                    }
                }
                View::Unset | View::Null => debug.field(name, value),
                _ if field.secret => debug.field(name, &Redacted),
                View::Str(text) if field.base64 => {
                    debug.field(name, &format_args!("<{} bytes of base64>", text.len()))
                }
                View::Json(json) if !SHOWN_WHOLE.contains(&field.name) => {
                    debug.field(name, &Masked(json))
                }
                View::JsonObject(json) if !SHOWN_WHOLE.contains(&field.name) => {
                    debug.field(name, &MaskedMap(json))
                }
                _ => debug.field(name, value),
            };
        }
        let mut invalid = super::check::faulty_field_names(View::Object(object));
        // A missing constant is implied by the type.
        invalid.retain(|name| {
            rest.mismatch(name).is_some() || shape.fields.iter().any(|field| field.name == *name)
        });
        if !invalid.is_empty() {
            debug.field("invalid_fields", &invalid);
        }
        if !rest.unknown_fields().is_empty() {
            debug.field("extra_fields", &MaskedExtras(shape, rest.unknown_fields()));
        }
    });
    for (name, value) in beside {
        if let Some(value) = value {
            debug.field(unraw(name), value);
        }
    }
    debug.finish()
}

/// Returns a predicate that tells which keys of an untyped JSON object have secret values: names
/// that sound secret, the `url` of an expiring link, and `MARKED_SECRETS`.
pub(crate) fn secrets_of(object: &Map<String, Value>) -> impl Fn(&str) -> bool + use<> {
    // Anyone who has an expiring URL can open it.
    let expires = object.contains_key("expires_at");
    let marked: Vec<_> = MARKED_SECRETS
        .iter()
        .filter(|(_, beside)| beside.iter().all(|key| object.contains_key(*key)))
        .map(|(name, _)| *name)
        .collect();
    move |name| is_secret(name) || (expires && name == "url") || marked.contains(&name)
}

/// Fields that are secret although their names do not say so. Each counts only in an object that
/// also has the listed keys.
const MARKED_SECRETS: &[(&str, &[&str])] = &[
    ("key", &["scope", "type"]),
    ("key", &["type"]),
    ("mcp_server_url", &[]),
    (
        "resource",
        &[
            "client_id",
            "refresh_token",
            "token_endpoint",
            "token_endpoint_auth",
        ],
    ),
    (
        "resource",
        &["client_id", "token_endpoint", "token_endpoint_auth"],
    ),
    ("token_endpoint", &[]),
    (
        "url",
        &[
            "created_at",
            "description",
            "disabled_reason",
            "enabled_events",
            "id",
            "name",
            "signing_secret",
            "state",
            "updated_at",
        ],
    ),
    (
        "url",
        &[
            "created_at",
            "description",
            "disabled_reason",
            "enabled_events",
            "id",
            "name",
            "state",
            "updated_at",
        ],
    ),
    ("url", &["enabled_events"]),
    ("url", &["expires_at", "type"]),
    ("url", &["name", "type"]),
    ("url", &[]),
    ("username", &[]),
    ("value", &["name"]),
];

fn is_secret(name: &str) -> bool {
    const SECRETS: &[&str] = &[
        "access_key",
        "api_key",
        "apikey",
        "assertion",
        "authorization",
        "cookie",
        "headers",
        "passphrase",
        "password",
        "private_key",
        "secret",
        "secret_key",
        "secret_value",
        "token",
    ];
    const PAGES: &[&str] = &["page", "next", "prev", "previous", "continuation", "cursor"];
    // Convert to lower snake case, so that apiKey, x-api-key and Authorization match `SECRETS`.
    let mut words = String::with_capacity(name.len());
    let mut was_lower = false;
    for c in name.chars() {
        if c.is_ascii_uppercase() && was_lower {
            words.push('_');
        }
        was_lower = c.is_ascii_lowercase() || c.is_ascii_digit();
        words.push(if c == '-' {
            '_'
        } else {
            c.to_ascii_lowercase()
        });
    }
    let ends_with = |text: &str, word: &str| {
        let before = text.strip_suffix(word);
        before.is_some_and(|before| before.is_empty() || before.ends_with('_'))
    };
    let of = words.strip_suffix("_token");
    let is_page = of.is_some_and(|of| PAGES.iter().any(|word| ends_with(of, word)));
    !is_page && SECRETS.iter().any(|secret| ends_with(&words, secret))
}

/// Replaces a secret in `Debug` output.
pub(crate) struct Redacted;

impl fmt::Debug for Redacted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("REDACTED")
    }
}

/// Formats JSON with its secrets redacted.
pub(crate) struct Masked<'a>(pub(crate) &'a Value);

impl fmt::Debug for Masked<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Value::Array(items) => f.debug_list().entries(items.iter().map(Masked)).finish(),
            Value::Object(fields) => MaskedMap(fields).fmt(f),
            other => other.fmt(f),
        }
    }
}

pub(crate) struct MaskedMap<'a>(pub(crate) &'a Map<String, Value>);

impl fmt::Debug for MaskedMap<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        debug_masked(f, self.0, |_, _| false)
    }
}

/// Formats the extra fields of a struct for `Debug`.
struct MaskedExtras<'a>(&'a Shape, &'a Map<String, Value>);

impl fmt::Debug for MaskedExtras<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The type of a field would hide secrets at any depth, which JSON in its place cannot.
        debug_masked(f, self.1, |name, json| {
            let mut named = self.0.fields.iter().filter(|field| field.name == name);
            named.any(|field| field.secret || field.base64 || json.is_object() || json.is_array())
        })
    }
}

fn debug_masked(
    f: &mut fmt::Formatter<'_>,
    fields: &Map<String, Value>,
    is_hidden: impl Fn(&str, &Value) -> bool,
) -> fmt::Result {
    let mut map = f.debug_map();
    let is_secret = secrets_of(fields);
    for (name, value) in fields {
        if !value.is_null() && (is_secret(name) || is_hidden(name, value)) {
            map.entry(name, &Redacted);
        } else {
            map.entry(name, &Masked(value));
        }
    }
    map.finish()
}

/// Converts through the shortest decimal form: 4.4 stays 4.4, whereas a cast yields
/// 4.400000095367432.
pub(crate) fn widen(value: f32) -> f64 {
    value.to_string().parse().unwrap_or(value.into())
}
