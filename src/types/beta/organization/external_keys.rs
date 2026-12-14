// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant},
    wire::{Rest, Wire},
};

/// Carried by the [`ExternalKeyCreateProviderConfig::Aws`], [`ExternalKeyUpdateProviderConfig::Aws`],
/// and [`BetaExternalKeyProviderConfig::Aws`] variants.
///
/// On the wire: a JSON object with `"type": "aws"`.
///
/// [`ExternalKeyCreateProviderConfig::Aws`]: variant@crate::types::beta::organization::external_keys::ExternalKeyCreateProviderConfig::Aws
/// [`BetaExternalKeyProviderConfig::Aws`]: variant@crate::types::beta::organization::external_keys::BetaExternalKeyProviderConfig::Aws
/// [`ExternalKeyUpdateProviderConfig::Aws`]: variant@crate::types::beta::organization::external_keys::ExternalKeyUpdateProviderConfig::Aws
#[derive(Clone, Object)]
#[wire(both, tag = "aws")]
#[non_exhaustive]
pub struct BetaAwsExternalKeyConfig {
    /// Full ARN of the AWS KMS key. On Claude Platform on AWS, alias ARNs are rejected, and your organization's
    /// own key must be a single-Region key.
    pub kms_arn: String,
    /// AWS region. Derived from `kms_arn` if omitted.
    pub region: Nullable<String>,
    /// IAM role ARN. This field is ignored.
    #[deprecated(note = "Leave this field out.")]
    pub role_arn: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaAwsExternalKeyConfig {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(kms_arn: impl Into<String>) -> Self {
        Self {
            kms_arn: kms_arn.into(),
            region: Nullable::Unset,
            role_arn: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// AWS region. Derived from `kms_arn` if omitted.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn region(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.region = value.into();
        self
    }

    /// IAM role ARN. This field is ignored.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[deprecated(note = "Leave this field out.")]
    #[must_use]
    pub fn role_arn(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.role_arn = value.into();
        self
    }
}

/// Carried by the [`BetaExternalKeyProviderConfig::Azure`] variant.
///
/// On the wire: a JSON object with `"type": "azure"`.
///
/// [`BetaExternalKeyProviderConfig::Azure`]: variant@crate::types::beta::organization::external_keys::BetaExternalKeyProviderConfig::Azure
#[derive(Clone, Object)]
#[wire(reply, tag = "azure")]
#[non_exhaustive]
pub struct BetaAzureExternalKeyConfig {
    /// Name of the key within the vault.
    pub key_name: String,
    /// Azure AD tenant ID.
    pub tenant_id: String,
    /// Key Vault data-plane URI — `https://{vault-name}.vault.azure.net` or `https://{hsm-name}.managedhsm.azure.net`.
    pub vault_uri: String,
    /// Azure AD application (client) ID. Omit to use Anthropic's multitenant app. Provide only if using
    /// a single-tenant app registration in the customer's directory.
    pub client_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Azure Key Vault provider configuration.
///
/// On the wire: a JSON object with `"type": "azure"`.
#[derive(Clone, Object)]
#[wire(request, tag = "azure")]
#[non_exhaustive]
pub struct BetaAzureExternalKeyConfigParam {
    /// Name of the key within the vault.
    pub key_name: String,
    /// Azure AD tenant ID.
    pub tenant_id: String,
    /// Key Vault data-plane URI — `https://{vault-name}.vault.azure.net` or `https://{hsm-name}.managedhsm.azure.net`.
    pub vault_uri: String,
    /// Azure AD application (client) ID. Omit to use Anthropic's multitenant app. Provide only if using
    /// a single-tenant app registration in the customer's directory.
    pub client_id: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaAzureExternalKeyConfigParam {
    /// Azure AD application (client) ID. Omit to use Anthropic's multitenant app. Provide only if using
    /// a single-tenant app registration in the customer's directory.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn client_id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.client_id = value.into();
        self
    }
}

/// A builder for [`BetaAzureExternalKeyConfigParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `key_name`
/// - `tenant_id`
/// - `vault_uri`
#[must_use]
pub struct BetaAzureExternalKeyConfigParamBuilder<_S>(
    BetaAzureExternalKeyConfigParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum key_name {}

    #[derive(Debug)]
    pub enum tenant_id {}

    #[derive(Debug)]
    pub enum vault_uri {}

    impl BetaAzureExternalKeyConfigParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaAzureExternalKeyConfigParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaAzureExternalKeyConfigParamBuilder<(
            Unset<key_name>,
            Unset<tenant_id>,
            Unset<vault_uri>,
        )> {
            let blank = Self {
                key_name: Wire::empty(),
                tenant_id: Wire::empty(),
                vault_uri: Wire::empty(),
                client_id: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaAzureExternalKeyConfigParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> BetaAzureExternalKeyConfigParamBuilder<(_S1, _S2, _S3)> {
    /// Name of the key within the vault.
    #[inline]
    pub fn key_name(
        mut self,
        value: impl Into<String>,
    ) -> BetaAzureExternalKeyConfigParamBuilder<(Set, _S2, _S3)> {
        self.0.key_name = value.into();
        BetaAzureExternalKeyConfigParamBuilder(self.0, PhantomData)
    }

    /// Azure AD tenant ID.
    #[inline]
    pub fn tenant_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaAzureExternalKeyConfigParamBuilder<(_S1, Set, _S3)> {
        self.0.tenant_id = value.into();
        BetaAzureExternalKeyConfigParamBuilder(self.0, PhantomData)
    }

    /// Key Vault data-plane URI — `https://{vault-name}.vault.azure.net` or `https://{hsm-name}.managedhsm.azure.net`.
    #[inline]
    pub fn vault_uri(
        mut self,
        value: impl Into<String>,
    ) -> BetaAzureExternalKeyConfigParamBuilder<(_S1, _S2, Set)> {
        self.0.vault_uri = value.into();
        BetaAzureExternalKeyConfigParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaAzureExternalKeyConfigParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> BetaAzureExternalKeyConfigParamBuilder<_S> {
    /// Azure AD application (client) ID. Omit to use Anthropic's multitenant app. Provide only if using
    /// a single-tenant app registration in the customer's directory.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn client_id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.client_id(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaAzureExternalKeyConfigParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaAzureExternalKeyConfigParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaAzureExternalKeyConfigParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaAzureExternalKeyConfigParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// CMEK external key config belonging to the caller's organization.
///
/// Configs are organization-scoped. Workspaces attach to a config; once any workspace references it,
/// the provider fields become effectively immutable (existing encrypted data needs the config for decrypt).
///
/// On the wire: a JSON object with `"type": "external_key"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "external_key")]
#[non_exhaustive]
pub struct BetaExternalKey {
    /// Identifier of the external key config: a tagged ID prefixed `ekey_`, or, on Claude Platform on
    /// AWS, an AWS KMS key's ARN.
    pub id: String,
    /// Whether any workspace uses this config to encrypt its data — counting live and archived workspaces
    /// (an archived workspace's data remains encrypted under the config), excluding deleted ones. Only
    /// an attached config is used by the encryption path; an `unattached` config is inert and can be deleted.
    #[wire(lazy)]
    pub attachment: BetaExternalKeyAttachment,
    /// The `created_at` field.
    pub created_at: Timestamp,
    /// Human-friendly display name. Null if none was set.
    #[wire(required)]
    pub display_name: Option<String>,
    /// Data residency geo. Selects the region this key is used in.
    pub geo: String,
    /// KMS provider identity and auth coordinates.
    #[wire(lazy)]
    pub provider_config: BetaExternalKeyProviderConfig,
    /// The `updated_at` field.
    pub updated_at: Timestamp,
    /// ID of the user profile the key is bound to, or null if the key is not bound to one. A key bound
    /// to a user profile can only be attached to a Workspace that has the same user profile. A key that
    /// isn't bound can only be attached to a Workspace that has no user profile.
    #[wire(required)]
    pub user_profile_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaExternalKey {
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

/// Whether any workspace uses this config to encrypt its data — counting live and archived workspaces
/// (an archived workspace's data remains encrypted under the config), excluding deleted ones. Only an
/// attached config is used by the encryption path; an `unattached` config is inert and can be deleted.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaExternalKeyAttachment {
    /// `"type": "attached"`
    #[wire("attached")]
    Attached(BetaExternalKeyAttachedAttachment),
    /// `"type": "unattached"`
    #[wire("unattached")]
    Unattached(BetaExternalKeyUnattachedAttachment),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaExternalKeyAttachment {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Attached(_) => "attached",
            Self::Unattached(_) => "unattached",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaExternalKeyAttachedAttachment> for BetaExternalKeyAttachment {
    #[inline]
    fn from(value: BetaExternalKeyAttachedAttachment) -> Self {
        Self::Attached(value)
    }
}

impl From<BetaExternalKeyUnattachedAttachment> for BetaExternalKeyAttachment {
    #[inline]
    fn from(value: BetaExternalKeyUnattachedAttachment) -> Self {
        Self::Unattached(value)
    }
}

/// KMS provider identity and auth coordinates.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaExternalKeyProviderConfig {
    /// `"type": "aws"`
    #[wire("aws")]
    Aws(BetaAwsExternalKeyConfig),
    /// `"type": "gcp"`
    #[wire("gcp")]
    Gcp(BetaGcpExternalKeyConfig),
    /// `"type": "azure"`
    #[wire("azure")]
    Azure(BetaAzureExternalKeyConfig),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaExternalKeyProviderConfig {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Aws(_) => "aws",
            Self::Gcp(_) => "gcp",
            Self::Azure(_) => "azure",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `key_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn key_name(&self) -> Option<&str> {
        match self {
            Self::Gcp(value) => Some(value.key_name.as_str()),
            Self::Azure(value) => Some(value.key_name.as_str()),
            Self::Unknown(value) => value.as_json()["key_name"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaAwsExternalKeyConfig> for BetaExternalKeyProviderConfig {
    #[inline]
    fn from(value: BetaAwsExternalKeyConfig) -> Self {
        Self::Aws(value)
    }
}

impl From<BetaGcpExternalKeyConfig> for BetaExternalKeyProviderConfig {
    #[inline]
    fn from(value: BetaGcpExternalKeyConfig) -> Self {
        Self::Gcp(value)
    }
}

impl From<BetaAzureExternalKeyConfig> for BetaExternalKeyProviderConfig {
    #[inline]
    fn from(value: BetaAzureExternalKeyConfig) -> Self {
        Self::Azure(value)
    }
}

/// Carried by the [`BetaExternalKeyAttachment::Attached`] variant.
///
/// On the wire: a JSON object with `"type": "attached"`.
///
/// [`BetaExternalKeyAttachment::Attached`]: variant@crate::types::beta::organization::external_keys::BetaExternalKeyAttachment::Attached
#[derive(Clone, Object)]
#[wire(reply, tag = "attached")]
#[non_exhaustive]
pub struct BetaExternalKeyAttachedAttachment {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaExternalKeyAttachment::Unattached`] variant.
///
/// On the wire: a JSON object with `"type": "unattached"`.
///
/// [`BetaExternalKeyAttachment::Unattached`]: variant@crate::types::beta::organization::external_keys::BetaExternalKeyAttachment::Unattached
#[derive(Clone, Object)]
#[wire(reply, tag = "unattached")]
#[non_exhaustive]
pub struct BetaExternalKeyUnattachedAttachment {
    pub(crate) rest: Rest,
}

/// Carried by the [`ExternalKeyCreateProviderConfig::Gcp`], [`ExternalKeyUpdateProviderConfig::Gcp`],
/// and [`BetaExternalKeyProviderConfig::Gcp`] variants.
///
/// On the wire: a JSON object with `"type": "gcp"`.
///
/// [`ExternalKeyCreateProviderConfig::Gcp`]: variant@crate::types::beta::organization::external_keys::ExternalKeyCreateProviderConfig::Gcp
/// [`BetaExternalKeyProviderConfig::Gcp`]: variant@crate::types::beta::organization::external_keys::BetaExternalKeyProviderConfig::Gcp
/// [`ExternalKeyUpdateProviderConfig::Gcp`]: variant@crate::types::beta::organization::external_keys::ExternalKeyUpdateProviderConfig::Gcp
#[derive(Clone, Object)]
#[wire(both, tag = "gcp")]
#[non_exhaustive]
pub struct BetaGcpExternalKeyConfig {
    /// Full resource name of the Cloud KMS key.
    pub key_name: String,
    pub(crate) rest: Rest,
}

impl BetaGcpExternalKeyConfig {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(key_name: impl Into<String>) -> Self {
        Self {
            key_name: key_name.into(),
            rest: Rest::NONE,
        }
    }
}

/// Returned by [`ExternalKeys::delete`].
///
/// On the wire: a JSON object with `"type": "external_key_deleted"`.
///
/// [`ExternalKeys::delete`]: crate::resources::beta::organization::external_keys::ExternalKeys::delete
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "external_key_deleted")]
#[non_exhaustive]
pub struct ExternalKeyDeleteResponse {
    /// ID of the deleted External Key.
    #[deprecated(note = "Use `external_key_id` instead; `id` always has the same value.")]
    pub id: String,
    /// ID of the deleted External Key.
    pub external_key_id: String,
    pub(crate) rest: Rest,
}

impl ExternalKeyDeleteResponse {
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

/// Result of a validation roundtrip against the customer's KMS.
///
/// HTTP 200 for both outcomes — the operation completed; `status` says whether the key works.
///
/// On the wire: a JSON object with `"type": "external_key_validation"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "external_key_validation")]
#[non_exhaustive]
pub struct ExternalKeyValidateResponse {
    /// Error message when status is `failure`. Null otherwise.
    #[wire(required)]
    pub error: Option<String>,
    /// `success` — encrypt/decrypt roundtrip succeeded. `failure` — the roundtrip failed or timed out;
    /// see `error`.
    pub status: ExternalKeyValidateResponseStatus,
    pub(crate) rest: Rest,
}

impl ExternalKeyValidateResponse {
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

/// `success` — encrypt/decrypt roundtrip succeeded. `failure` — the roundtrip failed or timed out; see `error`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ExternalKeyValidateResponseStatus {
    /// Wire value: `failure`.
    Failure,
    /// Wire value: `success`.
    Success,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl ExternalKeyValidateResponseStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Failure => "failure",
            Self::Success => "success",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["failure", "success"]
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
            "failure" => Some(Self::Failure),
            "success" => Some(Self::Success),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ExternalKeyValidateResponseStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ExternalKeyValidateResponseStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ExternalKeyValidateResponseStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ExternalKeyValidateResponseStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ExternalKeyValidateResponseStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ExternalKeyValidateResponseStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// KMS provider identity and auth coordinates.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum ExternalKeyCreateProviderConfig {
    /// `"type": "aws"`
    #[wire("aws")]
    Aws(BetaAwsExternalKeyConfig),
    /// `"type": "gcp"`
    #[wire("gcp")]
    Gcp(BetaGcpExternalKeyConfig),
    /// Azure Key Vault provider configuration.
    ///
    /// `"type": "azure"`
    #[wire("azure")]
    Azure(BetaAzureExternalKeyConfigParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ExternalKeyCreateProviderConfig {
    /// Creates a value whose `type` field is `aws`.
    #[must_use]
    pub fn aws(kms_arn: impl Into<String>) -> Self {
        Self::Aws(BetaAwsExternalKeyConfig::new(kms_arn))
    }

    /// Creates a value whose `type` field is `gcp`.
    #[must_use]
    pub fn gcp(key_name: impl Into<String>) -> Self {
        Self::Gcp(BetaGcpExternalKeyConfig::new(key_name))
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
            Self::Aws(_) => "aws",
            Self::Gcp(_) => "gcp",
            Self::Azure(_) => "azure",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `key_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn key_name(&self) -> Option<&str> {
        match self {
            Self::Gcp(value) => Some(value.key_name.as_str()),
            Self::Azure(value) => Some(value.key_name.as_str()),
            Self::Unknown(value) => value.as_json()["key_name"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaAwsExternalKeyConfig> for ExternalKeyCreateProviderConfig {
    #[inline]
    fn from(value: BetaAwsExternalKeyConfig) -> Self {
        Self::Aws(value)
    }
}

impl From<BetaGcpExternalKeyConfig> for ExternalKeyCreateProviderConfig {
    #[inline]
    fn from(value: BetaGcpExternalKeyConfig) -> Self {
        Self::Gcp(value)
    }
}

impl From<BetaAzureExternalKeyConfigParam> for ExternalKeyCreateProviderConfig {
    #[inline]
    fn from(value: BetaAzureExternalKeyConfigParam) -> Self {
        Self::Azure(value)
    }
}

impl TryFrom<serde_json::Value> for ExternalKeyCreateProviderConfig {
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

/// Parameters for [`ExternalKeys::create`](crate::resources::beta::organization::external_keys::ExternalKeys::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Unknown keys in deserialized
/// JSON are kept and sent with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ExternalKeyCreateParams {
    /// KMS provider identity and auth coordinates.
    pub provider_config: ExternalKeyCreateProviderConfig,
    /// Human-friendly display name.
    pub display_name: Nullable<String>,
    /// Data residency geo. Only `us` is supported.
    pub geo: Option<String>,
    /// ID of a user profile to bind the key to. A user profile represents one of your customers: bind
    /// a customer's key to that customer's user profile. A key bound to a user profile can only be attached
    /// to a Workspace that has the same user profile, and the binding cannot be changed later. Omit this
    /// field only for your organization's own key, never a customer's. A key created without a user
    /// profile ID can't be attached to a Workspace that has a user profile, and you can't add one to
    /// the key later.
    pub user_profile_id: Nullable<String>,
    pub(crate) rest: Rest,
}

impl ExternalKeyCreateParams {
    /// Creates the params from the required `provider_config`.
    #[must_use]
    pub fn new(provider_config: impl Into<ExternalKeyCreateProviderConfig>) -> Self {
        Self {
            provider_config: provider_config.into(),
            display_name: Nullable::Unset,
            geo: None,
            user_profile_id: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// KMS provider identity and auth coordinates.
    #[must_use]
    pub fn provider_config(mut self, value: impl Into<ExternalKeyCreateProviderConfig>) -> Self {
        self.provider_config = value.into();
        self.rest.reset(Self::SHAPE, "provider_config");
        self
    }

    /// Human-friendly display name.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn display_name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.display_name = value.into();
        self
    }

    /// Data residency geo. Only `us` is supported.
    #[must_use]
    pub fn geo(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.geo = value.into_option();
        self
    }

    /// ID of a user profile to bind the key to. A user profile represents one of your customers: bind
    /// a customer's key to that customer's user profile. A key bound to a user profile can only be attached
    /// to a Workspace that has the same user profile, and the binding cannot be changed later. Omit this
    /// field only for your organization's own key, never a customer's. A key created without a user
    /// profile ID can't be attached to a Workspace that has a user profile, and you can't add one to
    /// the key later.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn user_profile_id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.user_profile_id = value.into();
        self
    }
}

/// Parameters for [`ExternalKeys::retrieve`](crate::resources::beta::organization::external_keys::ExternalKeys::retrieve).
///
/// `external_key_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// This struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ExternalKeyRetrieveParams {
    /// ID of the External Key.
    pub external_key_id: String,
}

impl ExternalKeyRetrieveParams {
    /// Creates the params from the required `external_key_id`.
    #[must_use]
    pub fn new(external_key_id: impl Into<String>) -> Self {
        Self {
            external_key_id: external_key_id.into(),
        }
    }
}

impl IntoParams<ExternalKeyRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalKeyRetrieveParams> {
        ExternalKeyRetrieveParams::new(self)
    }
}

impl IntoParams<ExternalKeyRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalKeyRetrieveParams> {
        ExternalKeyRetrieveParams::new(self)
    }
}

impl IntoParams<ExternalKeyRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalKeyRetrieveParams> {
        ExternalKeyRetrieveParams::new(self)
    }
}

/// KMS provider identity and auth coordinates.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum ExternalKeyUpdateProviderConfig {
    /// `"type": "aws"`
    #[wire("aws")]
    Aws(BetaAwsExternalKeyConfig),
    /// `"type": "gcp"`
    #[wire("gcp")]
    Gcp(BetaGcpExternalKeyConfig),
    /// Azure Key Vault provider configuration.
    ///
    /// `"type": "azure"`
    #[wire("azure")]
    Azure(BetaAzureExternalKeyConfigParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ExternalKeyUpdateProviderConfig {
    /// Creates a value whose `type` field is `aws`.
    #[must_use]
    pub fn aws(kms_arn: impl Into<String>) -> Self {
        Self::Aws(BetaAwsExternalKeyConfig::new(kms_arn))
    }

    /// Creates a value whose `type` field is `gcp`.
    #[must_use]
    pub fn gcp(key_name: impl Into<String>) -> Self {
        Self::Gcp(BetaGcpExternalKeyConfig::new(key_name))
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
            Self::Aws(_) => "aws",
            Self::Gcp(_) => "gcp",
            Self::Azure(_) => "azure",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `key_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn key_name(&self) -> Option<&str> {
        match self {
            Self::Gcp(value) => Some(value.key_name.as_str()),
            Self::Azure(value) => Some(value.key_name.as_str()),
            Self::Unknown(value) => value.as_json()["key_name"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaAwsExternalKeyConfig> for ExternalKeyUpdateProviderConfig {
    #[inline]
    fn from(value: BetaAwsExternalKeyConfig) -> Self {
        Self::Aws(value)
    }
}

impl From<BetaGcpExternalKeyConfig> for ExternalKeyUpdateProviderConfig {
    #[inline]
    fn from(value: BetaGcpExternalKeyConfig) -> Self {
        Self::Gcp(value)
    }
}

impl From<BetaAzureExternalKeyConfigParam> for ExternalKeyUpdateProviderConfig {
    #[inline]
    fn from(value: BetaAzureExternalKeyConfigParam) -> Self {
        Self::Azure(value)
    }
}

impl TryFrom<serde_json::Value> for ExternalKeyUpdateProviderConfig {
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

impl<T: Into<ExternalKeyUpdateProviderConfig>> From<T>
    for Nullable<ExternalKeyUpdateProviderConfig>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Parameters for [`ExternalKeys::update`](crate::resources::beta::organization::external_keys::ExternalKeys::update).
///
/// `external_key_id` is the only required value, so the method also accepts it alone: `update("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct ExternalKeyUpdateParams {
    /// ID of the External Key.
    #[wire(beside)]
    pub external_key_id: String,
    /// Human-friendly display name.
    pub display_name: Nullable<String>,
    /// Data residency geo. Only `us` is supported.
    pub geo: Nullable<String>,
    /// KMS provider identity and auth coordinates.
    pub provider_config: Nullable<ExternalKeyUpdateProviderConfig>,
    pub(crate) rest: Rest,
}

impl ExternalKeyUpdateParams {
    /// Creates the params from the required `external_key_id`.
    #[must_use]
    pub fn new(external_key_id: impl Into<String>) -> Self {
        Self {
            external_key_id: external_key_id.into(),
            display_name: Nullable::Unset,
            geo: Nullable::Unset,
            provider_config: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Human-friendly display name.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn display_name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.display_name = value.into();
        self
    }

    /// Data residency geo. Only `us` is supported.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn geo(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.geo = value.into();
        self
    }

    /// KMS provider identity and auth coordinates.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn provider_config(
        mut self,
        value: impl crate::IntoNullable<ExternalKeyUpdateProviderConfig>,
    ) -> Self {
        self.provider_config = value.into();
        self
    }
}

impl IntoParams<ExternalKeyUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalKeyUpdateParams> {
        ExternalKeyUpdateParams::new(self)
    }
}

impl IntoParams<ExternalKeyUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalKeyUpdateParams> {
        ExternalKeyUpdateParams::new(self)
    }
}

impl IntoParams<ExternalKeyUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalKeyUpdateParams> {
        ExternalKeyUpdateParams::new(self)
    }
}

/// Parameters for [`ExternalKeys::list`](crate::resources::beta::organization::external_keys::ExternalKeys::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ExternalKeyListParams {
    /// Number of results per page.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Opaque cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
}

impl ExternalKeyListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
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
}

/// Parameters for [`ExternalKeys::delete`](crate::resources::beta::organization::external_keys::ExternalKeys::delete).
///
/// `external_key_id` is the only required value, so the method also accepts it alone: `delete("…")`.
/// This struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ExternalKeyDeleteParams {
    /// ID of the External Key.
    pub external_key_id: String,
}

impl ExternalKeyDeleteParams {
    /// Creates the params from the required `external_key_id`.
    #[must_use]
    pub fn new(external_key_id: impl Into<String>) -> Self {
        Self {
            external_key_id: external_key_id.into(),
        }
    }
}

impl IntoParams<ExternalKeyDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalKeyDeleteParams> {
        ExternalKeyDeleteParams::new(self)
    }
}

impl IntoParams<ExternalKeyDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalKeyDeleteParams> {
        ExternalKeyDeleteParams::new(self)
    }
}

impl IntoParams<ExternalKeyDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalKeyDeleteParams> {
        ExternalKeyDeleteParams::new(self)
    }
}

/// Parameters for [`ExternalKeys::validate`](crate::resources::beta::organization::external_keys::ExternalKeys::validate).
///
/// `external_key_id` is the only required value, so the method also accepts it alone: `validate("…")`.
/// This struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ExternalKeyValidateParams {
    /// ID of the External Key.
    pub external_key_id: String,
}

impl ExternalKeyValidateParams {
    /// Creates the params from the required `external_key_id`.
    #[must_use]
    pub fn new(external_key_id: impl Into<String>) -> Self {
        Self {
            external_key_id: external_key_id.into(),
        }
    }
}

impl IntoParams<ExternalKeyValidateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalKeyValidateParams> {
        ExternalKeyValidateParams::new(self)
    }
}

impl IntoParams<ExternalKeyValidateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalKeyValidateParams> {
        ExternalKeyValidateParams::new(self)
    }
}

impl IntoParams<ExternalKeyValidateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalKeyValidateParams> {
        ExternalKeyValidateParams::new(self)
    }
}

impl ExternalKeyCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.external_keys.create",
                    "/v1/organizations/external_keys",
                )
                .created_id("anthropic.organization.external_key.id", "id")
            },
            http::Method::POST,
            "/v1/organizations/external_keys",
        )
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self)
    }
}

impl ExternalKeyRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/external_keys/{}",
            crate::dispatch::path_segment("external_key_id", &self.external_key_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.external_keys.retrieve",
                    "/v1/organizations/external_keys/{external_key_id}",
                )
                .path_ids(&["anthropic.organization.external_key.id"])
            },
            http::Method::GET,
            path,
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl ExternalKeyUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/external_keys/{}",
            crate::dispatch::path_segment("external_key_id", &self.external_key_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.external_keys.update",
                    "/v1/organizations/external_keys/{external_key_id}",
                )
                .path_ids(&["anthropic.organization.external_key.id"])
            },
            http::Method::POST,
            path,
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl ExternalKeyListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.external_keys.list",
                    "/v1/organizations/external_keys",
                )
                .query(&["limit", "page"])
            },
            http::Method::GET,
            "/v1/organizations/external_keys",
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .qualifiers(&[("beta", "true")])
    }
}

impl ExternalKeyDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/external_keys/{}",
            crate::dispatch::path_segment("external_key_id", &self.external_key_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.external_keys.delete",
                    "/v1/organizations/external_keys/{external_key_id}",
                )
                .path_ids(&["anthropic.organization.external_key.id"])
            },
            http::Method::DELETE,
            path,
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl ExternalKeyValidateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/external_keys/{}/validate",
            crate::dispatch::path_segment("external_key_id", &self.external_key_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.external_keys.validate",
                    "/v1/organizations/external_keys/{external_key_id}/validate",
                )
                .path_ids(&["anthropic.organization.external_key.id"])
            },
            http::Method::POST,
            path,
        )
        .qualifiers(&[("beta", "true")]))
    }
}
