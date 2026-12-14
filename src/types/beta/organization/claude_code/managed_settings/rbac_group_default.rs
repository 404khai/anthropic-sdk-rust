// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::marker::PhantomData;

use serde_json::Value;
use wire_derive::Object;

use crate::{
    Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::beta::AnthropicBeta,
    wire::{Rest, Wire},
};

/// Returned by [`RbacGroupDefault::retrieve`] and [`RbacGroupDefault::update`].
///
/// On the wire: a JSON object with `"type": "claude_code_rbac_group_default_managed_settings"`.
///
/// [`RbacGroupDefault::retrieve`]: crate::resources::beta::organization::claude_code::managed_settings::rbac_group_default::RbacGroupDefault::retrieve
/// [`RbacGroupDefault::update`]: crate::resources::beta::organization::claude_code::managed_settings::rbac_group_default::RbacGroupDefault::update
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "claude_code_rbac_group_default_managed_settings")]
#[non_exhaustive]
pub struct BetaClaudeCodeRbacGroupDefaultManagedSettings {
    /// The default settings document, or `null` if none are set or the document can no longer be read.
    /// To tell these apart, `updated_at` is `null` only when none are set. An unreadable document stays
    /// `null` until it is replaced.
    #[wire(required)]
    pub settings: Option<Value>,
    /// When the default settings last changed, in RFC 3339 format, or `null` if none are set.
    #[wire(required)]
    pub updated_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

impl BetaClaudeCodeRbacGroupDefaultManagedSettings {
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

/// Parameters for [`RbacGroupDefault::retrieve`](crate::resources::beta::organization::claude_code::managed_settings::rbac_group_default::RbacGroupDefault::retrieve).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct RbacGroupDefaultRetrieveParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-claude-code-managed-settings-2026-10-06`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl RbacGroupDefaultRetrieveParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-claude-code-managed-settings-2026-10-06`.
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

/// Parameters for [`RbacGroupDefault::update`](crate::resources::beta::organization::claude_code::managed_settings::rbac_group_default::RbacGroupDefault::update).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct RbacGroupDefaultUpdateParams {
    /// The whole settings document, a JSON object of Claude Code managed settings. It replaces any stored
    /// document, or `null` clears the default settings. At most 1 MiB, measured as compact JSON with
    /// non-ASCII characters written as Unicode escapes.
    #[wire(required)]
    pub settings: Option<Value>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-claude-code-managed-settings-2026-10-06`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl RbacGroupDefaultUpdateParams {
    /// The whole settings document, a JSON object of Claude Code managed settings. It replaces any stored
    /// document, or `null` clears the default settings. At most 1 MiB, measured as compact JSON with
    /// non-ASCII characters written as Unicode escapes.
    ///
    /// Pass `None` to send `null`.
    #[must_use]
    pub fn settings(mut self, value: impl crate::ValueOrNull<Value>) -> Self {
        self.settings = value.into_option();
        self.rest.reset(Self::SHAPE, "settings");
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-claude-code-managed-settings-2026-10-06`.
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

/// A builder for [`RbacGroupDefaultUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `settings`
#[must_use]
pub struct RbacGroupDefaultUpdateParamsBuilder<_S>(
    RbacGroupDefaultUpdateParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum settings {}

    impl RbacGroupDefaultUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](RbacGroupDefaultUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> RbacGroupDefaultUpdateParamsBuilder<(Unset<settings>,)> {
            let blank = Self {
                settings: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            RbacGroupDefaultUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1> RbacGroupDefaultUpdateParamsBuilder<(_S1,)> {
    /// The whole settings document, a JSON object of Claude Code managed settings. It replaces any stored
    /// document, or `null` clears the default settings. At most 1 MiB, measured as compact JSON with
    /// non-ASCII characters written as Unicode escapes.
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn settings(
        mut self,
        value: impl crate::ValueOrNull<Value>,
    ) -> RbacGroupDefaultUpdateParamsBuilder<(Set,)> {
        self.0 = self.0.settings(value);
        RbacGroupDefaultUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> RbacGroupDefaultUpdateParams
    where
        _S1: IsSet,
    {
        self.0
    }
}

impl<_S> RbacGroupDefaultUpdateParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-claude-code-managed-settings-2026-10-06`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@RbacGroupDefaultUpdateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`RbacGroupDefaultUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for RbacGroupDefaultUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for RbacGroupDefaultUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("RbacGroupDefaultUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl RbacGroupDefaultRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(&const { crate::telemetry::Operation::new("anthropic.organization.claude_code.managed_settings.rbac_group_default.retrieve", "/v1/organizations/claude_code/managed_settings/rbac_group_default") }, http::Method::GET, "/v1/organizations/claude_code/managed_settings/rbac_group_default")
            .list_header("anthropic-beta", &self.betas, "ce-claude-code-managed-settings-2026-10-06")
            .qualifiers(&[("beta", "true")])
    }
}

impl RbacGroupDefaultUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_code.managed_settings.rbac_group_default.update",
                    "/v1/organizations/claude_code/managed_settings/rbac_group_default",
                )
            },
            http::Method::POST,
            "/v1/organizations/claude_code/managed_settings/rbac_group_default",
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "ce-claude-code-managed-settings-2026-10-06",
        )
        .qualifiers(&[("beta", "true")])
        .json(self)
    }
}
