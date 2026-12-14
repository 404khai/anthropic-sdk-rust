// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{error::Error as StdError, fmt, sync::Arc};

use http::{HeaderMap, StatusCode, header::AsHeaderName};

use super::{
    ParseJsonError,
    excerpt::{write_excerpt, write_request_id},
};
use crate::{
    Unvalidated,
    types::Reply,
    unvalidated::{Head, JsonSlice},
    wire::InvalidField,
};

/// An error for a response that could not be deserialized
/// ([`CallError::Decode`](crate::CallError::Decode)).
///
/// The invalid text can be a whole body, an item in a page of results, a stream event or a line of
/// a JSON Lines response. The error always has the status and the headers of the response.
/// Functions that only parse fail with a [`ParseJsonError`] instead.
///
/// If a call returns this error, the API has already processed the request. If a field in the
/// response of an API method is missing or has the wrong type,
/// [`invalid_fields`](Self::invalid_fields) names it. You can still read the other fields with
/// [`unvalidated`](Self::unvalidated):
///
/// ```no_run
/// # async fn run<T: anthropic::types::Reply>(call: anthropic::Call<T>) {
/// use anthropic::CallError;
///
/// if let Err(CallError::Decode(error)) = call.await
///     && let Some(reply) = error.unvalidated::<T>()
/// {
///     println!("{:?}", reply.field("id"));
/// }
/// # }
/// ```
///
/// If a page has invalid items, [`raw_body`](Self::raw_body) is the whole page. To get the valid
/// items, and one error for each invalid item, call `auto_pager()` on the
/// [`Call`](crate::Call) instead of awaiting it.
///
/// If `serde_json` rejected the text, for example because it is not valid JSON, you can get the
/// [`serde_json::Error`]: call [`CallError::downcast_ref`](crate::CallError::downcast_ref) on the error
/// that the call returned.
///
/// The error of a [token request](crate::credentials::TokenRequest::client) does not display the
/// parser's message or the names of fields, and has no `source`.
#[derive(Clone)]
pub struct DecodeError(Box<Inner>);

#[derive(Clone)]
struct Inner {
    head: Arc<Head>,
    cause: Cause,
    /// Used when the headers have no request id.
    request_id: Option<String>,
}

#[derive(Clone)]
enum Cause {
    Json {
        error: ParseJsonError,
        suggests_unvalidated: bool,
        /// Whether the text is what the response held, so that its headers may explain the error.
        is_whole: bool,
    },
    NotEventStream {
        body: String,
    },
    TooLarge,
    ResponseTooLarge {
        limit: usize,
    },
}

impl DecodeError {
    /// Returns the fields that are missing or have the wrong type, up to 100. The slice is empty if
    /// the text could not be parsed, or if the caller chose the type to deserialize, as in a
    /// [custom request](crate::call#custom-requests).
    #[must_use]
    pub fn invalid_fields(&self) -> &[InvalidField] {
        self.json().map_or(&[], ParseJsonError::invalid_fields)
    }

    /// Returns the response or item as an [`Unvalidated`], which can be read field by field.
    ///
    /// Returns `None` if the error contains no response of type `T`, for example if:
    ///
    /// - the response is not JSON,
    /// - the body does not have the shape of the API method's response at all, such as an error
    ///   body or an array instead of an object,
    /// - `T` is not the type that failed to deserialize (the response type of the API method, or
    ///   the type of the item or event), or
    /// - the error is about a whole page, because you awaited the call instead of calling
    ///   `auto_pager()`.
    ///
    /// For a custom request, where the caller chose the response type, any valid JSON is returned,
    /// whatever `T` is.
    #[must_use]
    pub fn unvalidated<T: Reply>(&self) -> Option<Unvalidated<T>> {
        self.json()?.unvalidated()
    }

    /// Returns whether the response, or one of its events or lines, was larger than the client's
    /// [`max_response_bytes`](crate::ClientBuilder::max_response_bytes) or
    /// [`max_event_bytes`](crate::ClientBuilder::max_event_bytes).
    #[must_use]
    pub fn is_too_large(&self) -> bool {
        matches!(
            self.0.cause,
            Cause::TooLarge | Cause::ResponseTooLarge { .. }
        )
    }

    /// Returns the text that could not be deserialized: the body, item, event data or line.
    ///
    /// It can be empty or truncated if the text was too large, for example an event above
    /// [`max_event_bytes`](crate::ClientBuilder::max_event_bytes).
    #[must_use]
    pub fn raw_body(&self) -> &str {
        match &self.0.cause {
            Cause::Json { error, .. } => error.raw_text(),
            Cause::NotEventStream { body } => body,
            Cause::TooLarge | Cause::ResponseTooLarge { .. } => "",
        }
    }

    /// Returns the status of the response.
    #[must_use]
    pub fn status(&self) -> StatusCode {
        self.0.head.status
    }

    /// Returns the headers of the response.
    #[must_use]
    pub fn headers(&self) -> &HeaderMap {
        &self.0.head.headers
    }

    /// Returns the first value of a response header, if it is present and valid UTF-8.
    #[must_use]
    pub fn header(&self, name: impl AsHeaderName) -> Option<&str> {
        crate::dispatch::header_str(self.headers(), name)
    }

    /// Returns the request id, if the response has one.
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        self.0.head.request_id().or(self.0.request_id.as_deref())
    }

    /// Returns the `anthropic-workspace-id` header of the response.
    #[doc(alias = "workspace_id")]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        self.header("anthropic-workspace-id")
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0.cause {
            Cause::Json {
                error,
                suggests_unvalidated,
                is_whole,
            } => {
                error.write_message(f)?;
                if error.hides_text() && error.invalid_type().is_some() {
                    // No hint to read a token response.
                } else if *suggests_unvalidated {
                    f.write_str(
                        " (to read the response anyway, call unvalidated() on the DecodeError)",
                    )?;
                } else if error.invalid_type() == Some("page") {
                    f.write_str(" (to read the valid items, use auto_pager() on the call and skip its decode errors)")?;
                } else if error.invalid_type().is_none()
                    && *is_whole
                    && !error.is_empty()
                    && !error.is_recoverable()
                    && let Some((name, value)) = self.unexpected_header()
                {
                    write!(f, "; its {name} is ")?;
                    write_excerpt(f, value, value, "the header")?;
                }
            }
            Cause::NotEventStream { .. } => {
                let content_type = self.header("content-type").unwrap_or_default();
                f.write_str("expected an event stream, but the content-type is ")?;
                write_excerpt(f, content_type, content_type, "the header")?;
            }
            Cause::TooLarge => {
                f.write_str("a server-sent event or a line of the response is larger than the limit (see ClientBuilder::max_event_bytes)")?;
            }
            Cause::ResponseTooLarge { limit } => {
                write!(
                    f,
                    "the response is larger than the limit of {limit} bytes (see ClientBuilder::max_response_bytes)"
                )?;
            }
        }
        write_request_id(f, self.request_id())
    }
}

// The body is omitted, because it can contain a token or a signing secret.
impl fmt::Debug for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DecodeError")
            .field("message", &self.to_string())
            .field("raw_body", &format_args!("{} bytes", self.raw_body().len()))
            .finish_non_exhaustive()
    }
}

impl StdError for DecodeError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        super::source_after(&self.to_string(), self.json()?.shown_cause()?)
    }
}

impl DecodeError {
    /// Creates the error for JSON from the response with this head.
    pub(crate) fn new(mut error: ParseJsonError, head: Arc<Head>) -> Self {
        let request_id = error.request_id().filter(|_| head.request_id().is_none());
        let request_id = request_id.map(str::to_owned);
        let is_whole = error.has_head();
        error.set_head(&head);
        let cause = Cause::Json {
            error,
            suggests_unvalidated: false,
            is_whole,
        };
        let mut error = Self::from_cause(cause, head);
        error.0.request_id = request_id;
        error
    }

    pub(crate) fn parse(source: serde_json::Error, text: String, head: Arc<Head>) -> Self {
        let text = JsonSlice::new(text, Some(Arc::clone(&head)));
        Self::new(ParseJsonError::parse(source, text), head)
    }

    /// Creates the error for a type that the caller chose, whose name is unknown.
    pub(crate) fn custom(source: serde_json::Error, text: String, head: Arc<Head>) -> Self {
        let text = JsonSlice::new(text, Some(Arc::clone(&head)));
        Self::new(ParseJsonError::custom(source, text), head)
    }

    pub(crate) fn invalid(
        type_name: &'static str,
        fields: Vec<InvalidField>,
        text: String,
        head: Arc<Head>,
    ) -> Self {
        let text = JsonSlice::new(text, Some(Arc::clone(&head)));
        Self::new(ParseJsonError::invalid(type_name, fields, text), head)
    }

    pub(crate) fn not_event_stream(body: String, head: Arc<Head>) -> Self {
        Self::from_cause(Cause::NotEventStream { body }, head)
    }

    pub(crate) fn too_large(head: Arc<Head>) -> Self {
        Self::from_cause(Cause::TooLarge, head)
    }

    pub(crate) fn response_too_large(limit: usize, head: Arc<Head>) -> Self {
        Self::from_cause(Cause::ResponseTooLarge { limit }, head)
    }

    pub(crate) fn with_subject(mut self, name: &'static str) -> Self {
        if let Cause::Json { error, .. } = &mut self.0.cause {
            error.set_subject(name);
        }
        self
    }

    /// Replaces the text with the text that encloses it, such as the page that contains an item.
    pub(crate) fn with_body(mut self, body: String) -> Self {
        if let Cause::Json { error, .. } = &mut self.0.cause {
            error.set_text(JsonSlice::new(body, Some(Arc::clone(&self.0.head))));
        }
        self
    }

    /// Makes the message say how to recover the response, if it can be recovered and the call was
    /// not already lenient.
    pub(crate) fn suggest_unvalidated(mut self, was_lenient: bool) -> Self {
        if let Cause::Json {
            error,
            suggests_unvalidated,
            ..
        } = &mut self.0.cause
        {
            let is_invalid = error.invalid_type().is_some();
            *suggests_unvalidated = is_invalid && error.is_recoverable() && !was_lenient;
        }
        self
    }

    fn from_cause(cause: Cause, head: Arc<Head>) -> Self {
        Self(Box::new(Inner {
            head,
            cause,
            request_id: None,
        }))
    }

    pub(super) fn json(&self) -> Option<&ParseJsonError> {
        match &self.0.cause {
            Cause::Json { error, .. } => Some(error),
            _ => None,
        }
    }

    pub(super) fn request_id_mut(&mut self) -> &mut Option<String> {
        &mut self.0.request_id
    }

    /// Returns the name and value of a header that may explain why the response is not JSON.
    fn unexpected_header(&self) -> Option<(&'static str, &str)> {
        let unexpected = |name, expected: &[&str]| {
            let value = self.header(name)?;
            (!expected.iter().any(|part| value.contains(part))).then_some((name, value))
        };
        unexpected("content-encoding", &["identity"])
            .or_else(|| unexpected("content-type", &["json", "event-stream"]))
    }
}
