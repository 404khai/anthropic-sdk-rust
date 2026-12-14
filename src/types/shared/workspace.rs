// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The request's Workspace has Human Review turned off, and this operation is not available there. Use
/// a Workspace with Human Review on.
///
/// On the wire: a JSON object with `"error_code": "workspace_human_review_disabled"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "workspace_human_review_disabled"))]
#[non_exhaustive]
pub struct WorkspaceHumanReviewDisabledErrorDetails {
    pub(crate) rest: Rest,
}

impl WorkspaceHumanReviewDisabledErrorDetails {
    /// Returns the `error_code` field. It is normally `workspace_human_review_disabled`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The workspace has reached its limit of active API keys.
///
/// On the wire: a JSON object with `"error_code": "workspace_api_key_limit_exceeded"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "workspace_api_key_limit_exceeded"))]
#[non_exhaustive]
pub struct WorkspaceApiKeyLimitExceededErrorDetails {
    pub(crate) rest: Rest,
}

impl WorkspaceApiKeyLimitExceededErrorDetails {
    /// Returns the `error_code` field. It is normally `workspace_api_key_limit_exceeded`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The Workspace was created, but some of what the request asked for did not take effect, or may not
/// have. Don't send the create again. The error's `message` says what to do with the Workspace at `workspace_id`.
///
/// On the wire: a JSON object with `"error_code": "workspace_created_incomplete"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "workspace_created_incomplete"))]
#[non_exhaustive]
pub struct WorkspaceCreatedIncompleteErrorDetails {
    /// ID of the Workspace the request created.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

impl WorkspaceCreatedIncompleteErrorDetails {
    /// Returns the `error_code` field. It is normally `workspace_created_incomplete`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The workspace has reached the member limit that Anthropic set for it.
///
/// On the wire: a JSON object with `"error_code": "workspace_member_limit_exceeded"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "workspace_member_limit_exceeded"))]
#[non_exhaustive]
pub struct WorkspaceMemberLimitExceededErrorDetails {
    pub(crate) rest: Rest,
}

impl WorkspaceMemberLimitExceededErrorDetails {
    /// Returns the `error_code` field. It is normally `workspace_member_limit_exceeded`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The type of the [`WorkspacePolicyViolationErrorDetails::field`] field.
///
/// [`WorkspacePolicyViolationErrorDetails::field`]: field@crate::types::shared::WorkspacePolicyViolationErrorDetails::field
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum WorkspacePolicyField {
    /// Wire value: `external_key_id`.
    ExternalKeyId,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl WorkspacePolicyField {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ExternalKeyId => "external_key_id",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["external_key_id"]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "external_key_id" => Some(Self::ExternalKeyId),
            _ => None,
        }
    }
}

impl TryFrom<&str> for WorkspacePolicyField {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for WorkspacePolicyField {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for WorkspacePolicyField {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for WorkspacePolicyField {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for WorkspacePolicyField {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for WorkspacePolicyField {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The request breaks the organization's Workspace Policy. The message says which rule it broke; an organization
/// admin can see and change the policy in the Console.
///
/// On the wire: a JSON object with `"error_code": "workspace_policy_violation"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "workspace_policy_violation"))]
#[non_exhaustive]
pub struct WorkspacePolicyViolationErrorDetails {
    /// The request field the broken rule applies to. Other values may be returned.
    #[wire(getter_name = "field_")]
    pub field: WorkspacePolicyField,
    pub(crate) rest: Rest,
}

impl WorkspacePolicyViolationErrorDetails {
    /// Returns the `error_code` field. It is normally `workspace_policy_violation`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}
