// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Information about the container used in the request (for the code execution tool)
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaContainer {
    /// Identifier for the container used in this request
    pub id: String,
    /// The time at which the container will expire.
    pub expires_at: Timestamp,
    /// Skills loaded in the container
    #[wire(required, lazy)]
    pub skills: Option<Vec<BetaContainerSkill>>,
    pub(crate) rest: Rest,
}

/// Container parameters with skills to be loaded.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaContainerParams {
    /// Container id
    pub id: Nullable<String>,
    /// List of skills to load in the container
    pub skills: Nullable<Vec<BetaSkillParams>>,
    pub(crate) rest: Rest,
}

impl BetaContainerParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends to [`skills`](field@Self::skills).
    #[must_use]
    pub fn add_skill(mut self, value: impl Into<BetaSkillParams>) -> Self {
        self.skills.get_or_insert_default().push(value.into());
        self
    }

    /// Container id
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.id = value.into();
        self
    }

    /// List of skills to load in the container
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn skills(mut self, value: impl crate::IntoNullable<Vec<BetaSkillParams>>) -> Self {
        self.skills = value.into();
        self
    }
}

/// A skill that was loaded in a container (response model).
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaContainerSkill {
    /// Skill ID
    pub skill_id: String,
    /// Type of skill \- either 'anthropic' (built-in) or 'custom' (user-defined)
    #[wire(rename = "type")]
    pub skill_type: BetaContainerSkillType,
    /// The resolved version: a skill version ID for custom skills.
    pub version: String,
    pub(crate) rest: Rest,
}

/// Type of skill \- either 'anthropic' (built-in) or 'custom' (user-defined)
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaContainerSkillType {
    /// Wire value: `anthropic`.
    Anthropic,
    /// Wire value: `custom`.
    Custom,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaContainerSkillType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Anthropic => "anthropic",
            Self::Custom => "custom",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["anthropic", "custom"]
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
            "anthropic" => Some(Self::Anthropic),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaContainerSkillType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaContainerSkillType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaContainerSkillType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaContainerSkillType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaContainerSkillType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaContainerSkillType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Response model for a file uploaded to the container.
///
/// On the wire: a JSON object with `"type": "container_upload"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "container_upload")]
#[non_exhaustive]
pub struct BetaContainerUploadBlock {
    /// The `file_id` field.
    pub file_id: String,
    pub(crate) rest: Rest,
}

/// A content block that represents a file to be uploaded to the container Files uploaded via this block
/// will be available in the container's input directory.
///
/// On the wire: a JSON object with `"type": "container_upload"`.
#[derive(Clone, Object)]
#[wire(request, tag = "container_upload")]
#[non_exhaustive]
pub struct BetaContainerUploadBlockParam {
    /// The `file_id` field.
    pub file_id: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    pub(crate) rest: Rest,
}

impl BetaContainerUploadBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            cache_control: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaContainerUploadBlock> for BetaContainerUploadBlockParam {
    #[inline]
    fn from(value: BetaContainerUploadBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            file_id: value.file_id,
            cache_control: Nullable::Unset,
            rest: value
                .rest
                .convert(BetaContainerUploadBlock::SHAPE, Self::SHAPE),
        })
    }
}
