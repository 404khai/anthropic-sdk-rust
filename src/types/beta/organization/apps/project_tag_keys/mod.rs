// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::Object;

use crate::{
    IntoParams, Timestamp, dispatch::RequestParts, types::beta::AnthropicBeta, wire::Rest,
};

/// Params and responses of `client.beta().organization().apps().project_tag_keys().values()`.
///
/// - [`create`](crate::resources::beta::organization::apps::project_tag_keys::values::Values::create) takes [`ValueCreateParams`](crate::types::beta::organization::apps::project_tag_keys::values::ValueCreateParams) and returns [`BetaProjectTagValue`](crate::types::beta::organization::apps::project_tag_keys::values::BetaProjectTagValue).
/// - [`list`](crate::resources::beta::organization::apps::project_tag_keys::values::Values::list) takes [`ValueListParams`](crate::types::beta::organization::apps::project_tag_keys::values::ValueListParams) and returns pages of [`BetaProjectTagValue`](crate::types::beta::organization::apps::project_tag_keys::values::BetaProjectTagValue).
pub mod values;

/// One tag key the organization defined in claude.ai.
///
/// On the wire: a JSON object with `"type": "project_tag_key"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "project_tag_key")]
#[non_exhaustive]
pub struct BetaProjectTagKey {
    /// ID of the tag key (prefixed `tkey_`).
    pub id: String,
    /// Whether a project can be given a value that is not on the key's list. If `true`, it can be given
    /// any valid value except the key's archived listed values. If `false`, it can be given only the
    /// key's active listed values.
    pub allow_any_value: bool,
    /// Whether the tag key is also allowed on chats and sessions. Always `false` while the key is archived.
    pub allow_on_chats_and_sessions: bool,
    /// RFC 3339 datetime at which the tag key was archived, or `null` while it is active.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// RFC 3339 datetime at which the tag key was created.
    pub created_at: Timestamp,
    /// The key's name, as it appears in a project's `tags`.
    pub key: String,
    pub(crate) rest: Rest,
}

impl BetaProjectTagKey {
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

/// Parameters for [`ProjectTagKeys::retrieve`](crate::resources::beta::organization::apps::project_tag_keys::ProjectTagKeys::retrieve).
///
/// `project_tag_key_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ProjectTagKeyRetrieveParams {
    /// ID of the tag key (prefixed `tkey_`).
    pub project_tag_key_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-project-tags-2026-10-09`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ProjectTagKeyRetrieveParams {
    /// Creates the params from the required `project_tag_key_id`.
    #[must_use]
    pub fn new(project_tag_key_id: impl Into<String>) -> Self {
        Self {
            project_tag_key_id: project_tag_key_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-project-tags-2026-10-09`.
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

impl IntoParams<ProjectTagKeyRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ProjectTagKeyRetrieveParams> {
        ProjectTagKeyRetrieveParams::new(self)
    }
}

impl IntoParams<ProjectTagKeyRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ProjectTagKeyRetrieveParams> {
        ProjectTagKeyRetrieveParams::new(self)
    }
}

impl IntoParams<ProjectTagKeyRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ProjectTagKeyRetrieveParams> {
        ProjectTagKeyRetrieveParams::new(self)
    }
}

/// Parameters for [`ProjectTagKeys::list`](crate::resources::beta::organization::apps::project_tag_keys::ProjectTagKeys::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ProjectTagKeyListParams {
    /// Whether to include archived tag keys. Defaults to `false`.
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `1000`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Cursor from the previous response's `next_page`. Send it with the same `include_archived` as that
    /// request. Otherwise, the request returns `400`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-project-tags-2026-10-09`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ProjectTagKeyListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether to include archived tag keys. Defaults to `false`.
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// Number of items to return per page.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Cursor from the previous response's `next_page`. Send it with the same `include_archived` as that
    /// request. Otherwise, the request returns `400`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-project-tags-2026-10-09`.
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

impl ProjectTagKeyRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/apps/project_tag_keys/{}",
            crate::dispatch::path_segment("project_tag_key_id", &self.project_tag_key_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.apps.project_tag_keys.retrieve",
                    "/v1/organizations/apps/project_tag_keys/{project_tag_key_id}",
                )
                .path_ids(&["anthropic.organization.app.project_tag_key.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "ce-project-tags-2026-10-09")
        .qualifiers(&[("beta", "true")]))
    }
}

impl ProjectTagKeyListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.apps.project_tag_keys.list",
                    "/v1/organizations/apps/project_tag_keys",
                )
                .query(&["include_archived", "limit", "page"])
            },
            http::Method::GET,
            "/v1/organizations/apps/project_tag_keys",
        )
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header("anthropic-beta", &self.betas, "ce-project-tags-2026-10-09")
        .qualifiers(&[("beta", "true")])
    }
}

#[doc(no_inline)]
pub use crate::types::beta::BetaTagKeyArchivedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaTagKeyNotListErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaTagValueArchivedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaTagValueNotOnListErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaTooManyListedTagValuesErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaTooManyUnlistedTagValuesErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaUnknownTagKeyErrorDetails;
