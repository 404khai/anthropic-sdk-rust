// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{fmt, sync::Arc, time::Duration};

use http::{HeaderMap, Method, StatusCode, Uri, header::AsHeaderName};
use serde_json::Value;

use super::{ApiErrorKind, ErrorEvent, custom, excerpt::write_excerpt, typed_body::TypedBody};
use crate::{
    dispatch::{self, Target},
    types::shared::ErrorType,
};

/// An error response from the API.
///
/// It displays as the status and the error message, for example
/// `429 Slow down (error_code: …, request_id: …, path: …, type: …)`.
/// A success status is not displayed. `path` is the [path](Self::path) of the URL that answered, without the host and the query.
/// A blank line and `error.details` as indented JSON follow, unless it is missing, null or an object with nothing but the error code.
/// If the body has no error message, as with a proxy's HTML page, the body is displayed instead.
/// Control characters other than line breaks and tabs are escaped, and long text is truncated.
/// Methods such as [`message`](Self::message) and [`raw_body`](Self::raw_body) return the text
/// unchanged.
///
/// The error of a [token request](crate::credentials::TokenRequest::client) displays only the
/// status, a standard OAuth error code or else the [kind](Self::kind), the request id and the path.
///
/// To tell errors apart, match on [`kind`](Self::kind) and not on the text, which can change.
#[derive(Clone)]
pub struct ApiError(pub(super) Box<Report<Answer>>);

#[derive(Clone)]
pub(super) struct Answer {
    target: Arc<Target>,
    status: StatusCode,
}

/// What the API said about an error, and where it said so.
#[derive(Clone)]
pub(super) struct Report<O> {
    pub(super) origin: O,
    pub(super) retryable: bool,
    pub(super) hides_text: bool,
    pub(super) request_id: Option<String>,
    headers: HeaderMap,
    pub(super) error_type: Option<ErrorType>,
    message: Option<String>,
    /// Not shown by `Display`, which shows the whole body of a gateway's error instead.
    gateway_message: Option<String>,
    delay_in_body: Option<Duration>,
    pub(super) typed: TypedBody,
    pub(super) raw_body: String,
}

impl ApiError {
    /// Creates an error from the method and the URL of a request and the parts of its response, for
    /// use in middleware and tests.
    #[must_use]
    pub fn new(
        method: Method,
        url: &Uri,
        status: StatusCode,
        headers: HeaderMap,
        body: impl Into<String>,
    ) -> Self {
        let target = Target::new(method, url);
        Self::from_response(target, &Sent::default(), status, headers, body.into())
    }

    /// Returns the HTTP status. It is a success status if the error came in a successful response,
    /// as some gateways send it.
    #[must_use]
    pub fn status(&self) -> StatusCode {
        self.0.origin.status
    }

    /// Returns the error type (`error.type`), which may be unknown to this version of the SDK.
    /// From a gateway or proxy it can be that service's own name for the error, or `None`, so match
    /// on [`kind`](Self::kind) instead.
    #[must_use]
    pub fn error_type(&self) -> Option<&ErrorType> {
        self.0.error_type.as_ref()
    }

    /// Returns the error message (`error.message`).
    ///
    /// A gateway in front of the API, such as one on a cloud platform, can return errors in its own
    /// format. If the SDK knows that format, this returns the gateway's message.
    #[must_use]
    pub fn message(&self) -> Option<&str> {
        self.0.message()
    }

    /// Returns the request id, if the response has one.
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        self.0.request_id()
    }

    /// Returns the `anthropic-workspace-id` header of the response.
    #[doc(alias = "workspace_id")]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        self.header("anthropic-workspace-id")
    }

    /// Returns the headers of the response.
    #[must_use]
    pub fn headers(&self) -> &HeaderMap {
        &self.0.headers
    }

    /// Returns the first value of a header, if it is present and valid UTF-8.
    #[must_use]
    pub fn header(&self, name: impl AsHeaderName) -> Option<&str> {
        self.0.header(name)
    }

    /// Returns the response body as a string. The body of an error status is cut after 1 MiB.
    #[must_use]
    pub fn raw_body(&self) -> &str {
        &self.0.raw_body
    }

    /// Returns the HTTP method of the request.
    #[must_use]
    pub fn method(&self) -> &Method {
        &self.0.origin.target.method
    }

    /// Returns the URL of the request, after redirects.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.0.origin.target.url
    }

    /// Returns the path of [`url`](Self::url), including any path prefix from the base URL.
    #[must_use]
    pub fn path(&self) -> &str {
        self.0.origin.target.path()
    }

    /// Returns whether a retry may succeed. See
    /// [`CallError::is_retryable`](super::CallError::is_retryable).
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        self.0.retryable
    }

    /// Returns how long the server asked to wait before a retry, or `None` if the delay is missing,
    /// invalid, zero or negative.
    ///
    /// The delay comes from the `retry-after-ms` or `retry-after` header.
    #[must_use]
    pub fn retry_after(&self) -> Option<Duration> {
        self.0.retry_after()
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_headline(f)?;
        self.0.write_details(f)
    }
}

impl fmt::Debug for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let target = Some(&*self.0.origin.target);
        let headline = written(|f| self.write_headline(f));
        self.0.debug(f, "ApiError", &headline, target)
    }
}

impl std::error::Error for ApiError {}

impl ApiError {
    pub(crate) fn from_response(
        target: Arc<Target>,
        sent: &Sent,
        status: StatusCode,
        headers: HeaderMap,
        raw_body: String,
    ) -> Self {
        let mut report = Report::new(Answer { target, status }, sent, headers, raw_body);
        if !status.is_success() {
            report.retryable = dispatch::should_retry(status, &report.headers);
        }
        Self(Box::new(report))
    }

    /// Returns the status, unless the error was the body of a successful response.
    pub(crate) fn error_status(&self) -> Option<StatusCode> {
        Some(self.status()).filter(|status| !status.is_success())
    }

    pub(super) fn into_event(self) -> ErrorEvent {
        let report = *self.0;
        ErrorEvent(Box::new(Report {
            origin: Some(report.origin.target),
            retryable: report.retryable,
            hides_text: report.hides_text,
            request_id: report.request_id,
            headers: report.headers,
            error_type: report.error_type,
            message: report.message,
            gateway_message: report.gateway_message,
            delay_in_body: report.delay_in_body,
            typed: report.typed,
            raw_body: report.raw_body,
        }))
    }

    fn write_headline(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0
            .write(f, self.error_status(), Some(self.path()), "path()")
    }

    /// Returns the text of the error without the path of the request and the details.
    #[allow(dead_code, reason = "only optional helpers use it")]
    pub(crate) fn without_path(&self) -> String {
        written(|f| self.0.write(f, self.error_status(), None, ""))
    }
}

/// Returns what `write` writes.
pub(super) fn written(write: impl Fn(&mut fmt::Formatter<'_>) -> fmt::Result) -> String {
    struct Text<F>(F);

    impl<F: Fn(&mut fmt::Formatter<'_>) -> fmt::Result> fmt::Display for Text<F> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            (self.0)(f)
        }
    }

    Text(write).to_string()
}

impl<O> Report<O> {
    /// Sets `retryable` from the status that the error code or type implies.
    pub(super) fn new(origin: O, sent: &Sent, headers: HeaderMap, raw_body: String) -> Self {
        let hides_text = sent.hides_text;
        let json: Value = crate::wire::from_str(without_bom(&raw_body)).unwrap_or_default();
        let in_body = json["request_id"].as_str().filter(|_| !hides_text);
        let request_id = dispatch::request_id_or(&headers, in_body).map(str::to_owned);
        // `ErrorType` is an enum or a `String`.
        let error_type = json["error"]["type"]
            .as_str()
            .or_else(|| custom::gateway_error_type(&headers, &json))
            .map(|text| crate::wire::from_value::<ErrorType>(text.into()));
        let mut report = Self {
            origin,
            retryable: false,
            hides_text,
            request_id,
            headers,
            error_type,
            message: json["error"]["message"].as_str().map(str::to_owned),
            gateway_message: custom::gateway_message(&json).map(str::to_owned),
            delay_in_body: custom::delay_in_body(&json),
            typed: TypedBody::parse(&json),
            raw_body,
        };
        report.retryable =
            sent.may_retry && matches!(report.implied_status(), Some(408 | 424 | 429 | 500..));
        report
    }

    /// Makes this the error of a token request.
    pub(super) fn hide_text(&mut self) {
        self.hides_text = true;
        self.request_id = dispatch::request_id(&self.headers).map(str::to_owned);
        dispatch::mark_unknown_sensitive(&mut self.headers);
    }

    pub(super) fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }

    pub(super) fn header(&self, name: impl AsHeaderName) -> Option<&str> {
        dispatch::header_str(&self.headers, name)
    }

    pub(super) fn message(&self) -> Option<&str> {
        let message = self.message.as_deref();
        message.or(self.gateway_message.as_deref())
    }

    pub(super) fn retry_after(&self) -> Option<Duration> {
        dispatch::server_delay(&self.headers).or(self.delay_in_body)
    }

    fn shown_message(&self) -> Option<&str> {
        let message = self.message.as_deref();
        message.filter(|message| !message.trim().is_empty())
    }

    /// Writes the text up to the closing bracket.
    pub(super) fn write(
        &self,
        f: &mut fmt::Formatter<'_>,
        status: Option<StatusCode>,
        path: Option<&str>,
        path_accessor: &str,
    ) -> fmt::Result {
        if let Some(status) = status {
            write!(f, "{} ", status.as_u16())?;
        }
        let body = without_bom(&self.raw_body).trim();
        if self.hides_text {
            match oauth_error(body) {
                Some(code) => f.write_str(code)?,
                None => match self.kind(status) {
                    ApiErrorKind::Other => f.write_str("error")?,
                    kind => write!(f, "{kind:?}")?,
                },
            }
            f.write_str(if body.is_empty() {
                ", no body"
            } else {
                ", body of a token response not shown"
            })?;
            let notes = [
                ("request_id", self.request_id(), "request_id()"),
                ("path", path, path_accessor),
            ];
            return write_notes(f, &notes);
        }
        if let Some(message) = self.shown_message() {
            write_excerpt(f, message, message, "message()")?;
        } else if body.is_empty() {
            f.write_str(match status {
                Some(_) => "status code (no body)",
                None => "error event (no body)",
            })?;
        } else {
            write_excerpt(f, body, &self.raw_body, "raw_body()")?;
        }

        let json: Value = crate::wire::from_str(body).unwrap_or_default();
        let notes = [
            (
                "error_code",
                self.error_code().map(crate::error::ErrorCode::as_str),
                "error_code()",
            ),
            ("request_id", self.request_id(), "request_id()"),
            ("path", path, path_accessor),
            ("type", json["error"]["type"].as_str(), "raw_body()"),
        ];
        write_notes(f, &notes)
    }

    /// Writes a blank line and the details, unless they are missing, null or an object with at most
    /// the code, or the body is hidden or already shown.
    pub(super) fn write_details(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.hides_text || self.shown_message().is_none() {
            return Ok(());
        }
        let json: Value = crate::wire::from_str(without_bom(&self.raw_body)).unwrap_or_default();
        let details = &json["error"]["details"];
        let is_shown = match details {
            Value::Null => false,
            Value::Object(object) => object.keys().any(|name| name != "error_code"),
            _ => true,
        };
        if is_shown {
            f.write_str("\n\n")?;
            // If the text is cut, the note counts its characters, not those of the body.
            let details = format!("{details:#}");
            write_excerpt(f, &details, &details, "raw_body()")?;
        }
        Ok(())
    }

    // The message comes first, because `Debug` is what users see when `main` returns the error.
    pub(super) fn debug(
        &self,
        f: &mut fmt::Formatter<'_>,
        name: &str,
        message: &str,
        target: Option<&Target>,
    ) -> fmt::Result {
        let alternate = f.alternate();
        let mut debug = f.debug_struct(name);
        debug.field("message", &message);
        if let Some(target) = target {
            debug
                .field("method", &target.method)
                .field("url", &dispatch::redacted_url(&target.url));
        }
        let shows_text = !self.hides_text;
        if let Some(error_type) = self.error_type.as_ref().filter(|_| shows_text) {
            debug.field("error_type", error_type);
        }
        if let Some(details) = self.typed.details.as_ref().filter(|_| shows_text) {
            debug.field("details", details);
        }
        if alternate {
            debug.field("headers", &dispatch::headers_redacted(&self.headers));
            if shows_text {
                debug.field("raw_body", &self.raw_body);
            }
        }
        debug.finish_non_exhaustive()
    }
}

/// Writes the notes that have a value in brackets. A note is a label, a value and its accessor.
fn write_notes(f: &mut fmt::Formatter<'_>, notes: &[(&str, Option<&str>, &str)]) -> fmt::Result {
    let mut separator = " (";
    for &(label, value, accessor) in notes {
        if let Some(value) = value.filter(|value| !value.is_empty()) {
            write!(f, "{separator}{label}: ")?;
            write_excerpt(f, value, value, accessor)?;
            separator = ", ";
        }
    }
    if separator == ", " {
        f.write_str(")")?;
    }
    Ok(())
}

/// Returns the body's error code if RFC 6749 defines it. Any other text could be a secret.
fn oauth_error(body: &str) -> Option<&'static str> {
    const CODES: &[&str] = &[
        "access_denied",
        "invalid_client",
        "invalid_grant",
        "invalid_request",
        "invalid_scope",
        "server_error",
        "temporarily_unavailable",
        "unauthorized_client",
        "unsupported_grant_type",
    ];
    let json: Value = crate::wire::from_str(body).ok()?;
    CODES.iter().copied().find(|code| json["error"] == *code)
}

fn without_bom(body: &str) -> &str {
    body.strip_prefix('\u{feff}').unwrap_or(body)
}

/// What is known about the request that a response belongs to.
#[derive(Clone, Default)]
#[allow(clippy::struct_excessive_bools, reason = "the facts are independent")]
pub(crate) struct Sent {
    /// `None` if there was no request, as for an error or a stream that the caller made.
    pub(crate) target: Option<Arc<Target>>,
    /// Whether an error in the body of a successful response may count as retryable.
    pub(crate) may_retry: bool,
    /// Whether the API may have processed the call: the request was redirected, or, with
    /// middleware, a send got neither a 4xx status nor a failure to connect. Read it only for a
    /// 4xx response: without middleware, it is `false` for a 2xx or 5xx.
    pub(crate) may_be_applied: bool,
    /// Whether every redirect stayed on the origin that the request was sent to. For a response
    /// that a middleware built, it is `true` only if the last response received was also a 401.
    pub(crate) stayed_on_origin: bool,
    /// Whether errors must not print text of the response, because it answers a token request.
    pub(crate) hides_text: bool,
}

impl Sent {
    /// Returns the host, which is empty if there was no request.
    pub(crate) fn host(&self) -> &str {
        self.target.as_ref().map_or("", |target| &target.host)
    }
}
