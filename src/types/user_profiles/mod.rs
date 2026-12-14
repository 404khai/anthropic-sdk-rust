// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    borrow::{Borrow, Cow},
    collections::BTreeMap,
};

use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant},
    wire::Rest,
};

/// Params and responses of `client.user_profiles().action_urls()`.
///
/// - [`create`](crate::resources::user_profiles::action_urls::ActionUrls::create) takes [`ActionUrlCreateParams`](crate::types::user_profiles::action_urls::ActionUrlCreateParams) and returns [`UserProfileActionUrl`](crate::types::user_profiles::action_urls::UserProfileActionUrl).
pub mod action_urls;

/// Returned by [`UserProfiles::delete`].
///
/// On the wire: a JSON object with `"type": "user_profile_deleted"`.
///
/// [`UserProfiles::delete`]: crate::resources::user_profiles::UserProfiles::delete
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "user_profile_deleted")]
#[non_exhaustive]
pub struct DeletedUserProfile {
    /// Identifier of the deleted user profile, prefixed `uprof_`.
    pub id: String,
    pub(crate) rest: Rest,
}

impl DeletedUserProfile {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// A record of an entity that the platform serves through the API, such as an end-user of the platform's
/// product or a company that the platform resells Claude access to.
///
/// A Messages, Message Batches or token counting request can send a profile's `id` in the `anthropic-user-profile-id`
/// header to attribute the request to that entity.
///
/// On the wire: a JSON object with `"type": "user_profile"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "user_profile")]
#[non_exhaustive]
pub struct UserProfile {
    /// Unique identifier for this user profile, prefixed `uprof_`.
    pub id: String,
    /// How the platform uses the API for this entity: `application` (default) or `passthrough`. Absent
    /// under the legacy `user-profiles-2026-03-24` beta header.
    pub access_type: UserProfileAccessType,
    /// When this user profile was created, in RFC 3339 format.
    pub created_at: Timestamp,
    /// The enforcement actions open on this profile; empty when none is open. Absent under the `user-profiles-2026-09-04`
    /// and earlier beta headers.
    #[wire(lazy)]
    pub enforcement_actions: Option<Vec<UserProfileEnforcementAction>>,
    /// Anthropic's enforcement status of this profile, from its open enforcement actions and any identity
    /// check under review, by the first rule that applies: `banned` while any open action is a `ban`;
    /// `pending` while a restriction that an identity check can clear is open, the end user has submitted
    /// that check, Anthropic's review of it has not ended, and no open action's `reason` is `account_compromise`;
    /// `restricted` while any action is open; `unrestricted` while none is. Absent under the `user-profiles-2026-09-04`
    /// and earlier beta headers.
    pub enforcement_status: UserProfileEnforcementStatus,
    /// Details about the entity this profile represents, as the platform states them; not verified by
    /// Anthropic. Every field is present, `null` until the platform supplies a value. Absent under the
    /// legacy `user-profiles-2026-03-24` and `user-profiles-2026-08-18` beta headers, which serve `reference_id`
    /// as the top-level `external_id` and, under `user-profiles-2026-08-18`, `onboarded_at` as `external_user_onboarded_at`.
    #[wire(lazy)]
    pub external_user_details: UserProfileExternalUserDetails,
    /// Arbitrary key-value metadata. Maximum 16 pairs, keys up to 64 chars, values up to 512 chars.
    pub metadata: BTreeMap<String, String>,
    /// Real-world name of the entity this profile represents (company or individual). For a company
    /// the platform resells Claude access to (`access_type` `passthrough`) this is that company's name.
    /// `null` until the platform supplies one.
    #[wire(required)]
    pub name: Option<String>,
    /// The profile's standing in each Anthropic program, such as the Cyber Verification Program. Present
    /// when the request sends no user-profiles beta header; absent under the `user-profiles-2026-09-04`
    /// and earlier beta headers, which serve `trust_grants` instead.
    #[wire(lazy)]
    pub programs: UserProfilePrograms,
    /// When this user profile was last modified, in RFC 3339 format. It normally also updates shortly
    /// after Anthropic gives the profile an approval or withdraws one. Other changes to the statuses
    /// that Anthropic reports do not always update it, so read the status itself rather than watching
    /// this timestamp.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl UserProfile {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// How the platform uses the API on behalf of the entity this profile represents. `application`: the
/// platform sells a product that uses the API behind the scenes, and the profile represents an individual
/// end-user of that product. `passthrough`: the platform resells raw inference, and the profile identifies
/// the resold-to company.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum UserProfileAccessType {
    /// The user profile represents an individual end-user of a product that the platform builds on the
    /// API. New profiles get this value by default.
    ///
    /// Wire value: `application`.
    Application,
    /// The user profile represents a company that the platform resells Claude access to.
    ///
    /// Wire value: `passthrough`.
    Passthrough,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl UserProfileAccessType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Application => "application",
            Self::Passthrough => "passthrough",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["application", "passthrough"]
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
            "application" => Some(Self::Application),
            "passthrough" => Some(Self::Passthrough),
            _ => None,
        }
    }
}

impl TryFrom<&str> for UserProfileAccessType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for UserProfileAccessType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for UserProfileAccessType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for UserProfileAccessType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for UserProfileAccessType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for UserProfileAccessType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<UserProfileAccessType>> From<T> for Nullable<UserProfileAccessType> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

crate::optional::values!(UserProfileAccessType);

/// The customer that the request's user profile represents has not authorized the caller to bill them,
/// or the authorization that the request's credential uses has ended. The response does not say which applies.
///
/// On the wire: a JSON object with `"error_code": "user_profile_billing_not_authorized"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "user_profile_billing_not_authorized"))]
#[non_exhaustive]
pub struct UserProfileBillingNotAuthorizedErrorDetails {
    pub(crate) rest: Rest,
}

impl UserProfileBillingNotAuthorizedErrorDetails {
    /// Returns the `error_code` field. It is normally `user_profile_billing_not_authorized`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// A user profile's standing in the Cyber Verification Program, which relaxes cyber safeguards for requests
/// that name the profile.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct UserProfileCyberProgram {
    /// What a request that names the profile must allow to get the relaxed safeguards of every `active`
    /// tier. `null` when no tier is `active`, and wherever `tiers` is `{}`.
    #[wire(required, lazy)]
    pub requirements: Option<UserProfileCyberRequirements>,
    /// `active` when at least one tier is `active`, or when the profile has the program's access to earlier
    /// models. That access is not a tier: a profile that has it alone reads `active` with every tier
    /// `inactive`, or with `tiers` `{}` on a response that does not report tiers. When nothing is `active`,
    /// `pending` means that an application or enrollment is under review, or that what Anthropic approved
    /// does not yet apply to this profile, and `rejected` means that the application or enrollment was declined.
    pub status: UserProfileProgramStatus,
    /// The program's tiers, keyed by tier: `a` (Specialized Access), `b` (Red Team Access) and `c` (Defense
    /// Access). A response reports either every tier or none. When it reports them, as retrieving the
    /// profile normally does, every tier has a key, whether or not it applies to the profile. When it
    /// does not, as in the list of user profiles, `tiers` is `{}`, which does not mean that the tiers
    /// are inactive. No tier implies another, so read the tier you need. Anthropic may add tiers; ignore
    /// a key you do not recognize.
    #[wire(lazy)]
    pub tiers: BTreeMap<String, UserProfileCyberTier>,
    pub(crate) rest: Rest,
}

/// What a request that names the profile must allow to get the relaxed safeguards of the profile's `active`
/// tiers. A field reads `true` when at least one of those tiers has the requirement and Anthropic has
/// not waived it on that tier for the profile. A request that does not meet a requirement is still served,
/// without the relaxed safeguards of the tiers that have it. The values differ between profiles and
/// can change, so read them rather than assuming them.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct UserProfileCyberRequirements {
    /// Whether Anthropic must be able to retain the request's inference data.
    pub data_retention: bool,
    /// Whether Anthropic personnel must be allowed to review the data retained from the request.
    pub human_review: bool,
    pub(crate) rest: Rest,
}

/// One tier of the Cyber Verification Program.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct UserProfileCyberTier {
    /// `active` when the tier applies to the profile, otherwise `inactive`. The response does not say
    /// why a tier is `inactive`: it can be in review, declined, withdrawn, never applied for, or approved
    /// but not applied to this profile.
    pub status: UserProfileCyberTierStatus,
    pub(crate) rest: Rest,
}

/// `active` when the tier applies to the profile, otherwise `inactive`. The response does not say why
/// a tier is `inactive`: it can be in review, declined, withdrawn, never applied for, or approved but
/// not applied to this profile.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum UserProfileCyberTierStatus {
    /// Wire value: `active`.
    Active,
    /// Wire value: `inactive`.
    Inactive,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl UserProfileCyberTierStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Inactive => "inactive",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["active", "inactive"]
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
            "inactive" => Some(Self::Inactive),
            _ => None,
        }
    }
}

impl TryFrom<&str> for UserProfileCyberTierStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for UserProfileCyberTierStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for UserProfileCyberTierStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for UserProfileCyberTierStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for UserProfileCyberTierStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for UserProfileCyberTierStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// One feature of Enterprise Frontier Safeguards.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct UserProfileEfsFeature {
    /// `active` when Anthropic has approved the entity the profile represents to use the feature, otherwise
    /// `inactive`. `active` does not mean that the feature is set up or switched on, which is a separate step.
    pub status: UserProfileEfsFeatureStatus,
    pub(crate) rest: Rest,
}

/// `active` when Anthropic has approved the entity the profile represents to use the feature, otherwise
/// `inactive`. `active` does not mean that the feature is set up or switched on, which is a separate step.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum UserProfileEfsFeatureStatus {
    /// Wire value: `active`.
    Active,
    /// Wire value: `inactive`.
    Inactive,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl UserProfileEfsFeatureStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Inactive => "inactive",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["active", "inactive"]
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
            "inactive" => Some(Self::Inactive),
            _ => None,
        }
    }
}

impl TryFrom<&str> for UserProfileEfsFeatureStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for UserProfileEfsFeatureStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for UserProfileEfsFeatureStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for UserProfileEfsFeatureStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for UserProfileEfsFeatureStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for UserProfileEfsFeatureStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// A user profile's standing in Enterprise Frontier Safeguards, a program under which Anthropic approves
/// the entity the profile represents and may approve any of the program's features.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct UserProfileEfsProgram {
    /// The program's features, keyed by feature: `data_retention_exemption` (use of models that normally
    /// require data retention, without the data being retained), `cmek` (customer-managed encryption
    /// keys) and `storage` (customer-owned storage). Every feature that the caller's organization may
    /// read has a key, whether or not it is approved; a missing key does not mean that the feature is
    /// inactive. Anthropic may add features; ignore a key you do not recognize.
    #[wire(lazy)]
    pub features: BTreeMap<String, UserProfileEfsFeature>,
    /// Anthropic's decision on the entity the profile represents: `pending` while it is awaited, `active`
    /// once Anthropic has approved the entity for the program, or `rejected` once Anthropic has declined
    /// or has removed the entity from the program. `active` does not mean that any one feature is approved:
    /// read the feature you need in `features`.
    pub status: UserProfileProgramStatus,
    pub(crate) rest: Rest,
}

/// A limit Anthropic has placed on the entity this profile represents and not yet resolved, discriminated
/// by `type`: `restriction` or `ban`. More types may be added; read a `type` you do not recognize as `restriction`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum UserProfileEnforcementAction {
    /// Anthropic has limited how it serves the end user until the action is resolved. The end user may
    /// still be served in part.
    ///
    /// `"type": "restriction"`
    #[wire("restriction")]
    Restriction(UserProfileEnforcementActionRestriction),
    /// Anthropic has stopped serving the end user where the ban applies and does not plan to serve them
    /// there again.
    ///
    /// `"type": "ban"`
    #[wire("ban")]
    Ban(UserProfileEnforcementActionBan),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl UserProfileEnforcementAction {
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
    /// [`field`](method@Self::field) still has the JSON.
    #[must_use]
    #[inline]
    pub fn action(&self) -> Option<Cow<'_, UserProfileEnforcementActionNextStep>> {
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
    /// [`field`](method@Self::field) still has the JSON.
    #[must_use]
    #[inline]
    pub fn reason(&self) -> Option<Cow<'_, UserProfileEnforcementActionReason>> {
        match self {
            Self::Restriction(value) => Some(Cow::Borrowed(&value.reason)),
            Self::Ban(value) => Some(Cow::Borrowed(&value.reason)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["reason"]).map(Cow::Owned)
            }
        }
    }
}

impl From<UserProfileEnforcementActionRestriction> for UserProfileEnforcementAction {
    #[inline]
    fn from(value: UserProfileEnforcementActionRestriction) -> Self {
        Self::Restriction(value)
    }
}

impl From<UserProfileEnforcementActionBan> for UserProfileEnforcementAction {
    #[inline]
    fn from(value: UserProfileEnforcementActionBan) -> Self {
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
pub struct UserProfileEnforcementActionBan {
    /// The action's ID (`enac_...`), stable while the action is open.
    pub id: String,
    /// Always `null`: the end user cannot clear a ban.
    #[wire(required)]
    pub action: Option<UserProfileEnforcementActionNextStep>,
    /// Always `null`: a ban has no end date.
    #[wire(required)]
    pub expires_at: Option<Timestamp>,
    /// When Anthropic opened the action, in RFC 3339 format.
    pub opened_at: Timestamp,
    /// Why Anthropic placed the limit: `unsupported_region`, `fraud_or_abuse`, `high_harm`, `usage_policy_violation`,
    /// `account_compromise` or `unspecified`.
    pub reason: UserProfileEnforcementActionReason,
    pub(crate) rest: Rest,
}

/// The next step on this enforcement action: `verify` means the end user can clear the action by passing
/// an identity check. More values may be added; read a value you do not recognize as `null`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum UserProfileEnforcementActionNextStep {
    /// Wire value: `verify`.
    Verify,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl UserProfileEnforcementActionNextStep {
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

impl TryFrom<&str> for UserProfileEnforcementActionNextStep {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for UserProfileEnforcementActionNextStep {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for UserProfileEnforcementActionNextStep {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for UserProfileEnforcementActionNextStep {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for UserProfileEnforcementActionNextStep {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for UserProfileEnforcementActionNextStep {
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
pub enum UserProfileEnforcementActionReason {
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

impl UserProfileEnforcementActionReason {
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

impl TryFrom<&str> for UserProfileEnforcementActionReason {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for UserProfileEnforcementActionReason {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for UserProfileEnforcementActionReason {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for UserProfileEnforcementActionReason {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for UserProfileEnforcementActionReason {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for UserProfileEnforcementActionReason {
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
pub struct UserProfileEnforcementActionRestriction {
    /// The action's ID (`enac_...`), stable while the action is open.
    pub id: String,
    /// The next step on the action: `verify` or `null`. `verify`: the end user can clear it now by passing
    /// an identity check. `null`: there is nothing the end user can do now to clear it, including while
    /// Anthropic reviews an identity check the end user submitted.
    #[wire(required)]
    pub action: Option<UserProfileEnforcementActionNextStep>,
    /// When the action ends on its own, in RFC 3339 format; it stops showing once this time has passed.
    /// `null` when it has no end date, and always `null` when `reason` is `account_compromise`.
    #[wire(required)]
    pub expires_at: Option<Timestamp>,
    /// When Anthropic opened the action, in RFC 3339 format.
    pub opened_at: Timestamp,
    /// Why Anthropic placed the limit: `unsupported_region`, `fraud_or_abuse`, `high_harm`, `usage_policy_violation`,
    /// `account_compromise` or `unspecified`.
    pub reason: UserProfileEnforcementActionReason,
    pub(crate) rest: Rest,
}

/// Anthropic's enforcement status of this profile: `unrestricted`, `pending`, `restricted` or `banned`.
/// More values may be added; read a value you do not recognize as `restricted`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum UserProfileEnforcementStatus {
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

impl UserProfileEnforcementStatus {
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

impl TryFrom<&str> for UserProfileEnforcementStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for UserProfileEnforcementStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for UserProfileEnforcementStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for UserProfileEnforcementStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for UserProfileEnforcementStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for UserProfileEnforcementStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The status of the entity's account on the platform, as the platform states it: `active`; `suspended`,
/// when the platform has restricted the account and may restore it; or `blocked`, when the platform
/// has barred it. It records the platform's decision only. The statuses that Anthropic itself reports
/// for the profile, such as its status in a program, are Anthropic's decisions and do not change with it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum UserProfileExternalUserAccountStatus {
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

impl UserProfileExternalUserAccountStatus {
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

impl TryFrom<&str> for UserProfileExternalUserAccountStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for UserProfileExternalUserAccountStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for UserProfileExternalUserAccountStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for UserProfileExternalUserAccountStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for UserProfileExternalUserAccountStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for UserProfileExternalUserAccountStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<UserProfileExternalUserAccountStatus>> From<T>
    for Nullable<UserProfileExternalUserAccountStatus>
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
pub struct UserProfileExternalUserDetails {
    /// The status of the entity's account on the platform: `active`, `suspended` or `blocked`. `null`
    /// until the platform supplies one.
    #[wire(required)]
    pub account_status: Option<UserProfileExternalUserAccountStatus>,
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
    pub entity_type: Option<UserProfileExternalUserEntityType>,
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
/// [`UserProfileCreateParams`]: crate::types::user_profiles::UserProfileCreateParams
/// [`UserProfileUpdateParams`]: crate::types::user_profiles::UserProfileUpdateParams
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct UserProfileExternalUserDetailsParams {
    /// The status of the entity's account on the platform: `active`, `suspended` or `blocked`.
    pub account_status: Nullable<UserProfileExternalUserAccountStatus>,
    /// The country of the entity (not of the platform), as the platform determines it: an ISO 3166-1
    /// alpha-2 code in upper case, for example `US`. Only the form, two uppercase ASCII letters, is checked.
    pub country: Nullable<String>,
    /// A hash of the entity's email address, computed by the platform. Anthropic treats it as an opaque
    /// string and does not prescribe the hash function. 1 to 255 characters.
    pub email_hash: Nullable<String>,
    /// What kind of entity the profile represents: `individual`, `business`, `non_profit` or `government`.
    pub entity_type: Nullable<UserProfileExternalUserEntityType>,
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

impl UserProfileExternalUserDetailsParams {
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
        value: impl crate::IntoNullable<UserProfileExternalUserAccountStatus>,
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
        value: impl crate::IntoNullable<UserProfileExternalUserEntityType>,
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

crate::optional::values!(UserProfileExternalUserDetailsParams);

/// What kind of entity the profile represents, as the platform states it: `individual`, `business`,
/// `non_profit` or `government`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum UserProfileExternalUserEntityType {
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

impl UserProfileExternalUserEntityType {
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

impl TryFrom<&str> for UserProfileExternalUserEntityType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for UserProfileExternalUserEntityType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for UserProfileExternalUserEntityType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for UserProfileExternalUserEntityType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for UserProfileExternalUserEntityType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for UserProfileExternalUserEntityType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<UserProfileExternalUserEntityType>> From<T>
    for Nullable<UserProfileExternalUserEntityType>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The direction that a list of user profiles is sorted in.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum UserProfileListOrder {
    /// Oldest first when `order_by` is `created_at`, or names in ascending order when `order_by` is `name`.
    ///
    /// Wire value: `asc`.
    Asc,
    /// Newest first when `order_by` is `created_at`, or names in descending order when `order_by` is
    /// `name`. This is the default.
    ///
    /// Wire value: `desc`.
    Desc,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl UserProfileListOrder {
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

impl TryFrom<&str> for UserProfileListOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for UserProfileListOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for UserProfileListOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for UserProfileListOrder {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for UserProfileListOrder {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for UserProfileListOrder {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(UserProfileListOrder);

/// Sort field for listing user profiles: `created_at` (default) or `name` (case-insensitive; profiles
/// without a name sort last).
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum UserProfileListOrderBy {
    /// Sort by when each user profile was created. This is the default.
    ///
    /// Wire value: `created_at`.
    CreatedAt,
    /// Sort by `name`, ignoring the case of ASCII letters. Profiles without a name come last in either direction.
    ///
    /// Wire value: `name`.
    Name,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl UserProfileListOrderBy {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::CreatedAt => "created_at",
            Self::Name => "name",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["created_at", "name"]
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
            "created_at" => Some(Self::CreatedAt),
            "name" => Some(Self::Name),
            _ => None,
        }
    }
}

impl TryFrom<&str> for UserProfileListOrderBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for UserProfileListOrderBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for UserProfileListOrderBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for UserProfileListOrderBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for UserProfileListOrderBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for UserProfileListOrderBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(UserProfileListOrderBy);

/// The request's user profile cannot be billed. The response gives no more specific error code and does
/// not say what the reason is.
///
/// On the wire: a JSON object with `"error_code": "user_profile_not_billable"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "user_profile_not_billable"))]
#[non_exhaustive]
pub struct UserProfileNotBillableErrorDetails {
    pub(crate) rest: Rest,
}

impl UserProfileNotBillableErrorDetails {
    /// Returns the `error_code` field. It is normally `user_profile_not_billable`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The request depends on a user profile that does not exist in the organization or is no longer active.
/// The request either names this user profile by ID, or names a resource, such as an External Key, that
/// is bound to it.
///
/// On the wire: a JSON object with `"error_code": "user_profile_not_found"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "user_profile_not_found"))]
#[non_exhaustive]
pub struct UserProfileNotFoundErrorDetails {
    pub(crate) rest: Rest,
}

impl UserProfileNotFoundErrorDetails {
    /// Returns the `error_code` field. It is normally `user_profile_not_found`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// A user profile's status in a program. Each program's `status` field says what the values mean there.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum UserProfileProgramStatus {
    /// The profile is in the program.
    ///
    /// Wire value: `active`.
    Active,
    /// The profile is not in the program yet, and something is still awaited.
    ///
    /// Wire value: `pending`.
    Pending,
    /// The profile is not in the program and nothing is awaited: Anthropic has declined, or has withdrawn
    /// an earlier approval.
    ///
    /// Wire value: `rejected`.
    Rejected,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl UserProfileProgramStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Pending => "pending",
            Self::Rejected => "rejected",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["active", "pending", "rejected"]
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
            "pending" => Some(Self::Pending),
            "rejected" => Some(Self::Rejected),
            _ => None,
        }
    }
}

impl TryFrom<&str> for UserProfileProgramStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for UserProfileProgramStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for UserProfileProgramStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for UserProfileProgramStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for UserProfileProgramStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for UserProfileProgramStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// A user profile's standing in each program. A program is a set of capabilities or exemptions that Anthropic
/// approves for the entity the profile represents. A program reads `null` when the profile has no status
/// in it, when the caller's organization is not entitled to read programs, or when the response does
/// not report that program. Retrieving the profile reports every program. Anthropic may add programs;
/// ignore a key you do not recognize.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct UserProfilePrograms {
    /// The profile's standing in the Cyber Verification Program. `null` when the profile has no status
    /// in it. Only retrieving the profile gives the full answer: a list or update response can show
    /// `null`, or a status other than `active`, for a profile that reads `active` when retrieved.
    #[wire(required, lazy)]
    pub cyber: Option<UserProfileCyberProgram>,
    /// The profile's standing in Enterprise Frontier Safeguards. `null` unless the platform's attestation
    /// for the program is in place on this profile, or the entity it represents has applied to the program.
    /// A list of user profiles does not report this program: there it reads `null` for every profile,
    /// so retrieve the profile to read it.
    #[wire(required, lazy)]
    pub efs: Option<UserProfileEfsProgram>,
    pub(crate) rest: Rest,
}

/// The request sets `billing_policy.bill_to` to `"user_profile"` but names no user profile. Name the
/// profile to bill in the `anthropic-user-profile-id` header.
///
/// On the wire: a JSON object with `"error_code": "user_profile_required"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "user_profile_required"))]
#[non_exhaustive]
pub struct UserProfileRequiredErrorDetails {
    pub(crate) rest: Rest,
}

impl UserProfileRequiredErrorDetails {
    /// Returns the `error_code` field. It is normally `user_profile_required`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Parameters for [`UserProfiles::create`](crate::resources::user_profiles::UserProfiles::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct UserProfileCreateParams {
    /// How the platform uses the API for this entity. `application` (default): the profile represents
    /// an individual end-user of the platform's product. `passthrough`: the profile identifies a company
    /// the platform resells Claude access to.
    pub access_type: Option<UserProfileAccessType>,
    /// Details about the entity this profile represents, as the platform states them. Every field is
    /// optional. Not accepted under the legacy `user-profiles-2026-03-24` and `user-profiles-2026-08-18`
    /// beta headers, which take the top-level `external_id` (and, under `user-profiles-2026-08-18`,
    /// `external_user_onboarded_at`) instead.
    pub external_user_details: Option<UserProfileExternalUserDetailsParams>,
    /// Free-form key-value data to attach to this user profile. Maximum 16 keys, with keys up to 64 characters
    /// and values up to 512 characters. Values must be non-empty strings.
    pub metadata: Option<BTreeMap<String, String>>,
    /// Optional for all profiles. Real-world name of the entity this profile represents (company or
    /// individual); for a company the platform resells Claude access to (`access_type` `passthrough`),
    /// that company's name where known. Maximum 255 characters.
    pub name: Nullable<String>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    #[wire(beside)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl UserProfileCreateParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// How the platform uses the API for this entity. `application` (default): the profile represents
    /// an individual end-user of the platform's product. `passthrough`: the profile identifies a company
    /// the platform resells Claude access to.
    #[must_use]
    pub fn access_type(mut self, value: impl crate::IntoOption<UserProfileAccessType>) -> Self {
        self.access_type = value.into_option();
        self
    }

    /// Details about the entity this profile represents, as the platform states them. Every field is
    /// optional. Not accepted under the legacy `user-profiles-2026-03-24` and `user-profiles-2026-08-18`
    /// beta headers, which take the top-level `external_id` (and, under `user-profiles-2026-08-18`,
    /// `external_user_onboarded_at`) instead.
    #[must_use]
    pub fn external_user_details(
        mut self,
        value: impl crate::IntoOption<UserProfileExternalUserDetailsParams>,
    ) -> Self {
        self.external_user_details = value.into_option();
        self
    }

    /// Free-form key-value data to attach to this user profile. Maximum 16 keys, with keys up to 64 characters
    /// and values up to 512 characters. Values must be non-empty strings.
    #[must_use]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.metadata = value.into_option();
        self
    }

    /// Optional for all profiles. Real-world name of the entity this profile represents (company or
    /// individual); for a company the platform resells Claude access to (`access_type` `passthrough`),
    /// that company's name where known. Maximum 255 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.name = value.into();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }
}

/// Parameters for [`UserProfiles::retrieve`](crate::resources::user_profiles::UserProfiles::retrieve).
///
/// `user_profile_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UserProfileRetrieveParams {
    /// The ID of the user profile to get (`uprof_...`).
    pub user_profile_id: String,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl UserProfileRetrieveParams {
    /// Creates the params from the required `user_profile_id`.
    #[must_use]
    pub fn new(user_profile_id: impl Into<String>) -> Self {
        Self {
            user_profile_id: user_profile_id.into(),
            workspace_id: None,
        }
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }
}

impl IntoParams<UserProfileRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<UserProfileRetrieveParams> {
        UserProfileRetrieveParams::new(self)
    }
}

impl IntoParams<UserProfileRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<UserProfileRetrieveParams> {
        UserProfileRetrieveParams::new(self)
    }
}

impl IntoParams<UserProfileRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<UserProfileRetrieveParams> {
        UserProfileRetrieveParams::new(self)
    }
}

/// Parameters for [`UserProfiles::update`](crate::resources::user_profiles::UserProfiles::update).
///
/// `user_profile_id` is the only required value, so the method also accepts it alone: `update("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct UserProfileUpdateParams {
    /// The ID of the user profile to update (`uprof_...`).
    #[wire(beside)]
    pub user_profile_id: String,
    /// If present, replaces the stored access type. Omit to leave unchanged.
    pub access_type: Nullable<UserProfileAccessType>,
    /// Details about the entity this profile represents, as the platform states them. Each field sent
    /// replaces the stored value; omit a field to leave it unchanged. Once set, a value cannot be cleared
    /// and `null` is rejected. Not accepted under the legacy `user-profiles-2026-03-24` and `user-profiles-2026-08-18`
    /// beta headers.
    pub external_user_details: Option<UserProfileExternalUserDetailsParams>,
    /// Key-value pairs to merge into the stored metadata. Keys provided overwrite existing values. To
    /// remove a key, set its value to an empty string. Keys not provided are left unchanged. Maximum
    /// 16 keys, with keys up to 64 characters and values up to 512 characters.
    pub metadata: Option<BTreeMap<String, String>>,
    /// If present, replaces the stored name. Omit to leave unchanged. Maximum 255 characters.
    pub name: Nullable<String>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    #[wire(beside)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl UserProfileUpdateParams {
    /// Creates the params from the required `user_profile_id`.
    #[must_use]
    pub fn new(user_profile_id: impl Into<String>) -> Self {
        Self {
            user_profile_id: user_profile_id.into(),
            access_type: Nullable::Unset,
            external_user_details: None,
            metadata: None,
            name: Nullable::Unset,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// If present, replaces the stored access type. Omit to leave unchanged.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn access_type(mut self, value: impl crate::IntoNullable<UserProfileAccessType>) -> Self {
        self.access_type = value.into();
        self
    }

    /// Details about the entity this profile represents, as the platform states them. Each field sent
    /// replaces the stored value; omit a field to leave it unchanged. Once set, a value cannot be cleared
    /// and `null` is rejected. Not accepted under the legacy `user-profiles-2026-03-24` and `user-profiles-2026-08-18`
    /// beta headers.
    #[must_use]
    pub fn external_user_details(
        mut self,
        value: impl crate::IntoOption<UserProfileExternalUserDetailsParams>,
    ) -> Self {
        self.external_user_details = value.into_option();
        self
    }

    /// Key-value pairs to merge into the stored metadata. Keys provided overwrite existing values. To
    /// remove a key, set its value to an empty string. Keys not provided are left unchanged. Maximum
    /// 16 keys, with keys up to 64 characters and values up to 512 characters.
    #[must_use]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.metadata = value.into_option();
        self
    }

    /// If present, replaces the stored name. Omit to leave unchanged. Maximum 255 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.name = value.into();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }
}

impl IntoParams<UserProfileUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<UserProfileUpdateParams> {
        UserProfileUpdateParams::new(self)
    }
}

impl IntoParams<UserProfileUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<UserProfileUpdateParams> {
        UserProfileUpdateParams::new(self)
    }
}

impl IntoParams<UserProfileUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<UserProfileUpdateParams> {
        UserProfileUpdateParams::new(self)
    }
}

/// Parameters for [`UserProfiles::list`](crate::resources::user_profiles::UserProfiles::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct UserProfileListParams {
    /// Return only the user profiles whose `enforcement_status` is one of these values: `unrestricted`,
    /// `pending`, `restricted` or `banned`. Repeat the parameter to match any of several. With it set,
    /// a page may hold fewer than `limit` profiles, or none, and still carry a `next_page`: the service
    /// examines a bounded number of profiles per request, and only a null `next_page` means the listing
    /// is complete. Rejected with `invalid_request_error` under the `user-profiles-2026-09-04` and earlier
    /// beta headers. Fails with `overloaded_error` when a profile's enforcement actions cannot be read
    /// for the moment.
    ///
    /// Sent as the `enforcement_status[]` query parameter, once for each item.
    pub enforcement_status: Option<Vec<UserProfileEnforcementStatus>>,
    /// The maximum number of user profiles to return, from 1 to 100\. Defaults to 20\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// The sort direction, applied to the field that `order_by` selects. Defaults to `desc`.
    ///
    /// Sent as the `order` query parameter.
    pub order: Option<UserProfileListOrder>,
    /// The field to sort user profiles by, in the direction that `order` sets. Defaults to `created_at`.
    ///
    /// Sent as the `order_by` query parameter.
    pub order_by: Option<UserProfileListOrderBy>,
    /// The cursor for the page to return, taken from `next_page` in a previous response.
    ///
    /// Leave it out to get the first page.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl UserProfileListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return only the user profiles whose `enforcement_status` is one of these values: `unrestricted`,
    /// `pending`, `restricted` or `banned`. Repeat the parameter to match any of several. With it set,
    /// a page may hold fewer than `limit` profiles, or none, and still carry a `next_page`: the service
    /// examines a bounded number of profiles per request, and only a null `next_page` means the listing
    /// is complete. Rejected with `invalid_request_error` under the `user-profiles-2026-09-04` and earlier
    /// beta headers. Fails with `overloaded_error` when a profile's enforcement actions cannot be read
    /// for the moment.
    #[must_use]
    pub fn enforcement_status(
        mut self,
        value: impl crate::IntoOption<Vec<UserProfileEnforcementStatus>>,
    ) -> Self {
        self.enforcement_status = value.into_option();
        self
    }

    /// The maximum number of user profiles to return, from 1 to 100\. Defaults to 20\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// The sort direction, applied to the field that `order_by` selects. Defaults to `desc`.
    #[must_use]
    pub fn order(mut self, value: impl crate::IntoOption<UserProfileListOrder>) -> Self {
        self.order = value.into_option();
        self
    }

    /// The field to sort user profiles by, in the direction that `order` sets. Defaults to `created_at`.
    #[must_use]
    pub fn order_by(mut self, value: impl crate::IntoOption<UserProfileListOrderBy>) -> Self {
        self.order_by = value.into_option();
        self
    }

    /// The cursor for the page to return, taken from `next_page` in a previous response.
    ///
    /// See the [`page`](field@Self::page) field for details.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`enforcement_status`](field@Self::enforcement_status).
    #[must_use]
    pub fn add_enforcement_status(
        mut self,
        value: impl Into<UserProfileEnforcementStatus>,
    ) -> Self {
        self.enforcement_status
            .get_or_insert_default()
            .push(value.into());
        self
    }
}

/// Parameters for [`UserProfiles::delete`](crate::resources::user_profiles::UserProfiles::delete).
///
/// `user_profile_id` is the only required value, so the method also accepts it alone: `delete("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UserProfileDeleteParams {
    /// The ID of the user profile to delete (`uprof_...`).
    pub user_profile_id: String,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl UserProfileDeleteParams {
    /// Creates the params from the required `user_profile_id`.
    #[must_use]
    pub fn new(user_profile_id: impl Into<String>) -> Self {
        Self {
            user_profile_id: user_profile_id.into(),
            workspace_id: None,
        }
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }
}

impl IntoParams<UserProfileDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<UserProfileDeleteParams> {
        UserProfileDeleteParams::new(self)
    }
}

impl IntoParams<UserProfileDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<UserProfileDeleteParams> {
        UserProfileDeleteParams::new(self)
    }
}

impl IntoParams<UserProfileDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<UserProfileDeleteParams> {
        UserProfileDeleteParams::new(self)
    }
}

impl UserProfileCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.user_profiles.create",
                    "/v1/user_profiles",
                )
                .created_id("anthropic.user_profile.id", "id")
            },
            http::Method::POST,
            "/v1/user_profiles",
        )
        .header("anthropic-workspace-id", &self.workspace_id)
        .json(self)
    }
}

impl UserProfileRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/user_profiles/{}",
            crate::dispatch::path_segment("user_profile_id", &self.user_profile_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.user_profiles.retrieve",
                    "/v1/user_profiles/{user_profile_id}",
                )
                .path_ids(&["anthropic.user_profile.id"])
            },
            http::Method::GET,
            path,
        )
        .header("anthropic-workspace-id", &self.workspace_id))
    }
}

impl UserProfileUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/user_profiles/{}",
            crate::dispatch::path_segment("user_profile_id", &self.user_profile_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.user_profiles.update",
                    "/v1/user_profiles/{user_profile_id}",
                )
                .path_ids(&["anthropic.user_profile.id"])
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-workspace-id", &self.workspace_id)
        .json(self))
    }
}

impl UserProfileListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.user_profiles.list",
                    "/v1/user_profiles",
                )
                .query(&[
                    "enforcement_status",
                    "limit",
                    "order",
                    "order_by",
                    "page",
                ])
            },
            http::Method::GET,
            "/v1/user_profiles",
        )
        .query("enforcement_status", &self.enforcement_status)
        .query("limit", &self.limit)
        .query("order", &self.order)
        .query("order_by", &self.order_by)
        .query("page", &self.page)
        .header("anthropic-workspace-id", &self.workspace_id)
    }
}

impl UserProfileDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/user_profiles/{}",
            crate::dispatch::path_segment("user_profile_id", &self.user_profile_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.user_profiles.delete",
                    "/v1/user_profiles/{user_profile_id}",
                )
                .path_ids(&["anthropic.user_profile.id"])
            },
            http::Method::DELETE,
            path,
        )
        .header("anthropic-workspace-id", &self.workspace_id))
    }
}
