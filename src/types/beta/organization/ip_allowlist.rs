// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::marker::PhantomData;

use serde_json::Value;
use wire_derive::{Object, Union};

use crate::{
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownVariant, beta::AnthropicBeta},
    wire::{Rest, Wire},
};

/// The organization's IP allowlist.
///
/// On the wire: a JSON object with `"type": "ip_allowlist"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "ip_allowlist")]
#[non_exhaustive]
pub struct BetaIpAllowlist {
    /// Whether the list is enforced. Read-only: turn enforcement on or off in the organization's settings.
    #[wire(lazy)]
    pub enforcement: BetaIpAllowlistEnforcement,
    /// The allowed ranges in CIDR notation, sorted by their text.
    pub ip_ranges: Vec<String>,
    /// An opaque version of `ip_ranges`. Send it with a replace, so that the replace cannot overwrite
    /// a change made since this read.
    pub ip_ranges_version: String,
    pub(crate) rest: Rest,
}

impl BetaIpAllowlist {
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

/// The type of the [`BetaIpAllowlistEnforcementEnabled::admin_access`] field.
///
/// [`BetaIpAllowlistEnforcementEnabled::admin_access`]: field@crate::types::beta::organization::ip_allowlist::BetaIpAllowlistEnforcementEnabled::admin_access
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaIpAllowlistAdminAccess {
    /// People who manage the list may open its settings page from any address.
    ///
    /// `"type": "any_address"`
    #[wire("any_address")]
    AnyAddress(BetaIpAllowlistAdminAccessAnyAddress),
    /// People who manage the list must open its settings page from a listed address.
    ///
    /// `"type": "listed_addresses_only"`
    #[wire("listed_addresses_only")]
    ListedAddressesOnly(BetaIpAllowlistAdminAccessListedAddressesOnly),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaIpAllowlistAdminAccess {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::AnyAddress(_) => "any_address",
            Self::ListedAddressesOnly(_) => "listed_addresses_only",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaIpAllowlistAdminAccessAnyAddress> for BetaIpAllowlistAdminAccess {
    #[inline]
    fn from(value: BetaIpAllowlistAdminAccessAnyAddress) -> Self {
        Self::AnyAddress(value)
    }
}

impl From<BetaIpAllowlistAdminAccessListedAddressesOnly> for BetaIpAllowlistAdminAccess {
    #[inline]
    fn from(value: BetaIpAllowlistAdminAccessListedAddressesOnly) -> Self {
        Self::ListedAddressesOnly(value)
    }
}

/// People who manage the list may open its settings page from any address.
///
/// On the wire: a JSON object with `"type": "any_address"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "any_address")]
#[non_exhaustive]
pub struct BetaIpAllowlistAdminAccessAnyAddress {
    pub(crate) rest: Rest,
}

/// People who manage the list must open its settings page from a listed address.
///
/// On the wire: a JSON object with `"type": "listed_addresses_only"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "listed_addresses_only")]
#[non_exhaustive]
pub struct BetaIpAllowlistAdminAccessListedAddressesOnly {
    pub(crate) rest: Rest,
}

/// The type of the [`BetaIpAllowlist::enforcement`] field.
///
/// [`BetaIpAllowlist::enforcement`]: field@crate::types::beta::organization::ip_allowlist::BetaIpAllowlist::enforcement
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaIpAllowlistEnforcement {
    /// The organization's allowlist is enforced.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaIpAllowlistEnforcementEnabled),
    /// The organization's allowlist is not enforced.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaIpAllowlistEnforcementDisabled),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaIpAllowlistEnforcement {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaIpAllowlistEnforcementEnabled> for BetaIpAllowlistEnforcement {
    #[inline]
    fn from(value: BetaIpAllowlistEnforcementEnabled) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaIpAllowlistEnforcementDisabled> for BetaIpAllowlistEnforcement {
    #[inline]
    fn from(value: BetaIpAllowlistEnforcementDisabled) -> Self {
        Self::Disabled(value)
    }
}

/// The organization's allowlist is not enforced.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "disabled")]
#[non_exhaustive]
pub struct BetaIpAllowlistEnforcementDisabled {
    pub(crate) rest: Rest,
}

/// The organization's allowlist is enforced.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "enabled")]
#[non_exhaustive]
pub struct BetaIpAllowlistEnforcementEnabled {
    /// Whether people who manage the list may open its settings page from an address outside it, where
    /// that page is available. This does not exempt API keys.
    #[wire(lazy)]
    pub admin_access: BetaIpAllowlistAdminAccess,
    pub(crate) rest: Rest,
}

/// Parameters for [`IpAllowlist::retrieve`](crate::resources::beta::organization::ip_allowlist::IpAllowlist::retrieve).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct IpAllowlistRetrieveParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `admin-ip-allowlist-2026-10-22`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl IpAllowlistRetrieveParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `admin-ip-allowlist-2026-10-22`.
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

/// Parameters for [`IpAllowlist::update`](crate::resources::beta::organization::ip_allowlist::IpAllowlist::update).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct IpAllowlistUpdateParams {
    /// Every range the list should hold, each an IPv4 or IPv6 range in CIDR notation or a single address.
    /// The response returns each range in a normalized form, so `10.0.0.5/24` becomes `10.0.0.0/24`.
    pub ip_ranges: Vec<String>,
    /// The `ip_ranges_version` from the read or replace this change is based on.
    pub ip_ranges_version: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `admin-ip-allowlist-2026-10-22`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl IpAllowlistUpdateParams {
    /// Every range the list should hold, each an IPv4 or IPv6 range in CIDR notation or a single address.
    /// The response returns each range in a normalized form, so `10.0.0.5/24` becomes `10.0.0.0/24`.
    #[must_use]
    pub fn ip_ranges(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ip_ranges = value.into_iter().map(Into::into).collect();
        self.rest.reset(Self::SHAPE, "ip_ranges");
        self
    }

    /// The `ip_ranges_version` from the read or replace this change is based on.
    #[must_use]
    pub fn ip_ranges_version(mut self, value: impl Into<String>) -> Self {
        self.ip_ranges_version = value.into();
        self.rest.reset(Self::SHAPE, "ip_ranges_version");
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `admin-ip-allowlist-2026-10-22`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`ip_ranges`](field@Self::ip_ranges).
    #[must_use]
    pub fn add_ip_range(mut self, value: impl Into<String>) -> Self {
        self.ip_ranges.push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`IpAllowlistUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `ip_ranges`
/// - `ip_ranges_version`
#[must_use]
pub struct IpAllowlistUpdateParamsBuilder<_S>(IpAllowlistUpdateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum ip_ranges {}

    #[derive(Debug)]
    pub enum ip_ranges_version {}

    impl IpAllowlistUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](IpAllowlistUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> IpAllowlistUpdateParamsBuilder<(Unset<ip_ranges>, Unset<ip_ranges_version>)> {
            let blank = Self {
                ip_ranges: Wire::empty(),
                ip_ranges_version: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            IpAllowlistUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> IpAllowlistUpdateParamsBuilder<(_S1, _S2)> {
    /// Every range the list should hold, each an IPv4 or IPv6 range in CIDR notation or a single address.
    /// The response returns each range in a normalized form, so `10.0.0.5/24` becomes `10.0.0.0/24`.
    #[inline]
    pub fn ip_ranges(
        mut self,
        value: impl IntoIterator<Item = impl Into<String>>,
    ) -> IpAllowlistUpdateParamsBuilder<(Set, _S2)> {
        self.0 = self.0.ip_ranges(value);
        IpAllowlistUpdateParamsBuilder(self.0, PhantomData)
    }

    /// The `ip_ranges_version` from the read or replace this change is based on.
    #[inline]
    pub fn ip_ranges_version(
        mut self,
        value: impl Into<String>,
    ) -> IpAllowlistUpdateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.ip_ranges_version(value);
        IpAllowlistUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Appends to [`ip_ranges`](field@IpAllowlistUpdateParams::ip_ranges).
    #[inline]
    pub fn add_ip_range(
        mut self,
        value: impl Into<String>,
    ) -> IpAllowlistUpdateParamsBuilder<(Set, _S2)> {
        self.0 = self.0.add_ip_range(value);
        IpAllowlistUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> IpAllowlistUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> IpAllowlistUpdateParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `admin-ip-allowlist-2026-10-22`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@IpAllowlistUpdateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`IpAllowlistUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for IpAllowlistUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for IpAllowlistUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("IpAllowlistUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl IpAllowlistRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.ip_allowlist.retrieve",
                    "/v1/organizations/ip_allowlist",
                )
            },
            http::Method::GET,
            "/v1/organizations/ip_allowlist",
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "admin-ip-allowlist-2026-10-22",
        )
        .qualifiers(&[("beta", "true")])
    }
}

impl IpAllowlistUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.ip_allowlist.update",
                    "/v1/organizations/ip_allowlist",
                )
            },
            http::Method::POST,
            "/v1/organizations/ip_allowlist",
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "admin-ip-allowlist-2026-10-22",
        )
        .qualifiers(&[("beta", "true")])
        .json(self)
    }
}

#[doc(no_inline)]
pub use crate::types::beta::BetaIpAllowlistBusyErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaIpAllowlistCannotRemoveLastRangeErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaIpAllowlistChangesDisabledErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaIpAllowlistDuplicateRangeErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaIpAllowlistRangeTooBroadErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaIpAllowlistTooManyChangesErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaIpAllowlistTooManyRangesErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaIpAllowlistVersionMismatchErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaIpAllowlistWouldLockOutErrorDetails;
