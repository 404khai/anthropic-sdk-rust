// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Cow, sync::OnceLock};

use bytes::Bytes;

use super::{
    params::{is_list_header, list_header},
    redirects::CROSS_ORIGIN_STRIPPED,
};
use crate::{
    client::Client,
    error::{ConfigError, InvalidHeader, RequestError},
};

/// Returns a header's value. Unlike `HeaderValue::to_str`, this accepts any UTF-8.
pub(crate) fn header_str(
    headers: &http::HeaderMap,
    name: impl http::header::AsHeaderName,
) -> Option<&str> {
    headers
        .get(name)
        .and_then(|value| std::str::from_utf8(value.as_bytes()).ok())
}

pub(super) fn header_pair(
    name: &str,
    value: &str,
) -> Result<(http::HeaderName, http::HeaderValue), InvalidHeader> {
    let parsed = http::HeaderName::try_from(name)
        .map_err(|error| InvalidHeader::name(Some(name), error.into()))?;
    let mut value = http::HeaderValue::try_from(value)
        .map_err(|error| InvalidHeader::value(name).with_source(error.into()))?;
    value.set_sensitive(CROSS_ORIGIN_STRIPPED.contains(&parsed.as_str()));
    Ok((parsed, value))
}

/// Converts a caller's header name into a lower-case string.
pub(crate) fn header_name<K>(name: K) -> Result<String, InvalidHeader>
where
    http::HeaderName: TryFrom<K, Error: Into<http::Error>>,
{
    match http::HeaderName::try_from(name) {
        Ok(name) => Ok(name.as_str().to_owned()),
        Err(error) => Err(InvalidHeader::name(None, error.into())),
    }
}

/// Converts a caller's header name and value into strings.
pub(crate) fn header_strings<K, V>(name: K, value: V) -> Result<(String, String), InvalidHeader>
where
    http::HeaderName: TryFrom<K, Error: Into<http::Error>>,
    http::HeaderValue: TryFrom<V, Error: Into<http::Error>>,
{
    let name = header_name(name)?;
    let value = http::HeaderValue::try_from(value)
        .map_err(|error| InvalidHeader::value(&name).with_source(error.into()))?;
    match std::str::from_utf8(value.as_bytes()) {
        Ok(value) => Ok((name, value.to_owned())),
        Err(_) => Err(InvalidHeader::not_utf8(&name)),
    }
}

pub(crate) fn validate_header(name: &str, value: &str) -> Result<(), ConfigError> {
    header_pair(name, value)?;
    Ok(())
}

/// Sets a header, replacing any earlier value. A sensitive value is kept out of `Debug` output and
/// HTTP/2's header compression table.
pub(crate) fn set_header(
    map: &mut http::HeaderMap,
    name: &str,
    value: &str,
    sensitive: bool,
) -> Result<(), RequestError> {
    let (name, mut value) = header_pair(name, value)?;
    if sensitive {
        value.set_sensitive(true);
    }
    map.insert(name, value);
    Ok(())
}

/// The header that names the SDK helpers used to make a request.
pub(crate) const HELPER_HEADER: &str = "x-stainless-helper";

/// Merges `entries` into a header that holds a comma-separated list. An empty list is not sent.
pub(crate) fn add_to_header(
    map: &mut http::HeaderMap,
    name: &str,
    entries: &str,
    sensitive: bool,
) -> Result<(), RequestError> {
    let mut joined = list_header(&joined_lines(map, name, ","), entries);
    if name.eq_ignore_ascii_case(HELPER_HEADER) {
        joined = joined.replace(',', ", ");
    }
    if joined.is_empty() {
        return Ok(());
    }
    let sensitive = sensitive || map.get(name).is_some_and(http::HeaderValue::is_sensitive);
    set_header(map, name, &joined, sensitive)
}

fn joined_lines(map: &http::HeaderMap, name: &str, separator: &str) -> String {
    let lines = map
        .get_all(name)
        .iter()
        .filter_map(|value| std::str::from_utf8(value.as_bytes()).ok());
    lines.collect::<Vec<_>>().join(separator)
}

/// Returns `true` for the headers whose new values are merged into the existing comma-separated
/// list: the headers that `is_list_header` accepts, and `HELPER_HEADER`.
pub(crate) fn is_additive_header(name: &str) -> bool {
    is_list_header(name) || name.eq_ignore_ascii_case(HELPER_HEADER)
}

/// Appends a caller's value to a header.
pub(super) fn append_header(
    map: &mut http::HeaderMap,
    name: &str,
    value: &str,
) -> Result<(), RequestError> {
    if is_additive_header(name) {
        return add_to_header(map, name, value, true);
    }
    let separator = match name {
        "cookie" => Some("; "),
        "user-agent" => Some(" "),
        _ => None,
    };
    if let Some(separator) = separator
        && map.contains_key(name)
    {
        let given = joined_lines(map, name, separator);
        return set_header(map, name, &format!("{given}{separator}{value}"), true);
    }
    let (name, mut value) = header_pair(name, value)?;
    value.set_sensitive(true);
    map.append(name, value);
    Ok(())
}

/// The SDK's default headers and the client's credential, built on first use.
#[derive(Default)]
pub(crate) struct DefaultHeaders(OnceLock<Result<http::HeaderMap, RequestError>>);

/// A clone builds its headers again on first use, because its client may have other settings.
impl Clone for DefaultHeaders {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl Client {
    pub(super) fn default_header_map(&self) -> Result<http::HeaderMap, RequestError> {
        let defaults = self.inner.default_headers.0.get_or_init(|| {
            let mut map = http::HeaderMap::new();
            for (name, value) in self.default_headers() {
                set_header(&mut map, name, &value, false)?;
            }
            Ok(map)
        });
        let defaults = defaults.as_ref().map_err(Clone::clone)?;
        // Leaves room for the headers that a request adds.
        let mut map = http::HeaderMap::with_capacity(defaults.len() + 8);
        map.extend(
            defaults
                .iter()
                .map(|(name, value)| (name.clone(), value.clone())),
        );
        Ok(map)
    }
}

pub(crate) fn request_id(headers: &http::HeaderMap) -> Option<&str> {
    request_id_or(headers, None)
}

/// The API's id, from a header or else from the body, outranks the id of a gateway.
pub(crate) fn request_id_or<'a>(
    headers: &'a http::HeaderMap,
    in_body: Option<&'a str>,
) -> Option<&'a str> {
    let find = |names: &[&str]| {
        (names.iter()).find_map(|name| header_str(headers, *name).filter(|id| !id.is_empty()))
    };
    find(&["request-id"])
        .or(in_body.filter(|id| !id.is_empty()))
        .or_else(|| find(crate::error::REQUEST_ID_HEADERS))
}

/// Like `String::from_utf8_lossy`, but faster for valid ASCII.
pub(crate) fn lossy_str(bytes: &[u8]) -> Cow<'_, str> {
    std::str::from_utf8(bytes).map_or_else(|_| String::from_utf8_lossy(bytes), Cow::Borrowed)
}

/// Returns a JSON body as text, without a byte order mark and with invalid UTF-8 replaced.
pub(crate) fn json_text(bytes: &[u8]) -> Cow<'_, str> {
    lossy_str(bytes.strip_prefix("\u{feff}".as_bytes()).unwrap_or(bytes))
}

/// Converts bytes to a string, replacing invalid UTF-8. Valid input is not copied, unless the
/// buffer is shared.
pub(crate) fn lossy_string(bytes: Bytes) -> String {
    match String::from_utf8(bytes.into()) {
        Ok(text) => text,
        Err(not_utf8) => String::from_utf8_lossy(not_utf8.as_bytes()).into_owned(),
    }
}
