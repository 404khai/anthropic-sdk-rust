// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use wire_derive::StringEnum;

use crate::types::UnknownValue;

/// Params and responses of `client.beta().compliance().review().cases()`.
///
/// - [`retrieve`](crate::resources::beta::compliance::review::cases::Cases::retrieve) takes [`CaseRetrieveParams`](crate::types::beta::compliance::review::cases::CaseRetrieveParams) and returns [`BetaComplianceReviewCase`](crate::types::beta::compliance::review::cases::BetaComplianceReviewCase).
/// - [`list`](crate::resources::beta::compliance::review::cases::Cases::list) takes [`CaseListParams`](crate::types::beta::compliance::review::cases::CaseListParams) and returns pages of [`BetaComplianceReviewCase`](crate::types::beta::compliance::review::cases::BetaComplianceReviewCase).
/// - [`respond`](crate::resources::beta::compliance::review::cases::Cases::respond) takes [`CaseRespondParams`](crate::types::beta::compliance::review::cases::CaseRespondParams) and returns [`BetaComplianceReviewCase`](crate::types::beta::compliance::review::cases::BetaComplianceReviewCase).
pub mod cases;
/// Params and responses of `client.beta().compliance().review().items()`.
///
/// - [`retrieve`](crate::resources::beta::compliance::review::items::Items::retrieve) takes [`ItemRetrieveParams`](crate::types::beta::compliance::review::items::ItemRetrieveParams) and returns [`BetaComplianceReviewItem`](crate::types::beta::compliance::review::items::BetaComplianceReviewItem).
pub mod items;
/// Params and responses of `client.beta().compliance().review().notices()`.
///
/// - [`list`](crate::resources::beta::compliance::review::notices::Notices::list) takes [`NoticeListParams`](crate::types::beta::compliance::review::notices::NoticeListParams) and returns pages of [`BetaComplianceReviewNotice`](crate::types::beta::compliance::review::notices::BetaComplianceReviewNotice).
pub mod notices;

/// A sort direction: `asc` or `desc`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaComplianceReviewOrder {
    /// Oldest first.
    ///
    /// Wire value: `asc`.
    Asc,
    /// Newest first.
    ///
    /// Wire value: `desc`.
    Desc,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaComplianceReviewOrder {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["asc", "desc"]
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
            "asc" => Some(Self::Asc),
            "desc" => Some(Self::Desc),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaComplianceReviewOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaComplianceReviewOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaComplianceReviewOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaComplianceReviewOrder {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaComplianceReviewOrder {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaComplianceReviewOrder {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaComplianceReviewOrder);
