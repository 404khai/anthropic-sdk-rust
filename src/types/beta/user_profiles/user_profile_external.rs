// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The status of the entity's account on the platform, as the platform states it: `active`; `suspended`,
/// when the platform has restricted the account and may restore it; or `blocked`, when the platform
/// has barred it. It records the platform's decision only. The statuses that Anthropic itself reports
/// for the profile, such as its status in a program, are Anthropic's decisions and do not change with it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaUserProfileExternalUserAccountStatus {
    /// The platform has neither restricted nor barred the account of the entity that the user profile represents.
    ///
    /// Wire value: `active`.
    Active,
    /// The platform has restricted the account of the entity that the user profile represents and may
    /// restore it.
    ///
    /// Wire value: `suspended`.
    Suspended,
    /// The platform has barred the account of the entity that the user profile represents.
    ///
    /// Wire value: `blocked`.
    Blocked,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaUserProfileExternalUserAccountStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Suspended => "suspended",
            Self::Blocked => "blocked",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["active", "suspended", "blocked"]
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
            "active" => Some(Self::Active),
            "suspended" => Some(Self::Suspended),
            "blocked" => Some(Self::Blocked),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaUserProfileExternalUserAccountStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaUserProfileExternalUserAccountStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaUserProfileExternalUserAccountStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaUserProfileExternalUserAccountStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaUserProfileExternalUserAccountStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaUserProfileExternalUserAccountStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<BetaUserProfileExternalUserAccountStatus>> From<T>
    for Nullable<BetaUserProfileExternalUserAccountStatus>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Details about the entity this profile represents, as the platform states them. Anthropic does not
/// verify them. Every field is present, `null` until the platform supplies a value.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaUserProfileExternalUserDetails {
    /// The status of the entity's account on the platform: `active`, `suspended` or `blocked`. `null`
    /// until the platform supplies one.
    #[wire(required)]
    pub account_status: Option<BetaUserProfileExternalUserAccountStatus>,
    /// The country the platform associates with the entity, as an ISO 3166-1 alpha-2 code. `null` until
    /// the platform supplies one.
    #[wire(required)]
    pub country: Option<String>,
    /// The platform-computed hash of the entity's email address. `null` until the platform supplies one.
    #[wire(required)]
    pub email_hash: Option<String>,
    /// What kind of entity the profile represents: `individual`, `business`, `non_profit` or `government`.
    /// `null` until the platform supplies one.
    #[wire(required)]
    pub entity_type: Option<BetaUserProfileExternalUserEntityType>,
    /// The platform-computed hash of the entity's name. `null` until the platform supplies one.
    #[wire(required)]
    pub name_hash: Option<String>,
    /// When the entity opened its account with the platform, as stated by the platform, in RFC 3339 format
    /// (UTC). `null` until the platform supplies one.
    #[wire(required)]
    pub onboarded_at: Option<Timestamp>,
    /// The platform's own reference for the entity. `null` until the platform supplies one.
    #[wire(required)]
    pub reference_id: Option<String>,
    pub(crate) rest: Rest,
}

/// The `external_user_details` parameter of [`UserProfileCreateParams`] and [`UserProfileUpdateParams`].
///
/// [`UserProfileCreateParams`]: crate::types::beta::user_profiles::UserProfileCreateParams
/// [`UserProfileUpdateParams`]: crate::types::beta::user_profiles::UserProfileUpdateParams
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaUserProfileExternalUserDetailsParams {
    /// The status of the entity's account on the platform: `active`, `suspended` or `blocked`.
    pub account_status: Nullable<BetaUserProfileExternalUserAccountStatus>,
    /// The country of the entity (not of the platform), as the platform determines it: an ISO 3166-1
    /// alpha-2 code in upper case, for example `US`. Only the form, two uppercase ASCII letters, is checked.
    pub country: Nullable<String>,
    /// A hash of the entity's email address, computed by the platform. Anthropic treats it as an opaque
    /// string and does not prescribe the hash function. 1 to 255 characters.
    pub email_hash: Nullable<String>,
    /// What kind of entity the profile represents: `individual`, `business`, `non_profit` or `government`.
    pub entity_type: Nullable<BetaUserProfileExternalUserEntityType>,
    /// A hash of the entity's name, computed by the platform. Anthropic treats it as an opaque string
    /// and does not prescribe the hash function. 1 to 255 characters.
    pub name_hash: Nullable<String>,
    /// When the entity opened its account with the platform, in RFC 3339 format: for an `application`
    /// profile, when the end-user signed up; for a `passthrough` profile, when the company became the
    /// platform's customer. Must be a complete timestamp no more than 1 minute in the future.
    pub onboarded_at: Option<Timestamp>,
    /// The platform's own reference for the entity, for example the key of the end-user's row in the
    /// platform's database. Not interpreted by Anthropic and not enforced unique. 1 to 255 characters.
    pub reference_id: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaUserProfileExternalUserDetailsParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The status of the entity's account on the platform: `active`, `suspended` or `blocked`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn account_status(
        mut self,
        value: impl crate::IntoNullable<BetaUserProfileExternalUserAccountStatus>,
    ) -> Self {
        self.account_status = value.into();
        self
    }

    /// The country of the entity (not of the platform), as the platform determines it: an ISO 3166-1
    /// alpha-2 code in upper case, for example `US`. Only the form, two uppercase ASCII letters, is checked.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn country(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.country = value.into();
        self
    }

    /// A hash of the entity's email address, computed by the platform. Anthropic treats it as an opaque
    /// string and does not prescribe the hash function. 1 to 255 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn email_hash(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.email_hash = value.into();
        self
    }

    /// What kind of entity the profile represents: `individual`, `business`, `non_profit` or `government`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn entity_type(
        mut self,
        value: impl crate::IntoNullable<BetaUserProfileExternalUserEntityType>,
    ) -> Self {
        self.entity_type = value.into();
        self
    }

    /// A hash of the entity's name, computed by the platform. Anthropic treats it as an opaque string
    /// and does not prescribe the hash function. 1 to 255 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn name_hash(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.name_hash = value.into();
        self
    }

    /// When the entity opened its account with the platform, in RFC 3339 format: for an `application`
    /// profile, when the end-user signed up; for a `passthrough` profile, when the company became the
    /// platform's customer. Must be a complete timestamp no more than 1 minute in the future.
    #[must_use]
    pub fn onboarded_at(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.onboarded_at = value.into_option();
        self
    }

    /// The platform's own reference for the entity, for example the key of the end-user's row in the
    /// platform's database. Not interpreted by Anthropic and not enforced unique. 1 to 255 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn reference_id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.reference_id = value.into();
        self
    }
}

crate::optional::values!(BetaUserProfileExternalUserDetailsParams);

/// What kind of entity the profile represents, as the platform states it: `individual`, `business`,
/// `non_profit` or `government`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaUserProfileExternalUserEntityType {
    /// Wire value: `individual`.
    Individual,
    /// Wire value: `business`.
    Business,
    /// Wire value: `non_profit`.
    NonProfit,
    /// Wire value: `government`.
    Government,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaUserProfileExternalUserEntityType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Individual => "individual",
            Self::Business => "business",
            Self::NonProfit => "non_profit",
            Self::Government => "government",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["individual", "business", "non_profit", "government"]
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
            "individual" => Some(Self::Individual),
            "business" => Some(Self::Business),
            "non_profit" => Some(Self::NonProfit),
            "government" => Some(Self::Government),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaUserProfileExternalUserEntityType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaUserProfileExternalUserEntityType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaUserProfileExternalUserEntityType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaUserProfileExternalUserEntityType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaUserProfileExternalUserEntityType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaUserProfileExternalUserEntityType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<BetaUserProfileExternalUserEntityType>> From<T>
    for Nullable<BetaUserProfileExternalUserEntityType>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}
