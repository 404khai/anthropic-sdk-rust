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

/// Registered external OIDC identity provider.
///
/// Records an external IdP the organization trusts for the RFC 7523 jwt-bearer grant. The `issuer_url`
/// must match the JWT `iss` claim exactly.
///
/// On the wire: a JSON object with `"type": "federation_issuer"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "federation_issuer")]
#[non_exhaustive]
pub struct BetaFederationIssuer {
    /// Tagged ID of the federation issuer.
    pub id: String,
    /// If set, all rules referencing this issuer reject token exchange.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// Tagged ID (`user_`/`svac_`) of the actor that archived this issuer.
    #[wire(required)]
    pub archived_by_actor_id: Option<String>,
    /// Whether the jwt-bearer exchange enforces JTI single-use (replay protection) for tokens from this
    /// issuer. Applies only to assertions carrying a `jti` claim; tokens without one are accepted without
    /// single-use enforcement.
    pub check_jti: bool,
    /// When this issuer was created.
    pub created_at: Timestamp,
    /// Tagged ID (`user_`/`svac_`) of the actor that created this issuer.
    #[wire(required)]
    pub created_by_actor_id: Option<String>,
    /// The `iss` claim value. Incoming JWTs must match exactly.
    pub issuer_url: String,
    /// How signing keys are obtained for signature verification.
    #[wire(lazy)]
    pub jwks: BetaJwks,
    /// If set, Anthropic's JWKS poller has paused polling for this issuer after repeated fetch failures.
    /// Re-enable by sending `jwks_polling_disabled: false` via the issuer update endpoint (POST) once
    /// the upstream JWKS endpoint is fixed. An OAuth caller cannot send this when the issuer backs a
    /// rule with any scope other than `workspace:developer` or `workspace:inference`; use a Console session.
    #[wire(required)]
    pub jwks_polling_disabled_at: Option<Timestamp>,
    /// Maximum allowed iat→exp spread for assertions from this issuer (1-176400 seconds, i.e. up to
    /// 49h). Assertions must carry both `iat` and `exp`; a missing `iat` is rejected.
    pub max_jwt_lifetime_seconds: i64,
    /// Admin-chosen slug identifier.
    pub name: String,
    /// Live state of Anthropic's JWKS polling for this issuer. Populated on both single-issuer retrieval
    /// and list responses, including archived issuers. Typically null for inline-key issuers (no polling),
    /// or when poll status is temporarily unavailable or polling has not started yet.
    #[wire(required, lazy)]
    pub poll_status: Option<BetaFederationIssuerPollStatus>,
    /// When this issuer was last updated.
    pub updated_at: Timestamp,
    /// Tagged ID (`user_`/`svac_`) of the actor that last updated this issuer.
    #[wire(required)]
    pub updated_by_actor_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaFederationIssuer {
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

/// Status of automatic JWKS polling for a federation issuer.
///
/// Anthropic periodically fetches the issuer's signing keys in the background. These fields summarize
/// the most recent fetches so the health of the JWKS endpoint can be monitored.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaFederationIssuerPollStatus {
    /// Consecutive fetch failures since the last success.
    pub consecutive_failures: i64,
    /// When the last successful fetch completed.
    #[wire(required)]
    pub last_fetched_at: Option<Timestamp>,
    /// When the next fetch is scheduled. Null if paused.
    #[wire(required)]
    pub next_poll_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// The `jwks` parameter of [`IssuerCreateParams`] and [`IssuerUpdateParams`].
///
/// Also the type of the [`BetaFederationIssuer::jwks`] field.
///
/// [`IssuerCreateParams`]: crate::types::beta::organization::federation::issuers::IssuerCreateParams
/// [`IssuerUpdateParams`]: crate::types::beta::organization::federation::issuers::IssuerUpdateParams
/// [`BetaFederationIssuer::jwks`]: field@crate::types::beta::organization::federation::issuers::BetaFederationIssuer::jwks
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaJwks {
    /// JWKS via the issuer's OIDC discovery document.
    ///
    /// `"type": "discovery"`
    #[wire("discovery")]
    Discovery(BetaJwksDiscovery),
    /// JWKS fetched from a fixed endpoint.
    ///
    /// `"type": "explicit_url"`
    #[wire("explicit_url")]
    ExplicitUrl(BetaJwksExplicitUrl),
    /// JWKS supplied directly; no network fetch.
    ///
    /// `"type": "inline"`
    #[wire("inline")]
    Inline(BetaJwksInline),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaJwks {
    /// Creates a value whose `type` field is `discovery`.
    ///
    /// JWKS via the issuer's OIDC discovery document.
    #[must_use]
    #[inline]
    pub fn discovery() -> Self {
        Self::Discovery(BetaJwksDiscovery::new())
    }

    /// Creates a value whose `type` field is `explicit_url`.
    ///
    /// JWKS fetched from a fixed endpoint.
    #[must_use]
    pub fn explicit_url(url: impl Into<String>) -> Self {
        Self::ExplicitUrl(BetaJwksExplicitUrl::new(url))
    }

    /// Creates a value whose `type` field is `inline`.
    ///
    /// JWKS supplied directly; no network fetch.
    #[must_use]
    pub fn inline(keys: impl IntoIterator<Item = impl Into<Value>>) -> Self {
        Self::Inline(BetaJwksInline::new(keys))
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
            Self::Discovery(_) => "discovery",
            Self::ExplicitUrl(_) => "explicit_url",
            Self::Inline(_) => "inline",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `ca_cert_pem` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn ca_cert_pem(&self) -> Option<&str> {
        match self {
            Self::Discovery(value) => value.ca_cert_pem.as_deref().into_option(),
            Self::ExplicitUrl(value) => value.ca_cert_pem.as_deref().into_option(),
            Self::Unknown(value) => value.as_json()["ca_cert_pem"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaJwksDiscovery> for BetaJwks {
    #[inline]
    fn from(value: BetaJwksDiscovery) -> Self {
        Self::Discovery(value)
    }
}

impl From<BetaJwksExplicitUrl> for BetaJwks {
    #[inline]
    fn from(value: BetaJwksExplicitUrl) -> Self {
        Self::ExplicitUrl(value)
    }
}

impl From<BetaJwksInline> for BetaJwks {
    #[inline]
    fn from(value: BetaJwksInline) -> Self {
        Self::Inline(value)
    }
}

impl TryFrom<serde_json::Value> for BetaJwks {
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

impl<T: Into<BetaJwks>> From<T> for Nullable<BetaJwks> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

crate::optional::values!(BetaJwks);

/// JWKS via the issuer's OIDC discovery document.
///
/// On the wire: a JSON object with `"type": "discovery"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "discovery")]
#[non_exhaustive]
pub struct BetaJwksDiscovery {
    /// Optional custom CA (PEM) for TLS verification of the JWKS fetch.
    pub ca_cert_pem: Nullable<String>,
    /// Set when the discovery URL differs from `issuer_url`.
    pub discovery_base: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaJwksDiscovery {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Optional custom CA (PEM) for TLS verification of the JWKS fetch.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn ca_cert_pem(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.ca_cert_pem = value.into();
        self
    }

    /// Set when the discovery URL differs from `issuer_url`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn discovery_base(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.discovery_base = value.into();
        self
    }
}

/// JWKS fetched from a fixed endpoint.
///
/// On the wire: a JSON object with `"type": "explicit_url"`.
#[derive(Clone, Object)]
#[wire(both, tag = "explicit_url")]
#[non_exhaustive]
pub struct BetaJwksExplicitUrl {
    /// JWKS endpoint.
    pub url: String,
    /// Optional custom CA (PEM) for TLS verification of the JWKS fetch.
    pub ca_cert_pem: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaJwksExplicitUrl {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            ca_cert_pem: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Optional custom CA (PEM) for TLS verification of the JWKS fetch.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn ca_cert_pem(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.ca_cert_pem = value.into();
        self
    }
}

/// JWKS supplied directly; no network fetch.
///
/// On the wire: a JSON object with `"type": "inline"`.
#[derive(Clone, Object)]
#[wire(both, tag = "inline")]
#[non_exhaustive]
pub struct BetaJwksInline {
    /// Inline JWK objects.
    pub keys: Vec<Value>,
    pub(crate) rest: Rest,
}

impl BetaJwksInline {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(keys: impl IntoIterator<Item = impl Into<Value>>) -> Self {
        Self {
            keys: keys.into_iter().map(Into::into).collect(),
            rest: Rest::NONE,
        }
    }
}

/// Parameters for [`Issuers::create`](crate::resources::beta::organization::federation::issuers::Issuers::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct IssuerCreateParams {
    /// The `iss` claim value to match against.
    pub issuer_url: String,
    /// Slug identifier (lowercase, digits, hyphens). Unique within the organization; a duplicate name
    /// returns 409\.
    pub name: String,
    /// Whether the jwt-bearer exchange enforces JTI single-use (replay protection) for tokens from this
    /// issuer. Defaults to true. Applies only to assertions carrying a `jti` claim; tokens without one
    /// are accepted without single-use enforcement.
    pub check_jti: Nullable<bool>,
    /// How signing keys are obtained. Defaults to OIDC discovery.
    pub jwks: Option<BetaJwks>,
    /// Maximum allowed iat→exp spread for assertions from this issuer (1-176400 seconds, i.e. up to
    /// 49h). Defaults to 3600 (1h). Assertions must carry both `iat` and `exp`; a missing `iat` is rejected.
    pub max_jwt_lifetime_seconds: Nullable<i64>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl IssuerCreateParams {
    /// The `iss` claim value to match against.
    #[must_use]
    pub fn issuer_url(mut self, value: impl Into<String>) -> Self {
        self.issuer_url = value.into();
        self.rest.reset(Self::SHAPE, "issuer_url");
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

    /// Whether the jwt-bearer exchange enforces JTI single-use (replay protection) for tokens from this
    /// issuer. Defaults to true. Applies only to assertions carrying a `jti` claim; tokens without one
    /// are accepted without single-use enforcement.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn check_jti(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.check_jti = value.into();
        self
    }

    /// How signing keys are obtained. Defaults to OIDC discovery.
    #[must_use]
    pub fn jwks(mut self, value: impl crate::IntoOption<BetaJwks>) -> Self {
        self.jwks = value.into_option();
        self
    }

    /// Maximum allowed iat→exp spread for assertions from this issuer (1-176400 seconds, i.e. up to
    /// 49h). Defaults to 3600 (1h). Assertions must carry both `iat` and `exp`; a missing `iat` is rejected.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_jwt_lifetime_seconds(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_jwt_lifetime_seconds = value.into();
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

/// A builder for [`IssuerCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `issuer_url`
/// - `name`
#[must_use]
pub struct IssuerCreateParamsBuilder<_S>(IssuerCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum issuer_url {}

    #[derive(Debug)]
    pub enum name {}

    impl IssuerCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](IssuerCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> IssuerCreateParamsBuilder<(Unset<issuer_url>, Unset<name>)> {
            let blank = Self {
                issuer_url: Wire::empty(),
                name: Wire::empty(),
                check_jti: Wire::empty(),
                jwks: Wire::empty(),
                max_jwt_lifetime_seconds: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            IssuerCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> IssuerCreateParamsBuilder<(_S1, _S2)> {
    /// The `iss` claim value to match against.
    #[inline]
    pub fn issuer_url(mut self, value: impl Into<String>) -> IssuerCreateParamsBuilder<(Set, _S2)> {
        self.0 = self.0.issuer_url(value);
        IssuerCreateParamsBuilder(self.0, PhantomData)
    }

    /// Slug identifier (lowercase, digits, hyphens). Unique within the organization; a duplicate name
    /// returns 409\.
    #[inline]
    pub fn name(mut self, value: impl Into<String>) -> IssuerCreateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.name(value);
        IssuerCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> IssuerCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> IssuerCreateParamsBuilder<_S> {
    /// Whether the jwt-bearer exchange enforces JTI single-use (replay protection) for tokens from this
    /// issuer. Defaults to true. Applies only to assertions carrying a `jti` claim; tokens without one
    /// are accepted without single-use enforcement.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn check_jti(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.0 = self.0.check_jti(value);
        self
    }

    /// How signing keys are obtained. Defaults to OIDC discovery.
    #[inline]
    pub fn jwks(mut self, value: impl crate::IntoOption<BetaJwks>) -> Self {
        self.0 = self.0.jwks(value);
        self
    }

    /// Maximum allowed iat→exp spread for assertions from this issuer (1-176400 seconds, i.e. up to
    /// 49h). Defaults to 3600 (1h). Assertions must carry both `iat` and `exp`; a missing `iat` is rejected.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn max_jwt_lifetime_seconds(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.0 = self.0.max_jwt_lifetime_seconds(value);
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@IssuerCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`IssuerCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for IssuerCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for IssuerCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("IssuerCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Issuers::retrieve`](crate::resources::beta::organization::federation::issuers::Issuers::retrieve).
///
/// `federation_issuer_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct IssuerRetrieveParams {
    /// ID of the federation issuer.
    pub federation_issuer_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl IssuerRetrieveParams {
    /// Creates the params from the required `federation_issuer_id`.
    #[must_use]
    pub fn new(federation_issuer_id: impl Into<String>) -> Self {
        Self {
            federation_issuer_id: federation_issuer_id.into(),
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

impl IntoParams<IssuerRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<IssuerRetrieveParams> {
        IssuerRetrieveParams::new(self)
    }
}

impl IntoParams<IssuerRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<IssuerRetrieveParams> {
        IssuerRetrieveParams::new(self)
    }
}

impl IntoParams<IssuerRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<IssuerRetrieveParams> {
        IssuerRetrieveParams::new(self)
    }
}

/// Parameters for [`Issuers::update`](crate::resources::beta::organization::federation::issuers::Issuers::update).
///
/// `federation_issuer_id` is the only required value, so the method also accepts it alone: `update("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct IssuerUpdateParams {
    /// ID of the federation issuer to update.
    #[wire(beside)]
    pub federation_issuer_id: String,
    /// Whether the jwt-bearer exchange enforces JTI single-use (replay protection) for tokens from this
    /// issuer. Applies only to assertions carrying a `jti` claim; tokens without one are accepted without
    /// single-use enforcement.
    pub check_jti: Nullable<bool>,
    /// Replaces the `iss` claim value to match against. For discovery-mode issuers without a `discovery_base`,
    /// this is also the URL Anthropic fetches the OIDC discovery document and signing keys from, so
    /// changing it repoints the JWKS source. Changing the issuer URL to a well-known shared platform
    /// is rejected while any live rule under this issuer would not constrain tenant identity.
    pub issuer_url: Nullable<String>,
    /// Replaces the entire JWKS configuration.
    pub jwks: Nullable<BetaJwks>,
    /// Only `false` is accepted, to re-enable polling after the system pauses it. Polling is paused automatically;
    /// sending `true` is rejected.
    pub jwks_polling_disabled: Nullable<bool>,
    /// Maximum allowed iat→exp spread for assertions from this issuer (1-176400 seconds, i.e. up to
    /// 49h). Assertions must carry both `iat` and `exp`; a missing `iat` is rejected.
    pub max_jwt_lifetime_seconds: Nullable<i64>,
    /// Replaces the slug identifier (lowercase, digits, hyphens). Unique within the organization; a
    /// duplicate name returns 409\.
    pub name: Nullable<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl IssuerUpdateParams {
    /// Creates the params from the required `federation_issuer_id`.
    #[must_use]
    pub fn new(federation_issuer_id: impl Into<String>) -> Self {
        Self {
            federation_issuer_id: federation_issuer_id.into(),
            check_jti: Nullable::Unset,
            issuer_url: Nullable::Unset,
            jwks: Nullable::Unset,
            jwks_polling_disabled: Nullable::Unset,
            max_jwt_lifetime_seconds: Nullable::Unset,
            name: Nullable::Unset,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// Whether the jwt-bearer exchange enforces JTI single-use (replay protection) for tokens from this
    /// issuer. Applies only to assertions carrying a `jti` claim; tokens without one are accepted without
    /// single-use enforcement.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn check_jti(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.check_jti = value.into();
        self
    }

    /// Replaces the `iss` claim value to match against. For discovery-mode issuers without a `discovery_base`,
    /// this is also the URL Anthropic fetches the OIDC discovery document and signing keys from, so
    /// changing it repoints the JWKS source. Changing the issuer URL to a well-known shared platform
    /// is rejected while any live rule under this issuer would not constrain tenant identity.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn issuer_url(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.issuer_url = value.into();
        self
    }

    /// Replaces the entire JWKS configuration.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn jwks(mut self, value: impl crate::IntoNullable<BetaJwks>) -> Self {
        self.jwks = value.into();
        self
    }

    /// Only `false` is accepted, to re-enable polling after the system pauses it. Polling is paused automatically;
    /// sending `true` is rejected.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn jwks_polling_disabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.jwks_polling_disabled = value.into();
        self
    }

    /// Maximum allowed iat→exp spread for assertions from this issuer (1-176400 seconds, i.e. up to
    /// 49h). Assertions must carry both `iat` and `exp`; a missing `iat` is rejected.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_jwt_lifetime_seconds(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_jwt_lifetime_seconds = value.into();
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

impl IntoParams<IssuerUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<IssuerUpdateParams> {
        IssuerUpdateParams::new(self)
    }
}

impl IntoParams<IssuerUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<IssuerUpdateParams> {
        IssuerUpdateParams::new(self)
    }
}

impl IntoParams<IssuerUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<IssuerUpdateParams> {
        IssuerUpdateParams::new(self)
    }
}

/// Parameters for [`Issuers::list`](crate::resources::beta::organization::federation::issuers::Issuers::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct IssuerListParams {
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

impl IssuerListParams {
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

/// Parameters for [`Issuers::archive`](crate::resources::beta::organization::federation::issuers::Issuers::archive).
///
/// `federation_issuer_id` is the only required value, so the method also accepts it alone: `archive("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct IssuerArchiveParams {
    /// ID of the federation issuer to archive.
    pub federation_issuer_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl IssuerArchiveParams {
    /// Creates the params from the required `federation_issuer_id`.
    #[must_use]
    pub fn new(federation_issuer_id: impl Into<String>) -> Self {
        Self {
            federation_issuer_id: federation_issuer_id.into(),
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

impl IntoParams<IssuerArchiveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<IssuerArchiveParams> {
        IssuerArchiveParams::new(self)
    }
}

impl IntoParams<IssuerArchiveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<IssuerArchiveParams> {
        IssuerArchiveParams::new(self)
    }
}

impl IntoParams<IssuerArchiveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<IssuerArchiveParams> {
        IssuerArchiveParams::new(self)
    }
}

impl IssuerCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.federation.issuers.create",
                    "/v1/organizations/federation_issuers",
                )
                .created_id("anthropic.organization.federation_issuer.id", "id")
            },
            http::Method::POST,
            "/v1/organizations/federation_issuers",
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self)
    }
}

impl IssuerRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/federation_issuers/{}",
            crate::dispatch::path_segment("federation_issuer_id", &self.federation_issuer_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.federation.issuers.retrieve",
                    "/v1/organizations/federation_issuers/{federation_issuer_id}",
                )
                .path_ids(&["anthropic.organization.federation_issuer.id"])
            },
            http::Method::GET,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
    }
}

impl IssuerUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/federation_issuers/{}",
            crate::dispatch::path_segment("federation_issuer_id", &self.federation_issuer_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.federation.issuers.update",
                    "/v1/organizations/federation_issuers/{federation_issuer_id}",
                )
                .path_ids(&["anthropic.organization.federation_issuer.id"])
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl IssuerListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.federation.issuers.list",
                    "/v1/organizations/federation_issuers",
                )
                .query(&["include_archived", "limit", "page"])
            },
            http::Method::GET,
            "/v1/organizations/federation_issuers",
        )
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
    }
}

impl IssuerArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/federation_issuers/{}/archive",
            crate::dispatch::path_segment("federation_issuer_id", &self.federation_issuer_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.federation.issuers.archive",
                    "/v1/organizations/federation_issuers/{federation_issuer_id}/archive",
                )
                .path_ids(&["anthropic.organization.federation_issuer.id"])
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
    }
}
