// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::{Object, StringEnum};

use crate::{
    IntoParams, Nullable, Timestamp,
    dispatch::RequestParts,
    types::{
        UnknownValue,
        beta::{AnthropicBeta, organization::workspaces::BetaWorkspaceRole},
    },
    wire::Rest,
};

/// Params and responses of `client.beta().organization().service_accounts().workspaces()`.
///
/// - [`list`](crate::resources::beta::organization::service_accounts::workspaces::Workspaces::list) takes [`WorkspaceListParams`](crate::types::beta::organization::service_accounts::workspaces::WorkspaceListParams) and returns pages of [`BetaServiceAccountWorkspaceMember`](crate::types::beta::organization::service_accounts::BetaServiceAccountWorkspaceMember).
/// - [`add`](crate::resources::beta::organization::service_accounts::workspaces::Workspaces::add) takes [`WorkspaceAddParams`](crate::types::beta::organization::service_accounts::workspaces::WorkspaceAddParams) and returns [`BetaServiceAccountWorkspaceMember`](crate::types::beta::organization::service_accounts::BetaServiceAccountWorkspaceMember).
/// - [`remove`](crate::resources::beta::organization::service_accounts::workspaces::Workspaces::remove) takes [`WorkspaceRemoveParams`](crate::types::beta::organization::service_accounts::workspaces::WorkspaceRemoveParams) and returns [`WorkspaceRemoveResponse`](crate::types::beta::organization::service_accounts::workspaces::WorkspaceRemoveResponse).
pub mod workspaces;

/// Named non-human identity within the caller's organization.
///
/// A service account is a pure identity: name \+ org. Authorization lives on whatever references it
/// (federation rules).
///
/// On the wire: a JSON object with `"type": "service_account"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "service_account")]
#[non_exhaustive]
pub struct BetaServiceAccount {
    /// Tagged ID of the service account.
    pub id: String,
    /// If set, this service account is archived.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// Tagged ID (`user_`/`svac_`) of the actor that archived this service account.
    #[wire(required)]
    pub archived_by_actor_id: Option<String>,
    /// When this service account was created.
    pub created_at: Timestamp,
    /// Tagged ID (`user_`/`svac_`) of the actor that created this service account.
    #[wire(required)]
    pub created_by_actor_id: Option<String>,
    /// Optional free-text description.
    #[wire(required)]
    pub description: Option<String>,
    /// Admin-chosen slug identifier.
    pub name: String,
    /// Org-level role. A token with `org:admin` scope can do only what the service account's roles allow.
    /// Rules granting `org:admin` are managed in the Console.
    pub organization_role: BetaServiceAccountOrganizationRole,
    /// When this service account was last updated.
    pub updated_at: Timestamp,
    /// Tagged ID (`user_`/`svac_`) of the actor that last updated this service account.
    #[wire(required)]
    pub updated_by_actor_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaServiceAccount {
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

/// Org-level role. A token with `org:admin` scope can do only what the service account's roles allow.
/// Rules granting `org:admin` are managed in the Console.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaServiceAccountOrganizationRole {
    /// Wire value: `admin`.
    Admin,
    /// Wire value: `developer`.
    Developer,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaServiceAccountOrganizationRole {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Admin => "admin",
            Self::Developer => "developer",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["admin", "developer"]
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
            "admin" => Some(Self::Admin),
            "developer" => Some(Self::Developer),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaServiceAccountOrganizationRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaServiceAccountOrganizationRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaServiceAccountOrganizationRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaServiceAccountOrganizationRole {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaServiceAccountOrganizationRole {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaServiceAccountOrganizationRole {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Returned by [`Workspaces::add`], [`ServiceAccounts::retrieve`], and 2 other methods.
///
/// Also the item type of pages returned by [`Workspaces::list`] and [`ServiceAccounts::list`].
///
/// On the wire: a JSON object with `"type": "service_account_workspace_member"`.
///
/// [`Workspaces::add`]: crate::resources::beta::organization::service_accounts::workspaces::Workspaces::add
/// [`ServiceAccounts::retrieve`]: crate::resources::beta::organization::workspaces::service_accounts::ServiceAccounts::retrieve
/// [`Workspaces::list`]: crate::resources::beta::organization::service_accounts::workspaces::Workspaces::list
/// [`ServiceAccounts::list`]: crate::resources::beta::organization::workspaces::service_accounts::ServiceAccounts::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "service_account_workspace_member")]
#[non_exhaustive]
pub struct BetaServiceAccountWorkspaceMember {
    /// Tagged ID (`user_...`/`svac_...`) of the actor who created this membership.
    #[wire(required)]
    pub created_by_actor_id: Option<String>,
    /// True when this is the implicit default-workspace membership every service account has when no
    /// explicit membership exists. Implicit memberships have role `workspace_user` and cannot be removed.
    #[wire(required)]
    pub implicit: Option<bool>,
    /// Tagged service account ID (`svac_...`).
    pub service_account_id: String,
    /// Tagged workspace ID (`wrkspc_...`).
    pub workspace_id: String,
    /// Role of the service account in this workspace. Service accounts cannot hold the `workspace_billing` role.
    pub workspace_role: BetaWorkspaceRole,
    pub(crate) rest: Rest,
}

impl BetaServiceAccountWorkspaceMember {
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

/// Org-level role. Defaults to `developer`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ServiceAccountCreateOrganizationRole {
    /// Wire value: `admin`.
    Admin,
    /// Wire value: `developer`.
    Developer,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl ServiceAccountCreateOrganizationRole {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Admin => "admin",
            Self::Developer => "developer",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["admin", "developer"]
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
            "admin" => Some(Self::Admin),
            "developer" => Some(Self::Developer),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ServiceAccountCreateOrganizationRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ServiceAccountCreateOrganizationRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ServiceAccountCreateOrganizationRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ServiceAccountCreateOrganizationRole {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ServiceAccountCreateOrganizationRole {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ServiceAccountCreateOrganizationRole {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(ServiceAccountCreateOrganizationRole);

/// Parameters for [`ServiceAccounts::create`](crate::resources::beta::organization::service_accounts::ServiceAccounts::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ServiceAccountCreateParams {
    /// Slug identifier (lowercase, digits, hyphens). Unique within the organization; a duplicate name
    /// returns 409\.
    pub name: String,
    /// Optional free-text description.
    pub description: Nullable<String>,
    /// Org-level role. Defaults to `developer`.
    pub organization_role: Option<ServiceAccountCreateOrganizationRole>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl ServiceAccountCreateParams {
    /// Creates the params from the required `name`.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: Nullable::Unset,
            organization_role: None,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// Slug identifier (lowercase, digits, hyphens). Unique within the organization; a duplicate name
    /// returns 409\.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self.rest.reset(Self::SHAPE, "name");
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

    /// Org-level role. Defaults to `developer`.
    #[must_use]
    pub fn organization_role(
        mut self,
        value: impl crate::IntoOption<ServiceAccountCreateOrganizationRole>,
    ) -> Self {
        self.organization_role = value.into_option();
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

/// Parameters for [`ServiceAccounts::retrieve`](crate::resources::beta::organization::service_accounts::ServiceAccounts::retrieve).
///
/// `service_account_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ServiceAccountRetrieveParams {
    /// ID of the service account.
    pub service_account_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ServiceAccountRetrieveParams {
    /// Creates the params from the required `service_account_id`.
    #[must_use]
    pub fn new(service_account_id: impl Into<String>) -> Self {
        Self {
            service_account_id: service_account_id.into(),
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

impl IntoParams<ServiceAccountRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ServiceAccountRetrieveParams> {
        ServiceAccountRetrieveParams::new(self)
    }
}

impl IntoParams<ServiceAccountRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ServiceAccountRetrieveParams> {
        ServiceAccountRetrieveParams::new(self)
    }
}

impl IntoParams<ServiceAccountRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ServiceAccountRetrieveParams> {
        ServiceAccountRetrieveParams::new(self)
    }
}

/// Replaces the org-level role. Omit or send `null` to leave unchanged.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ServiceAccountUpdateOrganizationRole {
    /// Wire value: `admin`.
    Admin,
    /// Wire value: `developer`.
    Developer,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl ServiceAccountUpdateOrganizationRole {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Admin => "admin",
            Self::Developer => "developer",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["admin", "developer"]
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
            "admin" => Some(Self::Admin),
            "developer" => Some(Self::Developer),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ServiceAccountUpdateOrganizationRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ServiceAccountUpdateOrganizationRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ServiceAccountUpdateOrganizationRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ServiceAccountUpdateOrganizationRole {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ServiceAccountUpdateOrganizationRole {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ServiceAccountUpdateOrganizationRole {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<ServiceAccountUpdateOrganizationRole>> From<T>
    for Nullable<ServiceAccountUpdateOrganizationRole>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Parameters for [`ServiceAccounts::update`](crate::resources::beta::organization::service_accounts::ServiceAccounts::update).
///
/// `service_account_id` is the only required value, so the method also accepts it alone: `update("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct ServiceAccountUpdateParams {
    /// ID of the service account to update.
    #[wire(beside)]
    pub service_account_id: String,
    /// Replaces the description. Omit to leave unchanged; send `null` to clear (the field is stored as
    /// an empty string).
    pub description: Nullable<String>,
    /// Replaces the org-level role. Omit or send `null` to leave unchanged.
    pub organization_role: Nullable<ServiceAccountUpdateOrganizationRole>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl ServiceAccountUpdateParams {
    /// Creates the params from the required `service_account_id`.
    #[must_use]
    pub fn new(service_account_id: impl Into<String>) -> Self {
        Self {
            service_account_id: service_account_id.into(),
            description: Nullable::Unset,
            organization_role: Nullable::Unset,
            betas: None,
            rest: Rest::NONE,
        }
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

    /// Replaces the org-level role. Omit or send `null` to leave unchanged.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn organization_role(
        mut self,
        value: impl crate::IntoNullable<ServiceAccountUpdateOrganizationRole>,
    ) -> Self {
        self.organization_role = value.into();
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

impl IntoParams<ServiceAccountUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ServiceAccountUpdateParams> {
        ServiceAccountUpdateParams::new(self)
    }
}

impl IntoParams<ServiceAccountUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ServiceAccountUpdateParams> {
        ServiceAccountUpdateParams::new(self)
    }
}

impl IntoParams<ServiceAccountUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ServiceAccountUpdateParams> {
        ServiceAccountUpdateParams::new(self)
    }
}

/// Parameters for [`ServiceAccounts::list`](crate::resources::beta::organization::service_accounts::ServiceAccounts::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ServiceAccountListParams {
    /// Include archived resources. Defaults to false.
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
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

impl ServiceAccountListParams {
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

/// Parameters for [`ServiceAccounts::archive`](crate::resources::beta::organization::service_accounts::ServiceAccounts::archive).
///
/// `service_account_id` is the only required value, so the method also accepts it alone: `archive("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ServiceAccountArchiveParams {
    /// ID of the service account to archive.
    pub service_account_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ServiceAccountArchiveParams {
    /// Creates the params from the required `service_account_id`.
    #[must_use]
    pub fn new(service_account_id: impl Into<String>) -> Self {
        Self {
            service_account_id: service_account_id.into(),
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

impl IntoParams<ServiceAccountArchiveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ServiceAccountArchiveParams> {
        ServiceAccountArchiveParams::new(self)
    }
}

impl IntoParams<ServiceAccountArchiveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ServiceAccountArchiveParams> {
        ServiceAccountArchiveParams::new(self)
    }
}

impl IntoParams<ServiceAccountArchiveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ServiceAccountArchiveParams> {
        ServiceAccountArchiveParams::new(self)
    }
}

impl ServiceAccountCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.service_accounts.create",
                    "/v1/organizations/service_accounts",
                )
                .created_id("anthropic.organization.service_account.id", "id")
            },
            http::Method::POST,
            "/v1/organizations/service_accounts",
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self)
    }
}

impl ServiceAccountRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/service_accounts/{}",
            crate::dispatch::path_segment("service_account_id", &self.service_account_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.service_accounts.retrieve",
                    "/v1/organizations/service_accounts/{service_account_id}",
                )
                .path_ids(&["anthropic.organization.service_account.id"])
            },
            http::Method::GET,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
    }
}

impl ServiceAccountUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/service_accounts/{}",
            crate::dispatch::path_segment("service_account_id", &self.service_account_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.service_accounts.update",
                    "/v1/organizations/service_accounts/{service_account_id}",
                )
                .path_ids(&["anthropic.organization.service_account.id"])
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl ServiceAccountListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.service_accounts.list",
                    "/v1/organizations/service_accounts",
                )
                .query(&["include_archived", "limit", "page"])
            },
            http::Method::GET,
            "/v1/organizations/service_accounts",
        )
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
    }
}

impl ServiceAccountArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/service_accounts/{}/archive",
            crate::dispatch::path_segment("service_account_id", &self.service_account_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.service_accounts.archive",
                    "/v1/organizations/service_accounts/{service_account_id}/archive",
                )
                .path_ids(&["anthropic.organization.service_account.id"])
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
    }
}
