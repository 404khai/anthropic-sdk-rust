// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The organization's IP allowlist is enforced, and the request came from an address outside it or from
/// an unknown address.
///
/// On the wire: a JSON object with `"error_code": "ip_not_in_allowed_range"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ip_not_in_allowed_range"))]
#[non_exhaustive]
pub struct BetaIpNotInAllowedRangeErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaIpNotInAllowedRangeErrorDetails {
    /// Returns the `error_code` field. It is normally `ip_not_in_allowed_range`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Other changes to the organization were in progress, so nothing was saved. Repeat the request.
///
/// On the wire: a JSON object with `"error_code": "ip_allowlist_busy"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ip_allowlist_busy"))]
#[non_exhaustive]
pub struct BetaIpAllowlistBusyErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaIpAllowlistBusyErrorDetails {
    /// Returns the `error_code` field. It is normally `ip_allowlist_busy`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The list cannot be empty while it is enforced. Add a range, or turn enforcement off first.
///
/// On the wire: a JSON object with `"error_code": "ip_allowlist_cannot_remove_last_range"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ip_allowlist_cannot_remove_last_range"))]
#[non_exhaustive]
pub struct BetaIpAllowlistCannotRemoveLastRangeErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaIpAllowlistCannotRemoveLastRangeErrorDetails {
    /// Returns the `error_code` field. It is normally `ip_allowlist_cannot_remove_last_range`, but a
    /// newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Anthropic sets this organization's IP allowlist, so only Anthropic support can change it.
///
/// On the wire: a JSON object with `"error_code": "ip_allowlist_changes_disabled"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ip_allowlist_changes_disabled"))]
#[non_exhaustive]
pub struct BetaIpAllowlistChangesDisabledErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaIpAllowlistChangesDisabledErrorDetails {
    /// Returns the `error_code` field. It is normally `ip_allowlist_changes_disabled`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Two elements of `ip_ranges` are the same network.
///
/// On the wire: a JSON object with `"error_code": "ip_allowlist_duplicate_range"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ip_allowlist_duplicate_range"))]
#[non_exhaustive]
pub struct BetaIpAllowlistDuplicateRangeErrorDetails {
    /// The network, normalized.
    pub ip_range: String,
    pub(crate) rest: Rest,
}

impl BetaIpAllowlistDuplicateRangeErrorDetails {
    /// Returns the `error_code` field. It is normally `ip_allowlist_duplicate_range`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// A range the request adds is broader than the API accepts.
///
/// On the wire: a JSON object with `"error_code": "ip_allowlist_range_too_broad"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ip_allowlist_range_too_broad"))]
#[non_exhaustive]
pub struct BetaIpAllowlistRangeTooBroadErrorDetails {
    /// The range, normalized.
    pub ip_range: String,
    /// The shortest prefix accepted for the range's IP version.
    pub min_prefix_length: i64,
    pub(crate) rest: Rest,
}

impl BetaIpAllowlistRangeTooBroadErrorDetails {
    /// Returns the `error_code` field. It is normally `ip_allowlist_range_too_broad`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The request adds and removes more ranges than one request can. Make the change over several requests.
///
/// On the wire: a JSON object with `"error_code": "ip_allowlist_too_many_changes"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ip_allowlist_too_many_changes"))]
#[non_exhaustive]
pub struct BetaIpAllowlistTooManyChangesErrorDetails {
    /// The number of ranges the request adds.
    pub added: i64,
    /// The most changes one request can make.
    pub max_changes: i64,
    /// The number of ranges the request removes.
    pub removed: i64,
    pub(crate) rest: Rest,
}

impl BetaIpAllowlistTooManyChangesErrorDetails {
    /// Returns the `error_code` field. It is normally `ip_allowlist_too_many_changes`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The list would grow past the most ranges it can hold.
///
/// On the wire: a JSON object with `"error_code": "ip_allowlist_too_many_ranges"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ip_allowlist_too_many_ranges"))]
#[non_exhaustive]
pub struct BetaIpAllowlistTooManyRangesErrorDetails {
    /// The most ranges the list can hold.
    pub max_ranges: i64,
    pub(crate) rest: Rest,
}

impl BetaIpAllowlistTooManyRangesErrorDetails {
    /// Returns the `error_code` field. It is normally `ip_allowlist_too_many_ranges`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The list has changed since `ip_ranges_version` was read, so nothing was saved. Read the list again.
///
/// On the wire: a JSON object with `"error_code": "ip_allowlist_version_mismatch"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ip_allowlist_version_mismatch"))]
#[non_exhaustive]
pub struct BetaIpAllowlistVersionMismatchErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaIpAllowlistVersionMismatchErrorDetails {
    /// Returns the `error_code` field. It is normally `ip_allowlist_version_mismatch`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The list is enforced, and the new list leaves out the address the request came from.
///
/// On the wire: a JSON object with `"error_code": "ip_allowlist_would_lock_out"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ip_allowlist_would_lock_out"))]
#[non_exhaustive]
pub struct BetaIpAllowlistWouldLockOutErrorDetails {
    /// The address the request came from.
    pub current_ip: String,
    pub(crate) rest: Rest,
}

impl BetaIpAllowlistWouldLockOutErrorDetails {
    /// Returns the `error_code` field. It is normally `ip_allowlist_would_lock_out`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}
