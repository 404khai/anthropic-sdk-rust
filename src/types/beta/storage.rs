// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The bucket is already in use, or was in use recently. Name a different bucket.
///
/// On the wire: a JSON object with `"error_code": "storage_in_use"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_in_use"))]
#[non_exhaustive]
pub struct BetaStorageInUseErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaStorageInUseErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_in_use`, but a newer version of the API
    /// may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Anthropic has not approved keeping data in a customer-owned storage bucket for the organization,
/// project or user profile this request applies to, or has paused or withdrawn its approval. If you did
/// not expect this, contact Anthropic.
///
/// On the wire: a JSON object with `"error_code": "storage_not_approved"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_not_approved"))]
#[non_exhaustive]
pub struct BetaStorageNotApprovedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaStorageNotApprovedErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_not_approved`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The organization already has External Storage for this bucket that it has not deleted. List the organization's
/// External Storage to find it.
///
/// On the wire: a JSON object with `"error_code": "storage_already_registered"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_already_registered"))]
#[non_exhaustive]
pub struct BetaStorageAlreadyRegisteredErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaStorageAlreadyRegisteredErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_already_registered`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The Workspace has reached its limit of 100 different External Storage resources attached over its
/// lifetime. Detached storage counts toward the limit until it is deleted.
///
/// On the wire: a JSON object with `"error_code": "storage_attach_limit_reached"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_attach_limit_reached"))]
#[non_exhaustive]
pub struct BetaStorageAttachLimitReachedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaStorageAttachLimitReachedErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_attach_limit_reached`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Anthropic has no room for this External Storage at the moment. Contact your Anthropic account team.
///
/// On the wire: a JSON object with `"error_code": "storage_capacity_reached"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_capacity_reached"))]
#[non_exhaustive]
pub struct BetaStorageCapacityReachedErrorDetails {
    /// The request field at fault.
    #[wire(getter_name = "field_")]
    pub field: String,
    pub(crate) rest: Rest,
}

impl BetaStorageCapacityReachedErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_capacity_reached`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Another request changed this storage setting while this one was running, so this request left it
/// as it is. Read the Workspace and send the request again if you still want the change.
///
/// On the wire: a JSON object with `"error_code": "storage_changed_concurrently"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_changed_concurrently"))]
#[non_exhaustive]
pub struct BetaStorageChangedConcurrentlyErrorDetails {
    /// The storage setting that changed.
    #[wire(getter_name = "field_")]
    pub field: String,
    pub(crate) rest: Rest,
}

impl BetaStorageChangedConcurrentlyErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_changed_concurrently`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// This External Storage can't be attached to the setting named in `field`. The error's `message` says why.
///
/// On the wire: a JSON object with `"error_code": "storage_not_attachable"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_not_attachable"))]
#[non_exhaustive]
pub struct BetaStorageNotAttachableErrorDetails {
    /// The request field at fault.
    #[wire(getter_name = "field_")]
    pub field: String,
    pub(crate) rest: Rest,
}

impl BetaStorageNotAttachableErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_not_attachable`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// This storage is bound to a different user profile from storage the Workspace has attached, or from
/// active or draining storage it once had for safeguards data. Detaching storage the Workspace uses
/// only for transcripts clears this. Detaching safeguards storage doesn't, so use a new Workspace instead.
///
/// On the wire: a JSON object with `"error_code": "storage_profile_still_required"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_profile_still_required"))]
#[non_exhaustive]
pub struct BetaStorageProfileStillRequiredErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaStorageProfileStillRequiredErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_profile_still_required`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The External Storage failed verification, so the request changed nothing. `failed_checks` lists what
/// to fix.
///
/// On the wire: a JSON object with `"error_code": "storage_verification_failed"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_verification_failed"))]
#[non_exhaustive]
pub struct BetaStorageVerificationFailedErrorDetails {
    /// One entry for each check that failed.
    #[wire(lazy)]
    pub failed_checks: Vec<BetaExternalStorageFailedCheck>,
    /// The request field at fault. Sent when the refused request is a Workspace's create or update.
    #[wire(getter_name = "field_")]
    pub field: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaStorageVerificationFailedErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_verification_failed`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}
