// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, collections::BTreeMap};

use wire_derive::Object;

use crate::{
    IntoParams, Nullable, Timestamp, dispatch::RequestParts, types::beta::AnthropicBeta, wire::Rest,
};

/// Params and responses of `client.beta().vaults().credentials()`.
///
/// - [`create`](crate::resources::beta::vaults::credentials::Credentials::create) takes [`CredentialCreateParams`](crate::types::beta::vaults::credentials::CredentialCreateParams) and returns [`BetaManagedAgentsCredential`](crate::types::beta::vaults::credentials::BetaManagedAgentsCredential).
/// - [`retrieve`](crate::resources::beta::vaults::credentials::Credentials::retrieve) takes [`CredentialRetrieveParams`](crate::types::beta::vaults::credentials::CredentialRetrieveParams) and returns [`BetaManagedAgentsCredential`](crate::types::beta::vaults::credentials::BetaManagedAgentsCredential).
/// - [`update`](crate::resources::beta::vaults::credentials::Credentials::update) takes [`CredentialUpdateParams`](crate::types::beta::vaults::credentials::CredentialUpdateParams) and returns [`BetaManagedAgentsCredential`](crate::types::beta::vaults::credentials::BetaManagedAgentsCredential).
/// - [`list`](crate::resources::beta::vaults::credentials::Credentials::list) takes [`CredentialListParams`](crate::types::beta::vaults::credentials::CredentialListParams) and returns pages of [`BetaManagedAgentsCredential`](crate::types::beta::vaults::credentials::BetaManagedAgentsCredential).
/// - [`delete`](crate::resources::beta::vaults::credentials::Credentials::delete) takes [`CredentialDeleteParams`](crate::types::beta::vaults::credentials::CredentialDeleteParams) and returns [`BetaManagedAgentsDeletedCredential`](crate::types::beta::vaults::credentials::BetaManagedAgentsDeletedCredential).
/// - [`archive`](crate::resources::beta::vaults::credentials::Credentials::archive) takes [`CredentialArchiveParams`](crate::types::beta::vaults::credentials::CredentialArchiveParams) and returns [`BetaManagedAgentsCredential`](crate::types::beta::vaults::credentials::BetaManagedAgentsCredential).
/// - [`mcp_oauth_validate`](crate::resources::beta::vaults::credentials::Credentials::mcp_oauth_validate) takes [`CredentialMcpOAuthValidateParams`](crate::types::beta::vaults::credentials::CredentialMcpOAuthValidateParams) and returns [`BetaManagedAgentsCredentialValidation`](crate::types::beta::vaults::credentials::BetaManagedAgentsCredentialValidation).
pub mod credentials;

/// Confirmation of a deleted vault.
///
/// On the wire: a JSON object with `"type": "vault_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "vault_deleted")]
#[non_exhaustive]
pub struct BetaManagedAgentsDeletedVault {
    /// The unique ID of the deleted vault (`vlt_...`).
    #[deprecated(note = "Use `vault_id` instead; `id` always has the same value.")]
    pub id: String,
    /// The unique ID of the deleted vault (`vlt_...`).
    pub vault_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsDeletedVault {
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

/// A vault that stores credentials for use by agents during sessions.
///
/// On the wire: a JSON object with `"type": "vault"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "vault")]
#[non_exhaustive]
pub struct BetaManagedAgentsVault {
    /// The unique ID of the vault (`vlt_...`).
    pub id: String,
    /// When the vault was archived. Null if not archived.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// A timestamp in RFC 3339 format
    pub created_at: Timestamp,
    /// Human-readable name for the vault.
    pub display_name: String,
    /// Arbitrary key-value metadata attached to the vault.
    pub metadata: BTreeMap<String, String>,
    /// A timestamp in RFC 3339 format
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsVault {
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

/// Parameters for [`Vaults::create`](crate::resources::beta::vaults::Vaults::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct VaultCreateParams {
    /// Human-readable name for the vault. 1-255 characters.
    pub display_name: String,
    /// Arbitrary key-value metadata to attach to the vault. Maximum 16 pairs, keys up to 64 chars, values
    /// up to 512 chars.
    pub metadata: Option<BTreeMap<String, String>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl VaultCreateParams {
    /// Creates the params from the required `display_name`.
    #[must_use]
    pub fn new(display_name: impl Into<String>) -> Self {
        Self {
            display_name: display_name.into(),
            metadata: None,
            betas: None,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// Human-readable name for the vault. 1-255 characters.
    #[must_use]
    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = value.into();
        self.rest.reset(Self::SHAPE, "display_name");
        self
    }

    /// Arbitrary key-value metadata to attach to the vault. Maximum 16 pairs, keys up to 64 chars, values
    /// up to 512 chars.
    #[must_use]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.metadata = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

/// Parameters for [`Vaults::retrieve`](crate::resources::beta::vaults::Vaults::retrieve).
///
/// `vault_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct VaultRetrieveParams {
    /// Unique identifier of the vault to retrieve.
    pub vault_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl VaultRetrieveParams {
    /// Creates the params from the required `vault_id`.
    #[must_use]
    pub fn new(vault_id: impl Into<String>) -> Self {
        Self {
            vault_id: vault_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl IntoParams<VaultRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<VaultRetrieveParams> {
        VaultRetrieveParams::new(self)
    }
}

impl IntoParams<VaultRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<VaultRetrieveParams> {
        VaultRetrieveParams::new(self)
    }
}

impl IntoParams<VaultRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<VaultRetrieveParams> {
        VaultRetrieveParams::new(self)
    }
}

/// Parameters for [`Vaults::update`](crate::resources::beta::vaults::Vaults::update).
///
/// `vault_id` is the only required value, so the method also accepts it alone: `update("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct VaultUpdateParams {
    /// Unique identifier of the vault to update.
    #[wire(beside)]
    pub vault_id: String,
    /// Updated human-readable name for the vault. 1-255 characters.
    pub display_name: Nullable<String>,
    /// Metadata patch. Set a key to a string to upsert it, or to null to delete it. Omitted keys are preserved.
    pub metadata: Nullable<BTreeMap<String, Option<String>>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl VaultUpdateParams {
    /// Creates the params from the required `vault_id`.
    #[must_use]
    pub fn new(vault_id: impl Into<String>) -> Self {
        Self {
            vault_id: vault_id.into(),
            display_name: Nullable::Unset,
            metadata: Nullable::Unset,
            betas: None,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// Updated human-readable name for the vault. 1-255 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn display_name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.display_name = value.into();
        self
    }

    /// Metadata patch. Set a key to a string to upsert it, or to null to delete it. Omitted keys are preserved.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn metadata(
        mut self,
        value: impl crate::IntoNullable<BTreeMap<String, Option<String>>>,
    ) -> Self {
        self.metadata = value.into();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl IntoParams<VaultUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<VaultUpdateParams> {
        VaultUpdateParams::new(self)
    }
}

impl IntoParams<VaultUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<VaultUpdateParams> {
        VaultUpdateParams::new(self)
    }
}

impl IntoParams<VaultUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<VaultUpdateParams> {
        VaultUpdateParams::new(self)
    }
}

/// Parameters for [`Vaults::list`](crate::resources::beta::vaults::Vaults::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct VaultListParams {
    /// Whether to include archived vaults in the results. Defaults to `false`.
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// Maximum number of vaults to return per page. Defaults to 20, maximum 100\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// The `next_page` value from a previous [List Vaults](https://platform.claude.com/docs/en/api/beta/vaults/list)
    /// response, to get the next page. Leave it out to get the first page.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl VaultListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether to include archived vaults in the results. Defaults to `false`.
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// Maximum number of vaults to return per page. Defaults to 20, maximum 100\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// The `next_page` value from a previous [List Vaults](https://platform.claude.com/docs/en/api/beta/vaults/list)
    /// response, to get the next page. Leave it out to get the first page.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

/// Parameters for [`Vaults::delete`](crate::resources::beta::vaults::Vaults::delete).
///
/// `vault_id` is the only required value, so the method also accepts it alone: `delete("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct VaultDeleteParams {
    /// Unique identifier of the vault to delete.
    pub vault_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl VaultDeleteParams {
    /// Creates the params from the required `vault_id`.
    #[must_use]
    pub fn new(vault_id: impl Into<String>) -> Self {
        Self {
            vault_id: vault_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl IntoParams<VaultDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<VaultDeleteParams> {
        VaultDeleteParams::new(self)
    }
}

impl IntoParams<VaultDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<VaultDeleteParams> {
        VaultDeleteParams::new(self)
    }
}

impl IntoParams<VaultDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<VaultDeleteParams> {
        VaultDeleteParams::new(self)
    }
}

/// Parameters for [`Vaults::archive`](crate::resources::beta::vaults::Vaults::archive).
///
/// `vault_id` is the only required value, so the method also accepts it alone: `archive("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct VaultArchiveParams {
    /// Unique identifier of the vault to archive.
    pub vault_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl VaultArchiveParams {
    /// Creates the params from the required `vault_id`.
    #[must_use]
    pub fn new(vault_id: impl Into<String>) -> Self {
        Self {
            vault_id: vault_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl IntoParams<VaultArchiveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<VaultArchiveParams> {
        VaultArchiveParams::new(self)
    }
}

impl IntoParams<VaultArchiveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<VaultArchiveParams> {
        VaultArchiveParams::new(self)
    }
}

impl IntoParams<VaultArchiveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<VaultArchiveParams> {
        VaultArchiveParams::new(self)
    }
}

impl VaultCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.vaults.create", "/v1/vaults")
                    .created_id("anthropic.vault.id", "id")
            },
            http::Method::POST,
            "/v1/vaults",
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self)
    }
}

impl VaultRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/vaults/{}",
            crate::dispatch::path_segment("vault_id", &self.vault_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.vaults.retrieve",
                    "/v1/vaults/{vault_id}",
                )
                .path_ids(&["anthropic.vault.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl VaultUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/vaults/{}",
            crate::dispatch::path_segment("vault_id", &self.vault_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.vaults.update", "/v1/vaults/{vault_id}")
                    .path_ids(&["anthropic.vault.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl VaultListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.vaults.list", "/v1/vaults").query(&[
                    "include_archived",
                    "limit",
                    "page",
                ])
            },
            http::Method::GET,
            "/v1/vaults",
        )
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
    }
}

impl VaultDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/vaults/{}",
            crate::dispatch::path_segment("vault_id", &self.vault_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.vaults.delete", "/v1/vaults/{vault_id}")
                    .path_ids(&["anthropic.vault.id"])
            },
            http::Method::DELETE,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl VaultArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/vaults/{}/archive",
            crate::dispatch::path_segment("vault_id", &self.vault_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.vaults.archive",
                    "/v1/vaults/{vault_id}/archive",
                )
                .path_ids(&["anthropic.vault.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}
