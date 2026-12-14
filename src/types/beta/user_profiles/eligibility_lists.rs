// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::Object;

use crate::{
    IntoParams, Timestamp, dispatch::RequestParts, types::beta::AnthropicBeta, wire::Rest,
};

/// One version of an eligibility list: the organizations that Anthropic has determined meet the definition
/// in one of its policies. Each version is complete, is one file, and never changes.
///
/// On the wire: a JSON object with `"type": "eligibility_list"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "eligibility_list")]
#[non_exhaustive]
pub struct BetaEligibilityList {
    /// Unique identifier for this version, prefixed `elst_`. Each version of a list has a new one.
    pub id: String,
    /// When Anthropic published this version, in RFC 3339 format.
    pub created_at: Timestamp,
    /// The length and hash of this version's file, for checking a downloaded copy.
    #[wire(lazy)]
    pub file: BetaEligibilityListFile,
    /// The policy attestation key that names this version's list.
    pub policy: String,
    pub(crate) rest: Rest,
}

impl BetaEligibilityList {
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

/// The length and hash of a version's file: of the file itself, not of a compressed transfer.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaEligibilityListFile {
    /// The SHA-256 of the file's bytes, as 64 lowercase hexadecimal characters.
    pub sha256: String,
    /// The file's length in bytes.
    pub size_bytes: i32,
    pub(crate) rest: Rest,
}

/// The version's file has been retired. List the versions again and download the newest.
///
/// On the wire: a JSON object with `"error_code": "eligibility_list_file_retired"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "eligibility_list_file_retired"))]
#[non_exhaustive]
pub struct BetaEligibilityListFileRetiredErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaEligibilityListFileRetiredErrorDetails {
    /// Returns the `error_code` field. It is normally `eligibility_list_file_retired`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// No version of an eligibility list that the organization can read has this ID.
///
/// On the wire: a JSON object with `"error_code": "eligibility_list_not_found"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "eligibility_list_not_found"))]
#[non_exhaustive]
pub struct BetaEligibilityListNotFoundErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaEligibilityListNotFoundErrorDetails {
    /// Returns the `error_code` field. It is normally `eligibility_list_not_found`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Parameters for [`EligibilityLists::retrieve`](crate::resources::beta::user_profiles::eligibility_lists::EligibilityLists::retrieve).
///
/// `eligibility_list_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EligibilityListRetrieveParams {
    /// The ID of the version to read (`elst_...`).
    pub eligibility_list_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `platform-efs-attestation-2026-11-05`.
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

impl EligibilityListRetrieveParams {
    /// Creates the params from the required `eligibility_list_id`.
    #[must_use]
    pub fn new(eligibility_list_id: impl Into<String>) -> Self {
        Self {
            eligibility_list_id: eligibility_list_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `platform-efs-attestation-2026-11-05`.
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

impl IntoParams<EligibilityListRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<EligibilityListRetrieveParams> {
        EligibilityListRetrieveParams::new(self)
    }
}

impl IntoParams<EligibilityListRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<EligibilityListRetrieveParams> {
        EligibilityListRetrieveParams::new(self)
    }
}

impl IntoParams<EligibilityListRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<EligibilityListRetrieveParams> {
        EligibilityListRetrieveParams::new(self)
    }
}

/// Parameters for [`EligibilityLists::list`](crate::resources::beta::user_profiles::eligibility_lists::EligibilityLists::list).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EligibilityListListParams {
    /// The policy attestation key that names the list. A value that names no list returns no versions.
    ///
    /// Sent as the `policy` query parameter.
    pub policy: String,
    /// The maximum number of versions to return, from 1 to 1000\. Defaults to 20\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// The cursor for the page to return, taken from `next_page` in a previous response.
    ///
    /// Leave it out to get the first page.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `platform-efs-attestation-2026-11-05`.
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

impl EligibilityListListParams {
    /// Creates the params from the required `policy`.
    #[must_use]
    pub fn new(policy: impl Into<String>) -> Self {
        Self {
            policy: policy.into(),
            limit: None,
            page: None,
            betas: None,
            workspace_id: None,
        }
    }

    /// The maximum number of versions to return, from 1 to 1000\. Defaults to 20\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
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

    /// Additional values for the `anthropic-beta` header. The SDK always adds `platform-efs-attestation-2026-11-05`.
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

/// Parameters for [`EligibilityLists::download`](crate::resources::beta::user_profiles::eligibility_lists::EligibilityLists::download).
///
/// `eligibility_list_id` is the only required value, so the method also accepts it alone: `download("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EligibilityListDownloadParams {
    /// The ID of the version whose file to download (`elst_...`).
    pub eligibility_list_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `platform-efs-attestation-2026-11-05`.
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

impl EligibilityListDownloadParams {
    /// Creates the params from the required `eligibility_list_id`.
    #[must_use]
    pub fn new(eligibility_list_id: impl Into<String>) -> Self {
        Self {
            eligibility_list_id: eligibility_list_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `platform-efs-attestation-2026-11-05`.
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

impl IntoParams<EligibilityListDownloadParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<EligibilityListDownloadParams> {
        EligibilityListDownloadParams::new(self)
    }
}

impl IntoParams<EligibilityListDownloadParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<EligibilityListDownloadParams> {
        EligibilityListDownloadParams::new(self)
    }
}

impl IntoParams<EligibilityListDownloadParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<EligibilityListDownloadParams> {
        EligibilityListDownloadParams::new(self)
    }
}

impl EligibilityListRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/user_profiles/eligibility_lists/{}",
            crate::dispatch::path_segment("eligibility_list_id", &self.eligibility_list_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.user_profiles.eligibility_lists.retrieve",
                    "/v1/user_profiles/eligibility_lists/{eligibility_list_id}",
                )
                .path_ids(&["anthropic.user_profile.eligibility_list.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "platform-efs-attestation-2026-11-05",
        )
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl EligibilityListListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.user_profiles.eligibility_lists.list",
                    "/v1/user_profiles/eligibility_lists",
                )
                .query(&["limit", "page", "policy"])
            },
            http::Method::GET,
            "/v1/user_profiles/eligibility_lists",
        )
        .query("policy", &self.policy)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header(
            "anthropic-beta",
            &self.betas,
            "platform-efs-attestation-2026-11-05",
        )
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
    }
}

impl EligibilityListDownloadParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/user_profiles/eligibility_lists/{}/content",
            crate::dispatch::path_segment("eligibility_list_id", &self.eligibility_list_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.user_profiles.eligibility_lists.download",
                    "/v1/user_profiles/eligibility_lists/{eligibility_list_id}/content",
                )
                .path_ids(&["anthropic.user_profile.eligibility_list.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "platform-efs-attestation-2026-11-05",
        )
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}
