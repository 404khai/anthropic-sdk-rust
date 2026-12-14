// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Parameters for [`UserProfiles::create`](crate::resources::beta::user_profiles::UserProfiles::create).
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
    pub access_type: Option<BetaUserProfileAccessType>,
    /// Details about the entity this profile represents, as the platform states them. Every field is
    /// optional. Not accepted under the legacy `user-profiles-2026-03-24` and `user-profiles-2026-08-18`
    /// beta headers, which take the top-level `external_id` (and, under `user-profiles-2026-08-18`,
    /// `external_user_onboarded_at`) instead.
    pub external_user_details: Option<BetaUserProfileExternalUserDetailsParams>,
    /// Free-form key-value data to attach to this user profile. Maximum 16 keys, with keys up to 64 characters
    /// and values up to 512 characters. Values must be non-empty strings.
    pub metadata: Option<BTreeMap<String, String>>,
    /// Optional for all profiles. Real-world name of the entity this profile represents (company or
    /// individual); for a company the platform resells Claude access to (`access_type` `passthrough`),
    /// that company's name where known. Maximum 255 characters.
    pub name: Nullable<String>,
    /// Policy attestations to record on the new profile, keyed by attestation key (for example `efs_edc_20261119`).
    /// Each value says how the platform established the attestation. A key sent with `null` records
    /// nothing. Keys must be attestation keys that Anthropic has published; any other key is rejected.
    /// Needs the `platform-efs-attestation-2026-11-05` beta header, and only platforms that Anthropic
    /// has approved for this can send it.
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
    pub fn access_type(mut self, value: impl crate::IntoOption<BetaUserProfileAccessType>) -> Self {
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
        value: impl crate::IntoOption<BetaUserProfileExternalUserDetailsParams>,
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

    /// Policy attestations to record on the new profile, keyed by attestation key (for example `efs_edc_20261119`).
    /// Each value says how the platform established the attestation. A key sent with `null` records
    /// nothing. Keys must be attestation keys that Anthropic has published; any other key is rejected.
    /// Needs the `platform-efs-attestation-2026-11-05` beta header, and only platforms that Anthropic
    /// has approved for this can send it.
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

/// Parameters for [`UserProfiles::create_enrollment_url`](crate::resources::beta::user_profiles::UserProfiles::create_enrollment_url).
///
/// `user_profile_id` is the only required value, so the method also accepts it alone: `create_enrollment_url("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UserProfileCreateEnrollmentUrlParams {
    /// The ID of the user profile to create an enrollment URL for (`uprof_...`).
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

impl UserProfileCreateEnrollmentUrlParams {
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

impl IntoParams<UserProfileCreateEnrollmentUrlParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<UserProfileCreateEnrollmentUrlParams> {
        UserProfileCreateEnrollmentUrlParams::new(self)
    }
}

impl IntoParams<UserProfileCreateEnrollmentUrlParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<UserProfileCreateEnrollmentUrlParams> {
        UserProfileCreateEnrollmentUrlParams::new(self)
    }
}

impl IntoParams<UserProfileCreateEnrollmentUrlParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<UserProfileCreateEnrollmentUrlParams> {
        UserProfileCreateEnrollmentUrlParams::new(self)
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
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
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
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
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
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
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
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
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
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl UserProfileCreateEnrollmentUrlParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/user_profiles/{}/enrollment_url",
            crate::dispatch::path_segment("user_profile_id", &self.user_profile_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.user_profiles.create_enrollment_url",
                    "/v1/user_profiles/{user_profile_id}/enrollment_url",
                )
                .path_ids(&["anthropic.user_profile.id"])
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}
