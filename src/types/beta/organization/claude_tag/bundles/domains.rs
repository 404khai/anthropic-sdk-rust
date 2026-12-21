// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant, beta::AnthropicBeta},
    wire::{Rest, Wire},
};

/// A network rule of a Bundle. It allows or blocks requests in the sessions that can use the Bundle.
///
/// On the wire: a JSON object with `"type": "bundle_domain"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "bundle_domain")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleDomain {
    /// The Bundle Domain's identifier. Starts with `apr_`.
    pub id: String,
    /// What happens to those requests.
    #[wire(lazy)]
    pub action: BetaClaudeTagBundleDomainAction,
    /// The Bundle's identifier. Starts with `capp_`.
    pub bundle_id: String,
    /// Time the Bundle Domain was created.
    pub created_at: Timestamp,
    /// The requests it covers.
    #[wire(rename = "match", lazy)]
    pub request_match: BetaClaudeTagBundleDomainMatch,
    /// True when this API cannot update or delete the Bundle Domain.
    pub read_only: bool,
    /// Time of the last change to the Bundle Domain.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagBundleDomain {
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

/// What happens to the requests. More types can be added.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaClaudeTagBundleDomainAction {
    /// Let the requests through.
    ///
    /// `"type": "allow"`
    #[wire("allow")]
    Allow(BetaClaudeTagBundleDomainAllow),
    /// Refuse the requests.
    ///
    /// `"type": "block"`
    #[wire("block")]
    Block(BetaClaudeTagBundleDomainBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClaudeTagBundleDomainAction {
    /// Creates a value whose `type` field is `allow`.
    ///
    /// Let the requests through.
    #[must_use]
    #[inline]
    pub fn allow() -> Self {
        Self::Allow(BetaClaudeTagBundleDomainAllow::new())
    }

    /// Creates a value whose `type` field is `block`.
    ///
    /// Refuse the requests.
    #[must_use]
    #[inline]
    pub fn block() -> Self {
        Self::Block(BetaClaudeTagBundleDomainBlock::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Allow(_) => "allow",
            Self::Block(_) => "block",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaClaudeTagBundleDomainAllow> for BetaClaudeTagBundleDomainAction {
    #[inline]
    fn from(value: BetaClaudeTagBundleDomainAllow) -> Self {
        Self::Allow(value)
    }
}

impl From<BetaClaudeTagBundleDomainBlock> for BetaClaudeTagBundleDomainAction {
    #[inline]
    fn from(value: BetaClaudeTagBundleDomainBlock) -> Self {
        Self::Block(value)
    }
}

impl TryFrom<Value> for BetaClaudeTagBundleDomainAction {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

crate::optional::values!(BetaClaudeTagBundleDomainAction);

/// Let the requests through.
///
/// On the wire: a JSON object with `"type": "allow"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "allow")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleDomainAllow {
    pub(crate) rest: Rest,
}

impl BetaClaudeTagBundleDomainAllow {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Refuse the requests.
///
/// On the wire: a JSON object with `"type": "block"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "block")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleDomainBlock {
    pub(crate) rest: Rest,
}

impl BetaClaudeTagBundleDomainBlock {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The requests that a Bundle Domain covers: those that fit every field.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaClaudeTagBundleDomainMatch {
    /// A CEL expression that the requests also fit. Null when there is none. This API cannot set it.
    #[wire(required)]
    pub condition: Option<String>,
    /// The hosts. An entry is a hostname, or `*.` followed by a domain, which covers the hosts under
    /// that domain and not the domain itself. `["*"]` covers every host. Never empty.
    pub hosts: Vec<String>,
    /// The HTTP methods. Null for every method.
    #[wire(required)]
    pub methods: Option<Vec<BetaClaudeTagBundleDomainMethod>>,
    /// RE2 regular expressions for the paths. Null for every path.
    #[wire(required)]
    pub path_patterns: Option<Vec<String>>,
    /// The ports. Null for every port.
    #[wire(required)]
    pub ports: Option<Vec<i32>>,
    pub(crate) rest: Rest,
}

/// The requests to cover.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaClaudeTagBundleDomainMatchParam {
    /// The hosts. An entry is a hostname, or `*.` followed by a domain. `*.example.com` does not cover
    /// `example.com` itself. To allow every host, send `["*"]`. You cannot use `*` in a block or with
    /// other hosts.
    pub hosts: Vec<String>,
    /// The HTTP methods. Null covers every method, including `POST` and `DELETE`. Defaults to `GET`,
    /// `HEAD`, and `OPTIONS` for an allow and to every method for a block.
    pub methods: Nullable<Vec<BetaClaudeTagBundleDomainMethod>>,
    /// RE2 regular expressions for the paths. A pattern can match anywhere in the path. Null, the default,
    /// covers every path.
    pub path_patterns: Nullable<Vec<String>>,
    /// The port numbers. Defaults to `[443]` for an allow, and to null, which covers every port, for
    /// a block. It cannot be null for an allow.
    pub ports: Nullable<Vec<i32>>,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagBundleDomainMatchParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(hosts: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            hosts: hosts.into_iter().map(Into::into).collect(),
            methods: Nullable::Unset,
            path_patterns: Nullable::Unset,
            ports: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// The HTTP methods. Null covers every method, including `POST` and `DELETE`. Defaults to `GET`,
    /// `HEAD`, and `OPTIONS` for an allow and to every method for a block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn methods(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaClaudeTagBundleDomainMethod>>,
    ) -> Self {
        self.methods = value.into();
        self
    }

    /// RE2 regular expressions for the paths. A pattern can match anywhere in the path. Null, the default,
    /// covers every path.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn path_patterns(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.path_patterns = value.into();
        self
    }

    /// The port numbers. Defaults to `[443]` for an allow, and to null, which covers every port, for
    /// a block. It cannot be null for an allow.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn ports(mut self, value: impl crate::IntoNullable<Vec<i32>>) -> Self {
        self.ports = value.into();
        self
    }
}

/// The requests to cover. A field left out is unchanged.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaClaudeTagBundleDomainMatchUpdate {
    /// The hosts, as the whole list. An entry is a hostname, or `*.` followed by a domain. `*.example.com`
    /// does not cover `example.com` itself. To allow every host, send `["*"]`. You cannot use `*` in
    /// a block or with other hosts.
    pub hosts: Option<Vec<String>>,
    /// The HTTP methods, as the whole list. Null covers every method, including `POST` and `DELETE`.
    pub methods: Nullable<Vec<BetaClaudeTagBundleDomainMethod>>,
    /// RE2 regular expressions for the paths, as the whole list. A pattern can match anywhere in the
    /// path. Null covers every path.
    pub path_patterns: Nullable<Vec<String>>,
    /// The port numbers, as the whole list. Null covers every port. It cannot be null for an allow.
    pub ports: Nullable<Vec<i32>>,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagBundleDomainMatchUpdate {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The hosts, as the whole list. An entry is a hostname, or `*.` followed by a domain. `*.example.com`
    /// does not cover `example.com` itself. To allow every host, send `["*"]`. You cannot use `*` in
    /// a block or with other hosts.
    #[must_use]
    pub fn hosts(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.hosts = value.into_option();
        self
    }

    /// The HTTP methods, as the whole list. Null covers every method, including `POST` and `DELETE`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn methods(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaClaudeTagBundleDomainMethod>>,
    ) -> Self {
        self.methods = value.into();
        self
    }

    /// RE2 regular expressions for the paths, as the whole list. A pattern can match anywhere in the
    /// path. Null covers every path.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn path_patterns(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.path_patterns = value.into();
        self
    }

    /// The port numbers, as the whole list. Null covers every port. It cannot be null for an allow.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn ports(mut self, value: impl crate::IntoNullable<Vec<i32>>) -> Self {
        self.ports = value.into();
        self
    }
}

crate::optional::values!(BetaClaudeTagBundleDomainMatchUpdate);

/// An HTTP method.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaClaudeTagBundleDomainMethod {
    /// Wire value: `GET`.
    Get,
    /// Wire value: `HEAD`.
    Head,
    /// Wire value: `POST`.
    Post,
    /// Wire value: `PUT`.
    Put,
    /// Wire value: `PATCH`.
    Patch,
    /// Wire value: `DELETE`.
    Delete,
    /// Wire value: `OPTIONS`.
    Options,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaClaudeTagBundleDomainMethod {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Get => "GET",
            Self::Head => "HEAD",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
            Self::Options => "OPTIONS",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["GET", "HEAD", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"]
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
            "GET" => Some(Self::Get),
            "HEAD" => Some(Self::Head),
            "POST" => Some(Self::Post),
            "PUT" => Some(Self::Put),
            "PATCH" => Some(Self::Patch),
            "DELETE" => Some(Self::Delete),
            "OPTIONS" => Some(Self::Options),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaClaudeTagBundleDomainMethod {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaClaudeTagBundleDomainMethod {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaClaudeTagBundleDomainMethod {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaClaudeTagBundleDomainMethod {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaClaudeTagBundleDomainMethod {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaClaudeTagBundleDomainMethod {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Confirms that a Bundle Domain was deleted.
///
/// On the wire: a JSON object with `"type": "bundle_domain_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "bundle_domain_deleted")]
#[non_exhaustive]
pub struct BetaClaudeTagDeletedBundleDomain {
    /// The identifier the Bundle Domain had.
    pub bundle_domain_id: String,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagDeletedBundleDomain {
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

/// Parameters for [`Domains::create`](crate::resources::beta::organization::claude_tag::bundles::domains::Domains::create).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct DomainCreateParams {
    /// The Bundle's identifier, starting with `capp_`.
    #[wire(beside)]
    pub bundle_id: String,
    /// The requests to cover.
    #[wire(rename = "match")]
    pub request_match: BetaClaudeTagBundleDomainMatchParam,
    /// What happens to those requests.
    pub action: BetaClaudeTagBundleDomainAction,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl DomainCreateParams {
    /// The requests to cover.
    #[must_use]
    pub fn request_match(mut self, value: impl Into<BetaClaudeTagBundleDomainMatchParam>) -> Self {
        self.request_match = value.into();
        self.rest.reset(Self::SHAPE, "match");
        self
    }

    /// What happens to those requests.
    #[must_use]
    pub fn action(mut self, value: impl Into<BetaClaudeTagBundleDomainAction>) -> Self {
        self.action = value.into();
        self.rest.reset(Self::SHAPE, "action");
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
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

/// A builder for [`DomainCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `bundle_id`
/// - `request_match`
/// - `action`
#[must_use]
pub struct DomainCreateParamsBuilder<_S>(DomainCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum bundle_id {}

    #[derive(Debug)]
    pub enum request_match {}

    #[derive(Debug)]
    pub enum action {}

    impl DomainCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](DomainCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> DomainCreateParamsBuilder<(Unset<bundle_id>, Unset<request_match>, Unset<action>)>
        {
            let blank = Self {
                bundle_id: Wire::empty(),
                request_match: Wire::empty(),
                action: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            DomainCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> DomainCreateParamsBuilder<(_S1, _S2, _S3)> {
    /// Sets [`bundle_id`](field@DomainCreateParams::bundle_id).
    #[inline]
    pub fn bundle_id(
        mut self,
        value: impl Into<String>,
    ) -> DomainCreateParamsBuilder<(Set, _S2, _S3)> {
        self.0.bundle_id = value.into();
        DomainCreateParamsBuilder(self.0, PhantomData)
    }

    /// The requests to cover.
    #[inline]
    pub fn request_match(
        mut self,
        value: impl Into<BetaClaudeTagBundleDomainMatchParam>,
    ) -> DomainCreateParamsBuilder<(_S1, Set, _S3)> {
        self.0 = self.0.request_match(value);
        DomainCreateParamsBuilder(self.0, PhantomData)
    }

    /// What happens to those requests.
    #[inline]
    pub fn action(
        mut self,
        value: impl Into<BetaClaudeTagBundleDomainAction>,
    ) -> DomainCreateParamsBuilder<(_S1, _S2, Set)> {
        self.0 = self.0.action(value);
        DomainCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> DomainCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> DomainCreateParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@DomainCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`DomainCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for DomainCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for DomainCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("DomainCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Domains::retrieve`](crate::resources::beta::organization::claude_tag::bundles::domains::Domains::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DomainRetrieveParams {
    /// The Bundle's identifier, starting with `capp_`.
    pub bundle_id: String,
    /// The Bundle Domain's identifier, starting with `apr_`.
    pub domain_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl DomainRetrieveParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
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

/// A builder for [`DomainRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `bundle_id`
/// - `domain_id`
#[must_use]
pub struct DomainRetrieveParamsBuilder<_S>(DomainRetrieveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum bundle_id {}

    #[derive(Debug)]
    pub enum domain_id {}

    impl DomainRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](DomainRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> DomainRetrieveParamsBuilder<(Unset<bundle_id>, Unset<domain_id>)> {
            let blank = Self {
                bundle_id: Wire::empty(),
                domain_id: Wire::empty(),
                betas: Wire::empty(),
            };
            DomainRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> DomainRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`bundle_id`](field@DomainRetrieveParams::bundle_id).
    #[inline]
    pub fn bundle_id(
        mut self,
        value: impl Into<String>,
    ) -> DomainRetrieveParamsBuilder<(Set, _S2)> {
        self.0.bundle_id = value.into();
        DomainRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`domain_id`](field@DomainRetrieveParams::domain_id).
    #[inline]
    pub fn domain_id(
        mut self,
        value: impl Into<String>,
    ) -> DomainRetrieveParamsBuilder<(_S1, Set)> {
        self.0.domain_id = value.into();
        DomainRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> DomainRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> DomainRetrieveParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@DomainRetrieveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for DomainRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for DomainRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("DomainRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Domains::update`](crate::resources::beta::organization::claude_tag::bundles::domains::Domains::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct DomainUpdateParams {
    /// The Bundle's identifier, starting with `capp_`.
    #[wire(beside)]
    pub bundle_id: String,
    /// The Bundle Domain's identifier, starting with `apr_`.
    #[wire(beside)]
    pub domain_id: String,
    /// What happens to those requests.
    pub action: Option<BetaClaudeTagBundleDomainAction>,
    /// The requests to cover.
    #[wire(rename = "match")]
    pub request_match: Option<BetaClaudeTagBundleDomainMatchUpdate>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl DomainUpdateParams {
    /// What happens to those requests.
    #[must_use]
    pub fn action(
        mut self,
        value: impl crate::IntoOption<BetaClaudeTagBundleDomainAction>,
    ) -> Self {
        self.action = value.into_option();
        self
    }

    /// The requests to cover.
    #[must_use]
    pub fn request_match(
        mut self,
        value: impl crate::IntoOption<BetaClaudeTagBundleDomainMatchUpdate>,
    ) -> Self {
        self.request_match = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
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

/// A builder for [`DomainUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `bundle_id`
/// - `domain_id`
#[must_use]
pub struct DomainUpdateParamsBuilder<_S>(DomainUpdateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum bundle_id {}

    #[derive(Debug)]
    pub enum domain_id {}

    impl DomainUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](DomainUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> DomainUpdateParamsBuilder<(Unset<bundle_id>, Unset<domain_id>)> {
            let blank = Self {
                bundle_id: Wire::empty(),
                domain_id: Wire::empty(),
                action: Wire::empty(),
                request_match: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            DomainUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> DomainUpdateParamsBuilder<(_S1, _S2)> {
    /// Sets [`bundle_id`](field@DomainUpdateParams::bundle_id).
    #[inline]
    pub fn bundle_id(mut self, value: impl Into<String>) -> DomainUpdateParamsBuilder<(Set, _S2)> {
        self.0.bundle_id = value.into();
        DomainUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`domain_id`](field@DomainUpdateParams::domain_id).
    #[inline]
    pub fn domain_id(mut self, value: impl Into<String>) -> DomainUpdateParamsBuilder<(_S1, Set)> {
        self.0.domain_id = value.into();
        DomainUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> DomainUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> DomainUpdateParamsBuilder<_S> {
    /// What happens to those requests.
    #[inline]
    pub fn action(
        mut self,
        value: impl crate::IntoOption<BetaClaudeTagBundleDomainAction>,
    ) -> Self {
        self.0 = self.0.action(value);
        self
    }

    /// The requests to cover.
    #[inline]
    pub fn request_match(
        mut self,
        value: impl crate::IntoOption<BetaClaudeTagBundleDomainMatchUpdate>,
    ) -> Self {
        self.0 = self.0.request_match(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@DomainUpdateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`DomainUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for DomainUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for DomainUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("DomainUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Domains::list`](crate::resources::beta::organization::claude_tag::bundles::domains::Domains::list).
///
/// `bundle_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DomainListParams {
    /// The Bundle's identifier, starting with `capp_`.
    pub bundle_id: String,
    /// Number of items to return per page, between 1 and 100\. Defaults to 20\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl DomainListParams {
    /// Creates the params from the required `bundle_id`.
    #[must_use]
    pub fn new(bundle_id: impl Into<String>) -> Self {
        Self {
            bundle_id: bundle_id.into(),
            limit: None,
            page: None,
            betas: None,
        }
    }

    /// Number of items to return per page, between 1 and 100\. Defaults to 20\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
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

impl IntoParams<DomainListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<DomainListParams> {
        DomainListParams::new(self)
    }
}

impl IntoParams<DomainListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<DomainListParams> {
        DomainListParams::new(self)
    }
}

impl IntoParams<DomainListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<DomainListParams> {
        DomainListParams::new(self)
    }
}

/// Parameters for [`Domains::delete`](crate::resources::beta::organization::claude_tag::bundles::domains::Domains::delete).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DomainDeleteParams {
    /// The Bundle's identifier, starting with `capp_`.
    pub bundle_id: String,
    /// The Bundle Domain's identifier, starting with `apr_`.
    pub domain_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl DomainDeleteParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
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

/// A builder for [`DomainDeleteParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `bundle_id`
/// - `domain_id`
#[must_use]
pub struct DomainDeleteParamsBuilder<_S>(DomainDeleteParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum bundle_id {}

    #[derive(Debug)]
    pub enum domain_id {}

    impl DomainDeleteParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](DomainDeleteParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> DomainDeleteParamsBuilder<(Unset<bundle_id>, Unset<domain_id>)> {
            let blank = Self {
                bundle_id: Wire::empty(),
                domain_id: Wire::empty(),
                betas: Wire::empty(),
            };
            DomainDeleteParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> DomainDeleteParamsBuilder<(_S1, _S2)> {
    /// Sets [`bundle_id`](field@DomainDeleteParams::bundle_id).
    #[inline]
    pub fn bundle_id(mut self, value: impl Into<String>) -> DomainDeleteParamsBuilder<(Set, _S2)> {
        self.0.bundle_id = value.into();
        DomainDeleteParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`domain_id`](field@DomainDeleteParams::domain_id).
    #[inline]
    pub fn domain_id(mut self, value: impl Into<String>) -> DomainDeleteParamsBuilder<(_S1, Set)> {
        self.0.domain_id = value.into();
        DomainDeleteParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> DomainDeleteParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> DomainDeleteParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@DomainDeleteParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for DomainDeleteParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for DomainDeleteParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("DomainDeleteParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl DomainCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/domains",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.domains.create",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/domains",
                )
                .path_ids(&["anthropic.organization.claude_tag.bundle.id"])
                .created_id("anthropic.organization.claude_tag.bundle.domain.id", "id")
            },
            http::Method::POST,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl DomainRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/domains/{}",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?,
            crate::dispatch::path_segment("domain_id", &self.domain_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.domains.retrieve",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/domains/{domain_id}",
                )
                .path_ids(&[
                    "anthropic.organization.claude_tag.bundle.id",
                    "anthropic.organization.claude_tag.bundle.domain.id",
                ])
            },
            http::Method::GET,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl DomainUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/domains/{}",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?,
            crate::dispatch::path_segment("domain_id", &self.domain_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.domains.update",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/domains/{domain_id}",
                )
                .path_ids(&[
                    "anthropic.organization.claude_tag.bundle.id",
                    "anthropic.organization.claude_tag.bundle.domain.id",
                ])
            },
            http::Method::POST,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl DomainListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/domains",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.domains.list",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/domains",
                )
                .query(&["limit", "page"])
                .path_ids(&["anthropic.organization.claude_tag.bundle.id"])
            },
            http::Method::GET,
            path,
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl DomainDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/domains/{}",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?,
            crate::dispatch::path_segment("domain_id", &self.domain_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.domains.delete",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/domains/{domain_id}",
                )
                .path_ids(&[
                    "anthropic.organization.claude_tag.bundle.id",
                    "anthropic.organization.claude_tag.bundle.domain.id",
                ])
            },
            http::Method::DELETE,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")]))
    }
}
