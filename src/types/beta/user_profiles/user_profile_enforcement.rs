// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// A limit Anthropic has placed on the entity this profile represents and not yet resolved, discriminated
/// by `type`: `restriction` or `ban`. More types may be added; read a `type` you do not recognize as `restriction`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaUserProfileEnforcementAction {
    /// Anthropic has limited how it serves the end user until the action is resolved. The end user may
    /// still be served in part.
    ///
    /// `"type": "restriction"`
    #[wire("restriction")]
    Restriction(BetaUserProfileEnforcementActionRestriction),
    /// Anthropic has stopped serving the end user where the ban applies and does not plan to serve them
    /// there again.
    ///
    /// `"type": "ban"`
    #[wire("ban")]
    Ban(BetaUserProfileEnforcementActionBan),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaUserProfileEnforcementAction {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Restriction(_) => "restriction",
            Self::Ban(_) => "ban",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Restriction(value) => Some(value.id.as_str()),
            Self::Ban(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
        }
    }

    /// Returns the variant's `action` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn action(&self) -> Option<Cow<'_, BetaUserProfileEnforcementActionNextStep>> {
        match self {
            Self::Restriction(value) => value.action.as_ref().map(Cow::Borrowed),
            Self::Ban(value) => value.action.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["action"]).map(Cow::Owned)
            }
        }
    }

    /// Returns the variant's `expires_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn expires_at(&self) -> Option<Timestamp> {
        match self {
            Self::Restriction(value) => value.expires_at,
            Self::Ban(value) => value.expires_at,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["expires_at"]),
        }
    }

    /// Returns the variant's `opened_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn opened_at(&self) -> Option<Timestamp> {
        match self {
            Self::Restriction(value) => Some(value.opened_at),
            Self::Ban(value) => Some(value.opened_at),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["opened_at"]),
        }
    }

    /// Returns the variant's `reason` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn reason(&self) -> Option<Cow<'_, BetaUserProfileEnforcementActionReason>> {
        match self {
            Self::Restriction(value) => Some(Cow::Borrowed(&value.reason)),
            Self::Ban(value) => Some(Cow::Borrowed(&value.reason)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["reason"]).map(Cow::Owned)
            }
        }
    }
}

impl From<BetaUserProfileEnforcementActionRestriction> for BetaUserProfileEnforcementAction {
    #[inline]
    fn from(value: BetaUserProfileEnforcementActionRestriction) -> Self {
        Self::Restriction(value)
    }
}

impl From<BetaUserProfileEnforcementActionBan> for BetaUserProfileEnforcementAction {
    #[inline]
    fn from(value: BetaUserProfileEnforcementActionBan) -> Self {
        Self::Ban(value)
    }
}

/// Anthropic has stopped serving the end user where the ban applies and does not plan to serve them
/// there again.
///
/// On the wire: a JSON object with `"type": "ban"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "ban")]
#[non_exhaustive]
pub struct BetaUserProfileEnforcementActionBan {
    /// The action's ID (`enac_...`), stable while the action is open.
    pub id: String,
    /// Always `null`: the end user cannot clear a ban.
    #[wire(required)]
    pub action: Option<BetaUserProfileEnforcementActionNextStep>,
    /// Always `null`: a ban has no end date.
    #[wire(required)]
    pub expires_at: Option<Timestamp>,
    /// When Anthropic opened the action, in RFC 3339 format.
    pub opened_at: Timestamp,
    /// Why Anthropic placed the limit: `unsupported_region`, `fraud_or_abuse`, `high_harm`, `usage_policy_violation`,
    /// `account_compromise` or `unspecified`.
    pub reason: BetaUserProfileEnforcementActionReason,
    pub(crate) rest: Rest,
}

/// The next step on this enforcement action: `verify` means the end user can clear the action by passing
/// an identity check. More values may be added; read a value you do not recognize as `null`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaUserProfileEnforcementActionNextStep {
    /// Wire value: `verify`.
    Verify,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaUserProfileEnforcementActionNextStep {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Verify => "verify",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["verify"]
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
            "verify" => Some(Self::Verify),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaUserProfileEnforcementActionNextStep {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaUserProfileEnforcementActionNextStep {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaUserProfileEnforcementActionNextStep {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaUserProfileEnforcementActionNextStep {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaUserProfileEnforcementActionNextStep {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaUserProfileEnforcementActionNextStep {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Why Anthropic placed this enforcement action: `unsupported_region`, `fraud_or_abuse`, `high_harm`,
/// `usage_policy_violation`, `account_compromise` or `unspecified`. More values may be added; read a
/// value you do not recognize as `unspecified`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaUserProfileEnforcementActionReason {
    /// Wire value: `unsupported_region`.
    UnsupportedRegion,
    /// Wire value: `fraud_or_abuse`.
    FraudOrAbuse,
    /// Wire value: `high_harm`.
    HighHarm,
    /// Wire value: `usage_policy_violation`.
    UsagePolicyViolation,
    /// Wire value: `account_compromise`.
    AccountCompromise,
    /// Wire value: `unspecified`.
    Unspecified,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaUserProfileEnforcementActionReason {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::UnsupportedRegion => "unsupported_region",
            Self::FraudOrAbuse => "fraud_or_abuse",
            Self::HighHarm => "high_harm",
            Self::UsagePolicyViolation => "usage_policy_violation",
            Self::AccountCompromise => "account_compromise",
            Self::Unspecified => "unspecified",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "unsupported_region",
            "fraud_or_abuse",
            "high_harm",
            "usage_policy_violation",
            "account_compromise",
            "unspecified",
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
            "unsupported_region" => Some(Self::UnsupportedRegion),
            "fraud_or_abuse" => Some(Self::FraudOrAbuse),
            "high_harm" => Some(Self::HighHarm),
            "usage_policy_violation" => Some(Self::UsagePolicyViolation),
            "account_compromise" => Some(Self::AccountCompromise),
            "unspecified" => Some(Self::Unspecified),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaUserProfileEnforcementActionReason {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaUserProfileEnforcementActionReason {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaUserProfileEnforcementActionReason {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaUserProfileEnforcementActionReason {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaUserProfileEnforcementActionReason {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaUserProfileEnforcementActionReason {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Anthropic has limited how it serves the end user until the action is resolved. The end user may still
/// be served in part.
///
/// On the wire: a JSON object with `"type": "restriction"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "restriction")]
#[non_exhaustive]
pub struct BetaUserProfileEnforcementActionRestriction {
    /// The action's ID (`enac_...`), stable while the action is open.
    pub id: String,
    /// The next step on the action: `verify` or `null`. `verify`: the end user can clear it now by passing
    /// an identity check. `null`: there is nothing the end user can do now to clear it, including while
    /// Anthropic reviews an identity check the end user submitted.
    #[wire(required)]
    pub action: Option<BetaUserProfileEnforcementActionNextStep>,
    /// When the action ends on its own, in RFC 3339 format; it stops showing once this time has passed.
    /// `null` when it has no end date, and always `null` when `reason` is `account_compromise`.
    #[wire(required)]
    pub expires_at: Option<Timestamp>,
    /// When Anthropic opened the action, in RFC 3339 format.
    pub opened_at: Timestamp,
    /// Why Anthropic placed the limit: `unsupported_region`, `fraud_or_abuse`, `high_harm`, `usage_policy_violation`,
    /// `account_compromise` or `unspecified`.
    pub reason: BetaUserProfileEnforcementActionReason,
    pub(crate) rest: Rest,
}

/// Anthropic's enforcement status of this profile: `unrestricted`, `pending`, `restricted` or `banned`.
/// More values may be added; read a value you do not recognize as `restricted`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaUserProfileEnforcementStatus {
    /// Wire value: `unrestricted`.
    Unrestricted,
    /// Wire value: `pending`.
    Pending,
    /// Wire value: `restricted`.
    Restricted,
    /// Wire value: `banned`.
    Banned,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaUserProfileEnforcementStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Unrestricted => "unrestricted",
            Self::Pending => "pending",
            Self::Restricted => "restricted",
            Self::Banned => "banned",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["unrestricted", "pending", "restricted", "banned"]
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
            "unrestricted" => Some(Self::Unrestricted),
            "pending" => Some(Self::Pending),
            "restricted" => Some(Self::Restricted),
            "banned" => Some(Self::Banned),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaUserProfileEnforcementStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaUserProfileEnforcementStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaUserProfileEnforcementStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaUserProfileEnforcementStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaUserProfileEnforcementStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaUserProfileEnforcementStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
