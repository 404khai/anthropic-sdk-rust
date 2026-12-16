// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Builds the request of an attempt: merges the layers of headers and query parameters.

use std::{borrow::Cow, sync::Arc, time::Duration};

use super::{
    body::{PreparedBody, copy_or_take},
    exchange::is_finite,
    headers::{
        add_to_header, append_header, header_pair, header_str, is_additive_header, set_header,
    },
    params::is_list_header,
    redaction::redacted_url,
    redirects::{CROSS_ORIGIN_STRIPPED, strip_for_other_origin},
    request::{RequestParts, StreamKind},
    urls::{absolute_url, host_of, other_origin, resolve_url},
};
use crate::{
    client::Client,
    error::{CallError, RequestError, Sent},
    transport::{Body, Bytes},
};

impl Client {
    /// Returns the value that the base URL, the client, the params or the options give the query
    /// parameter `name`.
    pub(crate) fn query_value(&self, parts: &RequestParts, name: &str) -> Option<String> {
        let mut pairs = self.query_for(parts).into_iter();
        if let Some((_, value)) = pairs.find(|(other, _)| *other == name) {
            return Some(value.to_owned());
        }
        let base_query = self.base_query_for(parts);
        let mut pairs = url::form_urlencoded::parse(base_query.as_bytes());
        Some(pairs.find(|(other, _)| other == name)?.1.into_owned())
    }

    /// Returns the parameters of the base URL's query that nothing replaces, as written.
    fn base_query_for(&self, parts: &RequestParts) -> String {
        let base_query = &self.inner.base_query;
        if base_query.is_empty() || other_origin(&self.inner.base_url, &parts.path).is_some() {
            return String::new();
        }
        let client_query = &self.inner.config.extra_query;
        query_without(base_query, |name, _| {
            client_query.iter().any(|(other, _)| other == name)
                || is_in_path(parts, name)
                || is_set_by_call(parts, name)
        })
    }

    /// Returns the query parameters of the client, the params and the options.
    fn query_for<'a>(&'a self, parts: &'a RequestParts) -> Vec<(&'a str, &'a str)> {
        let defaults = self.inner.config.extra_query.iter();
        let defaults = defaults.filter(|(name, _)| !is_in_path(parts, name));
        layer_query(defaults, &parts.query, &parts.options.query)
    }

    pub(super) fn build_request(
        &self,
        parts: &RequestParts,
        body: Option<&mut PreparedBody>,
        timeout: Duration,
        retries_taken: u32,
    ) -> Result<Outgoing, CallError> {
        if let Some(invalid) = &parts.options.invalid_header {
            return Err(RequestError::from(invalid.clone()).into());
        }
        let cross_origin_url = if parts.custom {
            other_origin(&self.inner.base_url, &parts.path)
        } else {
            None
        };
        let is_cross_origin = cross_origin_url.is_some();
        let mut headers = self.sdk_headers(parts)?;
        set_attempt_headers(&mut headers, parts, timeout, retries_taken);
        let removed = self.layer_headers(parts, &mut headers, is_cross_origin)?;
        let is_removed = |name: &str| removed.iter().any(|gone| gone.eq_ignore_ascii_case(name));
        let has_token_source = self.has_token_source();
        let wants_token =
            has_token_source && !is_cross_origin && self.wants_token(&headers, is_removed);
        if wants_token {
            self.add_token_list_headers(&mut headers, is_removed)?;
        }
        set_body_headers(parts, body.as_deref(), &mut headers, is_removed);
        let url = self.request_url(parts, cross_origin_url)?;
        let lacks_credential =
            !has_token_source && !is_cross_origin && self.lacks_credential(&headers, is_removed);
        if lacks_credential {
            return Err(RequestError::missing_credentials().into());
        }
        let body = match (body, content_length(&headers)) {
            // The length is also set on the body, because `Outgoing::from_request` drops a
            // `content-length` header that differs from the length that the body reports.
            (Some(body), Some(length)) => body.next_attempt().map(|body| body.with_length(length)),
            (Some(body), None) => body.next_attempt(),
            (None, _) => Some(Body::empty()),
        };
        Ok(Outgoing {
            method: parts.method.clone(),
            url,
            headers,
            body,
            extensions: parts.options.extensions.clone(),
            max_redirects: parts
                .options
                .max_redirects
                .unwrap_or(Self::DEFAULT_MAX_REDIRECTS),
            may_be_applied: false,
            left_origin: false,
            wants_token,
            is_cross_origin,
            removed: removed.into_iter().map(str::to_owned).collect(),
        })
    }

    /// Returns the lowest layer of headers: the SDK's defaults and the client's credential.
    fn sdk_headers(&self, parts: &RequestParts) -> Result<http::HeaderMap, RequestError> {
        let mut headers = self.default_header_map()?;
        if let Some(accept) = parts.streaming.and_then(StreamKind::accept) {
            headers.insert(http::header::ACCEPT, http::HeaderValue::from_static(accept));
        }
        Ok(headers)
    }

    /// Applies the headers of the client, the platform, the method's params and the call's options,
    /// in that order. Returns the names of the headers that a layer removed and no later layer set
    /// again, except list headers that the client's defaults removed.
    fn layer_headers<'a>(
        &'a self,
        parts: &'a RequestParts,
        headers: &mut http::HeaderMap,
        is_cross_origin: bool,
    ) -> Result<Vec<&'a str>, RequestError> {
        let options = &parts.options;
        let mut layers = HeaderLayers {
            headers,
            removed: Vec::new(),
        };
        layers.set_all(&self.inner.config.extra_headers)?;
        layers.append_all(&self.inner.config.options.appended)?;
        // If the client's defaults remove a list header (`is_list_header`), only the entries
        // set so far are dropped. Later layers can still add their own entries.
        layers.removed.retain(|gone| !is_list_header(gone));
        if is_cross_origin {
            strip_for_other_origin(layers.headers);
        }
        layers.set_all(self.host_headers(is_cross_origin))?;
        if !parts.custom
            && let Some(accept) = parts.streaming.and_then(StreamKind::accept)
        {
            layers.set("accept", Some(accept), false)?;
        }
        for (index, (name, value)) in parts.headers.iter().enumerate() {
            let is_repeated = parts.headers[..index]
                .iter()
                .any(|(other, _)| other.eq_ignore_ascii_case(name));
            if is_repeated {
                let (name, value) = header_pair(name, value)?;
                layers.headers.append(name, value);
            } else {
                layers.set(name, Some(value), false)?;
            }
        }
        layers.set_all(&options.headers)?;
        let HeaderLayers {
            headers,
            mut removed,
        } = layers;
        removed.retain(|gone| {
            !options
                .appended
                .iter()
                .any(|(name, _)| gone.eq_ignore_ascii_case(name))
        });
        for (name, entries) in &options.added {
            if !removed.iter().any(|gone| gone.eq_ignore_ascii_case(name)) {
                add_to_header(headers, name, entries, false)?;
            }
        }
        for (name, value) in &options.appended {
            append_header(headers, name, value)?;
        }
        Ok(removed)
    }

    fn request_url(
        &self,
        parts: &RequestParts,
        cross_origin_url: Option<url::Url>,
    ) -> Result<url::Url, CallError> {
        let mut url = match cross_origin_url {
            Some(url) => url,
            None => resolve_url(&self.inner.base_url, &parts.path)?,
        };
        drop_from_query(&mut url, |name, _| is_set_by_call(parts, name));
        append_to_query(&mut url, &self.base_query_for(parts));
        append_to_query(&mut url, &encode_query(self.query_for(parts)));
        Ok(url)
    }
}

/// The headers being merged, and the names of the headers removed so far.
struct HeaderLayers<'a, 'h> {
    headers: &'h mut http::HeaderMap,
    removed: Vec<&'a str>,
}

impl<'a> HeaderLayers<'a, '_> {
    fn set(
        &mut self,
        name: &'a str,
        value: Option<&str>,
        sensitive: bool,
    ) -> Result<(), RequestError> {
        self.removed.retain(|gone| !gone.eq_ignore_ascii_case(name));
        match value {
            None => {
                self.headers.remove(name);
                self.removed.push(name);
                Ok(())
            }
            Some(value) if is_additive_header(name) => {
                add_to_header(self.headers, name, value, sensitive)
            }
            Some(value) => set_header(self.headers, name, value, sensitive),
        }
    }

    fn set_all(&mut self, layer: &'a [(String, Option<String>)]) -> Result<(), RequestError> {
        for (name, value) in layer {
            self.set(name, value.as_deref(), true)?;
        }
        Ok(())
    }

    fn append_all(&mut self, layer: &[(String, String)]) -> Result<(), RequestError> {
        for (name, value) in layer {
            self.removed.retain(|gone| !gone.eq_ignore_ascii_case(name));
            append_header(self.headers, name, value)?;
        }
        Ok(())
    }
}

fn set_attempt_headers(
    headers: &mut http::HeaderMap,
    parts: &RequestParts,
    timeout: Duration,
    retries_taken: u32,
) {
    let mut set =
        |name, value: u64| headers.insert(http::HeaderName::from_static(name), value.into());
    // A limit under a second would round down to 0, which looks like no limit.
    let at_least_a_second = |limit: Duration| limit.as_secs().max(1);
    if is_finite(&timeout) {
        set("x-stainless-timeout", at_least_a_second(timeout));
    }
    if let Some(limit) = parts.options.read_timeout.filter(is_finite) {
        set("x-stainless-read-timeout", at_least_a_second(limit));
    }
    set("x-stainless-retry-count", retries_taken.into());
}

fn set_body_headers(
    parts: &RequestParts,
    body: Option<&PreparedBody>,
    headers: &mut http::HeaderMap,
    is_removed: impl Fn(&str) -> bool,
) {
    // The caller's `content-length` is dropped unless the body is a stream, because a wrong length
    // truncates the body or desynchronizes the connection.
    if body.is_none_or(|body| body.bytes().is_some()) {
        headers.remove(http::header::CONTENT_LENGTH);
    }
    let expects_body = matches!(
        parts.method,
        http::Method::POST | http::Method::PUT | http::Method::PATCH
    );
    let is_empty = body.is_none_or(|body| body.bytes().is_some_and(Bytes::is_empty));
    // Some gateways respond with 411 if `content-length: 0` is missing.
    if expects_body && is_empty && !is_removed("content-length") {
        headers.insert(http::header::CONTENT_LENGTH, 0.into());
    }
    let Some(body) = body else { return };
    let content_type = body.content_type();
    let is_content_type = |name: &str| name.eq_ignore_ascii_case("content-type");
    let options = &parts.options;
    let is_from_call = parts.headers.iter().any(|(name, _)| is_content_type(name))
        || options
            .headers
            .iter()
            .any(|(name, _)| is_content_type(name))
        || options
            .appended
            .iter()
            .any(|(name, _)| is_content_type(name));
    // The client's default `content-type` replaces the body's type only if both are JSON types. A
    // multipart type is never replaced, since it contains the boundary.
    let is_kept = header_str(headers, http::header::CONTENT_TYPE).is_some_and(|given| {
        let is_json = given.to_ascii_lowercase().contains("json");
        is_from_call || (content_type == "application/json" && is_json)
    });
    let is_multipart = content_type.as_bytes().starts_with(b"multipart/");
    if is_multipart || !(is_kept || is_removed("content-type")) {
        headers.insert(http::header::CONTENT_TYPE, content_type.clone());
    }
    if let Some(length) = body.declared_length()
        && !headers.contains_key(http::header::CONTENT_LENGTH)
        && !is_removed("content-length")
    {
        headers.insert(http::header::CONTENT_LENGTH, length.into());
    }
}

fn content_length(headers: &http::HeaderMap) -> Option<u64> {
    header_str(headers, http::header::CONTENT_LENGTH)?
        .parse()
        .ok()
}

/// Where a request went, after redirects.
pub(crate) struct Target {
    pub(crate) method: http::Method,
    /// Includes the port if it is not the default.
    pub(crate) host: String,
    /// Redact it before printing, because the query can contain secrets.
    pub(crate) url: String,
}

impl Target {
    pub(crate) fn new(method: http::Method, url: &http::Uri) -> Arc<Self> {
        let url = url.to_string();
        let host = url::Url::parse(&url).map_or_else(|_| String::new(), |url| host_of(&url));
        Arc::new(Self { method, host, url })
    }

    pub(crate) fn path(&self) -> &str {
        let url = self.url.split(['?', '#']).next().unwrap_or_default();
        let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
        rest.find('/').map_or("", |start| &rest[start..])
    }
}

#[cfg(test)]
impl Target {
    pub(crate) fn get(host: &str, url: &str) -> Arc<Self> {
        Arc::new(Self {
            method: http::Method::GET,
            host: host.to_owned(),
            url: url.to_owned(),
        })
    }
}

/// A fully built request, which a redirect can still change.
#[allow(clippy::struct_excessive_bools, reason = "independent facts")]
pub(crate) struct Outgoing {
    pub(crate) method: http::Method,
    pub(crate) url: url::Url,
    pub(crate) headers: http::HeaderMap,
    /// `None` once a body that can be sent only once has been taken for sending.
    pub(crate) body: Option<Body>,
    pub(crate) extensions: http::Extensions,
    pub(super) max_redirects: u32,
    /// Whether the API may have processed the call already: the request was redirected, or an
    /// earlier send by a middleware may have been processed.
    pub(super) may_be_applied: bool,
    /// Whether a redirect led to another origin.
    pub(super) left_origin: bool,
    /// Whether to send a token from the client's token source.
    pub(super) wants_token: bool,
    /// Whether a custom request was built with a URL whose origin differs from the base URL's.
    /// Redirects do not update it, and `from_request` always sets it to `false`.
    pub(super) is_cross_origin: bool,
    /// The names of removed headers. They are not sent even if `AccessToken::header` or the trace
    /// propagator adds them.
    pub(crate) removed: Vec<String>,
}

impl Outgoing {
    /// Builds an `Outgoing` from the request that comes out of the middleware chain.
    pub(super) fn from_request(
        request: http::Request<Body>,
        max_redirects: u32,
    ) -> Result<Self, RequestError> {
        let (mut head, body) = request.into_parts();
        for (name, value) in &mut head.headers {
            if CROSS_ORIGIN_STRIPPED.contains(&name.as_str()) {
                value.set_sensitive(true);
            }
        }
        // A middleware may have replaced the body, so `content-length` may be stale. It is kept
        // only if it matches a streamed or empty body. A transport would not add
        // `content-length: 0` itself.
        let is_current = content_length(&head.headers).is_some_and(|length| {
            http_body::Body::size_hint(&body).exact() == Some(length)
                && (length == 0 || body.is_streaming())
        });
        if !is_current {
            head.headers.remove(http::header::CONTENT_LENGTH);
        }
        let target = head.uri.to_string();
        let url = absolute_url(&target)?;
        Ok(Self {
            method: head.method,
            url,
            headers: head.headers,
            body: Some(body),
            extensions: head.extensions,
            max_redirects,
            may_be_applied: false,
            left_origin: false,
            wants_token: false,
            is_cross_origin: false,
            removed: Vec::new(),
        })
    }

    pub(super) fn target(&self) -> Arc<Target> {
        Arc::new(Target {
            method: self.method.clone(),
            host: host_of(&self.url),
            url: self.url.to_string(),
        })
    }

    /// Returns the details of the request that are included in errors.
    pub(super) fn sent(&self, target: &Arc<Target>) -> Sent {
        Sent {
            target: Some(Arc::clone(target)),
            may_retry: false,
            may_be_applied: self.may_be_applied,
            stayed_on_origin: !self.left_origin,
            hides_text: false,
        }
    }

    /// Builds the request for the transport. If the body cannot be copied, it is moved out of
    /// `self`.
    pub(super) fn request(&mut self) -> Result<http::Request<Body>, RequestError> {
        let uri: http::Uri =
            self.url
                .as_str()
                .parse()
                .map_err(|invalid: http::uri::InvalidUri| {
                    RequestError::invalid_url(
                        &redacted_url(self.url.as_str()),
                        &invalid.to_string(),
                    )
                })?;
        let body = copy_or_take(&mut self.body).expect("a one-shot request body is sent only once");
        let mut request = http::Request::new(body);
        *request.method_mut() = self.method.clone();
        *request.uri_mut() = uri;
        *request.headers_mut() = self.headers.clone();
        *request.extensions_mut() = self.extensions.clone();
        Ok(request)
    }
}

fn is_in_path(parts: &RequestParts, name: &str) -> bool {
    let query = parts.path.split_once('?').map_or("", |(_, query)| query);
    url::form_urlencoded::parse(query.as_bytes()).any(|(other, _)| other == name)
}

/// Returns `true` if the params or the options set or remove the query parameter `name`.
fn is_set_by_call(parts: &RequestParts, name: &str) -> bool {
    parts.query.iter().any(|(given, _)| given == name)
        || parts.options.query.iter().any(|(given, _)| given == name)
}

/// Removes the query parameters that `is_dropped` matches.
pub(super) fn drop_from_query(url: &mut url::Url, is_dropped: impl Fn(&str, &str) -> bool) {
    let Some(query) = url.query() else { return };
    let kept = query_without(query, is_dropped);
    url.set_query(Some(kept.as_str()).filter(|kept| !kept.is_empty()));
}

/// Returns `query` without the parameters that `is_dropped` matches. The rest are kept byte for
/// byte, since the URL may be signed.
pub(crate) fn query_without(query: &str, is_dropped: impl Fn(&str, &str) -> bool) -> String {
    let kept: Vec<_> = query
        .split('&')
        .filter(|pair| {
            !url::form_urlencoded::parse(pair.as_bytes())
                .any(|(name, value)| is_dropped(&name, &value))
        })
        .collect();
    kept.join("&")
}

/// Encodes query parameters. A space becomes `%20`, because not every server reads `+` as a space.
/// The serializer writes a plus as `%2B`, so every `+` in its output is a space.
pub(super) fn encode_query<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    let mut query = url::form_urlencoded::Serializer::new(String::new());
    query.extend_pairs(pairs).finish().replace('+', "%20")
}

/// Appends `added`, which must be encoded, to the query.
pub(super) fn append_to_query(url: &mut url::Url, added: &str) {
    match url.query() {
        _ if added.is_empty() => {}
        Some("") | None => url.set_query(Some(added)),
        Some(query) => url.set_query(Some(&format!("{query}&{added}"))),
    }
}

/// Merges three layers of query parameters. A parameter replaces those of the same name in earlier
/// layers. An entry of `options` with the value `None` removes the parameters of that name.
pub(super) fn layer_query<'a>(
    defaults: impl IntoIterator<Item = &'a (String, String)>,
    params: &'a [(Cow<'static, str>, String)],
    options: &'a [(String, Option<String>)],
) -> Vec<(&'a str, &'a str)> {
    let mut merged: Vec<_> = defaults
        .into_iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    merged.retain(|(name, _)| !params.iter().any(|(n, _)| n == name));
    merged.extend(params.iter().map(|(name, value)| (&**name, value.as_str())));
    merged.retain(|(name, _)| !options.iter().any(|(n, _)| n == name));
    for (name, value) in options {
        match value {
            Some(value) => merged.push((name, value)),
            None => merged.retain(|(n, _)| n != name),
        }
    }
    merged
}
