// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The organization has no active External Key with this ID. The message names the field.
///
/// On the wire: a JSON object with `"error_code": "external_key_not_found"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "external_key_not_found"))]
#[non_exhaustive]
pub struct BetaExternalKeyNotFoundErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaExternalKeyNotFoundErrorDetails {
    /// Returns the `error_code` field. It is normally `external_key_not_found`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The External Key is held by a key management service that this endpoint does not take. The message
/// names the field and the service it takes.
///
/// On the wire: a JSON object with `"error_code": "external_key_provider_mismatch"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "external_key_provider_mismatch"))]
#[non_exhaustive]
pub struct BetaExternalKeyProviderMismatchErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaExternalKeyProviderMismatchErrorDetails {
    /// Returns the `error_code` field. It is normally `external_key_provider_mismatch`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// One check that an External Storage's verification failed.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaExternalStorageFailedCheck {
    /// Name of the check that failed, such as `versioning`, for code to branch on. New names may be
    /// added; `other` is a check this API does not name. The value is a name with no data of its own.
    pub check: BetaExternalStorageFailedCheckCheck,
    /// What failed and how to fix it, in plain words.
    pub message: String,
    /// The part of your access grant that the check is about, such as `ingest`: on AWS, one of the IAM
    /// roles your setup created; on Google Cloud, the grant to one of Anthropic's service accounts. `null`
    /// when the check is not about one. New names may be added. The value is a name with no data of its own.
    #[wire(required)]
    pub role: Option<BetaExternalStorageFailedCheckRole>,
    pub(crate) rest: Rest,
}

/// Name of the check that failed, such as `versioning`, for code to branch on. New names may be added;
/// `other` is a check this API does not name. The value is a name with no data of its own.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaExternalStorageFailedCheckCheck {
    /// Wire value: `already_registered`.
    AlreadyRegistered,
    /// Wire value: `assume_role`.
    AssumeRole,
    /// Wire value: `bucket_empty`.
    BucketEmpty,
    /// Wire value: `bucket_not_confirmed`.
    BucketNotConfirmed,
    /// Wire value: `bucket_policy`.
    BucketPolicy,
    /// Wire value: `bucket_settings`.
    BucketSettings,
    /// Wire value: `default_encryption`.
    DefaultEncryption,
    /// Wire value: `deletion_policy`.
    DeletionPolicy,
    /// Wire value: `encryption`.
    Encryption,
    /// Wire value: `grant_mismatch`.
    GrantMismatch,
    /// Wire value: `key_usable`.
    KeyUsable,
    /// Wire value: `kms_key_refused`.
    KmsKeyRefused,
    /// Wire value: `lifecycle_no_archive`.
    LifecycleNoArchive,
    /// Wire value: `lifecycle_rules`.
    LifecycleRules,
    /// Wire value: `lifecycle_template`.
    LifecycleTemplate,
    /// Wire value: `location_mismatch`.
    LocationMismatch,
    /// Wire value: `object_lock`.
    ObjectLock,
    /// Wire value: `other`.
    Other,
    /// Wire value: `ownership_enforced`.
    OwnershipEnforced,
    /// Wire value: `probe_failed`.
    ProbeFailed,
    /// Wire value: `probe_object`.
    ProbeObject,
    /// Wire value: `probe_storage_class`.
    ProbeStorageClass,
    /// Wire value: `public_access_block`.
    PublicAccessBlock,
    /// Wire value: `region`.
    Region,
    /// Wire value: `replication`.
    Replication,
    /// Wire value: `request_metrics`.
    RequestMetrics,
    /// Wire value: `request_payment`.
    RequestPayment,
    /// Wire value: `transcripts_support`.
    TranscriptsSupport,
    /// Wire value: `trust_ingest_role`.
    TrustIngestRole,
    /// Wire value: `trust_maintenance_role`.
    TrustMaintenanceRole,
    /// Wire value: `trust_media_erasure_role`.
    TrustMediaErasureRole,
    /// Wire value: `trust_read_role`.
    TrustReadRole,
    /// Wire value: `trust_transcripts_role`.
    TrustTranscriptsRole,
    /// Wire value: `trust_transcripts_verify_role`.
    TrustTranscriptsVerifyRole,
    /// Wire value: `trust_verify_role`.
    TrustVerifyRole,
    /// Wire value: `versioning`.
    Versioning,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaExternalStorageFailedCheckCheck {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::AlreadyRegistered => "already_registered",
            Self::AssumeRole => "assume_role",
            Self::BucketEmpty => "bucket_empty",
            Self::BucketNotConfirmed => "bucket_not_confirmed",
            Self::BucketPolicy => "bucket_policy",
            Self::BucketSettings => "bucket_settings",
            Self::DefaultEncryption => "default_encryption",
            Self::DeletionPolicy => "deletion_policy",
            Self::Encryption => "encryption",
            Self::GrantMismatch => "grant_mismatch",
            Self::KeyUsable => "key_usable",
            Self::KmsKeyRefused => "kms_key_refused",
            Self::LifecycleNoArchive => "lifecycle_no_archive",
            Self::LifecycleRules => "lifecycle_rules",
            Self::LifecycleTemplate => "lifecycle_template",
            Self::LocationMismatch => "location_mismatch",
            Self::ObjectLock => "object_lock",
            Self::Other => "other",
            Self::OwnershipEnforced => "ownership_enforced",
            Self::ProbeFailed => "probe_failed",
            Self::ProbeObject => "probe_object",
            Self::ProbeStorageClass => "probe_storage_class",
            Self::PublicAccessBlock => "public_access_block",
            Self::Region => "region",
            Self::Replication => "replication",
            Self::RequestMetrics => "request_metrics",
            Self::RequestPayment => "request_payment",
            Self::TranscriptsSupport => "transcripts_support",
            Self::TrustIngestRole => "trust_ingest_role",
            Self::TrustMaintenanceRole => "trust_maintenance_role",
            Self::TrustMediaErasureRole => "trust_media_erasure_role",
            Self::TrustReadRole => "trust_read_role",
            Self::TrustTranscriptsRole => "trust_transcripts_role",
            Self::TrustTranscriptsVerifyRole => "trust_transcripts_verify_role",
            Self::TrustVerifyRole => "trust_verify_role",
            Self::Versioning => "versioning",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "already_registered",
            "assume_role",
            "bucket_empty",
            "bucket_not_confirmed",
            "bucket_policy",
            "bucket_settings",
            "default_encryption",
            "deletion_policy",
            "encryption",
            "grant_mismatch",
            "key_usable",
            "kms_key_refused",
            "lifecycle_no_archive",
            "lifecycle_rules",
            "lifecycle_template",
            "location_mismatch",
            "object_lock",
            "other",
            "ownership_enforced",
            "probe_failed",
            "probe_object",
            "probe_storage_class",
            "public_access_block",
            "region",
            "replication",
            "request_metrics",
            "request_payment",
            "transcripts_support",
            "trust_ingest_role",
            "trust_maintenance_role",
            "trust_media_erasure_role",
            "trust_read_role",
            "trust_transcripts_role",
            "trust_transcripts_verify_role",
            "trust_verify_role",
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
            "already_registered" => Some(Self::AlreadyRegistered),
            "assume_role" => Some(Self::AssumeRole),
            "bucket_empty" => Some(Self::BucketEmpty),
            "bucket_not_confirmed" => Some(Self::BucketNotConfirmed),
            "bucket_policy" => Some(Self::BucketPolicy),
            "bucket_settings" => Some(Self::BucketSettings),
            "default_encryption" => Some(Self::DefaultEncryption),
            "deletion_policy" => Some(Self::DeletionPolicy),
            "encryption" => Some(Self::Encryption),
            "grant_mismatch" => Some(Self::GrantMismatch),
            "key_usable" => Some(Self::KeyUsable),
            "kms_key_refused" => Some(Self::KmsKeyRefused),
            "lifecycle_no_archive" => Some(Self::LifecycleNoArchive),
            "lifecycle_rules" => Some(Self::LifecycleRules),
            "lifecycle_template" => Some(Self::LifecycleTemplate),
            "location_mismatch" => Some(Self::LocationMismatch),
            "object_lock" => Some(Self::ObjectLock),
            "other" => Some(Self::Other),
            "ownership_enforced" => Some(Self::OwnershipEnforced),
            "probe_failed" => Some(Self::ProbeFailed),
            "probe_object" => Some(Self::ProbeObject),
            "probe_storage_class" => Some(Self::ProbeStorageClass),
            "public_access_block" => Some(Self::PublicAccessBlock),
            "region" => Some(Self::Region),
            "replication" => Some(Self::Replication),
            "request_metrics" => Some(Self::RequestMetrics),
            "request_payment" => Some(Self::RequestPayment),
            "transcripts_support" => Some(Self::TranscriptsSupport),
            "trust_ingest_role" => Some(Self::TrustIngestRole),
            "trust_maintenance_role" => Some(Self::TrustMaintenanceRole),
            "trust_media_erasure_role" => Some(Self::TrustMediaErasureRole),
            "trust_read_role" => Some(Self::TrustReadRole),
            "trust_transcripts_role" => Some(Self::TrustTranscriptsRole),
            "trust_transcripts_verify_role" => Some(Self::TrustTranscriptsVerifyRole),
            "trust_verify_role" => Some(Self::TrustVerifyRole),
            "versioning" => Some(Self::Versioning),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaExternalStorageFailedCheckCheck {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaExternalStorageFailedCheckCheck {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaExternalStorageFailedCheckCheck {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaExternalStorageFailedCheckCheck {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaExternalStorageFailedCheckCheck {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaExternalStorageFailedCheckCheck {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The part of your access grant that the check is about, such as `ingest`: on AWS, one of the IAM roles
/// your setup created; on Google Cloud, the grant to one of Anthropic's service accounts. `null` when
/// the check is not about one. New names may be added. The value is a name with no data of its own.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaExternalStorageFailedCheckRole {
    /// Wire value: `ingest`.
    Ingest,
    /// Wire value: `maintenance`.
    Maintenance,
    /// Wire value: `media_erasure`.
    MediaErasure,
    /// Wire value: `read`.
    Read,
    /// Wire value: `transcripts`.
    Transcripts,
    /// Wire value: `transcripts_verify`.
    TranscriptsVerify,
    /// Wire value: `verify`.
    Verify,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaExternalStorageFailedCheckRole {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ingest => "ingest",
            Self::Maintenance => "maintenance",
            Self::MediaErasure => "media_erasure",
            Self::Read => "read",
            Self::Transcripts => "transcripts",
            Self::TranscriptsVerify => "transcripts_verify",
            Self::Verify => "verify",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "ingest",
            "maintenance",
            "media_erasure",
            "read",
            "transcripts",
            "transcripts_verify",
            "verify",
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
            "ingest" => Some(Self::Ingest),
            "maintenance" => Some(Self::Maintenance),
            "media_erasure" => Some(Self::MediaErasure),
            "read" => Some(Self::Read),
            "transcripts" => Some(Self::Transcripts),
            "transcripts_verify" => Some(Self::TranscriptsVerify),
            "verify" => Some(Self::Verify),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaExternalStorageFailedCheckRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaExternalStorageFailedCheckRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaExternalStorageFailedCheckRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaExternalStorageFailedCheckRole {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaExternalStorageFailedCheckRole {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaExternalStorageFailedCheckRole {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The External Storage is `active` or `draining`, so this delete didn't erase it. The message says
/// what to do next. On `draining` storage this delete may have started a removal that can't be undone:
/// get the storage and read `status.removal_started`.
///
/// On the wire: a JSON object with `"error_code": "external_storage_in_use"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "external_storage_in_use"))]
#[non_exhaustive]
pub struct BetaExternalStorageInUseErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaExternalStorageInUseErrorDetails {
    /// Returns the `error_code` field. It is normally `external_storage_in_use`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The External Storage can't be deleted while an Enterprise Frontier Safeguards workspace policy lists
/// it as allowed storage.
///
/// On the wire: a JSON object with `"error_code": "external_storage_in_workspace_policy"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "external_storage_in_workspace_policy"))]
#[non_exhaustive]
pub struct BetaExternalStorageInWorkspacePolicyErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaExternalStorageInWorkspacePolicyErrorDetails {
    /// Returns the `error_code` field. It is normally `external_storage_in_workspace_policy`, but a
    /// newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// External Storage isn't available for this Workspace, so only `internal` storage is accepted. The
/// error's `message` says why.
///
/// On the wire: a JSON object with `"error_code": "external_storage_not_available"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "external_storage_not_available"))]
#[non_exhaustive]
pub struct BetaExternalStorageNotAvailableErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaExternalStorageNotAvailableErrorDetails {
    /// Returns the `error_code` field. It is normally `external_storage_not_available`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}
