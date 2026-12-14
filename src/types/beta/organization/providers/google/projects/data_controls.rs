// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    borrow::{Borrow, Cow},
    collections::BTreeMap,
    marker::PhantomData,
};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant, beta::AnthropicBeta},
    wire::{Rest, Wire},
};

/// A Cloud Storage bucket, named by the project that holds it and by its own name.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectBucketReference {
    /// The bucket's Cloud Storage name.
    pub bucket_name: String,
    /// The number of the Google Cloud project that holds the bucket, in decimal.
    pub project_number: String,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaGoogleManagedProjectBucketReference`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `bucket_name`
/// - `project_number`
#[must_use]
pub struct BetaGoogleManagedProjectBucketReferenceBuilder<_S>(
    BetaGoogleManagedProjectBucketReference,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum bucket_name {}

    #[derive(Debug)]
    pub enum project_number {}

    impl BetaGoogleManagedProjectBucketReference {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaGoogleManagedProjectBucketReferenceBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaGoogleManagedProjectBucketReferenceBuilder<(
            Unset<bucket_name>,
            Unset<project_number>,
        )> {
            let blank = Self {
                bucket_name: Wire::empty(),
                project_number: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaGoogleManagedProjectBucketReferenceBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaGoogleManagedProjectBucketReferenceBuilder<(_S1, _S2)> {
    /// The bucket's Cloud Storage name.
    #[inline]
    pub fn bucket_name(
        mut self,
        value: impl Into<String>,
    ) -> BetaGoogleManagedProjectBucketReferenceBuilder<(Set, _S2)> {
        self.0.bucket_name = value.into();
        BetaGoogleManagedProjectBucketReferenceBuilder(self.0, PhantomData)
    }

    /// The number of the Google Cloud project that holds the bucket, in decimal.
    #[inline]
    pub fn project_number(
        mut self,
        value: impl Into<String>,
    ) -> BetaGoogleManagedProjectBucketReferenceBuilder<(_S1, Set)> {
        self.0.project_number = value.into();
        BetaGoogleManagedProjectBucketReferenceBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaGoogleManagedProjectBucketReference
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaGoogleManagedProjectBucketReferenceBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaGoogleManagedProjectBucketReference::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaGoogleManagedProjectBucketReferenceBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaGoogleManagedProjectBucketReferenceBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaGoogleManagedProjectBucketReferenceBuilder")
            .field(&self.0)
            .finish()
    }
}

/// The customer-managed encryption key control: the key in your Google Cloud KMS that is set for each
/// region. It covers the project's requests that name no user profile, or a user profile that has no
/// key of its own for the project.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaGoogleManagedProjectCmekControl {
    /// The control is off and has no keys.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaGoogleManagedProjectCmekDisabled),
    /// The control is on and has a key for at least one region.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaGoogleManagedProjectCmekEnabled),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaGoogleManagedProjectCmekControl {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Disabled(_) => "disabled",
            Self::Enabled(_) => "enabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `retired_keys` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    #[must_use]
    #[inline]
    pub fn retired_keys(&self) -> Option<Cow<'_, [BetaGoogleManagedProjectRetiredKey]>> {
        match self {
            Self::Disabled(value) => Some(Cow::Borrowed(&value.retired_keys)),
            Self::Enabled(value) => Some(Cow::Borrowed(&value.retired_keys)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["retired_keys"]).map(Cow::Owned)
            }
        }
    }
}

impl From<BetaGoogleManagedProjectCmekDisabled> for BetaGoogleManagedProjectCmekControl {
    #[inline]
    fn from(value: BetaGoogleManagedProjectCmekDisabled) -> Self {
        Self::Disabled(value)
    }
}

impl From<BetaGoogleManagedProjectCmekEnabled> for BetaGoogleManagedProjectCmekControl {
    #[inline]
    fn from(value: BetaGoogleManagedProjectCmekEnabled) -> Self {
        Self::Enabled(value)
    }
}

/// The customer-managed encryption key control. Leave it out to keep the control as it is. Send `cmek`,
/// `storage`, or both.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaGoogleManagedProjectCmekControlParams {
    /// Turns the control off and removes every region's key.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaGoogleManagedProjectCmekDisabledParams),
    /// Turns the control on, or changes its keys while it is on.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaGoogleManagedProjectCmekEnabledParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaGoogleManagedProjectCmekControlParams {
    /// Creates a value whose `type` field is `disabled`.
    ///
    /// Turns the control off and removes every region's key.
    #[must_use]
    #[inline]
    pub fn disabled() -> Self {
        Self::Disabled(BetaGoogleManagedProjectCmekDisabledParams::new())
    }

    /// Creates a value whose `type` field is `enabled`.
    ///
    /// Turns the control on, or changes its keys while it is on.
    #[must_use]
    #[inline]
    pub fn enabled() -> Self {
        Self::Enabled(BetaGoogleManagedProjectCmekEnabledParams::new())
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
            Self::Disabled(_) => "disabled",
            Self::Enabled(_) => "enabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaGoogleManagedProjectCmekDisabledParams>
    for BetaGoogleManagedProjectCmekControlParams
{
    #[inline]
    fn from(value: BetaGoogleManagedProjectCmekDisabledParams) -> Self {
        Self::Disabled(value)
    }
}

impl From<BetaGoogleManagedProjectCmekEnabledParams> for BetaGoogleManagedProjectCmekControlParams {
    #[inline]
    fn from(value: BetaGoogleManagedProjectCmekEnabledParams) -> Self {
        Self::Enabled(value)
    }
}

impl TryFrom<serde_json::Value> for BetaGoogleManagedProjectCmekControlParams {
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

crate::optional::values!(BetaGoogleManagedProjectCmekControlParams);

/// The control is off and has no keys.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "disabled")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectCmekDisabled {
    /// Keys that a region has retired, earliest `expires_at` first.
    #[wire(lazy)]
    pub retired_keys: Vec<BetaGoogleManagedProjectRetiredKey>,
    pub(crate) rest: Rest,
}

/// Turns the control off and removes every region's key.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "disabled")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectCmekDisabledParams {
    pub(crate) rest: Rest,
}

impl BetaGoogleManagedProjectCmekDisabledParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The control is on and has a key for at least one region.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "enabled")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectCmekEnabled {
    /// The ID of the External Key configured for each region (`ekey_...`), keyed by region code. A region
    /// with no key is left out.
    pub external_key_ids: BTreeMap<String, String>,
    /// Keys that a region has retired, earliest `expires_at` first.
    #[wire(lazy)]
    pub retired_keys: Vec<BetaGoogleManagedProjectRetiredKey>,
    /// Each region's status for the control, keyed by region code. A region that your organization is
    /// not offered may have no entry, and Anthropic may add regions.
    #[wire(lazy)]
    pub status: BTreeMap<String, BetaGoogleManagedProjectCmekRegionStatus>,
    pub(crate) rest: Rest,
}

/// Turns the control on, or changes its keys while it is on.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "enabled")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectCmekEnabledParams {
    /// The External Key to use in each region, keyed by region code, such as `us` or `eu`. An External
    /// Key ID (`ekey_...`) sets that region's key, `null` removes it, and a region you leave out keeps
    /// its key. While the control is on, at least one region must have a key.
    pub external_key_ids: Option<BTreeMap<String, Option<String>>>,
    pub(crate) rest: Rest,
}

impl BetaGoogleManagedProjectCmekEnabledParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The External Key to use in each region, keyed by region code, such as `us` or `eu`. An External
    /// Key ID (`ekey_...`) sets that region's key, `null` removes it, and a region you leave out keeps
    /// its key. While the control is on, at least one region must have a key.
    #[must_use]
    pub fn external_key_ids(
        mut self,
        value: impl IntoIterator<Item = (impl Into<String>, impl crate::types::TextOrNull)>,
    ) -> Self {
        self.external_key_ids = Some(
            value
                .into_iter()
                .map(|(key, value)| (key.into(), value.into_option()))
                .collect(),
        );
        self
    }
}

/// The configured key passed validation, and the region applies it.
///
/// On the wire: a JSON object with `"type": "active"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "active")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectCmekRegionActive {
    /// The ID of the External Key that the region applies now (`ekey_...`). While a replacement key
    /// is `pending` or `failed`, this is the previous key. `null` when the region applies no key.
    #[wire(required)]
    pub effective_external_key_id: Option<String>,
    /// Why Google Cloud KMS refused the region's latest use of the key. `null` when the region has no
    /// refusal to report. A `null` does not mean that the key works.
    #[wire(required)]
    pub error: Option<String>,
    /// When the region last got a successful answer from Google Cloud KMS for the key, in RFC 3339 format.
    /// `null` when it has none to report.
    #[wire(required)]
    pub last_checked_at: Option<Timestamp>,
    /// When the status last became `active`, in RFC 3339 format.
    pub validated_at: Timestamp,
    pub(crate) rest: Rest,
}

/// The region stopped retrying validation before the configured key passed. To restart validation, send
/// the region a key again. It can be the same key.
///
/// On the wire: a JSON object with `"type": "failed"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "failed")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectCmekRegionFailed {
    /// The ID of the External Key that the region applies now (`ekey_...`). While a replacement key
    /// is `pending` or `failed`, this is the previous key. `null` when the region applies no key.
    #[wire(required)]
    pub effective_external_key_id: Option<String>,
    /// Why the region cannot use the configured key.
    pub error: String,
    pub(crate) rest: Rest,
}

/// No key is set for this region.
///
/// On the wire: a JSON object with `"type": "not_configured"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "not_configured")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectCmekRegionNotConfigured {
    /// The ID of the External Key that the region applies now (`ekey_...`). While a replacement key
    /// is `pending` or `failed`, this is the previous key. `null` when the region applies no key.
    #[wire(required)]
    pub effective_external_key_id: Option<String>,
    pub(crate) rest: Rest,
}

/// The region is validating the configured key, or the key has passed validation and the region has not
/// started to apply it.
///
/// On the wire: a JSON object with `"type": "pending"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "pending")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectCmekRegionPending {
    /// The ID of the External Key that the region applies now (`ekey_...`). While a replacement key
    /// is `pending` or `failed`, this is the previous key. `null` when the region applies no key.
    #[wire(required)]
    pub effective_external_key_id: Option<String>,
    /// Why the latest validation attempt failed. `null` when no attempt has failed.
    #[wire(required)]
    pub error: Option<String>,
    pub(crate) rest: Rest,
}

/// The value type of the [`BetaGoogleManagedProjectCmekEnabled::status`] field.
///
/// [`BetaGoogleManagedProjectCmekEnabled::status`]: field@crate::types::beta::organization::providers::google::projects::data_controls::BetaGoogleManagedProjectCmekEnabled::status
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaGoogleManagedProjectCmekRegionStatus {
    /// No key is set for this region.
    ///
    /// `"type": "not_configured"`
    #[wire("not_configured")]
    NotConfigured(BetaGoogleManagedProjectCmekRegionNotConfigured),
    /// The region is validating the configured key, or the key has passed validation and the region
    /// has not started to apply it.
    ///
    /// `"type": "pending"`
    #[wire("pending")]
    Pending(BetaGoogleManagedProjectCmekRegionPending),
    /// The configured key passed validation, and the region applies it.
    ///
    /// `"type": "active"`
    #[wire("active")]
    Active(BetaGoogleManagedProjectCmekRegionActive),
    /// The region stopped retrying validation before the configured key passed. To restart validation,
    /// send the region a key again. It can be the same key.
    ///
    /// `"type": "failed"`
    #[wire("failed")]
    Failed(BetaGoogleManagedProjectCmekRegionFailed),
    /// Anthropic has withdrawn or paused its approval of customer-managed keys for this project, so
    /// the region does not apply the control.
    ///
    /// `"type": "suspended"`
    #[wire("suspended")]
    Suspended(BetaGoogleManagedProjectCmekRegionSuspended),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaGoogleManagedProjectCmekRegionStatus {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::NotConfigured(_) => "not_configured",
            Self::Pending(_) => "pending",
            Self::Active(_) => "active",
            Self::Failed(_) => "failed",
            Self::Suspended(_) => "suspended",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `effective_external_key_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn effective_external_key_id(&self) -> Option<&str> {
        match self {
            Self::NotConfigured(value) => value.effective_external_key_id.as_deref(),
            Self::Pending(value) => value.effective_external_key_id.as_deref(),
            Self::Active(value) => value.effective_external_key_id.as_deref(),
            Self::Failed(value) => value.effective_external_key_id.as_deref(),
            Self::Suspended(value) => value.effective_external_key_id.as_deref(),
            Self::Unknown(value) => value.as_json()["effective_external_key_id"].as_str(),
        }
    }

    /// Returns the variant's `error` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn error(&self) -> Option<&str> {
        match self {
            Self::Pending(value) => value.error.as_deref(),
            Self::Active(value) => value.error.as_deref(),
            Self::Failed(value) => Some(value.error.as_str()),
            Self::Unknown(value) => value.as_json()["error"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaGoogleManagedProjectCmekRegionNotConfigured>
    for BetaGoogleManagedProjectCmekRegionStatus
{
    #[inline]
    fn from(value: BetaGoogleManagedProjectCmekRegionNotConfigured) -> Self {
        Self::NotConfigured(value)
    }
}

impl From<BetaGoogleManagedProjectCmekRegionPending> for BetaGoogleManagedProjectCmekRegionStatus {
    #[inline]
    fn from(value: BetaGoogleManagedProjectCmekRegionPending) -> Self {
        Self::Pending(value)
    }
}

impl From<BetaGoogleManagedProjectCmekRegionActive> for BetaGoogleManagedProjectCmekRegionStatus {
    #[inline]
    fn from(value: BetaGoogleManagedProjectCmekRegionActive) -> Self {
        Self::Active(value)
    }
}

impl From<BetaGoogleManagedProjectCmekRegionFailed> for BetaGoogleManagedProjectCmekRegionStatus {
    #[inline]
    fn from(value: BetaGoogleManagedProjectCmekRegionFailed) -> Self {
        Self::Failed(value)
    }
}

impl From<BetaGoogleManagedProjectCmekRegionSuspended>
    for BetaGoogleManagedProjectCmekRegionStatus
{
    #[inline]
    fn from(value: BetaGoogleManagedProjectCmekRegionSuspended) -> Self {
        Self::Suspended(value)
    }
}

/// Anthropic has withdrawn or paused its approval of customer-managed keys for this project, so the region
/// does not apply the control.
///
/// On the wire: a JSON object with `"type": "suspended"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "suspended")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectCmekRegionSuspended {
    /// The ID of the External Key that the region applies now (`ekey_...`). While a replacement key
    /// is `pending` or `failed`, this is the previous key. `null` when the region applies no key.
    #[wire(required)]
    pub effective_external_key_id: Option<String>,
    pub(crate) rest: Rest,
}

/// A Google Cloud project's encryption key and storage bucket settings for Claude on Google Cloud's Agent
/// Platform. Your organization has one of these objects for each Google Cloud project that it has proved
/// it owns. You can read and update it, but not create or delete it. Keys and buckets are set for each
/// region. A request's region depends on the Google endpoint it is sent to: `us` is the US multi-region
/// endpoint and the regional endpoint of every location whose name starts with `us-`, `eu` is the EU
/// multi-region endpoint and the regional endpoint of every location whose name starts with `europe-`,
/// `sg` is the `asia-southeast1` regional endpoint, and `global` is the global endpoint, wherever Google
/// serves the request. Anthropic may add regions.
///
/// On the wire: a JSON object with `"type": "google_managed_project_data_controls"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "google_managed_project_data_controls")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectDataControls {
    /// The customer-managed encryption key control: the key in your Google Cloud KMS that is set for
    /// each region. It covers the project's requests that name no user profile, or a user profile that
    /// has no key of its own for the project.
    #[wire(lazy)]
    pub cmek: BetaGoogleManagedProjectCmekControl,
    /// The number of the Google Cloud project that these controls belong to, in decimal.
    pub project_number: String,
    /// The customer-owned storage control: your Cloud Storage bucket that is set for each region. It
    /// covers the project's requests that name no user profile, or a user profile that has no bucket
    /// of its own for the project.
    #[wire(lazy)]
    pub storage: BetaGoogleManagedProjectStorageControl,
    /// When an update last changed a control, or a region's status last changed, in RFC 3339 format.
    /// A region that starts or stops reading `suspended`, a change to `last_checked_at` alone, and the
    /// removal of a retired entry do not count.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaGoogleManagedProjectDataControls {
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

/// A Cloud Storage bucket, named by the project that holds it and by its own name.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectEffectiveBucket {
    /// The bucket's Cloud Storage name.
    pub bucket_name: String,
    /// The number of the Google Cloud project that holds the bucket, in decimal.
    pub project_number: String,
    pub(crate) rest: Rest,
}

/// A bucket that a region has retired. Until `expires_at`, keep the bucket and Anthropic's access to
/// it as they were when the bucket passed verification.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectRetiredBucket {
    /// The bucket's Cloud Storage name.
    pub bucket_name: String,
    /// When this entry is removed, in RFC 3339 format.
    pub expires_at: Timestamp,
    /// The number of the Google Cloud project that holds the bucket, in decimal.
    pub project_number: String,
    /// The code of the region that retired the bucket.
    pub region: String,
    pub(crate) rest: Rest,
}

/// A key that a region has retired. Keep the key usable until `expires_at`.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectRetiredKey {
    /// When this entry is removed, in RFC 3339 format.
    pub expires_at: Timestamp,
    /// The ID of the retired External Key (`ekey_...`).
    pub external_key_id: String,
    /// The code of the region that retired the key.
    pub region: String,
    pub(crate) rest: Rest,
}

/// The bucket configured for a region.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectStorageBucket {
    /// The bucket's Cloud Storage name.
    pub bucket_name: String,
    /// The resource name of the Cloud KMS key that the bucket encrypts objects under by default. `null`
    /// until the region has confirmed the bucket, and when the bucket has no default key.
    #[wire(required)]
    pub kms_key_name: Option<String>,
    /// The bucket's location, as Cloud Storage reports it. `null` until the region has confirmed the bucket.
    #[wire(required)]
    pub location: Option<String>,
    /// The ID of the project that holds the bucket. `null` until the region has confirmed the bucket.
    #[wire(required)]
    pub project_id: Option<String>,
    /// The number of the Google Cloud project that holds the bucket, in decimal.
    pub project_number: String,
    pub(crate) rest: Rest,
}

/// The customer-owned storage control: your Cloud Storage bucket that is set for each region. It covers
/// the project's requests that name no user profile, or a user profile that has no bucket of its own
/// for the project.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaGoogleManagedProjectStorageControl {
    /// The control is off and has no buckets.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaGoogleManagedProjectStorageDisabled),
    /// The control is on and has a bucket for at least one region.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaGoogleManagedProjectStorageEnabled),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaGoogleManagedProjectStorageControl {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Disabled(_) => "disabled",
            Self::Enabled(_) => "enabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `retired_buckets` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    #[must_use]
    #[inline]
    pub fn retired_buckets(&self) -> Option<Cow<'_, [BetaGoogleManagedProjectRetiredBucket]>> {
        match self {
            Self::Disabled(value) => Some(Cow::Borrowed(&value.retired_buckets)),
            Self::Enabled(value) => Some(Cow::Borrowed(&value.retired_buckets)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["retired_buckets"]).map(Cow::Owned)
            }
        }
    }
}

impl From<BetaGoogleManagedProjectStorageDisabled> for BetaGoogleManagedProjectStorageControl {
    #[inline]
    fn from(value: BetaGoogleManagedProjectStorageDisabled) -> Self {
        Self::Disabled(value)
    }
}

impl From<BetaGoogleManagedProjectStorageEnabled> for BetaGoogleManagedProjectStorageControl {
    #[inline]
    fn from(value: BetaGoogleManagedProjectStorageEnabled) -> Self {
        Self::Enabled(value)
    }
}

/// The customer-owned storage control. Leave it out to keep the control as it is. Send `cmek`, `storage`,
/// or both.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaGoogleManagedProjectStorageControlParams {
    /// Turns the control off and removes every region's bucket.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaGoogleManagedProjectStorageDisabledParams),
    /// Turns the control on, or changes its buckets while it is on.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaGoogleManagedProjectStorageEnabledParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaGoogleManagedProjectStorageControlParams {
    /// Creates a value whose `type` field is `disabled`.
    ///
    /// Turns the control off and removes every region's bucket.
    #[must_use]
    #[inline]
    pub fn disabled() -> Self {
        Self::Disabled(BetaGoogleManagedProjectStorageDisabledParams::new())
    }

    /// Creates a value whose `type` field is `enabled`.
    ///
    /// Turns the control on, or changes its buckets while it is on.
    #[must_use]
    #[inline]
    pub fn enabled() -> Self {
        Self::Enabled(BetaGoogleManagedProjectStorageEnabledParams::new())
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
            Self::Disabled(_) => "disabled",
            Self::Enabled(_) => "enabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaGoogleManagedProjectStorageDisabledParams>
    for BetaGoogleManagedProjectStorageControlParams
{
    #[inline]
    fn from(value: BetaGoogleManagedProjectStorageDisabledParams) -> Self {
        Self::Disabled(value)
    }
}

impl From<BetaGoogleManagedProjectStorageEnabledParams>
    for BetaGoogleManagedProjectStorageControlParams
{
    #[inline]
    fn from(value: BetaGoogleManagedProjectStorageEnabledParams) -> Self {
        Self::Enabled(value)
    }
}

impl TryFrom<serde_json::Value> for BetaGoogleManagedProjectStorageControlParams {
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

crate::optional::values!(BetaGoogleManagedProjectStorageControlParams);

/// The control is off and has no buckets.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "disabled")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectStorageDisabled {
    /// Buckets that a region has retired, earliest `expires_at` first.
    #[wire(lazy)]
    pub retired_buckets: Vec<BetaGoogleManagedProjectRetiredBucket>,
    pub(crate) rest: Rest,
}

/// Turns the control off and removes every region's bucket.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "disabled")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectStorageDisabledParams {
    pub(crate) rest: Rest,
}

impl BetaGoogleManagedProjectStorageDisabledParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The control is on and has a bucket for at least one region.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "enabled")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectStorageEnabled {
    /// The bucket configured for each region, keyed by region code. A region with no bucket is left out.
    #[wire(lazy)]
    pub buckets: BTreeMap<String, BetaGoogleManagedProjectStorageBucket>,
    /// Buckets that a region has retired, earliest `expires_at` first.
    #[wire(lazy)]
    pub retired_buckets: Vec<BetaGoogleManagedProjectRetiredBucket>,
    /// Each region's status for the control, keyed by region code. A region that your organization is
    /// not offered may have no entry, and Anthropic may add regions.
    #[wire(lazy)]
    pub status: BTreeMap<String, BetaGoogleManagedProjectStorageRegionStatus>,
    pub(crate) rest: Rest,
}

/// Turns the control on, or changes its buckets while it is on.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "enabled")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectStorageEnabledParams {
    /// The bucket to use in each region, keyed by region code, such as `us` or `eu`. An object with `project_number`
    /// and `bucket_name` sets that region's bucket, `null` removes it, and a region you leave out keeps
    /// its bucket. A bucket can serve only one region. While the control is on, at least one region
    /// must have a bucket.
    pub buckets: Option<BTreeMap<String, Option<BetaGoogleManagedProjectBucketReference>>>,
    pub(crate) rest: Rest,
}

impl BetaGoogleManagedProjectStorageEnabledParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The bucket to use in each region, keyed by region code, such as `us` or `eu`. An object with `project_number`
    /// and `bucket_name` sets that region's bucket, `null` removes it, and a region you leave out keeps
    /// its bucket. A bucket can serve only one region. While the control is on, at least one region
    /// must have a bucket.
    #[must_use]
    pub fn buckets(
        mut self,
        value: impl crate::IntoOption<BTreeMap<String, Option<BetaGoogleManagedProjectBucketReference>>>,
    ) -> Self {
        self.buckets = value.into_option();
        self
    }
}

/// One check that a verification attempt failed.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectStorageFailedCheck {
    /// Which check failed, such as `label_mismatch` or `grant_mismatch`. Anthropic may add values.
    pub check: BetaGoogleManagedProjectStorageFailedCheckCheck,
    /// What failed and, where you can fix it, what to change.
    pub message: String,
    /// On a check about one of the accounts that Anthropic uses to reach the bucket, that account's kind
    /// of access, such as `ingest`. `null` on any other check. Anthropic may add values.
    #[wire(required)]
    pub role: Option<BetaGoogleManagedProjectStorageFailedCheckRole>,
    pub(crate) rest: Rest,
}

/// Which check failed, such as `label_mismatch` or `grant_mismatch`. Anthropic may add values.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaGoogleManagedProjectStorageFailedCheckCheck {
    /// Wire value: `bucket_settings`.
    BucketSettings,
    /// Wire value: `deletion_policy`.
    DeletionPolicy,
    /// Wire value: `encryption`.
    Encryption,
    /// Wire value: `grant_mismatch`.
    GrantMismatch,
    /// Wire value: `kms_key_refused`.
    KmsKeyRefused,
    /// Wire value: `label_mismatch`.
    LabelMismatch,
    /// Wire value: `lifecycle_rules`.
    LifecycleRules,
    /// Wire value: `location_mismatch`.
    LocationMismatch,
    /// Wire value: `probe_failed`.
    ProbeFailed,
    /// Wire value: `project_not_verified`.
    ProjectNotVerified,
    /// Wire value: `versioning`.
    Versioning,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaGoogleManagedProjectStorageFailedCheckCheck {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::BucketSettings => "bucket_settings",
            Self::DeletionPolicy => "deletion_policy",
            Self::Encryption => "encryption",
            Self::GrantMismatch => "grant_mismatch",
            Self::KmsKeyRefused => "kms_key_refused",
            Self::LabelMismatch => "label_mismatch",
            Self::LifecycleRules => "lifecycle_rules",
            Self::LocationMismatch => "location_mismatch",
            Self::ProbeFailed => "probe_failed",
            Self::ProjectNotVerified => "project_not_verified",
            Self::Versioning => "versioning",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "bucket_settings",
            "deletion_policy",
            "encryption",
            "grant_mismatch",
            "kms_key_refused",
            "label_mismatch",
            "lifecycle_rules",
            "location_mismatch",
            "probe_failed",
            "project_not_verified",
            "versioning",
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
            "bucket_settings" => Some(Self::BucketSettings),
            "deletion_policy" => Some(Self::DeletionPolicy),
            "encryption" => Some(Self::Encryption),
            "grant_mismatch" => Some(Self::GrantMismatch),
            "kms_key_refused" => Some(Self::KmsKeyRefused),
            "label_mismatch" => Some(Self::LabelMismatch),
            "lifecycle_rules" => Some(Self::LifecycleRules),
            "location_mismatch" => Some(Self::LocationMismatch),
            "probe_failed" => Some(Self::ProbeFailed),
            "project_not_verified" => Some(Self::ProjectNotVerified),
            "versioning" => Some(Self::Versioning),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaGoogleManagedProjectStorageFailedCheckCheck {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaGoogleManagedProjectStorageFailedCheckCheck {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaGoogleManagedProjectStorageFailedCheckCheck {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaGoogleManagedProjectStorageFailedCheckCheck {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaGoogleManagedProjectStorageFailedCheckCheck {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaGoogleManagedProjectStorageFailedCheckCheck {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// On a check about one of the accounts that Anthropic uses to reach the bucket, that account's kind
/// of access, such as `ingest`. `null` on any other check. Anthropic may add values.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaGoogleManagedProjectStorageFailedCheckRole {
    /// Wire value: `ingest`.
    Ingest,
    /// Wire value: `maintenance`.
    Maintenance,
    /// Wire value: `media_erasure`.
    MediaErasure,
    /// Wire value: `read`.
    Read,
    /// Wire value: `verify`.
    Verify,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaGoogleManagedProjectStorageFailedCheckRole {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ingest => "ingest",
            Self::Maintenance => "maintenance",
            Self::MediaErasure => "media_erasure",
            Self::Read => "read",
            Self::Verify => "verify",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["ingest", "maintenance", "media_erasure", "read", "verify"]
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
            "ingest" => Some(Self::Ingest),
            "maintenance" => Some(Self::Maintenance),
            "media_erasure" => Some(Self::MediaErasure),
            "read" => Some(Self::Read),
            "verify" => Some(Self::Verify),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaGoogleManagedProjectStorageFailedCheckRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaGoogleManagedProjectStorageFailedCheckRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaGoogleManagedProjectStorageFailedCheckRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaGoogleManagedProjectStorageFailedCheckRole {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaGoogleManagedProjectStorageFailedCheckRole {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaGoogleManagedProjectStorageFailedCheckRole {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The configured bucket passed verification, and the region applies it.
///
/// On the wire: a JSON object with `"type": "active"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "active")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectStorageRegionActive {
    /// The bucket that the region applies now. While a replacement bucket is `pending` or `failed`, this
    /// is the previous bucket. `null` when the region applies no bucket.
    #[wire(required, lazy)]
    pub effective_bucket: Option<BetaGoogleManagedProjectEffectiveBucket>,
    /// The checks that the latest reported daily verification failed. Empty when it passed.
    #[wire(lazy)]
    pub failed_checks: Vec<BetaGoogleManagedProjectStorageFailedCheck>,
    /// When the status last became `active`, in RFC 3339 format.
    pub validated_at: Timestamp,
    pub(crate) rest: Rest,
}

/// The region stopped retrying verification before the configured bucket passed. To restart verification,
/// send the region a bucket again. It can be the same bucket.
///
/// On the wire: a JSON object with `"type": "failed"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "failed")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectStorageRegionFailed {
    /// The bucket that the region applies now. While a replacement bucket is `pending` or `failed`, this
    /// is the previous bucket. `null` when the region applies no bucket.
    #[wire(required, lazy)]
    pub effective_bucket: Option<BetaGoogleManagedProjectEffectiveBucket>,
    /// The checks that the last reported verification attempt failed.
    #[wire(lazy)]
    pub failed_checks: Vec<BetaGoogleManagedProjectStorageFailedCheck>,
    pub(crate) rest: Rest,
}

/// No bucket is set for this region.
///
/// On the wire: a JSON object with `"type": "not_configured"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "not_configured")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectStorageRegionNotConfigured {
    /// The bucket that the region applies now. While a replacement bucket is `pending` or `failed`, this
    /// is the previous bucket. `null` when the region applies no bucket.
    #[wire(required, lazy)]
    pub effective_bucket: Option<BetaGoogleManagedProjectEffectiveBucket>,
    pub(crate) rest: Rest,
}

/// The region is verifying the configured bucket.
///
/// On the wire: a JSON object with `"type": "pending"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "pending")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectStorageRegionPending {
    /// The bucket that the region applies now. While a replacement bucket is `pending` or `failed`, this
    /// is the previous bucket. `null` when the region applies no bucket.
    #[wire(required, lazy)]
    pub effective_bucket: Option<BetaGoogleManagedProjectEffectiveBucket>,
    /// The checks that the latest reported verification attempt failed. Empty when none has failed.
    #[wire(lazy)]
    pub failed_checks: Vec<BetaGoogleManagedProjectStorageFailedCheck>,
    pub(crate) rest: Rest,
}

/// The value type of the [`BetaGoogleManagedProjectStorageEnabled::status`] field.
///
/// [`BetaGoogleManagedProjectStorageEnabled::status`]: field@crate::types::beta::organization::providers::google::projects::data_controls::BetaGoogleManagedProjectStorageEnabled::status
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaGoogleManagedProjectStorageRegionStatus {
    /// No bucket is set for this region.
    ///
    /// `"type": "not_configured"`
    #[wire("not_configured")]
    NotConfigured(BetaGoogleManagedProjectStorageRegionNotConfigured),
    /// The region is verifying the configured bucket.
    ///
    /// `"type": "pending"`
    #[wire("pending")]
    Pending(BetaGoogleManagedProjectStorageRegionPending),
    /// The configured bucket passed verification, and the region applies it.
    ///
    /// `"type": "active"`
    #[wire("active")]
    Active(BetaGoogleManagedProjectStorageRegionActive),
    /// The region stopped retrying verification before the configured bucket passed. To restart verification,
    /// send the region a bucket again. It can be the same bucket.
    ///
    /// `"type": "failed"`
    #[wire("failed")]
    Failed(BetaGoogleManagedProjectStorageRegionFailed),
    /// Anthropic has withdrawn or paused its approval of customer-owned storage for this project, so
    /// the region does not apply the control.
    ///
    /// `"type": "suspended"`
    #[wire("suspended")]
    Suspended(BetaGoogleManagedProjectStorageRegionSuspended),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaGoogleManagedProjectStorageRegionStatus {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::NotConfigured(_) => "not_configured",
            Self::Pending(_) => "pending",
            Self::Active(_) => "active",
            Self::Failed(_) => "failed",
            Self::Suspended(_) => "suspended",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `effective_bucket` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    #[must_use]
    #[inline]
    pub fn effective_bucket(&self) -> Option<Cow<'_, BetaGoogleManagedProjectEffectiveBucket>> {
        match self {
            Self::NotConfigured(value) => value.effective_bucket.as_ref().map(Cow::Borrowed),
            Self::Pending(value) => value.effective_bucket.as_ref().map(Cow::Borrowed),
            Self::Active(value) => value.effective_bucket.as_ref().map(Cow::Borrowed),
            Self::Failed(value) => value.effective_bucket.as_ref().map(Cow::Borrowed),
            Self::Suspended(value) => value.effective_bucket.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["effective_bucket"]).map(Cow::Owned)
            }
        }
    }

    /// Returns the variant's `failed_checks` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    #[must_use]
    #[inline]
    pub fn failed_checks(&self) -> Option<Cow<'_, [BetaGoogleManagedProjectStorageFailedCheck]>> {
        match self {
            Self::Pending(value) => Some(Cow::Borrowed(&value.failed_checks)),
            Self::Active(value) => Some(Cow::Borrowed(&value.failed_checks)),
            Self::Failed(value) => Some(Cow::Borrowed(&value.failed_checks)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["failed_checks"]).map(Cow::Owned)
            }
            _ => None,
        }
    }
}

impl From<BetaGoogleManagedProjectStorageRegionNotConfigured>
    for BetaGoogleManagedProjectStorageRegionStatus
{
    #[inline]
    fn from(value: BetaGoogleManagedProjectStorageRegionNotConfigured) -> Self {
        Self::NotConfigured(value)
    }
}

impl From<BetaGoogleManagedProjectStorageRegionPending>
    for BetaGoogleManagedProjectStorageRegionStatus
{
    #[inline]
    fn from(value: BetaGoogleManagedProjectStorageRegionPending) -> Self {
        Self::Pending(value)
    }
}

impl From<BetaGoogleManagedProjectStorageRegionActive>
    for BetaGoogleManagedProjectStorageRegionStatus
{
    #[inline]
    fn from(value: BetaGoogleManagedProjectStorageRegionActive) -> Self {
        Self::Active(value)
    }
}

impl From<BetaGoogleManagedProjectStorageRegionFailed>
    for BetaGoogleManagedProjectStorageRegionStatus
{
    #[inline]
    fn from(value: BetaGoogleManagedProjectStorageRegionFailed) -> Self {
        Self::Failed(value)
    }
}

impl From<BetaGoogleManagedProjectStorageRegionSuspended>
    for BetaGoogleManagedProjectStorageRegionStatus
{
    #[inline]
    fn from(value: BetaGoogleManagedProjectStorageRegionSuspended) -> Self {
        Self::Suspended(value)
    }
}

/// Anthropic has withdrawn or paused its approval of customer-owned storage for this project, so the
/// region does not apply the control.
///
/// On the wire: a JSON object with `"type": "suspended"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "suspended")]
#[non_exhaustive]
pub struct BetaGoogleManagedProjectStorageRegionSuspended {
    /// The bucket that the region applies now. While a replacement bucket is `pending` or `failed`, this
    /// is the previous bucket. `null` when the region applies no bucket.
    #[wire(required, lazy)]
    pub effective_bucket: Option<BetaGoogleManagedProjectEffectiveBucket>,
    pub(crate) rest: Rest,
}

/// Parameters for [`DataControls::retrieve`](crate::resources::beta::organization::providers::google::projects::data_controls::DataControls::retrieve).
///
/// `project_number` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DataControlRetrieveParams {
    /// The Google Cloud project's number, such as `123456789012`, not its project ID.
    pub project_number: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `google-managed-data-controls-2026-09-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl DataControlRetrieveParams {
    /// Creates the params from the required `project_number`.
    #[must_use]
    pub fn new(project_number: impl Into<String>) -> Self {
        Self {
            project_number: project_number.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `google-managed-data-controls-2026-09-01`.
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

impl IntoParams<DataControlRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<DataControlRetrieveParams> {
        DataControlRetrieveParams::new(self)
    }
}

impl IntoParams<DataControlRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<DataControlRetrieveParams> {
        DataControlRetrieveParams::new(self)
    }
}

impl IntoParams<DataControlRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<DataControlRetrieveParams> {
        DataControlRetrieveParams::new(self)
    }
}

/// Parameters for [`DataControls::update`](crate::resources::beta::organization::providers::google::projects::data_controls::DataControls::update).
///
/// `project_number` is the only required value, so the method also accepts it alone: `update("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct DataControlUpdateParams {
    /// The Google Cloud project's number, such as `123456789012`, not its project ID.
    #[wire(beside)]
    pub project_number: String,
    /// The customer-managed encryption key control. Leave it out to keep the control as it is. Send
    /// `cmek`, `storage`, or both.
    pub cmek: Option<BetaGoogleManagedProjectCmekControlParams>,
    /// The customer-owned storage control. Leave it out to keep the control as it is. Send `cmek`, `storage`,
    /// or both.
    pub storage: Option<BetaGoogleManagedProjectStorageControlParams>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `google-managed-data-controls-2026-09-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl DataControlUpdateParams {
    /// Creates the params from the required `project_number`.
    #[must_use]
    pub fn new(project_number: impl Into<String>) -> Self {
        Self {
            project_number: project_number.into(),
            cmek: None,
            storage: None,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// The customer-managed encryption key control. Leave it out to keep the control as it is. Send
    /// `cmek`, `storage`, or both.
    #[must_use]
    pub fn cmek(
        mut self,
        value: impl crate::IntoOption<BetaGoogleManagedProjectCmekControlParams>,
    ) -> Self {
        self.cmek = value.into_option();
        self
    }

    /// The customer-owned storage control. Leave it out to keep the control as it is. Send `cmek`, `storage`,
    /// or both.
    #[must_use]
    pub fn storage(
        mut self,
        value: impl crate::IntoOption<BetaGoogleManagedProjectStorageControlParams>,
    ) -> Self {
        self.storage = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `google-managed-data-controls-2026-09-01`.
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

impl IntoParams<DataControlUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<DataControlUpdateParams> {
        DataControlUpdateParams::new(self)
    }
}

impl IntoParams<DataControlUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<DataControlUpdateParams> {
        DataControlUpdateParams::new(self)
    }
}

impl IntoParams<DataControlUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<DataControlUpdateParams> {
        DataControlUpdateParams::new(self)
    }
}

impl DataControlRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/providers/google/projects/{}/data_controls",
            crate::dispatch::path_segment("project_number", &self.project_number)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.providers.google.projects.data_controls.retrieve",
                    "/v1/organizations/providers/google/projects/{project_number}/data_controls",
                )
                .path_ids(&["anthropic.organization.provider.google.project.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "google-managed-data-controls-2026-09-01",
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl DataControlUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/providers/google/projects/{}/data_controls",
            crate::dispatch::path_segment("project_number", &self.project_number)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.providers.google.projects.data_controls.update",
                    "/v1/organizations/providers/google/projects/{project_number}/data_controls",
                )
                .path_ids(&["anthropic.organization.provider.google.project.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "google-managed-data-controls-2026-09-01",
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}
