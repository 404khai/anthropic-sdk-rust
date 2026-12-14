// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The type of the [`BetaAnalyticsCostGroup::actor`] and [`BetaAnalyticsUsageGroup::actor`] fields.
///
/// [`BetaAnalyticsUsageGroup::actor`]: field@crate::types::beta::organization::analytics::usage::BetaAnalyticsUsageGroup::actor
/// [`BetaAnalyticsCostGroup::actor`]: field@crate::types::beta::organization::analytics::cost::BetaAnalyticsCostGroup::actor
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaAnalyticsActor {
    /// `"type": "user_actor"`
    #[doc(alias = "user_actor")]
    #[wire("user_actor")]
    User(BetaAnalyticsReportUserActor),
    /// `"type": "service_account_actor"`
    #[doc(alias = "service_account_actor")]
    #[wire("service_account_actor")]
    ServiceAccount(BetaAnalyticsServiceAccountActor),
    /// `"type": "federated_actor"`
    #[doc(alias = "federated_actor")]
    #[wire("federated_actor")]
    Federated(BetaAnalyticsFederatedActor),
    /// `"type": "api_actor"`
    #[doc(alias = "api_actor")]
    #[wire("api_actor")]
    Api(BetaAnalyticsApiActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaAnalyticsActor {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::User(_) => "user_actor",
            Self::ServiceAccount(_) => "service_account_actor",
            Self::Federated(_) => "federated_actor",
            Self::Api(_) => "api_actor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaAnalyticsReportUserActor> for BetaAnalyticsActor {
    #[inline]
    fn from(value: BetaAnalyticsReportUserActor) -> Self {
        Self::User(value)
    }
}

impl From<BetaAnalyticsServiceAccountActor> for BetaAnalyticsActor {
    #[inline]
    fn from(value: BetaAnalyticsServiceAccountActor) -> Self {
        Self::ServiceAccount(value)
    }
}

impl From<BetaAnalyticsFederatedActor> for BetaAnalyticsActor {
    #[inline]
    fn from(value: BetaAnalyticsFederatedActor) -> Self {
        Self::Federated(value)
    }
}

impl From<BetaAnalyticsApiActor> for BetaAnalyticsActor {
    #[inline]
    fn from(value: BetaAnalyticsApiActor) -> Self {
        Self::Api(value)
    }
}

/// Kind of identity a row's usage is attributed to.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsActorType {
    /// Wire value: `api_actor`.
    ApiActor,
    /// Wire value: `federated_actor`.
    FederatedActor,
    /// Wire value: `service_account_actor`.
    ServiceAccountActor,
    /// Wire value: `user_actor`.
    UserActor,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsActorType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ApiActor => "api_actor",
            Self::FederatedActor => "federated_actor",
            Self::ServiceAccountActor => "service_account_actor",
            Self::UserActor => "user_actor",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "api_actor",
            "federated_actor",
            "service_account_actor",
            "user_actor",
        ]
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
            "api_actor" => Some(Self::ApiActor),
            "federated_actor" => Some(Self::FederatedActor),
            "service_account_actor" => Some(Self::ServiceAccountActor),
            "user_actor" => Some(Self::UserActor),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsActorType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsActorType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsActorType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsActorType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsActorType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsActorType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
