// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Hides credentials that an error response repeats. When AWS rejects a request, its message can
//! quote the request's headers, and logs and errors show that message.

use std::sync::Arc;

use bytes::Bytes;
use futures_util::stream;
use http::{HeaderMap, header::CONTENT_LENGTH};
use serde_json::Value;

use crate::{
    dispatch::json_text,
    transport::{Body, BoxError},
};

/// The headers whose values are credentials.
pub(super) const SECRET_HEADERS: &[&str] = &[
    "api-key",
    "authorization",
    "cookie",
    "cookie2",
    "proxy-authorization",
    "x-amz-security-token",
    "x-amz-sso_bearer_token",
    "x-api-key",
];

/// Shorter values are left alone, because they also match ordinary text.
const MIN_LEN: usize = 8;

/// A larger error body is dropped, so that no credential is cut and then not found.
const MAX_BODY: usize = 1 << 20;

/// The credentials that a request sent.
#[derive(Clone, Default)]
pub(in crate::platforms) struct Secrets(Arc<[String]>);

impl Secrets {
    pub(super) fn of(headers: &HeaderMap) -> Self {
        let mut secrets = Vec::new();
        for (name, value) in headers {
            if !SECRET_HEADERS.contains(&name.as_str()) {
                continue;
            }
            let value = String::from_utf8_lossy(value.as_bytes());
            let secret = match value.split_once(' ') {
                // Without the scheme, such as `Bearer`.
                Some((_, rest)) if name.as_str().ends_with("authorization") => rest.trim(),
                _ => value.trim(),
            };
            if secret.len() >= MIN_LEN {
                let in_json = Value::from(secret).to_string();
                secrets.push(in_json[1..in_json.len() - 1].to_owned());
                secrets.push(secret.to_owned());
            }
        }
        Self(secrets.into())
    }

    pub(super) fn hide_in_error(&self, mut response: http::Response<Body>) -> http::Response<Body> {
        if response.status().is_success() || self.0.is_empty() {
            return response;
        }
        response.headers_mut().remove(CONTENT_LENGTH);
        response.map(|body| Body::from_stream(stream::once(self.clone().read(body))))
    }

    async fn read(self, body: Body) -> Result<Bytes, BoxError> {
        let body = body.collect_up_to(MAX_BODY).await?;
        Ok(self.hide_in(body.unwrap_or_default()))
    }

    pub(in crate::platforms) fn hide_in(&self, body: Bytes) -> Bytes {
        let text = json_text(&body);
        // JSON can write any character as an escape. Written again, it has only those it needs.
        let text = match crate::wire::from_str::<Value>(&text) {
            Ok(json) => json.to_string().into(),
            Err(_) => text,
        };
        if !self.0.iter().any(|secret| text.contains(secret)) {
            return body;
        }
        // Without angle brackets, which would break a body in XML.
        let hide = |text: String, secret: &String| text.replace(secret, "[redacted]");
        self.0.iter().fold(text.into_owned(), hide).into()
    }
}
