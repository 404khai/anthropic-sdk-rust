// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownVariant, beta::AnthropicBeta},
    wire::{Rest, Wire},
};

/// At least one Workspace has the storage attached.
///
/// On the wire: a JSON object with `"type": "active"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "active")]
#[non_exhaustive]
pub struct BetaActiveExternalStorageStatus {
    /// Whether the bucket passed its latest recorded check. It can stay `true` after the bucket stops
    /// working, so don't use it for monitoring.
    pub healthy: bool,
    /// When the bucket's latest recorded check ran, in RFC 3339\.
    pub last_checked_at: Timestamp,
    pub(crate) rest: Rest,
}

/// The storage is verified, no Workspace has it attached, and Anthropic doesn't use the bucket.
///
/// On the wire: a JSON object with `"type": "available"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "available")]
#[non_exhaustive]
pub struct BetaAvailableExternalStorageStatus {
    /// Whether the bucket passed its latest recorded check. It can stay `true` after the bucket stops
    /// working, so don't use it for monitoring.
    pub healthy: bool,
    /// When the bucket's latest recorded check ran, in RFC 3339\.
    pub last_checked_at: Timestamp,
    pub(crate) rest: Rest,
}

/// An Amazon S3 bucket.
///
/// On the wire: a JSON object with `"type": "aws"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "aws")]
#[non_exhaustive]
pub struct BetaAwsExternalStorageConfig {
    /// 12-digit ID of the AWS account that owns the bucket.
    pub account_id: String,
    /// The bucket's name, without `s3://`.
    pub bucket_name: String,
    /// The bucket's AWS region.
    pub region: String,
    pub(crate) rest: Rest,
}

/// An Amazon S3 bucket.
///
/// On the wire: a JSON object with `"type": "aws"`.
#[derive(Clone, Object)]
#[wire(request, tag = "aws")]
#[non_exhaustive]
pub struct BetaAwsExternalStorageConfigParam {
    /// 12-digit ID of the AWS account that owns the bucket.
    pub account_id: String,
    /// The bucket's name, without `s3://`: 3 to 63 lower-case letters, digits and hyphens, starting
    /// and ending with a letter or digit.
    pub bucket_name: String,
    /// The bucket's AWS region. Activating the storage fails if Anthropic can't use buckets in that region.
    pub region: String,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaAwsExternalStorageConfigParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `account_id`
/// - `bucket_name`
/// - `region`
#[must_use]
pub struct BetaAwsExternalStorageConfigParamBuilder<_S>(
    BetaAwsExternalStorageConfigParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum account_id {}

    #[derive(Debug)]
    pub enum bucket_name {}

    #[derive(Debug)]
    pub enum region {}

    impl BetaAwsExternalStorageConfigParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaAwsExternalStorageConfigParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaAwsExternalStorageConfigParamBuilder<(
            Unset<account_id>,
            Unset<bucket_name>,
            Unset<region>,
        )> {
            let blank = Self {
                account_id: Wire::empty(),
                bucket_name: Wire::empty(),
                region: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaAwsExternalStorageConfigParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> BetaAwsExternalStorageConfigParamBuilder<(_S1, _S2, _S3)> {
    /// 12-digit ID of the AWS account that owns the bucket.
    #[inline]
    pub fn account_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaAwsExternalStorageConfigParamBuilder<(Set, _S2, _S3)> {
        self.0.account_id = value.into();
        BetaAwsExternalStorageConfigParamBuilder(self.0, PhantomData)
    }

    /// The bucket's name, without `s3://`: 3 to 63 lower-case letters, digits and hyphens, starting
    /// and ending with a letter or digit.
    #[inline]
    pub fn bucket_name(
        mut self,
        value: impl Into<String>,
    ) -> BetaAwsExternalStorageConfigParamBuilder<(_S1, Set, _S3)> {
        self.0.bucket_name = value.into();
        BetaAwsExternalStorageConfigParamBuilder(self.0, PhantomData)
    }

    /// The bucket's AWS region. Activating the storage fails if Anthropic can't use buckets in that region.
    #[inline]
    pub fn region(
        mut self,
        value: impl Into<String>,
    ) -> BetaAwsExternalStorageConfigParamBuilder<(_S1, _S2, Set)> {
        self.0.region = value.into();
        BetaAwsExternalStorageConfigParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaAwsExternalStorageConfigParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> BetaAwsExternalStorageConfigParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaAwsExternalStorageConfigParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaAwsExternalStorageConfigParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaAwsExternalStorageConfigParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaAwsExternalStorageConfigParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Returned by [`ExternalStorage::delete`].
///
/// On the wire: a JSON object with `"type": "external_storage_deleted"`.
///
/// [`ExternalStorage::delete`]: crate::resources::beta::organization::external_storage::ExternalStorage::delete
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "external_storage_deleted")]
#[non_exhaustive]
pub struct BetaDeletedExternalStorage {
    /// The External Storage ID, which starts with `estrg_`. Through Claude Platform on AWS, storage
    /// whose `provider_config.type` is `aws` has its bucket ARN as its ID instead: `arn:<partition>:s3:::<bucket_name>`,
    /// where `<partition>` is the partition of the bucket's region.
    #[deprecated(note = "Use `external_storage_id` instead; `id` always has the same value.")]
    pub id: String,
    /// The External Storage ID, which starts with `estrg_`. Through Claude Platform on AWS, storage
    /// whose `provider_config.type` is `aws` has its bucket ARN as its ID instead: `arn:<partition>:s3:::<bucket_name>`,
    /// where `<partition>` is the partition of the bucket's region.
    pub external_storage_id: String,
    pub(crate) rest: Rest,
}

impl BetaDeletedExternalStorage {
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

/// No Workspace has the storage attached. A Workspace can attach it again, unless `removal_started`
/// is true.
///
/// On the wire: a JSON object with `"type": "draining"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "draining")]
#[non_exhaustive]
pub struct BetaDrainingExternalStorageStatus {
    /// Whether the bucket passed its latest recorded check. It can stay `true` after the bucket stops
    /// working, so don't use it for monitoring.
    pub healthy: bool,
    /// When the bucket's latest recorded check ran, in RFC 3339\.
    pub last_checked_at: Timestamp,
    /// True once a delete has started removing this storage, which can't be undone. It then can't be
    /// attached, and another delete finishes the removal.
    #[wire(default = "false")]
    pub removal_started: bool,
    pub(crate) rest: Rest,
}

/// A storage bucket in the organization's own cloud account. Anthropic writes inference data to it from
/// each Workspace it is attached to.
///
/// On the wire: a JSON object with `"type": "external_storage"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "external_storage")]
#[non_exhaustive]
pub struct BetaExternalStorage {
    /// The External Storage ID, which starts with `estrg_`. Through Claude Platform on AWS, storage
    /// whose `provider_config.type` is `aws` has its bucket ARN as its ID instead: `arn:<partition>:s3:::<bucket_name>`,
    /// where `<partition>` is the partition of the bucket's region.
    pub id: String,
    /// The `created_at` field.
    pub created_at: Timestamp,
    /// Human-friendly display name. Null if none was set.
    #[wire(required)]
    pub display_name: Option<String>,
    /// The `provider_config` field.
    #[wire(lazy)]
    pub provider_config: BetaExternalStorageProviderConfig,
    /// The version of Anthropic's setup template whose IAM role names this storage was found to use
    /// at activation. Null if no version was recorded, as for storage not yet activated or not on S3.
    #[wire(required)]
    pub setup_template_version: Option<String>,
    /// The `status` field.
    #[wire(lazy)]
    pub status: BetaExternalStorageStatus,
    /// The `updated_at` field.
    pub updated_at: Timestamp,
    /// The user profile the storage is bound to, or null.
    #[wire(required)]
    pub user_profile_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaExternalStorage {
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

/// The type of the [`BetaExternalStorage::provider_config`] field.
///
/// [`BetaExternalStorage::provider_config`]: field@crate::types::beta::organization::external_storage::BetaExternalStorage::provider_config
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaExternalStorageProviderConfig {
    /// An Amazon S3 bucket.
    ///
    /// `"type": "aws"`
    #[wire("aws")]
    Aws(BetaAwsExternalStorageConfig),
    /// A Google Cloud Storage bucket.
    ///
    /// `"type": "gcp"`
    #[wire("gcp")]
    Gcp(BetaGcpExternalStorageConfig),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaExternalStorageProviderConfig {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Aws(_) => "aws",
            Self::Gcp(_) => "gcp",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `bucket_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn bucket_name(&self) -> Option<&str> {
        match self {
            Self::Aws(value) => Some(value.bucket_name.as_str()),
            Self::Gcp(value) => Some(value.bucket_name.as_str()),
            Self::Unknown(value) => value.as_json()["bucket_name"].as_str(),
        }
    }

    /// Returns the variant's `region` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn region(&self) -> Option<&str> {
        match self {
            Self::Aws(value) => Some(value.region.as_str()),
            Self::Gcp(value) => Some(value.region.as_str()),
            Self::Unknown(value) => value.as_json()["region"].as_str(),
        }
    }
}

impl From<BetaAwsExternalStorageConfig> for BetaExternalStorageProviderConfig {
    #[inline]
    fn from(value: BetaAwsExternalStorageConfig) -> Self {
        Self::Aws(value)
    }
}

impl From<BetaGcpExternalStorageConfig> for BetaExternalStorageProviderConfig {
    #[inline]
    fn from(value: BetaGcpExternalStorageConfig) -> Self {
        Self::Gcp(value)
    }
}

/// The type of the [`BetaExternalStorage::status`] field.
///
/// [`BetaExternalStorage::status`]: field@crate::types::beta::organization::external_storage::BetaExternalStorage::status
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaExternalStorageStatus {
    /// The storage isn't verified yet.
    ///
    /// `"type": "pending_configuration"`
    #[wire("pending_configuration")]
    PendingConfiguration(BetaPendingConfigurationExternalStorageStatus),
    /// The storage is verified, no Workspace has it attached, and Anthropic doesn't use the bucket.
    ///
    /// `"type": "available"`
    #[wire("available")]
    Available(BetaAvailableExternalStorageStatus),
    /// At least one Workspace has the storage attached.
    ///
    /// `"type": "active"`
    #[wire("active")]
    Active(BetaActiveExternalStorageStatus),
    /// No Workspace has the storage attached. A Workspace can attach it again, unless `removal_started`
    /// is true.
    ///
    /// `"type": "draining"`
    #[wire("draining")]
    Draining(BetaDrainingExternalStorageStatus),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaExternalStorageStatus {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::PendingConfiguration(_) => "pending_configuration",
            Self::Available(_) => "available",
            Self::Active(_) => "active",
            Self::Draining(_) => "draining",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `healthy` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn healthy(&self) -> Option<bool> {
        match self {
            Self::Available(value) => Some(value.healthy),
            Self::Active(value) => Some(value.healthy),
            Self::Draining(value) => Some(value.healthy),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["healthy"]),
            _ => None,
        }
    }

    /// Returns the variant's `last_checked_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn last_checked_at(&self) -> Option<Timestamp> {
        match self {
            Self::Available(value) => Some(value.last_checked_at),
            Self::Active(value) => Some(value.last_checked_at),
            Self::Draining(value) => Some(value.last_checked_at),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["last_checked_at"]),
            _ => None,
        }
    }
}

impl From<BetaPendingConfigurationExternalStorageStatus> for BetaExternalStorageStatus {
    #[inline]
    fn from(value: BetaPendingConfigurationExternalStorageStatus) -> Self {
        Self::PendingConfiguration(value)
    }
}

impl From<BetaAvailableExternalStorageStatus> for BetaExternalStorageStatus {
    #[inline]
    fn from(value: BetaAvailableExternalStorageStatus) -> Self {
        Self::Available(value)
    }
}

impl From<BetaActiveExternalStorageStatus> for BetaExternalStorageStatus {
    #[inline]
    fn from(value: BetaActiveExternalStorageStatus) -> Self {
        Self::Active(value)
    }
}

impl From<BetaDrainingExternalStorageStatus> for BetaExternalStorageStatus {
    #[inline]
    fn from(value: BetaDrainingExternalStorageStatus) -> Self {
        Self::Draining(value)
    }
}

/// A Google Cloud Storage bucket.
///
/// On the wire: a JSON object with `"type": "gcp"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "gcp")]
#[non_exhaustive]
pub struct BetaGcpExternalStorageConfig {
    /// The bucket's name, without `gs://`.
    pub bucket_name: String,
    /// Number of the Google Cloud project that holds the bucket.
    pub project_number: String,
    /// The bucket's Google Cloud region.
    pub region: String,
    pub(crate) rest: Rest,
}

/// A Google Cloud Storage bucket.
///
/// On the wire: a JSON object with `"type": "gcp"`.
#[derive(Clone, Object)]
#[wire(request, tag = "gcp")]
#[non_exhaustive]
pub struct BetaGcpExternalStorageConfigParam {
    /// The bucket's name, without `gs://`: 3 to 63 lower-case letters, digits and hyphens, starting
    /// and ending with a letter or digit. It can't start with `goog` or contain `google`.
    pub bucket_name: String,
    /// Project number, not project ID, of the Google Cloud project that holds the bucket.
    pub project_number: String,
    /// The bucket's Google Cloud region, such as `us-east5`: one of the single regions that the setup
    /// guide lists. Dual-regions and multi-regions aren't supported.
    pub region: String,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaGcpExternalStorageConfigParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `bucket_name`
/// - `project_number`
/// - `region`
#[must_use]
pub struct BetaGcpExternalStorageConfigParamBuilder<_S>(
    BetaGcpExternalStorageConfigParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum bucket_name {}

    #[derive(Debug)]
    pub enum project_number {}

    #[derive(Debug)]
    pub enum region {}

    impl BetaGcpExternalStorageConfigParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaGcpExternalStorageConfigParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaGcpExternalStorageConfigParamBuilder<(
            Unset<bucket_name>,
            Unset<project_number>,
            Unset<region>,
        )> {
            let blank = Self {
                bucket_name: Wire::empty(),
                project_number: Wire::empty(),
                region: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaGcpExternalStorageConfigParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> BetaGcpExternalStorageConfigParamBuilder<(_S1, _S2, _S3)> {
    /// The bucket's name, without `gs://`: 3 to 63 lower-case letters, digits and hyphens, starting
    /// and ending with a letter or digit. It can't start with `goog` or contain `google`.
    #[inline]
    pub fn bucket_name(
        mut self,
        value: impl Into<String>,
    ) -> BetaGcpExternalStorageConfigParamBuilder<(Set, _S2, _S3)> {
        self.0.bucket_name = value.into();
        BetaGcpExternalStorageConfigParamBuilder(self.0, PhantomData)
    }

    /// Project number, not project ID, of the Google Cloud project that holds the bucket.
    #[inline]
    pub fn project_number(
        mut self,
        value: impl Into<String>,
    ) -> BetaGcpExternalStorageConfigParamBuilder<(_S1, Set, _S3)> {
        self.0.project_number = value.into();
        BetaGcpExternalStorageConfigParamBuilder(self.0, PhantomData)
    }

    /// The bucket's Google Cloud region, such as `us-east5`: one of the single regions that the setup
    /// guide lists. Dual-regions and multi-regions aren't supported.
    #[inline]
    pub fn region(
        mut self,
        value: impl Into<String>,
    ) -> BetaGcpExternalStorageConfigParamBuilder<(_S1, _S2, Set)> {
        self.0.region = value.into();
        BetaGcpExternalStorageConfigParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaGcpExternalStorageConfigParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> BetaGcpExternalStorageConfigParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaGcpExternalStorageConfigParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaGcpExternalStorageConfigParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaGcpExternalStorageConfigParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaGcpExternalStorageConfigParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// The storage isn't verified yet.
///
/// On the wire: a JSON object with `"type": "pending_configuration"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "pending_configuration")]
#[non_exhaustive]
pub struct BetaPendingConfigurationExternalStorageStatus {
    pub(crate) rest: Rest,
}

/// The `provider_config` parameter of [`ExternalStorageCreateParams`].
///
/// [`ExternalStorageCreateParams`]: crate::types::beta::organization::external_storage::ExternalStorageCreateParams
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum ExternalStorageCreateProviderConfig {
    /// An Amazon S3 bucket.
    ///
    /// `"type": "aws"`
    #[wire("aws")]
    Aws(BetaAwsExternalStorageConfigParam),
    /// A Google Cloud Storage bucket.
    ///
    /// `"type": "gcp"`
    #[wire("gcp")]
    Gcp(BetaGcpExternalStorageConfigParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ExternalStorageCreateProviderConfig {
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
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `bucket_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn bucket_name(&self) -> Option<&str> {
        match self {
            Self::Aws(value) => Some(value.bucket_name.as_str()),
            Self::Gcp(value) => Some(value.bucket_name.as_str()),
            Self::Unknown(value) => value.as_json()["bucket_name"].as_str(),
        }
    }

    /// Returns the variant's `region` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn region(&self) -> Option<&str> {
        match self {
            Self::Aws(value) => Some(value.region.as_str()),
            Self::Gcp(value) => Some(value.region.as_str()),
            Self::Unknown(value) => value.as_json()["region"].as_str(),
        }
    }
}

impl From<BetaAwsExternalStorageConfigParam> for ExternalStorageCreateProviderConfig {
    #[inline]
    fn from(value: BetaAwsExternalStorageConfigParam) -> Self {
        Self::Aws(value)
    }
}

impl From<BetaGcpExternalStorageConfigParam> for ExternalStorageCreateProviderConfig {
    #[inline]
    fn from(value: BetaGcpExternalStorageConfigParam) -> Self {
        Self::Gcp(value)
    }
}

impl TryFrom<serde_json::Value> for ExternalStorageCreateProviderConfig {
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

/// Parameters for [`ExternalStorage::create`](crate::resources::beta::organization::external_storage::ExternalStorage::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ExternalStorageCreateParams {
    /// The `provider_config` field.
    pub provider_config: ExternalStorageCreateProviderConfig,
    /// Human-friendly display name.
    pub display_name: Nullable<String>,
    /// The user profile to bind the storage to. It can't be changed later. The storage can be attached
    /// only to Workspaces with this profile, and the bucket's setup must name the same ID.
    pub user_profile_id: Nullable<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `efs-2026-10-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl ExternalStorageCreateParams {
    /// Creates the params from the required `provider_config`.
    #[must_use]
    pub fn new(provider_config: impl Into<ExternalStorageCreateProviderConfig>) -> Self {
        Self {
            provider_config: provider_config.into(),
            display_name: Nullable::Unset,
            user_profile_id: Nullable::Unset,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// Sets [`provider_config`](field@Self::provider_config).
    #[must_use]
    pub fn provider_config(
        mut self,
        value: impl Into<ExternalStorageCreateProviderConfig>,
    ) -> Self {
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

    /// The user profile to bind the storage to. It can't be changed later. The storage can be attached
    /// only to Workspaces with this profile, and the bucket's setup must name the same ID.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn user_profile_id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.user_profile_id = value.into();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `efs-2026-10-01`.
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

/// Parameters for [`ExternalStorage::retrieve`](crate::resources::beta::organization::external_storage::ExternalStorage::retrieve).
///
/// `external_storage_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ExternalStorageRetrieveParams {
    /// The External Storage ID, which starts with `estrg_`. Through Claude Platform on AWS, storage
    /// whose `provider_config.type` is `aws` has its bucket ARN as its ID instead: `arn:<partition>:s3:::<bucket_name>`,
    /// where `<partition>` is the partition of the bucket's region.
    pub external_storage_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `efs-2026-10-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ExternalStorageRetrieveParams {
    /// Creates the params from the required `external_storage_id`.
    #[must_use]
    pub fn new(external_storage_id: impl Into<String>) -> Self {
        Self {
            external_storage_id: external_storage_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `efs-2026-10-01`.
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

impl IntoParams<ExternalStorageRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalStorageRetrieveParams> {
        ExternalStorageRetrieveParams::new(self)
    }
}

impl IntoParams<ExternalStorageRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalStorageRetrieveParams> {
        ExternalStorageRetrieveParams::new(self)
    }
}

impl IntoParams<ExternalStorageRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalStorageRetrieveParams> {
        ExternalStorageRetrieveParams::new(self)
    }
}

/// Parameters for [`ExternalStorage::update`](crate::resources::beta::organization::external_storage::ExternalStorage::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct ExternalStorageUpdateParams {
    /// The External Storage ID, which starts with `estrg_`. Through Claude Platform on AWS, storage
    /// whose `provider_config.type` is `aws` has its bucket ARN as its ID instead: `arn:<partition>:s3:::<bucket_name>`,
    /// where `<partition>` is the partition of the bucket's region.
    #[wire(beside)]
    pub external_storage_id: String,
    /// Human-friendly display name; null clears it.
    #[wire(required)]
    pub display_name: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `efs-2026-10-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl ExternalStorageUpdateParams {
    /// Human-friendly display name; null clears it.
    ///
    /// Pass `None` to send `null`.
    #[must_use]
    pub fn display_name(mut self, value: impl crate::types::TextOrNull) -> Self {
        self.display_name = value.into_option();
        self.rest.reset(Self::SHAPE, "display_name");
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `efs-2026-10-01`.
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

/// A builder for [`ExternalStorageUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `external_storage_id`
/// - `display_name`
#[must_use]
pub struct ExternalStorageUpdateParamsBuilder<_S>(
    ExternalStorageUpdateParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum external_storage_id {}

    #[derive(Debug)]
    pub enum display_name {}

    impl ExternalStorageUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](ExternalStorageUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> ExternalStorageUpdateParamsBuilder<(Unset<external_storage_id>, Unset<display_name>)>
        {
            let blank = Self {
                external_storage_id: Wire::empty(),
                display_name: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            ExternalStorageUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> ExternalStorageUpdateParamsBuilder<(_S1, _S2)> {
    /// Sets [`external_storage_id`](field@ExternalStorageUpdateParams::external_storage_id).
    #[inline]
    pub fn external_storage_id(
        mut self,
        value: impl Into<String>,
    ) -> ExternalStorageUpdateParamsBuilder<(Set, _S2)> {
        self.0.external_storage_id = value.into();
        ExternalStorageUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Human-friendly display name; null clears it.
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn display_name(
        mut self,
        value: impl crate::types::TextOrNull,
    ) -> ExternalStorageUpdateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.display_name(value);
        ExternalStorageUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> ExternalStorageUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> ExternalStorageUpdateParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `efs-2026-10-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@ExternalStorageUpdateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`ExternalStorageUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for ExternalStorageUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ExternalStorageUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ExternalStorageUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`ExternalStorage::list`](crate::resources::beta::organization::external_storage::ExternalStorage::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ExternalStorageListParams {
    /// Number of results per page.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Opaque cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Returns only External Storage bound to one of these user profile IDs (`uprof_...`). An empty entry
    /// matches storage bound to no user profile. At most 10 entries, counting repeats.
    ///
    /// Sent as the `user_profile_ids[]` query parameter, once for each item.
    pub user_profile_ids: Option<Vec<String>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `efs-2026-10-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ExternalStorageListParams {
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

    /// Returns only External Storage bound to one of these user profile IDs (`uprof_...`). An empty entry
    /// matches storage bound to no user profile. At most 10 entries, counting repeats.
    #[must_use]
    pub fn user_profile_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.user_profile_ids = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `efs-2026-10-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`user_profile_ids`](field@Self::user_profile_ids).
    #[must_use]
    pub fn add_user_profile_id(mut self, value: impl Into<String>) -> Self {
        self.user_profile_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`ExternalStorage::delete`](crate::resources::beta::organization::external_storage::ExternalStorage::delete).
///
/// `external_storage_id` is the only required value, so the method also accepts it alone: `delete("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ExternalStorageDeleteParams {
    /// The External Storage ID, which starts with `estrg_`. Through Claude Platform on AWS, storage
    /// whose `provider_config.type` is `aws` has its bucket ARN as its ID instead: `arn:<partition>:s3:::<bucket_name>`,
    /// where `<partition>` is the partition of the bucket's region.
    pub external_storage_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `efs-2026-10-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ExternalStorageDeleteParams {
    /// Creates the params from the required `external_storage_id`.
    #[must_use]
    pub fn new(external_storage_id: impl Into<String>) -> Self {
        Self {
            external_storage_id: external_storage_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `efs-2026-10-01`.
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

impl IntoParams<ExternalStorageDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalStorageDeleteParams> {
        ExternalStorageDeleteParams::new(self)
    }
}

impl IntoParams<ExternalStorageDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalStorageDeleteParams> {
        ExternalStorageDeleteParams::new(self)
    }
}

impl IntoParams<ExternalStorageDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalStorageDeleteParams> {
        ExternalStorageDeleteParams::new(self)
    }
}

/// Parameters for [`ExternalStorage::activate`](crate::resources::beta::organization::external_storage::ExternalStorage::activate).
///
/// `external_storage_id` is the only required value, so the method also accepts it alone: `activate("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ExternalStorageActivateParams {
    /// The External Storage ID, which starts with `estrg_`. Through Claude Platform on AWS, storage
    /// whose `provider_config.type` is `aws` has its bucket ARN as its ID instead: `arn:<partition>:s3:::<bucket_name>`,
    /// where `<partition>` is the partition of the bucket's region.
    pub external_storage_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `efs-2026-10-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ExternalStorageActivateParams {
    /// Creates the params from the required `external_storage_id`.
    #[must_use]
    pub fn new(external_storage_id: impl Into<String>) -> Self {
        Self {
            external_storage_id: external_storage_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `efs-2026-10-01`.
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

impl IntoParams<ExternalStorageActivateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalStorageActivateParams> {
        ExternalStorageActivateParams::new(self)
    }
}

impl IntoParams<ExternalStorageActivateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalStorageActivateParams> {
        ExternalStorageActivateParams::new(self)
    }
}

impl IntoParams<ExternalStorageActivateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ExternalStorageActivateParams> {
        ExternalStorageActivateParams::new(self)
    }
}

impl ExternalStorageCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.external_storage.create",
                    "/v1/organizations/external_storage",
                )
                .created_id("anthropic.organization.external_storage.id", "id")
            },
            http::Method::POST,
            "/v1/organizations/external_storage",
        )
        .list_header("anthropic-beta", &self.betas, "efs-2026-10-01")
        .qualifiers(&[("beta", "true")])
        .json(self)
    }
}

impl ExternalStorageRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/external_storage/{}",
            crate::dispatch::path_segment("external_storage_id", &self.external_storage_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.external_storage.retrieve",
                    "/v1/organizations/external_storage/{external_storage_id}",
                )
                .path_ids(&["anthropic.organization.external_storage.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "efs-2026-10-01")
        .qualifiers(&[("beta", "true")]))
    }
}

impl ExternalStorageUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/external_storage/{}",
            crate::dispatch::path_segment("external_storage_id", &self.external_storage_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.external_storage.update",
                    "/v1/organizations/external_storage/{external_storage_id}",
                )
                .path_ids(&["anthropic.organization.external_storage.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "efs-2026-10-01")
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl ExternalStorageListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.external_storage.list",
                    "/v1/organizations/external_storage",
                )
                .query(&["limit", "page", "user_profile_ids"])
            },
            http::Method::GET,
            "/v1/organizations/external_storage",
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .query("user_profile_ids", &self.user_profile_ids)
        .list_header("anthropic-beta", &self.betas, "efs-2026-10-01")
        .qualifiers(&[("beta", "true")])
    }
}

impl ExternalStorageDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/external_storage/{}",
            crate::dispatch::path_segment("external_storage_id", &self.external_storage_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.external_storage.delete",
                    "/v1/organizations/external_storage/{external_storage_id}",
                )
                .path_ids(&["anthropic.organization.external_storage.id"])
            },
            http::Method::DELETE,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "efs-2026-10-01")
        .qualifiers(&[("beta", "true")]))
    }
}

impl ExternalStorageActivateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/external_storage/{}/activate",
            crate::dispatch::path_segment("external_storage_id", &self.external_storage_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.external_storage.activate",
                    "/v1/organizations/external_storage/{external_storage_id}/activate",
                )
                .path_ids(&["anthropic.organization.external_storage.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "efs-2026-10-01")
        .qualifiers(&[("beta", "true")]))
    }
}

#[doc(no_inline)]
pub use crate::types::beta::BetaExternalStorageFailedCheck;

#[doc(no_inline)]
pub use crate::types::beta::BetaExternalStorageFailedCheckCheck;

#[doc(no_inline)]
pub use crate::types::beta::BetaExternalStorageFailedCheckRole;

#[doc(no_inline)]
pub use crate::types::beta::BetaExternalStorageInUseErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaExternalStorageInWorkspacePolicyErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaExternalStorageNotAvailableErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaGrantRequiredErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaInvalidStorageArnErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaProviderNotAllowedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaStorageAlreadyRegisteredErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaStorageAttachLimitReachedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaStorageCapacityReachedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaStorageChangedConcurrentlyErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaStorageNotAttachableErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaStorageProfileStillRequiredErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaStorageVerificationFailedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaUnsupportedRegionErrorDetails;
