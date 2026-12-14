// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::Object;

use crate::{IntoParams, Nullable, dispatch::RequestParts, types::beta::AnthropicBeta, wire::Rest};

/// The GitHub repositories a Bundle grants Claude write access or read-only access to.
///
/// On the wire: a JSON object with `"type": "bundle_repositories"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "bundle_repositories")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleRepositories {
    /// The Bundle's identifier, starting with `capp_`.
    pub bundle_id: String,
    /// The repositories with read-only access, spelled and sorted like `repositories`. A repository
    /// with write access is only in `repositories`.
    pub read_only_repositories: Vec<String>,
    /// The repositories with write access. Entries of the form `owner/repo`, or `owner/*` for every
    /// repository Claude's GitHub App reaches in that GitHub organization, with `host/` in front on
    /// a GitHub Enterprise host. Each is spelled as GitHub spells it now, and the list is sorted by
    /// code point after lowercasing.
    pub repositories: Vec<String>,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagBundleRepositories {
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

/// Parameters for [`Repositories::retrieve`](crate::resources::beta::organization::claude_tag::bundles::repositories::Repositories::retrieve).
///
/// `bundle_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RepositoryRetrieveParams {
    /// The Bundle's identifier, starting with `capp_`.
    pub bundle_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl RepositoryRetrieveParams {
    /// Creates the params from the required `bundle_id`.
    #[must_use]
    pub fn new(bundle_id: impl Into<String>) -> Self {
        Self {
            bundle_id: bundle_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<RepositoryRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<RepositoryRetrieveParams> {
        RepositoryRetrieveParams::new(self)
    }
}

impl IntoParams<RepositoryRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<RepositoryRetrieveParams> {
        RepositoryRetrieveParams::new(self)
    }
}

impl IntoParams<RepositoryRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<RepositoryRetrieveParams> {
        RepositoryRetrieveParams::new(self)
    }
}

/// Parameters for [`Repositories::update`](crate::resources::beta::organization::claude_tag::bundles::repositories::Repositories::update).
///
/// `bundle_id` is the only required value, so the method also accepts it alone: `update("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct RepositoryUpdateParams {
    /// The Bundle's identifier, starting with `capp_`.
    #[wire(beside)]
    pub bundle_id: String,
    /// The whole list of repositories with read-only access. Each entry the update adds has the form
    /// `owner/repo`. Order and letter case are ignored. At most 1,000 distinct entries when the update
    /// adds one. Null or an empty list clears it.
    pub read_only_repositories: Nullable<Vec<String>>,
    /// The whole list, in the forms a read returns. Order and letter case are ignored. At most 1,000
    /// distinct entries when the update adds one. Null or an empty list clears it.
    pub repositories: Nullable<Vec<String>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl RepositoryUpdateParams {
    /// Creates the params from the required `bundle_id`.
    #[must_use]
    pub fn new(bundle_id: impl Into<String>) -> Self {
        Self {
            bundle_id: bundle_id.into(),
            read_only_repositories: Nullable::Unset,
            repositories: Nullable::Unset,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// The whole list of repositories with read-only access. Each entry the update adds has the form
    /// `owner/repo`. Order and letter case are ignored. At most 1,000 distinct entries when the update
    /// adds one. Null or an empty list clears it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn read_only_repositories(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.read_only_repositories = value.into();
        self
    }

    /// The whole list, in the forms a read returns. Order and letter case are ignored. At most 1,000
    /// distinct entries when the update adds one. Null or an empty list clears it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn repositories(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.repositories = value.into();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`read_only_repositories`](field@Self::read_only_repositories).
    #[must_use]
    pub fn add_read_only_repository(mut self, value: impl Into<String>) -> Self {
        self.read_only_repositories
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`repositories`](field@Self::repositories).
    #[must_use]
    pub fn add_repository(mut self, value: impl Into<String>) -> Self {
        self.repositories.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<RepositoryUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<RepositoryUpdateParams> {
        RepositoryUpdateParams::new(self)
    }
}

impl IntoParams<RepositoryUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<RepositoryUpdateParams> {
        RepositoryUpdateParams::new(self)
    }
}

impl IntoParams<RepositoryUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<RepositoryUpdateParams> {
        RepositoryUpdateParams::new(self)
    }
}

impl RepositoryRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/repositories",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.repositories.retrieve",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/repositories",
                )
                .path_ids(&["anthropic.organization.claude_tag.bundle.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl RepositoryUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/repositories",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.repositories.update",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/repositories",
                )
                .path_ids(&["anthropic.organization.claude_tag.bundle.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}
