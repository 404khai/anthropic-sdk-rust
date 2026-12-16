// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Typed access to the fields of an API error body.

use serde::Deserialize;
use serde_json::Value;

use super::{ApiError, ErrorCode, ErrorEvent, Sent};
use crate::{
    types::shared::{ErrorDetails, ErrorResponse},
    wire::{Lenient, Wire},
};

#[derive(Clone)]
pub(super) struct TypedBody {
    code: Option<ErrorCode>,
    pub(super) details: Option<ErrorDetails>,
    response: Option<ErrorResponse>,
}

impl TypedBody {
    pub(super) fn parse(json: &Value) -> Self {
        Self {
            code: json["error"]["details"]["error_code"]
                .as_str()
                .map(ErrorCode::from_raw),
            details: parse_object(&json["error"]["details"]),
            response: parse_object::<ErrorResponse>(json)
                .filter(|body| crate::wire::has_required_fields(body.view())),
        }
    }
}

impl ApiError {
    /// Returns the code that identifies the specific failure (`error.details.error_code`).
    #[must_use]
    pub fn error_code(&self) -> Option<&ErrorCode> {
        self.0.error_code()
    }
}

impl ErrorEvent {
    /// Returns the code that identifies the specific failure. See [`ApiError::error_code`].
    #[must_use]
    pub fn error_code(&self) -> Option<&ErrorCode> {
        self.0.error_code()
    }
}

impl<O> super::api::Report<O> {
    pub(super) fn error_code(&self) -> Option<&ErrorCode> {
        self.typed.code.as_ref()
    }
}

impl ApiError {
    /// Returns the details (`error.details`), as an enum with a variant for each
    /// [`error_code`](Self::error_code) that comes with data. For the others it is `Unknown`.
    ///
    /// A required field that the API left out or sent with another type is empty, such as zero or
    /// `""`.
    #[must_use]
    pub fn details(&self) -> Option<&ErrorDetails> {
        self.0.typed.details.as_ref()
    }
}

impl ErrorEvent {
    /// Returns the details. See [`ApiError::details`].
    ///
    /// A required field that the API left out or sent with another type is empty, such as zero or
    /// `""`.
    #[must_use]
    pub fn details(&self) -> Option<&ErrorDetails> {
        self.0.typed.details.as_ref()
    }
}

impl ApiError {
    /// Returns the deserialized response body, or `None` if it is not in the API's error format.
    #[must_use]
    pub fn body(&self) -> Option<&ErrorResponse> {
        self.0.typed.response.as_ref()
    }
}

impl ErrorEvent {
    /// Returns the deserialized error, or `None` if it is not in the API's error format.
    #[must_use]
    pub fn body(&self) -> Option<&ErrorResponse> {
        self.0.typed.response.as_ref()
    }

    pub(crate) fn from_body(body: &impl serde::Serialize) -> Self {
        let body = serde_json::to_string(body).unwrap_or_default();
        let sent = Sent {
            may_retry: true,
            ..Sent::default()
        };
        Self::new(&sent, http::HeaderMap::new(), body)
    }
}

/// Converts an error body that is part of a successful response, such as the result of a failed
/// request in a batch.
impl From<&ErrorResponse> for ErrorEvent {
    fn from(body: &ErrorResponse) -> Self {
        Self::from_body(body)
    }
}

pub(super) fn parse_object<T: Wire>(json: &Value) -> Option<T> {
    let Lenient(value) = json.is_object().then(|| Lenient::deserialize(json))?.ok()?;
    Some(value)
}
