// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The OAuth token endpoint, which exchanges an identity token or a refresh token for an
//! access token.

use std::{
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use futures_util::stream;

use super::{AccessToken, SignInError, login::InFile, sign_in_error::Detail};
use crate::{
    Call, CallError, Client, RequestOptions,
    dispatch::{RequestBody, RequestParts, is_loopback, lossy_str, request_id, split_off_query},
    middleware::{Next, Request, Response, from_fn},
    time,
    transport::{AttemptOptions, Body, HttpClient, SharedHttpClient, TransportError},
    wire::Json,
};

const PATH: &str = "/v1/oauth/token";
const TIMEOUT: Duration = Duration::from_secs(30);
/// Includes the retries and their waits. All requests of the client may be waiting for the token.
const TOTAL_TIMEOUT: Duration = Duration::from_secs(100);
const MAX_RESPONSE_LEN: usize = 1 << 20;

/// The body of a token request.
#[derive(serde::Serialize)]
#[serde(tag = "grant_type")]
pub(super) enum Grant<'a> {
    #[serde(rename = "urn:ietf:params:oauth:grant-type:jwt-bearer")]
    Workload {
        assertion: &'a str,
        federation_rule_id: &'a str,
        organization_id: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        service_account_id: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        workspace_id: Option<&'a str>,
    },
    #[serde(rename = "refresh_token")]
    Login {
        refresh_token: &'a str,
        client_id: &'a str,
        #[serde(skip)]
        in_file: InFile,
    },
}

impl Grant<'_> {
    fn betas(&self) -> &'static str {
        match self {
            Grant::Workload { .. } => "oauth-2025-04-20,oidc-federation-2026-04-01",
            Grant::Login { .. } => "oauth-2025-04-20",
        }
    }

    /// The value to keep out of errors and logs. Callers have checked that it is not empty.
    fn secret(&self) -> &str {
        match self {
            Grant::Workload { assertion, .. } => assertion,
            Grant::Login { refresh_token, .. } => refresh_token,
        }
    }
}

pub(super) struct Issued {
    pub(super) token: AccessToken,
    pub(super) refresh_token: Option<String>,
}

#[derive(serde::Deserialize)]
struct TokenResponse {
    access_token: String,
    token_type: Option<String>,
    /// In seconds, as a number or a string. Any other value counts as no expiry.
    expires_in: Option<Json>,
    refresh_token: Option<String>,
}

impl TokenResponse {
    fn has_bearer_token(&self) -> bool {
        !self.access_token.trim().is_empty()
            && self
                .token_type
                .as_ref()
                .is_none_or(|kind| kind.is_empty() || kind.eq_ignore_ascii_case("bearer"))
    }

    fn lifetime(&self) -> Option<Duration> {
        let Json(seconds) = self.expires_in.as_ref()?;
        let seconds = seconds
            .as_f64()
            .or_else(|| seconds.as_str()?.trim().parse().ok())
            .filter(|seconds| seconds.is_finite())?;
        Some(Duration::try_from_secs_f64(seconds.max(0.0)).unwrap_or(Duration::MAX))
    }
}

/// Exchanges a grant for a token at `base_url`, using the HTTP client of `client`. The query
/// of `base_url` is sent too, as written.
pub(super) async fn exchange(
    client: &Client,
    base_url: &str,
    grant: &Grant<'_>,
) -> Result<Issued, SignInError> {
    let query = split_off_query(&mut base_url.to_owned());
    let base_url = &canonical(base_url)?;
    check_secure(base_url)?;
    let mut client = client.for_token_requests_to(base_url);
    let inner = Arc::make_mut(&mut client.inner);
    // This replaces the caller's limit. Error bodies have their own.
    inner.config.max_response_bytes = Some(MAX_RESPONSE_LEN);
    inner.http = SharedHttpClient::new(TokenHttpClient {
        http: inner.http.clone(),
        in_file: match grant {
            Grant::Login { in_file, .. } => Some(in_file.clone()),
            Grant::Workload { .. } => None,
        },
        secret: grant.secret().to_ascii_lowercase(),
    });
    let mut parts = RequestParts::new(http::Method::POST, format!("{PATH}?{query}"));
    parts.headers = vec![("anthropic-beta".into(), grant.betas().to_owned())];
    parts.options = RequestOptions::new()
        .timeout(TIMEOUT)
        .total_timeout(TOTAL_TIMEOUT)
        .middleware(from_fn(without_api_headers));
    parts.non_idempotent = matches!(grant, Grant::Login { .. }); // a refresh token is single-use
    let json = serde_json::to_vec(grant).map_err(|error| SignInError::config(error.to_string()))?;
    parts.body = Some(RequestBody::json(json));
    // `expires_in` counts from before the request. Unless it runs as a task, this future makes
    // progress only while an API request polls it, so the response may be read long after.
    let requested_at = time::now();
    let response = Call::new_unit(&client, parts)
        .read_as(None, Ok)
        .await
        .map_err(|error| SignInError::from_exchange(base_url, grant.secret(), error))?;
    // serde's error is discarded because it can quote a token.
    let issued = serde_json::from_slice(response.bytes())
        .ok()
        .filter(TokenResponse::has_bearer_token)
        .ok_or_else(|| {
            let request_id = request_id(&response.head.headers);
            SignInError::unusable(base_url, "without a bearer token", request_id)
        })?;
    let lifetime = issued.lifetime();
    Ok(Issued {
        token: AccessToken {
            expires_at: lifetime
                .and_then(|lifetime| requested_at.checked_add(lifetime))
                .map(in_whole_seconds),
            ..AccessToken::new(issued.access_token)
        },
        refresh_token: issued.refresh_token,
    })
}

/// Rounds down as a credentials file does. Otherwise the file's copy of a login could fall due
/// first, and its refresh could start while no request waits for it.
fn in_whole_seconds(time: SystemTime) -> SystemTime {
    let fraction = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    time - Duration::from_nanos(fraction.subsec_nanos().into())
}

/// Removes the headers that are meant only for the API's own endpoints.
async fn without_api_headers(mut request: Request, next: Next) -> Result<Response, CallError> {
    let names: Vec<_> = request
        .headers()
        .keys()
        .filter(|name| *name == "anthropic-version" || name.as_str().starts_with("x-stainless-"))
        .cloned()
        .collect();
    for name in names {
        request.headers_mut().remove(name);
    }
    next.run(request).await
}

/// Sends token requests through `http`, and removes the response headers whose name or value
/// contains `secret`, in any letter case.
struct TokenHttpClient {
    http: SharedHttpClient,
    /// In lower case.
    secret: String,
    /// The refresh token, if that is what is sent.
    in_file: Option<InFile>,
}

impl HttpClient for TokenHttpClient {
    async fn send(
        &self,
        request: http::Request<Body>,
        options: AttemptOptions,
    ) -> Result<http::Response<Body>, TransportError> {
        let in_file = self.in_file.clone();
        // As a stream, the body cannot be sent again by an HTTP client that follows redirects.
        let mut request = request.map(|json| {
            let length = http_body::Body::size_hint(&json).lower();
            // The body can be sent late, after a pause or a retry. Another program may have used
            // the refresh token by then.
            let checked = async move {
                if in_file.as_ref().is_none_or(InFile::is_current) {
                    json.collect_bytes().await
                } else {
                    Err("the refresh token is out of date".into())
                }
            };
            Body::from_stream(stream::once(checked)).with_length(length)
        });
        if let Some(length) = http_body::Body::size_hint(request.body()).exact() {
            let headers = request.headers_mut();
            headers.insert(http::header::CONTENT_LENGTH, length.into());
        }
        let mut response = self.http.send(request, options).await?;
        // A middleware could not remove these headers in time, because a response is logged before
        // a middleware receives it.
        let echoes = |text: &[u8]| lossy_str(&text.to_ascii_lowercase()).contains(&self.secret);
        let names: Vec<_> = response
            .headers()
            .iter()
            .filter(|(name, value)| echoes(name.as_ref()) || echoes(value.as_bytes()))
            .map(|(name, _)| name.clone())
            .collect();
        for name in names {
            response.headers_mut().remove(name);
        }
        Ok(response)
    }
}

/// Normalizes a base URL in the same way as `ClientBuilder::build`, and removes its query.
pub(super) fn canonical(base_url: &str) -> Result<String, SignInError> {
    match crate::dispatch::validate_base_url(base_url, "the base URL") {
        Ok(url) => Ok(url.as_str().trim_end_matches('/').to_owned()),
        Err(error) => Err(SignInError::Config {
            detail: Detail::of(error),
        }),
    }
}

/// Fails unless `base_url`, as returned by [`canonical`], uses https or points to localhost.
pub(super) fn check_secure(base_url: &str) -> Result<(), SignInError> {
    let url = url::Url::parse(base_url).map_err(|error| SignInError::config(error.to_string()))?;
    if url.scheme() == "https" || is_loopback(&url) {
        return Ok(());
    }
    Err(SignInError::config(format!(
        "cannot send credentials to {url}: the URL must use https or point to localhost"
    )))
}
