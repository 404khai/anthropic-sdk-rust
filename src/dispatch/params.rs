// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use serde::Serialize;
use serde_json::Value;

use super::{
    body::RequestBody,
    param_style::{HEADER_STYLE, Param, QUERY_STYLE},
    request::{Qualifiers, RequestParts},
};
use crate::{
    error::RequestError,
    wire::{Object, View, WithField},
};

/// Builder methods for generated params. Unset values are omitted.
impl RequestParts {
    pub(crate) fn query<'a>(mut self, name: &'static str, value: impl Into<View<'a>>) -> Self {
        QUERY_STYLE.encode(name.into(), value.into(), &mut self.query);
        self
    }

    pub(crate) fn header<'a>(mut self, name: &'static str, value: impl Into<View<'a>>) -> Self {
        let mut pairs = Vec::new();
        HEADER_STYLE.encode(name.into(), value.into(), &mut pairs);
        self.headers.retain(|(earlier, _)| {
            !pairs
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case(earlier))
        });
        self.headers.extend(pairs);
        self
    }

    /// Sets a header that holds a comma-separated list: the caller's entries, then the method's
    /// `defaults`.
    pub(crate) fn list_header<'a>(
        mut self,
        name: &'static str,
        given: impl Into<View<'a>>,
        defaults: &str,
    ) -> Self {
        self.headers
            .push((name.into(), list_header(&scalar_string(given), defaults)));
        self
    }

    pub(crate) fn json(mut self, body: &impl Serialize) -> Self {
        // This cannot fail: the keys of our maps are strings, and our types return no errors.
        self.body = Some(RequestBody::json(
            serde_json::to_vec(body).expect("params serialize to JSON"),
        ));
        self
    }

    /// Like `json`, but also sets `field` to `true` if `stream` is `true`.
    pub(crate) fn json_streaming<T: Serialize + Object>(
        mut self,
        body: &T,
        field: &'static str,
        stream: bool,
    ) -> Self {
        if stream {
            self.stream_field = Some(field);
            self.json(&WithField(body, field, true))
        } else {
            self.json(body)
        }
    }

    pub(crate) fn form(mut self, form: crate::multipart::Form) -> Self {
        for helper in form.helpers() {
            self.options = self
                .options
                .add_to_header(super::headers::HELPER_HEADER, helper);
        }
        self.body = Some(RequestBody::Multipart(form));
        self
    }

    pub(crate) fn qualifiers(
        mut self,
        qualifiers: &'static [(&'static str, &'static str)],
    ) -> Self {
        self.qualifiers = Qualifiers(qualifiers);
        self
    }

    pub(crate) fn non_idempotent(mut self) -> Self {
        self.non_idempotent = true;
        self
    }

    /// Sets the body field that requests a stream to `true`.
    pub(crate) fn enable_stream_field(mut self, field: &'static str) -> Self {
        self.stream_field = Some(field);
        if let Some(RequestBody::Bytes { bytes, .. }) = &mut self.body {
            let found = crate::wire::fields(bytes, |name| name == field);
            match (found.get(field), bytes.trim_ascii_end().strip_suffix(b"}")) {
                (Some(Value::Bool(true)), _) => return self,
                // The field is spliced into the JSON text, so the rest is sent byte for byte.
                (None, Some(open)) => {
                    let is_empty = open.trim_ascii_end().ends_with(b"{");
                    let comma = if is_empty { "" } else { "," };
                    let mut body = open.to_vec();
                    body.extend(format!("{comma}\"{field}\":true}}").bytes());
                    *bytes = body.into();
                    return self;
                }
                _ => {}
            }
        }
        let Some(mut body) = self.json_object() else {
            return self;
        };
        body.insert(field.to_owned(), true.into());
        self.json(&body)
    }

    /// Returns the body if it is a JSON object. No body, or `null`, counts as an empty object.
    pub(crate) fn json_object(&self) -> Option<serde_json::Map<String, serde_json::Value>> {
        match &self.body {
            Some(RequestBody::Bytes { bytes, .. }) => match crate::wire::from_slice(bytes).ok()? {
                Value::Object(fields) => Some(fields),
                Value::Null => Some(serde_json::Map::new()),
                _ => None,
            },
            Some(_) => None,
            None => Some(serde_json::Map::new()),
        }
    }
}

/// Formats a param as one string, with the items of a list joined by commas.
pub(crate) fn scalar_string<'a>(value: impl Into<View<'a>>) -> String {
    match Param::from(value.into()) {
        Param::Null => String::new(),
        Param::List(list) => {
            let items = (0..list.len()).map(|index| list.item(index));
            items.map(text_or_json).collect::<Vec<_>>().join(",")
        }
        Param::Text(text) => text,
        Param::Object(object) => object.to_value().to_string(),
    }
}

/// Formats a list item: text as it is, anything else as JSON.
fn text_or_json(value: View<'_>) -> String {
    match value.into() {
        Param::Text(text) => text,
        Param::Null | Param::List(_) | Param::Object(_) => value.to_value().to_string(),
    }
}

/// Joins two comma-separated lists, without blank or duplicate entries.
pub(crate) fn list_header(first: &str, second: &str) -> String {
    let mut entries: Vec<&str> = Vec::new();
    for entry in first.split(',').chain(second.split(',')).map(str::trim) {
        if !entry.is_empty() && !entries.contains(&entry) {
            entries.push(entry);
        }
    }
    entries.join(",")
}

/// Returns `true` for a header that holds a comma-separated list, whose entries are merged rather
/// than replaced.
pub(crate) fn is_list_header(name: &str) -> bool {
    const LISTS: &[&str] = &["anthropic-beta"];
    LISTS.iter().any(|list| list.eq_ignore_ascii_case(name))
}

/// Percent-encodes a path segment. Rejects a value that would change the route: empty, `.` or `..`.
/// Only the part before the first `;` is compared, so `..;x` is rejected too, because some servers
/// truncate a segment at `;`.
pub(crate) fn path_segment(name: &str, value: &str) -> Result<String, RequestError> {
    /// Everything except RFC 3986's `pchar`.
    const SEGMENT: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'_')
        .remove(b'.')
        .remove(b'~')
        .remove(b'!')
        .remove(b'$')
        .remove(b'&')
        .remove(b'\'')
        .remove(b'(')
        .remove(b')')
        .remove(b'*')
        .remove(b'+')
        .remove(b',')
        .remove(b';')
        .remove(b'=')
        .remove(b':')
        .remove(b'@');
    let routed = value.split(';').next().unwrap_or_default();
    if matches!(routed, "" | "." | "..") {
        return Err(RequestError::invalid_path_param(name, routed));
    }
    Ok(percent_encoding::utf8_percent_encode(value, SEGMENT).to_string())
}
