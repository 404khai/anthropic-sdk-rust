// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, collections::BTreeMap, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownVariant, beta::AnthropicBeta},
    wire::{Rest, Wire},
};

/// Params and responses of `client.beta().organization().federation().rules().workspaces()`.
///
/// - [`list`](crate::resources::beta::organization::federation::rules::workspaces::Workspaces::list) takes [`WorkspaceListParams`](crate::types::beta::organization::federation::rules::workspaces::WorkspaceListParams) and returns pages of [`BetaFederationRuleWorkspace`](crate::types::beta::organization::federation::rules::BetaFederationRuleWorkspace).
/// - [`add`](crate::resources::beta::organization::federation::rules::workspaces::Workspaces::add) takes [`WorkspaceAddParams`](crate::types::beta::organization::federation::rules::workspaces::WorkspaceAddParams) and returns [`BetaFederationRuleWorkspace`](crate::types::beta::organization::federation::rules::BetaFederationRuleWorkspace).
/// - [`remove`](crate::resources::beta::organization::federation::rules::workspaces::Workspaces::remove) takes [`WorkspaceRemoveParams`](crate::types::beta::organization::federation::rules::workspaces::WorkspaceRemoveParams) and returns [`WorkspaceRemoveResponse`](crate::types::beta::organization::federation::rules::workspaces::WorkspaceRemoveResponse).
pub mod workspaces;

/// Authorization rule binding an external OIDC identity to Anthropic.
///
/// Evaluates the match conditions and mints an OAuth access token for the resolved target, scoped to
/// a single workspace where the rule is enabled (chosen by the caller at exchange time when the rule
/// is enabled for more than one). For rules enabled via `workspace_ids` or `applies_to_all_workspaces`,
/// the target service account must be a member of that workspace (it is implicitly a member of the default
/// workspace); rules carrying only the legacy `workspace_id` binding do not enforce this.
///
/// On the wire: a JSON object with `"type": "federation_rule"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "federation_rule")]
#[non_exhaustive]
pub struct BetaFederationRule {
    /// Tagged ID of the federation rule.
    pub id: String,
    /// When true, this rule is enabled for every workspace in the org (including ones created after
    /// the rule). `workspace_ids` is ignored at exchange time.
    pub applies_to_all_workspaces: bool,
    /// If set, this rule is archived and rejects token exchange.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// Tagged ID (`user_`/`svac_`) of the actor that archived this rule.
    #[wire(required)]
    pub archived_by_actor_id: Option<String>,
    /// CEL expressions extracting named values from claims. Not yet supported; always null.
    #[wire(required)]
    pub attributes: Option<BTreeMap<String, String>>,
    /// When this rule was created.
    pub created_at: Timestamp,
    /// Tagged ID (`user_`/`svac_`) of the actor that created this rule.
    #[wire(required)]
    pub created_by_actor_id: Option<String>,
    /// Optional free-text description.
    #[wire(required)]
    pub description: Option<String>,
    /// Tagged ID of the issuer whose tokens this rule accepts.
    pub issuer_id: String,
    /// Issuer's display name at read time.
    #[wire(required)]
    pub issuer_name: Option<String>,
    /// Conditions the verified JWT must satisfy for this rule to apply. All populated matcher fields
    /// must pass.
    #[wire(rename = "match", lazy)]
    pub rule_match: BetaFederationRuleMatch,
    /// Admin-chosen slug identifier.
    pub name: String,
    /// Space-separated OAuth scopes granted on the minted token.
    pub oauth_scope: String,
    /// What this rule targets. Check `type` before reading the other fields. Tokens minted via a rule
    /// whose target `type` is `service_account` act as that service account.
    #[wire(lazy)]
    pub target: BetaFederationRuleTarget,
    /// Lifetime in seconds of access tokens minted via this rule. Minted tokens are capped at `max(60, min(this value, 2 × remaining assertion validity))` seconds.
    pub token_lifetime_seconds: i64,
    /// When this rule was last updated.
    pub updated_at: Timestamp,
    /// Tagged ID (`user_`/`svac_`) of the actor that last updated this rule.
    #[wire(required)]
    pub updated_by_actor_id: Option<String>,
    /// Legacy single-workspace binding. Prefer `workspace_ids` and the `/federation_rules/{federation_rule_id}/workspaces`
    /// sub-resource for managing workspace enablement.
    #[wire(required)]
    pub workspace_id: Option<String>,
    /// Tagged IDs of the workspaces this rule is enabled for. May be empty for older rules that only
    /// carry the legacy `workspace_id` binding. Ignored at exchange time when `applies_to_all_workspaces`
    /// is true (the list may still be non-empty).
    pub workspace_ids: Vec<String>,
    pub(crate) rest: Rest,
}

impl BetaFederationRule {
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

/// Does the incoming JWT qualify?
///
/// All populated fields must pass; omitted fields are skipped. At least one of `subject_prefix` (other
/// than a wildcard-only value like `*`), `claims`, or `condition` is required; `audience` alone is not
/// sufficient, and neither is an `iss` entry in `claims` that equals the issuer's own `issuer_url`, which
/// narrows nothing.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaFederationRuleMatch {
    /// Exact match against the `aud` claim (any element if array). When omitted, the JWT's `aud` must
    /// still equal Anthropic's expected audience for the issuer; setting this field overrides that default.
    pub audience: Nullable<String>,
    /// Exact-match `{claim: value}` pairs against top-level claims. Only string-valued claims can be
    /// matched; use `condition` for non-string claims.
    pub claims: Nullable<BTreeMap<String, String>>,
    /// CEL expression over claims for logic the structural fields can't express. Must evaluate to a boolean
    /// and may reference only the `claims` variable; a constant-true expression (such as `true`) is
    /// rejected with 400\.
    pub condition: Nullable<String>,
    /// Match the verified JWT `sub` claim. Exact match unless the value ends with `*`, in which case
    /// it is a prefix match. Example: `repo:my-org/my-repo:ref:refs/heads/main`.
    pub subject_prefix: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaFederationRuleMatch {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Exact match against the `aud` claim (any element if array). When omitted, the JWT's `aud` must
    /// still equal Anthropic's expected audience for the issuer; setting this field overrides that default.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn audience(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.audience = value.into();
        self
    }

    /// Exact-match `{claim: value}` pairs against top-level claims. Only string-valued claims can be
    /// matched; use `condition` for non-string claims.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn claims(mut self, value: impl crate::IntoNullable<BTreeMap<String, String>>) -> Self {
        self.claims = value.into();
        self
    }

    /// CEL expression over claims for logic the structural fields can't express. Must evaluate to a boolean
    /// and may reference only the `claims` variable; a constant-true expression (such as `true`) is
    /// rejected with 400\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn condition(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.condition = value.into();
        self
    }

    /// Match the verified JWT `sub` claim. Exact match unless the value ends with `*`, in which case
    /// it is a prefix match. Example: `repo:my-org/my-repo:ref:refs/heads/main`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn subject_prefix(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.subject_prefix = value.into();
        self
    }
}

impl<T: Into<BetaFederationRuleMatch>> From<T> for Nullable<BetaFederationRuleMatch> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The `target` parameter of [`RuleCreateParams`].
///
/// Also the type of the [`BetaFederationRule::target`] field.
///
/// [`RuleCreateParams`]: crate::types::beta::organization::federation::rules::RuleCreateParams
/// [`BetaFederationRule::target`]: field@crate::types::beta::organization::federation::rules::BetaFederationRule::target
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaFederationRuleTarget {
    /// Bind to a fixed service account by ID.
    ///
    /// `"type": "service_account"`
    #[wire("service_account")]
    ServiceAccount(BetaServiceAccountTarget),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaFederationRuleTarget {
    /// Creates a value whose `type` field is `service_account`.
    ///
    /// Bind to a fixed service account by ID.
    #[must_use]
    pub fn service_account(service_account_id: impl Into<String>) -> Self {
        Self::ServiceAccount(BetaServiceAccountTarget::new(service_account_id))
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::ServiceAccount(_) => "service_account",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaServiceAccountTarget> for BetaFederationRuleTarget {
    #[inline]
    fn from(value: BetaServiceAccountTarget) -> Self {
        Self::ServiceAccount(value)
    }
}

impl TryFrom<serde_json::Value> for BetaFederationRuleTarget {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// Returned by [`Workspaces::add`].
///
/// Also the item type of pages returned by [`Workspaces::list`].
///
/// On the wire: a JSON object with `"type": "federation_rule_workspace"`.
///
/// [`Workspaces::add`]: crate::resources::beta::organization::federation::rules::workspaces::Workspaces::add
/// [`Workspaces::list`]: crate::resources::beta::organization::federation::rules::workspaces::Workspaces::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "federation_rule_workspace")]
#[non_exhaustive]
pub struct BetaFederationRuleWorkspace {
    /// When this workspace was enabled for the rule.
    pub created_at: Timestamp,
    /// Tagged ID (`user_...` or `svac_...`) of the actor that enabled this workspace for the rule, if known.
    #[wire(required)]
    pub created_by_actor_id: Option<String>,
    /// Tagged ID of the federation rule.
    pub federation_rule_id: String,
    /// Tagged ID of the workspace this rule is enabled for.
    pub workspace_id: String,
    /// Workspace display name. Populated when listing; null in the enable response.
    #[wire(required)]
    pub workspace_name: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaFederationRuleWorkspace {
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

/// Bind to a fixed service account by ID.
///
/// On the wire: a JSON object with `"type": "service_account"`.
#[derive(Clone, Object)]
#[wire(both, tag = "service_account")]
#[non_exhaustive]
pub struct BetaServiceAccountTarget {
    /// Tagged ID of the service account to mint tokens for.
    pub service_account_id: String,
    /// Service account's display name at read time. Ignored on writes.
    pub service_account_name: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaServiceAccountTarget {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(service_account_id: impl Into<String>) -> Self {
        Self {
            service_account_id: service_account_id.into(),
            service_account_name: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Service account's display name at read time. Ignored on writes.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn service_account_name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.service_account_name = value.into();
        self
    }
}

impl<T: Into<BetaServiceAccountTarget>> From<T> for Nullable<BetaServiceAccountTarget> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Parameters for [`Rules::create`](crate::resources::beta::organization::federation::rules::Rules::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct RuleCreateParams {
    /// Tagged ID of the federation issuer.
    pub issuer_id: String,
    /// Conditions the verified JWT must satisfy for this rule to apply. At least one of `subject_prefix`
    /// (other than a wildcard-only value like `*`), `claims`, or `condition` is required; `audience`
    /// alone is not sufficient, and neither is an `iss` entry in `claims` that equals the issuer's own `issuer_url`.
    #[wire(rename = "match")]
    pub rule_match: BetaFederationRuleMatch,
    /// Slug identifier (lowercase, digits, hyphens). Unique within the organization; a duplicate name
    /// returns 409\.
    pub name: String,
    /// Space-separated OAuth scopes. OAuth callers may only set `workspace:developer` or `workspace:inference`;
    /// other scopes (such as `org:admin`) require a Console session.
    pub oauth_scope: String,
    /// Identity that tokens minted via this rule act as. Currently always a `service_account` target.
    pub target: BetaFederationRuleTarget,
    /// When true, enable this rule for every workspace in the org (including workspaces created later).
    pub applies_to_all_workspaces: Option<bool>,
    /// CEL expressions `{name: expr}` extracting named values from claims. Not yet supported; any non-empty
    /// value is rejected with 400\.
    pub attributes: Nullable<BTreeMap<String, String>>,
    /// Optional free-text description.
    pub description: Nullable<String>,
    /// Lifetime in seconds for access tokens minted via this rule (60-86400). Defaults to 3600 (1h).
    /// Minted tokens are capped at `max(60, min(this value, 2 × remaining assertion validity))` seconds.
    pub token_lifetime_seconds: Option<i64>,
    /// Tagged ID of the workspace to enable this rule for. Required unless `applies_to_all_workspaces`
    /// is true. Additional workspaces can be added via the `/federation_rules/{federation_rule_id}/workspaces` sub-resource.
    pub workspace_id: Nullable<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl RuleCreateParams {
    /// Tagged ID of the federation issuer.
    #[must_use]
    pub fn issuer_id(mut self, value: impl Into<String>) -> Self {
        self.issuer_id = value.into();
        self.rest.reset(Self::SHAPE, "issuer_id");
        self
    }

    /// Conditions the verified JWT must satisfy for this rule to apply. At least one of `subject_prefix`
    /// (other than a wildcard-only value like `*`), `claims`, or `condition` is required; `audience`
    /// alone is not sufficient, and neither is an `iss` entry in `claims` that equals the issuer's own `issuer_url`.
    #[must_use]
    pub fn rule_match(mut self, value: impl Into<BetaFederationRuleMatch>) -> Self {
        self.rule_match = value.into();
        self.rest.reset(Self::SHAPE, "match");
        self
    }

    /// Slug identifier (lowercase, digits, hyphens). Unique within the organization; a duplicate name
    /// returns 409\.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self.rest.reset(Self::SHAPE, "name");
        self
    }

    /// Space-separated OAuth scopes. OAuth callers may only set `workspace:developer` or `workspace:inference`;
    /// other scopes (such as `org:admin`) require a Console session.
    #[must_use]
    pub fn oauth_scope(mut self, value: impl Into<String>) -> Self {
        self.oauth_scope = value.into();
        self.rest.reset(Self::SHAPE, "oauth_scope");
        self
    }

    /// Identity that tokens minted via this rule act as. Currently always a `service_account` target.
    #[must_use]
    pub fn target(mut self, value: impl Into<BetaFederationRuleTarget>) -> Self {
        self.target = value.into();
        self.rest.reset(Self::SHAPE, "target");
        self
    }

    /// When true, enable this rule for every workspace in the org (including workspaces created later).
    #[must_use]
    pub fn applies_to_all_workspaces(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.applies_to_all_workspaces = value.into_option();
        self
    }

    /// CEL expressions `{name: expr}` extracting named values from claims. Not yet supported; any non-empty
    /// value is rejected with 400\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn attributes(mut self, value: impl crate::IntoNullable<BTreeMap<String, String>>) -> Self {
        self.attributes = value.into();
        self
    }

    /// Optional free-text description.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }

    /// Lifetime in seconds for access tokens minted via this rule (60-86400). Defaults to 3600 (1h).
    /// Minted tokens are capped at `max(60, min(this value, 2 × remaining assertion validity))` seconds.
    #[must_use]
    pub fn token_lifetime_seconds(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.token_lifetime_seconds = value.into_option();
        self
    }

    /// Tagged ID of the workspace to enable this rule for. Required unless `applies_to_all_workspaces`
    /// is true. Additional workspaces can be added via the `/federation_rules/{federation_rule_id}/workspaces` sub-resource.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.workspace_id = value.into();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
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

/// A builder for [`RuleCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `issuer_id`
/// - `rule_match`
/// - `name`
/// - `oauth_scope`
/// - `target`
#[must_use]
pub struct RuleCreateParamsBuilder<_S>(RuleCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum issuer_id {}

    #[derive(Debug)]
    pub enum rule_match {}

    #[derive(Debug)]
    pub enum name {}

    #[derive(Debug)]
    pub enum oauth_scope {}

    #[derive(Debug)]
    pub enum target {}

    impl RuleCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](RuleCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> RuleCreateParamsBuilder<(
            Unset<issuer_id>,
            Unset<rule_match>,
            Unset<name>,
            Unset<oauth_scope>,
            Unset<target>,
        )> {
            let blank = Self {
                issuer_id: Wire::empty(),
                rule_match: Wire::empty(),
                name: Wire::empty(),
                oauth_scope: Wire::empty(),
                target: Wire::empty(),
                applies_to_all_workspaces: Wire::empty(),
                attributes: Wire::empty(),
                description: Wire::empty(),
                token_lifetime_seconds: Wire::empty(),
                workspace_id: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            RuleCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4, _S5> RuleCreateParamsBuilder<(_S1, _S2, _S3, _S4, _S5)> {
    /// Tagged ID of the federation issuer.
    #[inline]
    pub fn issuer_id(
        mut self,
        value: impl Into<String>,
    ) -> RuleCreateParamsBuilder<(Set, _S2, _S3, _S4, _S5)> {
        self.0 = self.0.issuer_id(value);
        RuleCreateParamsBuilder(self.0, PhantomData)
    }

    /// Conditions the verified JWT must satisfy for this rule to apply. At least one of `subject_prefix`
    /// (other than a wildcard-only value like `*`), `claims`, or `condition` is required; `audience`
    /// alone is not sufficient, and neither is an `iss` entry in `claims` that equals the issuer's own `issuer_url`.
    #[inline]
    pub fn rule_match(
        mut self,
        value: impl Into<BetaFederationRuleMatch>,
    ) -> RuleCreateParamsBuilder<(_S1, Set, _S3, _S4, _S5)> {
        self.0 = self.0.rule_match(value);
        RuleCreateParamsBuilder(self.0, PhantomData)
    }

    /// Slug identifier (lowercase, digits, hyphens). Unique within the organization; a duplicate name
    /// returns 409\.
    #[inline]
    pub fn name(
        mut self,
        value: impl Into<String>,
    ) -> RuleCreateParamsBuilder<(_S1, _S2, Set, _S4, _S5)> {
        self.0 = self.0.name(value);
        RuleCreateParamsBuilder(self.0, PhantomData)
    }

    /// Space-separated OAuth scopes. OAuth callers may only set `workspace:developer` or `workspace:inference`;
    /// other scopes (such as `org:admin`) require a Console session.
    #[inline]
    pub fn oauth_scope(
        mut self,
        value: impl Into<String>,
    ) -> RuleCreateParamsBuilder<(_S1, _S2, _S3, Set, _S5)> {
        self.0 = self.0.oauth_scope(value);
        RuleCreateParamsBuilder(self.0, PhantomData)
    }

    /// Identity that tokens minted via this rule act as. Currently always a `service_account` target.
    #[inline]
    pub fn target(
        mut self,
        value: impl Into<BetaFederationRuleTarget>,
    ) -> RuleCreateParamsBuilder<(_S1, _S2, _S3, _S4, Set)> {
        self.0 = self.0.target(value);
        RuleCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> RuleCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
        _S5: IsSet,
    {
        self.0
    }
}

impl<_S> RuleCreateParamsBuilder<_S> {
    /// When true, enable this rule for every workspace in the org (including workspaces created later).
    #[inline]
    pub fn applies_to_all_workspaces(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.0 = self.0.applies_to_all_workspaces(value);
        self
    }

    /// CEL expressions `{name: expr}` extracting named values from claims. Not yet supported; any non-empty
    /// value is rejected with 400\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn attributes(mut self, value: impl crate::IntoNullable<BTreeMap<String, String>>) -> Self {
        self.0 = self.0.attributes(value);
        self
    }

    /// Optional free-text description.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.description(value);
        self
    }

    /// Lifetime in seconds for access tokens minted via this rule (60-86400). Defaults to 3600 (1h).
    /// Minted tokens are capped at `max(60, min(this value, 2 × remaining assertion validity))` seconds.
    #[inline]
    pub fn token_lifetime_seconds(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.0 = self.0.token_lifetime_seconds(value);
        self
    }

    /// Tagged ID of the workspace to enable this rule for. Required unless `applies_to_all_workspaces`
    /// is true. Additional workspaces can be added via the `/federation_rules/{federation_rule_id}/workspaces` sub-resource.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@RuleCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`RuleCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for RuleCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for RuleCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("RuleCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Rules::retrieve`](crate::resources::beta::organization::federation::rules::Rules::retrieve).
///
/// `federation_rule_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RuleRetrieveParams {
    /// ID of the federation rule.
    pub federation_rule_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl RuleRetrieveParams {
    /// Creates the params from the required `federation_rule_id`.
    #[must_use]
    pub fn new(federation_rule_id: impl Into<String>) -> Self {
        Self {
            federation_rule_id: federation_rule_id.into(),
            betas: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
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

impl IntoParams<RuleRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<RuleRetrieveParams> {
        RuleRetrieveParams::new(self)
    }
}

impl IntoParams<RuleRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<RuleRetrieveParams> {
        RuleRetrieveParams::new(self)
    }
}

impl IntoParams<RuleRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<RuleRetrieveParams> {
        RuleRetrieveParams::new(self)
    }
}

/// Parameters for [`Rules::update`](crate::resources::beta::organization::federation::rules::Rules::update).
///
/// `federation_rule_id` is the only required value, so the method also accepts it alone: `update("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct RuleUpdateParams {
    /// ID of the federation rule to update.
    #[wire(beside)]
    pub federation_rule_id: String,
    /// When true, enables this rule for every workspace in the org (including workspaces created later).
    /// Setting `false` is rejected with 400 if no workspace would remain enabled; a rule with only a
    /// legacy `workspace_id` binding continues to mint.
    pub applies_to_all_workspaces: Nullable<bool>,
    /// Replaces the CEL expressions `{name: expr}` extracting named values from claims. Send null to
    /// clear them. Not yet supported; any non-empty value is rejected with 400\.
    pub attributes: Nullable<BTreeMap<String, String>>,
    /// Replaces the description. Omit to leave unchanged; send `null` to clear (the field is stored as
    /// an empty string).
    pub description: Nullable<String>,
    /// Replaces the entire match object. All populated matcher fields must pass.
    #[wire(rename = "match")]
    pub rule_match: Nullable<BetaFederationRuleMatch>,
    /// Replaces the slug identifier (lowercase, digits, hyphens). Unique within the organization; a
    /// duplicate name returns 409\.
    pub name: Nullable<String>,
    /// Replaces the space-separated OAuth scopes granted on minted tokens. OAuth callers may only set
    /// `workspace:developer` or `workspace:inference`; other scopes (such as `org:admin`) require a
    /// Console session.
    pub oauth_scope: Nullable<String>,
    /// Replaces the entire target object. Currently always a `service_account` target.
    pub target: Nullable<BetaServiceAccountTarget>,
    /// Replaces the lifetime in seconds for access tokens minted via this rule (60-86400). Minted tokens
    /// are capped at `max(60, min(this value, 2 × remaining assertion validity))` seconds.
    pub token_lifetime_seconds: Nullable<i64>,
    /// Replaces the existing single workspace enablement (the previous one is removed). Rejected with
    /// 400 if the rule is enabled for more than one workspace; use the `/federation_rules/{federation_rule_id}/workspaces`
    /// sub-resource instead.
    pub workspace_id: Nullable<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl RuleUpdateParams {
    /// Creates the params from the required `federation_rule_id`.
    #[must_use]
    pub fn new(federation_rule_id: impl Into<String>) -> Self {
        Self {
            federation_rule_id: federation_rule_id.into(),
            applies_to_all_workspaces: Nullable::Unset,
            attributes: Nullable::Unset,
            description: Nullable::Unset,
            rule_match: Nullable::Unset,
            name: Nullable::Unset,
            oauth_scope: Nullable::Unset,
            target: Nullable::Unset,
            token_lifetime_seconds: Nullable::Unset,
            workspace_id: Nullable::Unset,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// When true, enables this rule for every workspace in the org (including workspaces created later).
    /// Setting `false` is rejected with 400 if no workspace would remain enabled; a rule with only a
    /// legacy `workspace_id` binding continues to mint.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn applies_to_all_workspaces(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.applies_to_all_workspaces = value.into();
        self
    }

    /// Replaces the CEL expressions `{name: expr}` extracting named values from claims. Send null to
    /// clear them. Not yet supported; any non-empty value is rejected with 400\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn attributes(mut self, value: impl crate::IntoNullable<BTreeMap<String, String>>) -> Self {
        self.attributes = value.into();
        self
    }

    /// Replaces the description. Omit to leave unchanged; send `null` to clear (the field is stored as
    /// an empty string).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }

    /// Replaces the entire match object. All populated matcher fields must pass.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn rule_match(mut self, value: impl crate::IntoNullable<BetaFederationRuleMatch>) -> Self {
        self.rule_match = value.into();
        self
    }

    /// Replaces the slug identifier (lowercase, digits, hyphens). Unique within the organization; a
    /// duplicate name returns 409\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.name = value.into();
        self
    }

    /// Replaces the space-separated OAuth scopes granted on minted tokens. OAuth callers may only set
    /// `workspace:developer` or `workspace:inference`; other scopes (such as `org:admin`) require a
    /// Console session.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn oauth_scope(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.oauth_scope = value.into();
        self
    }

    /// Replaces the entire target object. Currently always a `service_account` target.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn target(mut self, value: impl crate::IntoNullable<BetaServiceAccountTarget>) -> Self {
        self.target = value.into();
        self
    }

    /// Replaces the lifetime in seconds for access tokens minted via this rule (60-86400). Minted tokens
    /// are capped at `max(60, min(this value, 2 × remaining assertion validity))` seconds.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn token_lifetime_seconds(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.token_lifetime_seconds = value.into();
        self
    }

    /// Replaces the existing single workspace enablement (the previous one is removed). Rejected with
    /// 400 if the rule is enabled for more than one workspace; use the `/federation_rules/{federation_rule_id}/workspaces`
    /// sub-resource instead.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.workspace_id = value.into();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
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

impl IntoParams<RuleUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<RuleUpdateParams> {
        RuleUpdateParams::new(self)
    }
}

impl IntoParams<RuleUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<RuleUpdateParams> {
        RuleUpdateParams::new(self)
    }
}

impl IntoParams<RuleUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<RuleUpdateParams> {
        RuleUpdateParams::new(self)
    }
}

/// Parameters for [`Rules::list`](crate::resources::beta::organization::federation::rules::Rules::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct RuleListParams {
    /// Include archived resources. Defaults to false.
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// Filter to rules referencing this federation issuer.
    ///
    /// Sent as the `issuer_id` query parameter.
    pub issuer_id: Option<String>,
    /// Number of results per page.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Opaque cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl RuleListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Include archived resources. Defaults to false.
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// Filter to rules referencing this federation issuer.
    #[must_use]
    pub fn issuer_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.issuer_id = value.into_option();
        self
    }

    /// Number of results per page.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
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

/// Parameters for [`Rules::archive`](crate::resources::beta::organization::federation::rules::Rules::archive).
///
/// `federation_rule_id` is the only required value, so the method also accepts it alone: `archive("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RuleArchiveParams {
    /// ID of the federation rule to archive.
    pub federation_rule_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl RuleArchiveParams {
    /// Creates the params from the required `federation_rule_id`.
    #[must_use]
    pub fn new(federation_rule_id: impl Into<String>) -> Self {
        Self {
            federation_rule_id: federation_rule_id.into(),
            betas: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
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

impl IntoParams<RuleArchiveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<RuleArchiveParams> {
        RuleArchiveParams::new(self)
    }
}

impl IntoParams<RuleArchiveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<RuleArchiveParams> {
        RuleArchiveParams::new(self)
    }
}

impl IntoParams<RuleArchiveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<RuleArchiveParams> {
        RuleArchiveParams::new(self)
    }
}

impl RuleCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.federation.rules.create",
                    "/v1/organizations/federation_rules",
                )
                .created_id("anthropic.organization.federation_rule.id", "id")
            },
            http::Method::POST,
            "/v1/organizations/federation_rules",
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self)
    }
}

impl RuleRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/federation_rules/{}",
            crate::dispatch::path_segment("federation_rule_id", &self.federation_rule_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.federation.rules.retrieve",
                    "/v1/organizations/federation_rules/{federation_rule_id}",
                )
                .path_ids(&["anthropic.organization.federation_rule.id"])
            },
            http::Method::GET,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
    }
}

impl RuleUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/federation_rules/{}",
            crate::dispatch::path_segment("federation_rule_id", &self.federation_rule_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.federation.rules.update",
                    "/v1/organizations/federation_rules/{federation_rule_id}",
                )
                .path_ids(&["anthropic.organization.federation_rule.id"])
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl RuleListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.federation.rules.list",
                    "/v1/organizations/federation_rules",
                )
                .query(&["include_archived", "issuer_id", "limit", "page"])
            },
            http::Method::GET,
            "/v1/organizations/federation_rules",
        )
        .query("include_archived", &self.include_archived)
        .query("issuer_id", &self.issuer_id)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
    }
}

impl RuleArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/federation_rules/{}/archive",
            crate::dispatch::path_segment("federation_rule_id", &self.federation_rule_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.federation.rules.archive",
                    "/v1/organizations/federation_rules/{federation_rule_id}/archive",
                )
                .path_ids(&["anthropic.organization.federation_rule.id"])
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
    }
}
