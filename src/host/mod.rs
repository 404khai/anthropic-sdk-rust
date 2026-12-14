// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Support for platforms, such as cloud providers, that offer the API in their own format.
//!
//! A platform's settings implement [`PlatformConfig`]. When the client is built, they are
//! resolved into a [`Host`], whose [`Adapter`] translates and authorizes each request.

mod json_object;
#[cfg(test)]
mod tests;

use std::{fmt, sync::Arc};

pub(crate) use self::json_object::JsonObject;
pub(crate) use crate::transport::BoxFuture;
use crate::{
    CallError, Client, ConfigError,
    credentials::{AccessToken, Lease, TokenCache},
    dispatch::Outgoing,
    error::RequestError,
    transport::{Body, Bytes, Deadline, DeadlinePassed, TransportError},
};

/// A platform's settings, as set on its builder.
pub(crate) trait PlatformConfig: fmt::Debug + Send + Sync + 'static {
    /// The platform's name in error messages.
    fn label(&self) -> &'static str;

    /// The names of the credential setters of [`Builder`](crate::client::Builder) that the platform
    /// supports. `build` fails if a credential setter that is not in this list was used.
    fn accepts(&self) -> &'static [&'static str];

    /// A description of how the platform authenticates. The error message for an unsupported
    /// credential setter includes it.
    fn authentication(&self) -> &'static str;

    /// Drops the credentials that were set with the platform's own builder methods. A platform
    /// that keeps them has to handle [`BuildContext::without_auth`] in `resolve`.
    #[allow(dead_code, reason = "only optional hosts use it")]
    fn drop_credentials(&mut self) {}

    /// Fills in unset values and validates the settings.
    fn resolve(&self, context: &BuildContext<'_>) -> Result<Host, ConfigError>;
}

/// The settings of [`Builder`](crate::client::Builder) that [`PlatformConfig::resolve`] needs.
#[derive(Clone, Copy)]
pub(crate) struct BuildContext<'a> {
    pub(crate) base_url: Option<&'a str>,
    /// Whether the base URL was set on this builder, not copied by `to_builder`.
    pub(crate) base_url_in_code: bool,
    pub(crate) without_auth: bool,
    /// The name of a credential setter and the string passed to it. The string is sent only if
    /// the platform passes it to [`Host::key`] or its [`Adapter`] adds it to the request.
    pub(crate) credential: Option<(&'static str, &'a str)>,
    /// Whether the client has a source of access tokens or API keys.
    pub(crate) has_token_source: bool,
    /// The default headers. A header without a value is removed from each request.
    #[allow(dead_code, reason = "only optional hosts use it")]
    pub(crate) headers: &'a [(String, Option<String>)],
}

/// Translates the request and response of each attempt. It runs between the innermost middleware
/// and the transport.
pub(crate) trait Adapter: Send + Sync + 'static {
    /// Rewrites and authorizes the request, or rejects it, within the attempt's timeout.
    fn prepare<'a>(&'a self, request: &'a mut Request) -> BoxFuture<'a, Result<(), CallError>>;

    /// Adds a credential that does not depend on the request. `Client::authorization` calls it.
    /// Fails if the credential cannot be obtained, or if the host signs each request instead.
    fn authorize<'a>(&'a self, request: &'a mut Request) -> BoxFuture<'a, Result<(), CallError>>;

    /// Translates the response into the API's format.
    fn receive(
        &self,
        _request_extensions: &http::Extensions,
        response: http::Response<Body>,
    ) -> http::Response<Body> {
        response
    }
}

/// A platform with its settings resolved.
pub(crate) struct Host {
    pub(crate) name: &'static str,
    pub(crate) product: &'static str,
    pub(crate) base_url: String,
    pub(crate) key: Option<String>,
    pub(crate) headers: Vec<(String, Option<String>)>,
    pub(crate) extensions: http::Extensions,
    /// The resolved settings, which [`Client::to_builder`] copies.
    pub(crate) settings: Arc<dyn PlatformConfig>,
    adapter: Option<Box<dyn Adapter>>,
}

impl Host {
    /// Creates a host. `name` identifies it in telemetry, and `product` is the first part of the
    /// `user-agent` header.
    pub(crate) fn new<T: PlatformConfig + Clone>(
        name: &'static str,
        product: &'static str,
        base_url: impl Into<String>,
        settings: T,
    ) -> Self {
        Self {
            name,
            product,
            base_url: base_url.into(),
            key: None,
            headers: Vec::new(),
            extensions: http::Extensions::new(),
            settings: Arc::new(settings.clone()),
            adapter: None,
        }
        .extension(settings)
    }

    /// Sends `key` in the `authorization` header. The header is one of the client's default
    /// headers, so middleware can see it.
    pub(crate) fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Adds a header that overrides the client's default headers, but not headers set on a call.
    pub(crate) fn header(mut self, name: &str, value: impl Into<String>) -> Self {
        self.headers.push((name.to_owned(), Some(value.into())));
        self
    }

    /// Stores a value for [`Client::platform_extension`].
    pub(crate) fn extension<T: Clone + Send + Sync + 'static>(mut self, value: T) -> Self {
        self.extensions.insert(value);
        self
    }

    pub(crate) fn adapter(mut self, adapter: impl Adapter) -> Self {
        self.adapter = Some(Box::new(adapter));
        self
    }
}

impl Client {
    pub(crate) fn platform_extension<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.inner.tokens.host.as_ref()?.extensions.get()
    }
}

/// The API routes that a host supports: only the listed ones, or all except the listed ones. A
/// route looks like `GET /things/{id}`.
pub(crate) enum Routes {
    Only(&'static [&'static str]),
    Except(&'static [&'static str]),
}

impl Routes {
    /// Fails if a generated method made the request, middleware left its route unchanged, and the
    /// route is not supported. The error message names `host` and ends with `hint`.
    pub(crate) fn check(
        &self,
        request: &Request,
        host: &str,
        hint: &str,
    ) -> Result<(), RequestError> {
        let route = request.route().unwrap_or_default();
        let matches = |pattern: &&str| matches_route(pattern, request.method(), route);
        let is_supported = match self {
            Self::Only(routes) => routes.iter().any(matches),
            Self::Except(routes) => !routes.iter().any(matches),
        };
        if is_supported || !request.is_resource_call() {
            return Ok(());
        }
        let call = crate::dispatch::escape_controls(format!("{} {route}", request.method()));
        Err(RequestError::unsupported(format!(
            "{call} is not available on {host}; {hint}"
        )))
    }
}

fn matches_route(pattern: &str, method: &http::Method, route: &str) -> bool {
    let (expected_method, pattern) = pattern.split_once(' ').unwrap_or_default();
    let mut segments = route.split('/');
    expected_method == method
        && pattern.split('/').all(|expected| {
            segments
                .next()
                .is_some_and(|segment| matches_segment(expected, segment))
        })
        && segments.next().is_none()
}

/// Whether `segment` matches `pattern`. A parameter such as `{id}` matches any text, so
/// `{id}:cancel` matches `abc:cancel`.
fn matches_segment(pattern: &str, segment: &str) -> bool {
    match (pattern.split_once('{'), pattern.rsplit_once('}')) {
        (Some((before, _)), Some((_, after))) => segment
            .strip_prefix(before)
            .is_some_and(|rest| rest.ends_with(after)),
        _ => segment == pattern,
    }
}

/// The details of a request, recorded before middleware runs.
#[derive(Clone)]
pub(crate) struct RequestSource {
    pub(crate) client: Client,
    /// The part of the URL's path after the base URL's path.
    pub(crate) route: String,
    /// Whether a generated method made the request, as opposed to `Client::get` and the like.
    pub(crate) from_method: bool,
    pub(crate) without_auth: bool,
    /// The names of the headers that the client's or the call's settings removed.
    pub(crate) removed: Vec<String>,
    pub(crate) credential_headers: http::HeaderMap,
}

impl RequestSource {
    fn adapter(&self) -> Option<&dyn Adapter> {
        self.client.inner.tokens.host.as_ref()?.adapter.as_deref()
    }

    /// Returns the translated request.
    pub(crate) async fn prepare(
        &self,
        out: Outgoing,
        deadline: &mut Deadline,
    ) -> Result<Outgoing, CallError> {
        let Some(adapter) = self.adapter() else {
            return Ok(out);
        };
        let mut request = Request::new(out, self.clone());
        match deadline.race(adapter.prepare(&mut request)).await {
            Ok(prepared) => prepared.map(|()| request.out),
            // `Request::bytes` takes the body while it reads it, so a missing body means that the
            // time ran out while reading the upload.
            Err(DeadlinePassed) if request.out.body.is_none() => {
                let host = crate::dispatch::host_of(&request.out.url);
                Err(CallError::attempt_timeout(&host, deadline.limit()))
            }
            Err(DeadlinePassed) => Err(RequestError::no_token_within(deadline.limit()).into()),
        }
    }

    pub(crate) async fn authorize(&self, out: Outgoing) -> Result<Outgoing, CallError> {
        let Some(adapter) = self.adapter() else {
            return Ok(out);
        };
        let mut request = Request::new(out, self.clone());
        adapter.authorize(&mut request).await?;
        Ok(request.out)
    }

    pub(crate) fn receive(
        &self,
        out: &Outgoing,
        response: http::Response<Body>,
    ) -> http::Response<Body> {
        // A cross-origin redirect strips the token, so a 401 after such a redirect does not mean
        // that the token was rejected.
        if response.status() == http::StatusCode::UNAUTHORIZED
            && out.headers.contains_key("authorization")
            && let Some(SentToken(tokens, token)) = out.extensions.get()
        {
            tokens.refuse(token);
        }
        match self.adapter() {
            Some(adapter) => adapter.receive(&out.extensions, response),
            None => response,
        }
    }
}

/// The token that was set on a request, and the cache it came from.
#[derive(Clone)]
pub(crate) struct SentToken(pub(crate) Arc<TokenCache>, pub(crate) Arc<AccessToken>);

/// A request being translated for the host.
pub(crate) struct Request {
    out: Outgoing,
    source: RequestSource,
    /// The byte offset in the URL's path at which the route starts.
    route_at: Option<usize>,
}

impl Request {
    fn new(mut out: Outgoing, source: RequestSource) -> Self {
        out.removed.clone_from(&source.removed);
        let path = out.url.path();
        // Middleware may have changed the route, or the part of the path before it.
        let route_at = match path.strip_suffix(&source.route) {
            Some(prefix) => Some(prefix.len()),
            None => {
                route_under(source.client.base_url(), path).map(|route| path.len() - route.len())
            }
        };
        Self {
            out,
            source,
            route_at,
        }
    }

    pub(crate) fn method(&self) -> &http::Method {
        &self.out.method
    }

    pub(crate) fn url(&self) -> &url::Url {
        &self.out.url
    }

    /// Returns the part of the URL's path after the base URL's path, or `None` if middleware
    /// changed the path so that the route cannot be found.
    pub(crate) fn route(&self) -> Option<&str> {
        Some(&self.out.url.path()[self.route_at?..])
    }

    /// Whether a generated method made the request and middleware left its route unchanged.
    pub(crate) fn is_resource_call(&self) -> bool {
        self.source.from_method && self.route() == Some(&self.source.route)
    }

    /// Replaces the route. `route` must be percent-encoded.
    pub(crate) fn set_route(&mut self, route: &str) {
        let at = self.route_at.unwrap_or(0);
        let path = format!("{}{route}", &self.out.url.path()[..at]);
        self.out.url.set_path(&path);
        self.route_at = Some(at);
    }

    /// Moves the route and the query to another base URL.
    pub(crate) fn rebase(&mut self, base_url: &str) -> Result<(), RequestError> {
        let route = self.route().unwrap_or(self.out.url.path());
        let mut url = crate::dispatch::resolve_url(base_url, route)?;
        let route_at = url.path().len().checked_sub(route.len());
        url.set_query(self.out.url.query());
        self.out.url = url;
        self.route_at = route_at;
        Ok(())
    }

    pub(crate) fn remove_query(&mut self, name: &str) {
        let url = &mut self.out.url;
        let query = url.query().unwrap_or_default();
        let query = crate::dispatch::query_without(query, |other, _| other == name);
        url.set_query(Some(&*query).filter(|query| !query.is_empty()));
    }

    /// Replaces `+` with `%20` in the query, because a server can read `+` as a space or as a plus
    /// sign.
    pub(crate) fn escape_spaces_in_query(&mut self) {
        let query = self.out.url.query().map(|query| query.replace('+', "%20"));
        self.out.url.set_query(query.as_deref());
    }

    pub(crate) fn headers(&self) -> &http::HeaderMap {
        &self.out.headers
    }

    pub(crate) fn headers_mut(&mut self) -> &mut http::HeaderMap {
        &mut self.out.headers
    }

    pub(crate) fn header(&self, name: &str) -> Option<&str> {
        crate::dispatch::header_str(&self.out.headers, name)
    }

    /// Removes a header and returns its values, joined with commas.
    pub(crate) fn take_header(&mut self, name: &str) -> Option<String> {
        let values: Vec<_> = self
            .out
            .headers
            .get_all(name)
            .iter()
            .map(|value| String::from_utf8_lossy(value.as_bytes()))
            .collect();
        let joined = (!values.is_empty()).then(|| values.join(","));
        self.out.headers.remove(name);
        joined
    }

    /// Sets a header and marks its value as sensitive.
    pub(crate) fn set_secret_header(
        &mut self,
        name: &str,
        value: &str,
    ) -> Result<(), RequestError> {
        crate::dispatch::set_header(&mut self.out.headers, name, value, true)
    }

    /// Sets the headers for the token, and records the token so that a 401 invalidates it.
    pub(crate) fn set_token(
        &mut self,
        tokens: &Arc<TokenCache>,
        lease: Lease,
    ) -> Result<(), RequestError> {
        self.out.set_token(&lease.token)?;
        self.out
            .extensions
            .insert(SentToken(Arc::clone(tokens), lease.token));
        Ok(())
    }

    /// Does nothing, and goes once no client calls it.
    #[allow(clippy::unused_self)]
    pub(crate) fn hold_lease(&mut self, _lease: Lease) {}

    pub(crate) fn extensions_mut(&mut self) -> &mut http::Extensions {
        &mut self.out.extensions
    }

    fn is_removed(&self, name: &str) -> bool {
        let removed = &self.source.removed;
        removed.iter().any(|gone| gone.eq_ignore_ascii_case(name))
    }

    fn is_cross_origin(&self) -> bool {
        crate::dispatch::base_origin(self.source.client.base_url()) != Some(self.out.url.origin())
    }

    /// Whether middleware moved the request to another origin and set its own credential.
    pub(crate) fn is_rerouted(&self) -> bool {
        let is_new = |name: &&str| {
            self.out.headers.get(*name).is_some_and(|value| {
                !value.as_bytes().trim_ascii().is_empty()
                    && self.source.credential_headers.get(*name) != Some(value)
            })
        };
        crate::dispatch::CREDENTIAL_HEADERS.iter().any(is_new) && self.is_cross_origin()
    }

    /// Returns `true` if the host is allowed to put its credential in the given header and the
    /// caller has not set that header.
    pub(crate) fn wants_header(&self, name: &str) -> bool {
        let is_set = self
            .header(name)
            .is_some_and(|value| !value.trim().is_empty());
        !is_set && self.may_carry(name)
    }

    /// Whether the host is allowed to sign the request. A signature replaces any `authorization`
    /// header.
    pub(crate) fn may_be_signed(&self) -> bool {
        self.may_carry("authorization")
    }

    fn may_carry(&self, name: &str) -> bool {
        let is_downgraded = self.out.url.scheme() == "http"
            && self.source.client.base_url().starts_with("https:")
            && !crate::dispatch::is_loopback(&self.out.url);
        !(self.source.without_auth || self.is_removed(name) || is_downgraded || self.is_rerouted())
    }

    pub(crate) fn client(&self) -> &Client {
        &self.source.client
    }

    /// Parses the body. Returns `None` unless the body is in memory and is a JSON object.
    pub(crate) fn json(&self) -> Option<JsonObject> {
        JsonObject::parse(self.out.body.as_ref()?.as_bytes()?)
    }

    pub(crate) fn set_json(&mut self, body: &JsonObject) {
        self.out.headers.remove(http::header::CONTENT_LENGTH);
        self.out.body = Some(body.to_vec().into());
    }

    /// Returns the body, buffering a streamed upload in memory.
    pub(crate) async fn bytes(&mut self) -> Result<Bytes, CallError> {
        let body = self.out.body.take().unwrap_or_default();
        if body.is_streaming() {
            self.out.headers.remove(http::header::CONTENT_LENGTH);
        }
        let bytes = body.collect_bytes().await.map_err(|error| {
            CallError::from_transport(
                &crate::dispatch::host_of(&self.out.url),
                TransportError::io(error),
            )
        })?;
        self.out.body = Some(bytes.clone().into());
        Ok(bytes)
    }
}

/// Returns the part of `path` after the path of the base URL.
pub(crate) fn route_under<'a>(base_url: &str, path: &'a str) -> Option<&'a str> {
    let after_scheme = base_url
        .split_once("://")
        .map_or(base_url, |(_, rest)| rest);
    let base_path = after_scheme.find('/').map_or("", |at| &after_scheme[at..]);
    path.strip_prefix(base_path)
        .filter(|route| route.starts_with('/'))
}
