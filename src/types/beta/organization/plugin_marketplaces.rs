// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownValue,
        beta::{
            AnthropicBeta,
            organization::plugins::{
                BetaPluginInstallationPreference, BetaPluginOwner, BetaPluginOwnerType,
            },
        },
    },
    wire::{Rest, Wire},
};

/// Returned by [`PluginMarketplaces::retrieve`] and [`PluginMarketplaces::update`].
///
/// Also the item type of pages returned by [`PluginMarketplaces::list`].
///
/// On the wire: a JSON object with `"type": "plugin_marketplace"`.
///
/// [`PluginMarketplaces::retrieve`]: crate::resources::beta::organization::plugin_marketplaces::PluginMarketplaces::retrieve
/// [`PluginMarketplaces::update`]: crate::resources::beta::organization::plugin_marketplaces::PluginMarketplaces::update
/// [`PluginMarketplaces::list`]: crate::resources::beta::organization::plugin_marketplaces::PluginMarketplaces::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "plugin_marketplace")]
#[non_exhaustive]
pub struct BetaPluginMarketplace {
    /// The plugin marketplace's ID, prefixed `marketplace_`.
    pub id: String,
    /// RFC 3339\.
    pub created_at: Timestamp,
    /// Organization plugin marketplace: the organization-wide setting every Plugin in it with no setting
    /// of its own gets. Null for a member's personal plugin marketplace. One of `required`, `auto_install`,
    /// `available`, `not_available`; a value this API does not yet name is returned as stored.
    #[wire(required)]
    pub default_installation_preference: Option<BetaPluginInstallationPreference>,
    /// RFC 3339\. When the most recent synchronization attempt to finish did so, whatever its outcome;
    /// for a repository plugin marketplace no synchronization has run on yet, when it was created. Null
    /// for a plugin marketplace that is not synchronized from a repository.
    #[wire(required)]
    pub last_sync_ended_at: Option<Timestamp>,
    /// The commit the last synchronization attempt that reached the repository read, whether or not
    /// its content was then accepted (see `sync_status`); an attempt that ends `failed_auth` or `failed_transient`
    /// leaves it unchanged. Null until an attempt has first read the repository, and for a plugin marketplace
    /// that is not synchronized from a repository.
    #[wire(required)]
    pub last_sync_read_sha: Option<String>,
    /// Fixed for the plugin marketplace's lifetime.
    pub name: String,
    /// The organization, or the member whose personal plugin marketplace it is.
    #[wire(lazy)]
    pub owner: BetaPluginOwner,
    /// Where the plugin marketplace's Plugins come from: `manual` when they are uploaded; `github`, `gitlab`
    /// or `public_git` when they are synchronized from the Git repository the owner connected, into
    /// which nothing can be uploaded; `directory` is Anthropic's own catalog, which this API does not
    /// list. A value this API does not yet name is returned as stored.
    pub source: BetaPluginMarketplaceSource,
    /// Outcome of the plugin marketplace's most recent synchronization: one of `success`, `in_progress`,
    /// `failed_content`, `failed_transient`, `failed_auth`, `failed_limits`; a value this API does not
    /// yet name is returned as stored. Null until a synchronization is first attempted — so always for
    /// a `manual` plugin marketplace.
    #[wire(required)]
    pub sync_status: Option<BetaPluginMarketplaceSyncStatus>,
    pub(crate) rest: Rest,
}

impl BetaPluginMarketplace {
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

/// Outcome of the plugin marketplace's most recent synchronization: one of `success`, `in_progress`,
/// `failed_content`, `failed_transient`, `failed_auth`, `failed_limits`; a value this API does not yet
/// name is returned as stored. Null until a synchronization is first attempted — so always for a `manual`
/// plugin marketplace.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaPluginMarketplaceSyncStatus {
    /// Wire value: `failed_auth`.
    FailedAuth,
    /// Wire value: `failed_content`.
    FailedContent,
    /// Wire value: `failed_limits`.
    FailedLimits,
    /// Wire value: `failed_transient`.
    FailedTransient,
    /// Wire value: `in_progress`.
    InProgress,
    /// Wire value: `success`.
    Success,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaPluginMarketplaceSyncStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::FailedAuth => "failed_auth",
            Self::FailedContent => "failed_content",
            Self::FailedLimits => "failed_limits",
            Self::FailedTransient => "failed_transient",
            Self::InProgress => "in_progress",
            Self::Success => "success",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "failed_auth",
            "failed_content",
            "failed_limits",
            "failed_transient",
            "in_progress",
            "success",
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
            "failed_auth" => Some(Self::FailedAuth),
            "failed_content" => Some(Self::FailedContent),
            "failed_limits" => Some(Self::FailedLimits),
            "failed_transient" => Some(Self::FailedTransient),
            "in_progress" => Some(Self::InProgress),
            "success" => Some(Self::Success),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaPluginMarketplaceSyncStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaPluginMarketplaceSyncStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaPluginMarketplaceSyncStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaPluginMarketplaceSyncStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaPluginMarketplaceSyncStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaPluginMarketplaceSyncStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The `source` parameter of [`PluginMarketplaceListParams`].
///
/// Also the type of the [`BetaPluginMarketplace::source`] field.
///
/// [`PluginMarketplaceListParams`]: crate::types::beta::organization::plugin_marketplaces::PluginMarketplaceListParams
/// [`BetaPluginMarketplace::source`]: field@crate::types::beta::organization::plugin_marketplaces::BetaPluginMarketplace::source
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaPluginMarketplaceSource {
    /// Wire value: `directory`.
    Directory,
    /// Wire value: `github`.
    GitHub,
    /// Wire value: `gitlab`.
    GitLab,
    /// Wire value: `manual`.
    Manual,
    /// Wire value: `public_git`.
    PublicGit,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaPluginMarketplaceSource {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Directory => "directory",
            Self::GitHub => "github",
            Self::GitLab => "gitlab",
            Self::Manual => "manual",
            Self::PublicGit => "public_git",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["directory", "github", "gitlab", "manual", "public_git"]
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
            "directory" => Some(Self::Directory),
            "github" => Some(Self::GitHub),
            "gitlab" => Some(Self::GitLab),
            "manual" => Some(Self::Manual),
            "public_git" => Some(Self::PublicGit),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaPluginMarketplaceSource {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaPluginMarketplaceSource {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaPluginMarketplaceSource {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaPluginMarketplaceSource {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaPluginMarketplaceSource {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaPluginMarketplaceSource {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaPluginMarketplaceSource);

/// The element type of the [`BetaPluginMarketplaceValidationReport::plugin_errors`] field.
///
/// [`BetaPluginMarketplaceValidationReport::plugin_errors`]: field@crate::types::beta::organization::plugin_marketplaces::BetaPluginMarketplaceValidationReport::plugin_errors
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaPluginMarketplaceValidationPluginErrorObject {
    /// Why the plugin would be skipped by a synchronization.
    pub error: String,
    /// A stable identifier for the reason — the value to branch on. For these codes, try the same request
    /// again later: `marketplace_host_rate_limited`, `marketplace_host_server_error`, `marketplace_host_timeout`,
    /// `marketplace_host_unreachable`, `marketplace_repo_access_denied`, `marketplace_sync_transient_fetch_budget_exhausted`.
    /// Any other code usually means something to fix, which `error` describes. More codes may be added.
    pub error_code: String,
    /// The plugin's name, as its entry in marketplace.json declares it.
    pub name: String,
    pub(crate) rest: Rest,
}

/// The element type of the [`BetaPluginMarketplaceValidationPluginWarnings::warnings`] field.
///
/// [`BetaPluginMarketplaceValidationPluginWarnings::warnings`]: field@crate::types::beta::organization::plugin_marketplaces::BetaPluginMarketplaceValidationPluginWarnings::warnings
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaPluginMarketplaceValidationPluginWarning {
    /// A stable identifier for the kind of warning. `message` says what to do, if anything. More codes
    /// may be added.
    pub error_code: String,
    /// What the warning is about, such as what would be left out and why.
    pub message: String,
    pub(crate) rest: Rest,
}

/// The element type of the [`BetaPluginMarketplaceValidationReport::plugin_warnings`] field.
///
/// [`BetaPluginMarketplaceValidationReport::plugin_warnings`]: field@crate::types::beta::organization::plugin_marketplaces::BetaPluginMarketplaceValidationReport::plugin_warnings
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaPluginMarketplaceValidationPluginWarnings {
    /// The plugin's name, as its entry in marketplace.json declares it.
    pub name: String,
    /// The plugin's warnings.
    #[wire(lazy)]
    pub warnings: Vec<BetaPluginMarketplaceValidationPluginWarning>,
    pub(crate) rest: Rest,
}

/// The outcome of validating plugin marketplace content: a report, not a stored object, so nothing in
/// it can be retrieved afterwards.
///
/// On the wire: a JSON object with `"type": "plugin_marketplace_validation_report"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "plugin_marketplace_validation_report")]
#[non_exhaustive]
pub struct BetaPluginMarketplaceValidationReport {
    /// The full SHA of the commit that was validated: for a repository, the commit that was read; for
    /// an uploaded archive, the commit recorded in the archive's comment (as a Git host's download writes
    /// it; not verified), else null.
    #[wire(required)]
    pub commit_sha: Option<String>,
    /// Set when nothing could be validated: the repository or archive could not be read, or marketplace.json
    /// is missing, malformed or over a limit. Null otherwise.
    #[wire(required)]
    pub manifest_error: Option<String>,
    /// A stable identifier for `manifest_error`; null when that is. For these codes, try the same request
    /// again later: `marketplace_host_rate_limited`, `marketplace_host_server_error`, `marketplace_host_timeout`,
    /// `marketplace_host_unreachable`, `marketplace_repo_access_denied`, `marketplace_validate_deadline_exceeded`,
    /// `marketplace_validate_network_error`. Any other code usually means something to fix, which `manifest_error`
    /// describes. More codes may be added. `marketplace_validate_deadline_exceeded` can recur when plugin
    /// sources outside the marketplace are too many or too large.
    #[wire(required)]
    pub manifest_error_code: Option<String>,
    /// One entry per plugin a synchronization would skip entirely, keyed by the plugin's name in marketplace.json.
    #[wire(lazy)]
    pub plugin_errors: Vec<BetaPluginMarketplaceValidationPluginErrorObject>,
    /// One entry per plugin that has warnings, keyed by the plugin's name in marketplace.json.
    #[wire(lazy)]
    pub plugin_warnings: Vec<BetaPluginMarketplaceValidationPluginWarnings>,
    /// For a repository, the branch that was read by name: the one requested, or else the branch a synchronization
    /// of this repository is set to read. Null when no branch is named or set and the repository's default
    /// branch was read, for a request by commit SHA, and for an uploaded archive.
    #[wire(rename = "ref", required)]
    pub git_ref: Option<String>,
    /// How many plugins marketplace.json declares; 0 when it could not be read.
    pub total_plugin_count: i64,
    /// True when marketplace.json is well-formed and no plugin would be skipped; warnings never make
    /// it false.
    pub valid: bool,
    pub(crate) rest: Rest,
}

impl BetaPluginMarketplaceValidationReport {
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

/// Parameters for [`PluginMarketplaces::retrieve`](crate::resources::beta::organization::plugin_marketplaces::PluginMarketplaces::retrieve).
///
/// `marketplace_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PluginMarketplaceRetrieveParams {
    /// ID of the plugin marketplace (prefixed `marketplace_`).
    pub marketplace_id: String,
    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    ///
    /// Sent as the `organization_id` query parameter.
    pub organization_id: Option<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl PluginMarketplaceRetrieveParams {
    /// Creates the params from the required `marketplace_id`.
    #[must_use]
    pub fn new(marketplace_id: impl Into<String>) -> Self {
        Self {
            marketplace_id: marketplace_id.into(),
            organization_id: None,
            betas: None,
        }
    }

    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    #[must_use]
    pub fn organization_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.organization_id = value.into_option();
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

impl IntoParams<PluginMarketplaceRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<PluginMarketplaceRetrieveParams> {
        PluginMarketplaceRetrieveParams::new(self)
    }
}

impl IntoParams<PluginMarketplaceRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<PluginMarketplaceRetrieveParams> {
        PluginMarketplaceRetrieveParams::new(self)
    }
}

impl IntoParams<PluginMarketplaceRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<PluginMarketplaceRetrieveParams> {
        PluginMarketplaceRetrieveParams::new(self)
    }
}

/// Parameters for [`PluginMarketplaces::update`](crate::resources::beta::organization::plugin_marketplaces::PluginMarketplaces::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct PluginMarketplaceUpdateParams {
    /// ID of the plugin marketplace (prefixed `marketplace_`).
    #[wire(beside)]
    pub marketplace_id: String,
    /// The organization-wide installation setting every Plugin in the marketplace without one of its
    /// own gets: one of `required`, `auto_install`, `available`, `not_available`. Once set it can be
    /// changed but not removed.
    pub default_installation_preference: BetaPluginInstallationPreference,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl PluginMarketplaceUpdateParams {
    /// The organization-wide installation setting every Plugin in the marketplace without one of its
    /// own gets: one of `required`, `auto_install`, `available`, `not_available`. Once set it can be
    /// changed but not removed.
    #[must_use]
    pub fn default_installation_preference(
        mut self,
        value: impl Into<BetaPluginInstallationPreference>,
    ) -> Self {
        self.default_installation_preference = value.into();
        self.rest
            .reset(Self::SHAPE, "default_installation_preference");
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

/// A builder for [`PluginMarketplaceUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `marketplace_id`
/// - `default_installation_preference`
#[must_use]
pub struct PluginMarketplaceUpdateParamsBuilder<_S>(
    PluginMarketplaceUpdateParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum marketplace_id {}

    #[derive(Debug)]
    pub enum default_installation_preference {}

    impl PluginMarketplaceUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](PluginMarketplaceUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> PluginMarketplaceUpdateParamsBuilder<(
            Unset<marketplace_id>,
            Unset<default_installation_preference>,
        )> {
            let blank = Self {
                marketplace_id: Wire::empty(),
                default_installation_preference: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            PluginMarketplaceUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> PluginMarketplaceUpdateParamsBuilder<(_S1, _S2)> {
    /// Sets [`marketplace_id`](field@PluginMarketplaceUpdateParams::marketplace_id).
    #[inline]
    pub fn marketplace_id(
        mut self,
        value: impl Into<String>,
    ) -> PluginMarketplaceUpdateParamsBuilder<(Set, _S2)> {
        self.0.marketplace_id = value.into();
        PluginMarketplaceUpdateParamsBuilder(self.0, PhantomData)
    }

    /// The organization-wide installation setting every Plugin in the marketplace without one of its
    /// own gets: one of `required`, `auto_install`, `available`, `not_available`. Once set it can be
    /// changed but not removed.
    #[inline]
    pub fn default_installation_preference(
        mut self,
        value: impl Into<BetaPluginInstallationPreference>,
    ) -> PluginMarketplaceUpdateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.default_installation_preference(value);
        PluginMarketplaceUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> PluginMarketplaceUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> PluginMarketplaceUpdateParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@PluginMarketplaceUpdateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`PluginMarketplaceUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for PluginMarketplaceUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for PluginMarketplaceUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("PluginMarketplaceUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`PluginMarketplaces::list`](crate::resources::beta::organization::plugin_marketplaces::PluginMarketplaces::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct PluginMarketplaceListParams {
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `1000`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    ///
    /// Sent as the `organization_id` query parameter.
    pub organization_id: Option<String>,
    /// `organization` for the organization's plugin marketplaces, `user` for members' personal plugin marketplaces.
    ///
    /// Sent as the `owner_type` query parameter.
    pub owner_type: Option<BetaPluginOwnerType>,
    /// Optionally set to the `next_page` token from the previous response.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Only plugin marketplaces with this `source`: `manual` for those whose Plugins are uploaded; `github`,
    /// `gitlab` or `public_git` for those synchronized from a Git repository. `directory` (Anthropic's
    /// catalog) is never listed here.
    ///
    /// Sent as the `source` query parameter.
    pub source: Option<BetaPluginMarketplaceSource>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl PluginMarketplaceListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of items to return per page.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    #[must_use]
    pub fn organization_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.organization_id = value.into_option();
        self
    }

    /// `organization` for the organization's plugin marketplaces, `user` for members' personal plugin marketplaces.
    #[must_use]
    pub fn owner_type(mut self, value: impl crate::IntoOption<BetaPluginOwnerType>) -> Self {
        self.owner_type = value.into_option();
        self
    }

    /// Optionally set to the `next_page` token from the previous response.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Only plugin marketplaces with this `source`: `manual` for those whose Plugins are uploaded; `github`,
    /// `gitlab` or `public_git` for those synchronized from a Git repository. `directory` (Anthropic's
    /// catalog) is never listed here.
    #[must_use]
    pub fn source(mut self, value: impl crate::IntoOption<BetaPluginMarketplaceSource>) -> Self {
        self.source = value.into_option();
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

/// Parameters for [`PluginMarketplaces::validate_archive`](crate::resources::beta::organization::plugin_marketplaces::PluginMarketplaces::validate_archive).
///
/// Contains an [`Upload`](crate::Upload), which may own a stream, so this struct implements neither `Clone`
/// nor `PartialEq`. Build a new value for each call.
///
/// `archive` is the only required value, so the method also accepts it alone: `validate_archive(archive)`.
/// Use this struct to set optional parameters.
#[derive(Object)]
#[wire(upload)]
#[non_exhaustive]
pub struct PluginMarketplaceValidateArchiveParams {
    /// A .zip of the marketplace directory (its contents at the root, or wrapped in one folder as a
    /// Git host's download produces), sent as a file part with a filename; DEFLATE- or STORE-compressed,
    /// at most 32 MB. A part sent without a filename, a second archive part, or any other form field
    /// is a 400; a larger archive is a 413\.
    #[wire(beside)]
    pub archive: crate::Upload,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl PluginMarketplaceValidateArchiveParams {
    /// Creates the params from the required `archive`.
    #[must_use]
    pub fn new(archive: impl Into<crate::Upload>) -> Self {
        Self {
            archive: archive.into(),
            betas: None,
            rest: Rest::NONE,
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

    /// Builds the `multipart/form-data` body: the fields as text
    /// parts, then each upload as a file part.
    #[inline]
    pub(crate) fn into_form(self) -> crate::multipart::Form {
        let mut form = crate::multipart::Form::new();
        form.fields(crate::wire::view_of(&self));
        form.file("archive", self.archive);
        form
    }
}

impl From<crate::Upload> for PluginMarketplaceValidateArchiveParams {
    #[inline]
    fn from(archive: crate::Upload) -> Self {
        Self::new(archive)
    }
}

impl From<Vec<u8>> for PluginMarketplaceValidateArchiveParams {
    #[inline]
    fn from(archive: Vec<u8>) -> Self {
        Self::new(archive)
    }
}

impl From<bytes::Bytes> for PluginMarketplaceValidateArchiveParams {
    #[inline]
    fn from(archive: bytes::Bytes) -> Self {
        Self::new(archive)
    }
}

impl From<crate::streaming::ByteStream> for PluginMarketplaceValidateArchiveParams {
    #[inline]
    fn from(archive: crate::streaming::ByteStream) -> Self {
        Self::new(archive)
    }
}

/// Parameters for [`PluginMarketplaces::validate_repository`](crate::resources::beta::organization::plugin_marketplaces::PluginMarketplaces::validate_repository).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct PluginMarketplaceValidateRepositoryParams {
    /// The `https://` URL of a public repository on github.com that holds the marketplace. A URL longer
    /// than 2,048 characters, on any other host or scheme, with a port other than 443 or 80, with credentials
    /// in it, or that does not name exactly `owner/repo` (a trailing `.git` or `/` is accepted) is a
    /// 400\. A private or missing repository is reported in the response, not refused.
    pub repository_url: String,
    /// The branch to validate the tip of, or the full 40-character SHA of the commit to validate. When
    /// omitted, the branch a synchronization would read (usually the repository's default branch); if
    /// that is not the default branch, the report's `ref` says which branch was read. An empty string,
    /// a value longer than 255 characters, or one that contains `..` or a character other than ASCII
    /// letters, digits, `.`, `_`, `-`, `+`, and `/`, is a 400\. Any other value that is not a 40-character
    /// SHA is read as a branch name; if the repository has no such branch, the response is a report with
    /// `valid: false`, not a 400\.
    #[wire(rename = "ref")]
    pub git_ref: Nullable<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl PluginMarketplaceValidateRepositoryParams {
    /// Creates the params from the required `repository_url`.
    #[must_use]
    pub fn new(repository_url: impl Into<String>) -> Self {
        Self {
            repository_url: repository_url.into(),
            git_ref: Nullable::Unset,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// The `https://` URL of a public repository on github.com that holds the marketplace. A URL longer
    /// than 2,048 characters, on any other host or scheme, with a port other than 443 or 80, with credentials
    /// in it, or that does not name exactly `owner/repo` (a trailing `.git` or `/` is accepted) is a
    /// 400\. A private or missing repository is reported in the response, not refused.
    #[must_use]
    pub fn repository_url(mut self, value: impl Into<String>) -> Self {
        self.repository_url = value.into();
        self.rest.reset(Self::SHAPE, "repository_url");
        self
    }

    /// The branch to validate the tip of, or the full 40-character SHA of the commit to validate. When
    /// omitted, the branch a synchronization would read (usually the repository's default branch); if
    /// that is not the default branch, the report's `ref` says which branch was read. An empty string,
    /// a value longer than 255 characters, or one that contains `..` or a character other than ASCII
    /// letters, digits, `.`, `_`, `-`, `+`, and `/`, is a 400\. Any other value that is not a 40-character
    /// SHA is read as a branch name; if the repository has no such branch, the response is a report with
    /// `valid: false`, not a 400\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn git_ref(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.git_ref = value.into();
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

impl PluginMarketplaceRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/plugin_marketplaces/{}",
            crate::dispatch::path_segment("marketplace_id", &self.marketplace_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugin_marketplaces.retrieve",
                    "/v1/organizations/plugin_marketplaces/{marketplace_id}",
                )
                .query(&["organization_id"])
                .path_ids(&["anthropic.organization.plugin_marketplace.id"])
            },
            http::Method::GET,
            path,
        )
        .query("organization_id", &self.organization_id)
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
    }
}

impl PluginMarketplaceUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/plugin_marketplaces/{}",
            crate::dispatch::path_segment("marketplace_id", &self.marketplace_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugin_marketplaces.update",
                    "/v1/organizations/plugin_marketplaces/{marketplace_id}",
                )
                .path_ids(&["anthropic.organization.plugin_marketplace.id"])
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl PluginMarketplaceListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugin_marketplaces.list",
                    "/v1/organizations/plugin_marketplaces",
                )
                .query(&[
                    "limit",
                    "organization_id",
                    "owner_type",
                    "page",
                    "source",
                ])
            },
            http::Method::GET,
            "/v1/organizations/plugin_marketplaces",
        )
        .query("limit", &self.limit)
        .query("organization_id", &self.organization_id)
        .query("owner_type", &self.owner_type)
        .query("page", &self.page)
        .query("source", &self.source)
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
    }
}

impl PluginMarketplaceValidateArchiveParams {
    #[inline]
    pub(crate) fn into_request(self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugin_marketplaces.validate_archive",
                    "/v1/organizations/plugin_marketplaces/validate_archive",
                )
            },
            http::Method::POST,
            "/v1/organizations/plugin_marketplaces/validate_archive",
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
        .form(self.into_form())
    }
}

impl PluginMarketplaceValidateRepositoryParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugin_marketplaces.validate_repository",
                    "/v1/organizations/plugin_marketplaces/validate_repository",
                )
            },
            http::Method::POST,
            "/v1/organizations/plugin_marketplaces/validate_repository",
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
        .json(self)
    }
}
