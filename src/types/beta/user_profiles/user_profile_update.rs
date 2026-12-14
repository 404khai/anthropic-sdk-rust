// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Parameters for [`UserProfiles::update`](crate::resources::beta::user_profiles::UserProfiles::update).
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
    pub access_type: Nullable<BetaUserProfileAccessType>,
    /// Details about the entity this profile represents, as the platform states them. Each field sent
    /// replaces the stored value; omit a field to leave it unchanged. Once set, a value cannot be cleared
    /// and `null` is rejected. Not accepted under the legacy `user-profiles-2026-03-24` and `user-profiles-2026-08-18`
    /// beta headers.
    pub external_user_details: Option<BetaUserProfileExternalUserDetailsParams>,
    /// Key-value pairs to merge into the stored metadata. Keys provided overwrite existing values. To
    /// remove a key, set its value to an empty string. Keys not provided are left unchanged. Maximum
    /// 16 keys, with keys up to 64 characters and values up to 512 characters.
    pub metadata: Option<BTreeMap<String, String>>,
    /// If present, replaces the stored name. Omit to leave unchanged. Maximum 255 characters.
    pub name: Nullable<String>,
    /// Policy attestations to merge into the stored set, keyed by attestation key (for example `efs_edc_20261119`).
    /// Each value says how the platform established the attestation, and replaces the stored value whole.
    /// A key sent with `null` is withdrawn. Keys not provided are left unchanged. Keys must be attestation
    /// keys that Anthropic has published; any other key is rejected. Needs the `platform-efs-attestation-2026-11-05`
    /// beta header, and only platforms that Anthropic has approved for this can send it.
    pub policy_attestations:
        Option<BTreeMap<String, Option<BetaUserProfilePolicyAttestationParams>>>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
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
            policy_attestations: None,
            betas: None,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// If present, replaces the stored access type. Omit to leave unchanged.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn access_type(
        mut self,
        value: impl crate::IntoNullable<BetaUserProfileAccessType>,
    ) -> Self {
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
        value: impl crate::IntoOption<BetaUserProfileExternalUserDetailsParams>,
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

    /// Policy attestations to merge into the stored set, keyed by attestation key (for example `efs_edc_20261119`).
    /// Each value says how the platform established the attestation, and replaces the stored value whole.
    /// A key sent with `null` is withdrawn. Keys not provided are left unchanged. Keys must be attestation
    /// keys that Anthropic has published; any other key is rejected. Needs the `platform-efs-attestation-2026-11-05`
    /// beta header, and only platforms that Anthropic has approved for this can send it.
    #[must_use]
    pub fn policy_attestations(
        mut self,
        value: impl crate::IntoOption<BTreeMap<String, Option<BetaUserProfilePolicyAttestationParams>>>,
    ) -> Self {
        self.policy_attestations = value.into_option();
        self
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
