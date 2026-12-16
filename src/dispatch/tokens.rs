// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Adds an access token to a request, and replaces it after a 401.

use super::{
    CREDENTIAL_HEADERS,
    credentials::carries,
    custom::TOKEN_LIST_HEADERS,
    exchange::{CallContext, may_be_applied},
    headers::{add_to_header, append_header, is_additive_header, set_header},
    outgoing::Outgoing,
    request::RequestParts,
};
pub(super) use crate::host::RequestSource;
use crate::{
    client::Client,
    credentials::{AccessToken, Authorization, Lease},
    error::{CallError, RequestError, Sent},
    transport::{Body, Deadline, DeadlinePassed},
};

/// No access token is added to a request that has a value in one of these headers.
const CONFLICTING_HEADERS: &[&str] = &["authorization", "api-key", "x-api-key"];

impl Client {
    /// Returns this client's credential, so that you can authenticate a request that you send
    /// with another HTTP client.
    ///
    /// Call it for every request, because an access token can expire. The result has no headers if
    /// the client was set up to send no credential. [`Authorization`] shows how to add the headers
    /// to a request.
    ///
    /// # Errors
    ///
    /// Fails if:
    ///
    /// - the API requires a credential, and the client has none and was not set up to send requests
    ///   without one,
    /// - the client cannot get a token within its timeout, or
    /// - the client is for a [cloud platform](crate::platforms) and signs each request, so there is
    ///   no reusable credential. The error is then
    ///   [`Unsupported`](crate::error::RequestError::Unsupported).
    pub async fn authorization(&self) -> Result<Authorization, RequestError> {
        authorization(self).await.map_err(|error| match error {
            CallError::Request(error) => error,
            error => RequestError::no_token(std::sync::Arc::new(error)),
        })
    }

    /// Returns `true` unless the request has its own credential or the caller removed the
    /// `authorization` header.
    pub(super) fn wants_token(
        &self,
        headers: &http::HeaderMap,
        is_removed: impl Fn(&str) -> bool,
    ) -> bool {
        // An API key from the token source behaves like a fixed API key: only a value in the
        // `authorization` header overrides it.
        let rivals = if self.has_keys() {
            &["authorization"]
        } else {
            CONFLICTING_HEADERS
        };
        !carries(headers, rivals) && !is_removed("authorization")
    }

    /// Adds `TOKEN_LIST_HEADERS`, unless the token source provides API keys (see `has_keys`)
    /// instead of access tokens.
    pub(super) fn add_token_list_headers(
        &self,
        headers: &mut http::HeaderMap,
        is_removed: impl Fn(&str) -> bool,
    ) -> Result<(), RequestError> {
        if self.has_keys() {
            return Ok(());
        }
        for (name, entries) in TOKEN_LIST_HEADERS {
            if !is_removed(name) {
                add_to_header(headers, name, entries, false)?;
            }
        }
        Ok(())
    }

    pub(super) fn has_keys(&self) -> bool {
        self.inner
            .tokens
            .credentials
            .as_ref()
            .is_some_and(|credentials| credentials.has_keys())
    }

    pub(super) fn has_token_source(&self) -> bool {
        self.inner.tokens.credentials.is_some()
    }

    pub(super) fn has_platform(&self) -> bool {
        self.inner.tokens.host.is_some()
    }

    /// Returns the headers that the platform adds, or none for a request to another origin.
    pub(super) fn host_headers(&self, is_cross_origin: bool) -> &[(String, Option<String>)] {
        match &self.inner.tokens.host {
            Some(host) if !is_cross_origin => &host.headers,
            _ => &[],
        }
    }

    pub(super) fn targets_platform(&self, out: &Outgoing) -> bool {
        self.has_platform() && !out.is_cross_origin
    }

    /// Records the details of the request before middleware runs, for use by `host::Adapter`.
    /// Returns `None` unless the request goes to a cloud platform.
    pub(super) fn request_source(
        &self,
        out: &Outgoing,
        from_method: bool,
    ) -> Option<RequestSource> {
        self.targets_platform(out).then(|| RequestSource {
            client: self.clone(),
            route: crate::host::route_under(self.base_url(), out.url.path())
                .unwrap_or(out.url.path())
                .to_owned(),
            from_method,
            without_auth: self.inner.config.auth_omitted,
            removed: out.removed.clone(),
            credential_headers: select(&out.headers, CREDENTIAL_HEADERS.iter().copied()),
        })
    }

    /// Gets a token and sets it on the request, if the client has a token source and
    /// `outgoing.wants_token` is `true`.
    pub(super) async fn authorize(
        &self,
        outgoing: &mut Outgoing,
        deadline: &mut Deadline,
    ) -> Result<Option<Lease>, RequestError> {
        let Some(credentials) = &self.inner.tokens.credentials else {
            return Ok(None);
        };
        if !outgoing.wants_token {
            return Ok(None);
        }
        let Ok(lease) = deadline.race(credentials.lease(self)).await else {
            return Err(RequestError::no_token_within(deadline.limit()));
        };
        let lease = lease.map_err(RequestError::no_token)?;
        outgoing.set_token(&lease.token)?;
        Ok(Some(lease))
    }

    /// After a 401, drops the rejected token and returns whether to resend the request with a new
    /// token. Resending it does not count as a retry.
    pub(super) fn refuse_token(
        &self,
        head: &http::response::Parts,
        lease: &Lease,
        call: &CallContext<'_>,
    ) -> bool {
        let Some(credentials) = &self.inner.tokens.credentials else {
            return false;
        };
        // A 401 after a redirect to another origin, or one that a middleware built without
        // receiving a 401, does not mean that the token was rejected. A missing header is not
        // checked, because a middleware can move the token to another header.
        let sent = head.extensions.get::<Sent>();
        let stayed_on_origin = sent.is_some_and(|sent| sent.stayed_on_origin);
        if head.status != http::StatusCode::UNAUTHORIZED || !stayed_on_origin {
            return false;
        }
        credentials.refuse(&lease.token);
        // A request with an API key is not resent.
        if credentials.has_keys() {
            return false;
        }
        if !call.is_replayable {
            call.observer.log.stream_refused();
        }
        call.is_replayable && !(call.non_idempotent && may_be_applied(head))
    }
}

async fn authorization(client: &Client) -> Result<Authorization, CallError> {
    let timeout = client.inner.config.timeout();
    let mut parts = RequestParts::new(http::Method::GET, "");
    parts.options = client.inner.config.call_options();
    let mut outgoing = client.build_request(&parts, None, timeout, 0)?;
    let mut deadline = Deadline::new(&client.inner.sleep, timeout);
    let lease = client.authorize(&mut outgoing, &mut deadline).await?;
    let credentials = client.inner.tokens.credentials.clone();
    let mut token = credentials.zip(lease.map(|lease| lease.token));
    if let Some(source) = client.request_source(&outgoing, false) {
        let authorized = deadline.race(source.authorize(outgoing)).await;
        outgoing =
            authorized.map_err(|DeadlinePassed| RequestError::no_token_within(timeout))??;
        token = outgoing
            .extensions
            .remove()
            .map(|crate::host::SentToken(tokens, token)| (tokens, token))
            .or(token);
    }
    let token_headers = token.iter().flat_map(|(_, token)| token.headers());
    Ok(Authorization {
        credential: select(&outgoing.headers, CREDENTIAL_HEADERS.iter().copied()),
        token_headers: select(&outgoing.headers, token_headers.map(|(name, _)| &**name)),
        list_entries: TOKEN_LIST_HEADERS
            .iter()
            .copied()
            .filter(|(name, _)| {
                outgoing.wants_token && !client.has_keys() && outgoing.headers.contains_key(*name)
            })
            .collect(),
        token,
    })
}

/// Rewrites and authorizes the request for the platform, if there is one.
pub(super) async fn prepare(
    source: Option<&RequestSource>,
    out: Outgoing,
    deadline: &mut Deadline,
) -> Result<Outgoing, CallError> {
    match source {
        Some(source) => source.prepare(out, deadline).await,
        None => Ok(out),
    }
}

/// Converts a platform's response to the API's format.
pub(super) fn receive(
    source: Option<&RequestSource>,
    out: &Outgoing,
    response: http::Response<Body>,
) -> http::Response<Body> {
    match source {
        Some(source) => source.receive(out, response),
        None => response,
    }
}

fn select<'a>(headers: &http::HeaderMap, names: impl Iterator<Item = &'a str>) -> http::HeaderMap {
    names
        .filter_map(|name| http::HeaderName::try_from(name).ok())
        .filter_map(|name| Some((name.clone(), headers.get(name)?.clone())))
        .collect()
}

impl Outgoing {
    pub(crate) fn set_token(&mut self, token: &AccessToken) -> Result<(), RequestError> {
        let value = ["Bearer ", token.value()].concat();
        set_header(&mut self.headers, "authorization", &value, true)?;
        for (name, value) in token.headers() {
            let is_set = (self.headers.contains_key(name) && !is_additive_header(name))
                || self
                    .removed
                    .iter()
                    .any(|gone| gone.eq_ignore_ascii_case(name));
            if !is_set {
                append_header(&mut self.headers, name, value)?;
            }
        }
        Ok(())
    }
}

/// Returns `true` if the default headers in `headers` contain a credential, or if they set or
/// remove the `authorization` header.
pub(crate) fn names_credentials(headers: &[(String, Option<String>)]) -> bool {
    headers.iter().any(|(name, value)| {
        let given = value.as_ref().is_some_and(|value| !value.trim().is_empty());
        name.eq_ignore_ascii_case("authorization")
            || (given
                && CREDENTIAL_HEADERS
                    .iter()
                    .any(|header| header.eq_ignore_ascii_case(name)))
    })
}
