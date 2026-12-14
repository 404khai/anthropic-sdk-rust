// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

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
pub struct BetaUserProfile {
    /// Unique identifier for this user profile, prefixed `uprof_`.
    pub id: String,
    /// How the platform uses the API for this entity: `application` (default) or `passthrough`. Absent
    /// under the legacy `user-profiles-2026-03-24` beta header.
    pub access_type: BetaUserProfileAccessType,
    /// When this user profile was created, in RFC 3339 format.
    pub created_at: Timestamp,
    /// The enforcement actions open on this profile; empty when none is open. Absent under the `user-profiles-2026-09-04`
    /// and earlier beta headers.
    #[wire(lazy)]
    pub enforcement_actions: Option<Vec<BetaUserProfileEnforcementAction>>,
    /// Anthropic's enforcement status of this profile, from its open enforcement actions and any identity
    /// check under review, by the first rule that applies: `banned` while any open action is a `ban`;
    /// `pending` while a restriction that an identity check can clear is open, the end user has submitted
    /// that check, Anthropic's review of it has not ended, and no open action's `reason` is `account_compromise`;
    /// `restricted` while any action is open; `unrestricted` while none is. Absent under the `user-profiles-2026-09-04`
    /// and earlier beta headers.
    pub enforcement_status: BetaUserProfileEnforcementStatus,
    /// Details about the entity this profile represents, as the platform states them; not verified by
    /// Anthropic. Every field is present, `null` until the platform supplies a value. Absent under the
    /// legacy `user-profiles-2026-03-24` and `user-profiles-2026-08-18` beta headers, which serve `reference_id`
    /// as the top-level `external_id` and, under `user-profiles-2026-08-18`, `onboarded_at` as `external_user_onboarded_at`.
    #[wire(lazy)]
    pub external_user_details: BetaUserProfileExternalUserDetails,
    /// Arbitrary key-value metadata. Maximum 16 pairs, keys up to 64 chars, values up to 512 chars.
    pub metadata: BTreeMap<String, String>,
    /// Real-world name of the entity this profile represents (company or individual). For a company
    /// the platform resells Claude access to (`access_type` `passthrough`) this is that company's name.
    /// `null` until the platform supplies one.
    #[wire(required)]
    pub name: Option<String>,
    /// Policy attestations recorded on this profile, keyed by attestation key (for example `efs_edc_20261119`).
    /// Each value says how the platform established the attestation. Send the `platform-efs-attestation-2026-11-05`
    /// beta header to read these; without that header this can be `{}` whatever the profile holds.
    #[wire(lazy)]
    pub policy_attestations: BTreeMap<String, BetaUserProfilePolicyAttestation>,
    /// The profile's standing in each Anthropic program, such as the Cyber Verification Program. Present
    /// when the request sends no user-profiles beta header; absent under the `user-profiles-2026-09-04`
    /// and earlier beta headers, which serve `trust_grants` instead.
    #[wire(lazy)]
    pub programs: BetaUserProfilePrograms,
    /// When this user profile was last modified, in RFC 3339 format. It normally also updates shortly
    /// after Anthropic gives the profile an approval or withdraws one. Other changes to the statuses
    /// that Anthropic reports do not always update it, so read the status itself rather than watching
    /// this timestamp.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaUserProfile {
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
pub enum BetaUserProfileAccessType {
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

impl BetaUserProfileAccessType {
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

impl TryFrom<&str> for BetaUserProfileAccessType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaUserProfileAccessType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaUserProfileAccessType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaUserProfileAccessType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaUserProfileAccessType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaUserProfileAccessType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<BetaUserProfileAccessType>> From<T> for Nullable<BetaUserProfileAccessType> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

crate::optional::values!(BetaUserProfileAccessType);

/// One feature of Enterprise Frontier Safeguards.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaUserProfileEfsFeature {
    /// `active` when Anthropic has approved the entity the profile represents to use the feature, otherwise
    /// `inactive`. `active` does not mean that the feature is set up or switched on, which is a separate step.
    pub status: BetaUserProfileEfsFeatureStatus,
    pub(crate) rest: Rest,
}

/// `active` when Anthropic has approved the entity the profile represents to use the feature, otherwise
/// `inactive`. `active` does not mean that the feature is set up or switched on, which is a separate step.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaUserProfileEfsFeatureStatus {
    /// Wire value: `active`.
    Active,
    /// Wire value: `inactive`.
    Inactive,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaUserProfileEfsFeatureStatus {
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

impl TryFrom<&str> for BetaUserProfileEfsFeatureStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaUserProfileEfsFeatureStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaUserProfileEfsFeatureStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaUserProfileEfsFeatureStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaUserProfileEfsFeatureStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaUserProfileEfsFeatureStatus {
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
pub struct BetaUserProfileEfsProgram {
    /// The program's features, keyed by feature: `data_retention_exemption` (use of models that normally
    /// require data retention, without the data being retained), `cmek` (customer-managed encryption
    /// keys) and `storage` (customer-owned storage). Every feature that the caller's organization may
    /// read has a key, whether or not it is approved; a missing key does not mean that the feature is
    /// inactive. Anthropic may add features; ignore a key you do not recognize.
    #[wire(lazy)]
    pub features: BTreeMap<String, BetaUserProfileEfsFeature>,
    /// Anthropic's decision on the entity the profile represents: `pending` while it is awaited, `active`
    /// once Anthropic has approved the entity for the program, or `rejected` once Anthropic has declined
    /// or has removed the entity from the program. `active` does not mean that any one feature is approved:
    /// read the feature you need in `features`.
    pub status: BetaUserProfileProgramStatus,
    pub(crate) rest: Rest,
}

/// A URL to give to the entity that a user profile represents, so that the entity can enroll in a program.
///
/// On the wire: a JSON object with `"type": "enrollment_url"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "enrollment_url")]
#[non_exhaustive]
pub struct BetaUserProfileEnrollmentUrl {
    /// When this enrollment URL expires, in RFC 3339 format.
    pub expires_at: Timestamp,
    /// Enrollment URL to send to the end user. Valid until `expires_at`.
    #[wire(secret)]
    pub url: String,
    pub(crate) rest: Rest,
}

impl BetaUserProfileEnrollmentUrl {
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

/// A user profile's status in a program. Each program's `status` field says what the values mean there.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaUserProfileProgramStatus {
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

impl BetaUserProfileProgramStatus {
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

impl TryFrom<&str> for BetaUserProfileProgramStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaUserProfileProgramStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaUserProfileProgramStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaUserProfileProgramStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaUserProfileProgramStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaUserProfileProgramStatus {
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
pub struct BetaUserProfilePrograms {
    /// The profile's standing in the Cyber Verification Program. `null` when the profile has no status
    /// in it. Only retrieving the profile gives the full answer: a list or update response can show
    /// `null`, or a status other than `active`, for a profile that reads `active` when retrieved.
    #[wire(required, lazy)]
    pub cyber: Option<BetaUserProfileCyberProgram>,
    /// The profile's standing in Enterprise Frontier Safeguards. `null` unless the platform's attestation
    /// for the program is in place on this profile, or the entity it represents has applied to the program.
    /// A list of user profiles does not report this program: there it reads `null` for every profile,
    /// so retrieve the profile to read it.
    #[wire(required, lazy)]
    pub efs: Option<BetaUserProfileEfsProgram>,
    pub(crate) rest: Rest,
}

/// Parameters for [`UserProfiles::retrieve`](crate::resources::beta::user_profiles::UserProfiles::retrieve).
///
/// `user_profile_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UserProfileRetrieveParams {
    /// The ID of the user profile to get (`uprof_...`).
    pub user_profile_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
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
            betas: None,
            workspace_id: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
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

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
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

/// Parameters for [`UserProfiles::delete`](crate::resources::beta::user_profiles::UserProfiles::delete).
///
/// `user_profile_id` is the only required value, so the method also accepts it alone: `delete("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UserProfileDeleteParams {
    /// The ID of the user profile to delete (`uprof_...`).
    pub user_profile_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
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
            betas: None,
            workspace_id: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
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

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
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
