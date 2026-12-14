// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::{redaction::redacted_url, urls::MAX_SERVER_URL_LEN};
use crate::error::RequestError;

/// Headers that are removed when a request goes to another origin. Their values are always marked
/// as sensitive.
pub(super) const CROSS_ORIGIN_STRIPPED: &[&str] = &[
    "authorization",
    "api-key",
    "x-api-key",
    "x-amz-security-token",
    "cookie",
    "cookie2",
    "proxy-authorization",
];

/// Removes the headers that are meant for one origin only.
pub(super) fn strip_for_other_origin(headers: &mut http::HeaderMap) {
    for name in CROSS_ORIGIN_STRIPPED {
        headers.remove(*name);
    }
    headers.remove(http::header::HOST);
    crate::telemetry::remove_trace_headers(headers);
}

/// Headers that are removed with the body when a redirect turns the request into a GET.
pub(super) const BODY_HEADERS: &[&str] = &[
    "content-type",
    "content-length",
    "content-encoding",
    "content-language",
    "content-location",
];

#[derive(Debug, PartialEq)]
pub(super) struct Redirect {
    pub(super) url: url::Url,
    /// Set after a 303 (unless the request was a HEAD), or after a 301 or 302 in response to a
    /// POST, as browsers do.
    pub(super) becomes_get: bool,
    pub(super) strip_credentials: bool,
}

/// Returns the redirect to follow from `current`, or `None` if the response is final.
pub(super) fn plan_redirect(
    status: http::StatusCode,
    current: &url::Url,
    location: Option<&str>,
    method: &http::Method,
    followed: u32,
    limit: u32,
) -> Result<Option<Redirect>, RequestError> {
    let status = status.as_u16();
    if limit == 0 || !matches!(status, 301 | 302 | 303 | 307 | 308) {
        return Ok(None);
    }
    let Some(mut url) = location
        .map(str::trim)
        .filter(|l| !l.is_empty() && l.len() <= MAX_SERVER_URL_LEN)
        .and_then(|l| current.join(l).ok())
        .filter(|url| url.as_str().len() <= MAX_SERVER_URL_LEN)
    else {
        return Ok(None);
    };
    if !matches!(url.scheme(), "http" | "https") {
        return Ok(None);
    }
    // A transport could turn userinfo into a credential.
    let _ = url.set_username("");
    let _ = url.set_password(None);
    if current.scheme() == "https" && url.scheme() != "https" {
        return Err(RequestError::insecure_redirect(&redacted_url(url.as_str())));
    }
    if followed >= limit {
        return Err(RequestError::too_many_redirects(
            limit,
            &redacted_url(url.as_str()),
        ));
    }
    let becomes_get = (status == 303 && method != http::Method::HEAD)
        || (matches!(status, 301 | 302) && method == http::Method::POST);
    let strip_credentials = url.origin() != current.origin();
    Ok(Some(Redirect {
        url,
        becomes_get,
        strip_credentials,
    }))
}
