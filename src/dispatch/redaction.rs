// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::urls::MAX_SERVER_URL_LEN;

/// Keeps the names of name-value pairs and hides the values, for `Debug` output.
pub(crate) fn names_redacted(pairs: &[(String, String)]) -> Vec<(&str, &str)> {
    pairs
        .iter()
        .map(|(name, _)| (name.as_str(), "REDACTED"))
        .collect()
}

/// Like [`names_redacted`], but shows `<removed>` as the value if the value is `None`.
pub(crate) fn overrides_redacted(pairs: &[(String, Option<String>)]) -> Vec<(&str, &str)> {
    pairs
        .iter()
        .map(|(name, value)| {
            let shown = if value.is_some() {
                "REDACTED"
            } else {
                "<removed>"
            };
            (name.as_str(), shown)
        })
        .collect()
}

/// Response headers that can contain a secret, such as a credential that a proxy echoed or a cookie
/// that a gateway set.
const SENSITIVE_RESPONSE_HEADERS: &[&str] = &[
    "authorization",
    "proxy-authorization",
    "api-key",
    "x-api-key",
    "x-amz-security-token",
    "cookie",
    "set-cookie",
    "cookie2",
    "x-amz-sso_bearer_token",
];

/// Marks the `SENSITIVE_RESPONSE_HEADERS` as sensitive, which also hides them in the `Debug` output
/// of the `http` types.
pub(super) fn mark_sensitive(headers: &mut http::HeaderMap) {
    for (name, value) in headers {
        if SENSITIVE_RESPONSE_HEADERS.contains(&name.as_str()) {
            value.set_sensitive(true);
        }
    }
}

/// Response headers of a token request whose values are shown.
const SAFE_TOKEN_RESPONSE_HEADERS: &[&str] = &[
    "content-encoding",
    "content-length",
    "content-type",
    "date",
    "retry-after",
    "retry-after-ms",
    "x-should-retry",
];

/// Marks every header but the `SAFE_TOKEN_RESPONSE_HEADERS` as sensitive, because a token endpoint
/// can return the token in any header.
pub(crate) fn mark_unknown_sensitive(headers: &mut http::HeaderMap) {
    for (name, value) in headers {
        if !SAFE_TOKEN_RESPONSE_HEADERS.contains(&name.as_str()) {
            value.set_sensitive(true);
        }
    }
}

/// Formats response headers for `Debug` output, with sensitive values hidden.
pub(crate) fn headers_redacted(
    headers: &http::HeaderMap,
) -> Vec<(&str, std::borrow::Cow<'_, str>)> {
    headers
        .iter()
        .map(|(name, value)| {
            let shown =
                if value.is_sensitive() || SENSITIVE_RESPONSE_HEADERS.contains(&name.as_str()) {
                    "REDACTED".into()
                } else {
                    match (name.as_str(), value.to_str()) {
                        (_, Err(_)) => "<non-ascii>".into(),
                        ("location" | "content-location" | "link" | "refresh", Ok(url)) => {
                            redacted_url(url.split(['?', '#']).next().unwrap_or_default()).into()
                        }
                        (_, Ok(text)) => text.into(),
                    }
                };
            (name.as_str(), shown)
        })
        .collect()
}

/// Removes the parts of a URL that can hold a secret: userinfo, query and fragment. A URL longer
/// than [`MAX_SERVER_URL_LEN`] is not parsed and is truncated.
pub(crate) fn redacted_url(text: &str) -> String {
    if text.len() > MAX_SERVER_URL_LEN {
        return escape_controls(redacted_text(text));
    }
    if let Ok(mut url) = url::Url::parse(text)
        && url.has_host()
    {
        let _ = url.set_username("");
        let _ = url.set_password(None);
        url.set_query(None);
        url.set_fragment(None);
        return url.into();
    }
    redacted_text(text)
}

/// Like [`redacted_url`], for text that was not parsed as a URL with a host.
fn redacted_text(text: &str) -> String {
    // Everything up to the last `@` is dropped as possible userinfo.
    // If a `?` or `#` comes before that `@`, the text after the `@` may be part of a query, so the
    // whole URL is hidden.
    let (before, after) = text.rsplit_once('@').unwrap_or(("", text));
    if before.contains(['?', '#']) {
        return "…".to_owned();
    }
    let shown = after.split(['?', '#']).next().unwrap_or_default();
    // In a URL without `@`, `user:password` looks like `host:port`. So an invalid port may be a
    // password, and is hidden.
    if let Some((scheme, rest)) = shown.split_once("://")
        && let Some((name, port)) = rest.split('/').next().and_then(|it| it.split_once(':'))
        && port.parse::<u16>().is_err()
    {
        return format!("{scheme}://{name}:…");
    }
    shown.to_owned()
}

/// Makes untrusted text safe to display: escapes control characters and truncates it to 200
/// characters.
pub(crate) fn escape_controls(text: String) -> String {
    escape_controls_within(text, 200)
}

/// Like [`escape_controls`], but truncates to `limit` characters.
pub(crate) fn escape_controls_within(text: String, limit: usize) -> String {
    if text.len() <= limit && !text.chars().any(must_escape) {
        return text;
    }
    let mut escaped = String::with_capacity(text.len().min(4 * limit) + 8);
    for (shown, c) in text.chars().enumerate() {
        if shown == limit {
            escaped.push('…');
            break;
        }
        if must_escape(c) {
            escaped.extend(c.escape_unicode());
        } else {
            escaped.push(c);
        }
    }
    escaped
}

/// Returns `true` for a character that could split a log line, overwrite it or reorder its text
/// (a bidirectional embedding, override or isolate).
pub(crate) fn must_escape(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}
