// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

mod api;
mod layers;
mod other;
mod text;

use super::*;
use crate::transport::TransportErrorKind;

/// Without a status, the error is the body of a successful response.
fn made(
    sent: Sent,
    status: Option<::http::StatusCode>,
    request_id: Option<String>,
    headers: ::http::HeaderMap,
    body: String,
) -> ApiError {
    let target = (sent.target.clone()).unwrap_or_else(|| crate::dispatch::Target::get("", ""));
    let status = status.unwrap_or_default();
    let mut error = ApiError::from_response(target, &sent, status, headers, body);
    if request_id.is_some() {
        error.0.request_id = request_id;
    }
    error
}

fn event(body: &str) -> ErrorEvent {
    ErrorEvent::new(&Sent::default(), ::http::HeaderMap::new(), body.to_owned())
}

fn api(status: Option<u16>, headers: &[(&str, &str)], body: &str) -> ApiError {
    made(
        Sent::default(),
        status.map(|s| ::http::StatusCode::from_u16(s).expect("a valid status code")),
        Some("req_unit".to_string()),
        headers
            .iter()
            .map(|(n, v)| {
                (
                    ::http::header::HeaderName::from_bytes(n.as_bytes()).expect("header name"),
                    ::http::HeaderValue::from_str(v).expect("header value"),
                )
            })
            .collect(),
        body.to_string(),
    )
}

/// What an error without a request id prints.
fn printed(status: u16, body: &str) -> String {
    let status = ::http::StatusCode::from_u16(status).expect("a valid status code");
    let headers = ::http::HeaderMap::new();
    made(
        Sent::default(),
        Some(status),
        None,
        headers,
        body.to_string(),
    )
    .to_string()
}

fn typed_body(error_type: &str) -> String {
    body_with_message(error_type, "it broke")
}

fn body_with_message(error_type: &str, message: impl Into<serde_json::Value>) -> String {
    let mut json = serde_json::json!({ "type": "error", "error": { "type": error_type } });
    json["error"]["message"] = message.into();
    json.to_string()
}

fn decode(error: ParseJsonError) -> DecodeError {
    let (head, ()) = ::http::Response::new(()).into_parts();
    DecodeError::new(error, crate::unvalidated::Head::of(&head))
}
