// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum};

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownValue, organization::OrganizationRole},
    wire::{Rest, Wire},
};

/// The type of the [`OrganizationInvite::status`] field.
///
/// [`OrganizationInvite::status`]: field@crate::types::organization::invites::OrganizationInvite::status
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum InviteStatus {
    /// Wire value: `accepted`.
    Accepted,
    /// Wire value: `deleted`.
    Deleted,
    /// Wire value: `expired`.
    Expired,
    /// Wire value: `pending`.
    Pending,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl InviteStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Accepted => "accepted",
            Self::Deleted => "deleted",
            Self::Expired => "expired",
            Self::Pending => "pending",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["accepted", "deleted", "expired", "pending"]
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
            "accepted" => Some(Self::Accepted),
            "deleted" => Some(Self::Deleted),
            "expired" => Some(Self::Expired),
            "pending" => Some(Self::Pending),
            _ => None,
        }
    }
}

impl TryFrom<&str> for InviteStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for InviteStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for InviteStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for InviteStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for InviteStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for InviteStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Returned by [`Invites::create`] and [`Invites::retrieve`].
///
/// Also the item type of pages returned by [`Invites::list`].
///
/// On the wire: a JSON object with `"type": "invite"`.
///
/// [`Invites::create`]: crate::resources::organization::invites::Invites::create
/// [`Invites::retrieve`]: crate::resources::organization::invites::Invites::retrieve
/// [`Invites::list`]: crate::resources::organization::invites::Invites::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "invite")]
#[non_exhaustive]
pub struct OrganizationInvite {
    /// ID of the Invite.
    pub id: String,
    /// RFC 3339 datetime string indicating when the Invite was accepted, or null.
    #[wire(required)]
    pub accepted_at: Option<Timestamp>,
    /// Email of the User being invited.
    pub email: String,
    /// RFC 3339 datetime string indicating when the Invite expires.
    pub expires_at: Timestamp,
    /// RFC 3339 datetime string indicating when the Invite was created.
    pub invited_at: Timestamp,
    /// RBAC group IDs recorded on the Invite (Claude Enterprise organizations), to be assigned to the
    /// User when the Invite is accepted. `[]` when none.
    pub rbac_group_ids: Vec<String>,
    /// Organization role of the User.
    pub role: OrganizationRole,
    /// Status of the Invite.
    pub status: InviteStatus,
    pub(crate) rest: Rest,
}

impl OrganizationInvite {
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

/// Returned by [`Invites::delete`].
///
/// On the wire: a JSON object with `"type": "invite_deleted"`.
///
/// [`Invites::delete`]: crate::resources::organization::invites::Invites::delete
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "invite_deleted")]
#[non_exhaustive]
pub struct InviteDeleteResponse {
    /// ID of the Invite.
    #[deprecated(note = "Use `invite_id` instead; `id` always has the same value.")]
    pub id: String,
    /// ID of the Invite.
    pub invite_id: String,
    pub(crate) rest: Rest,
}

impl InviteDeleteResponse {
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

/// Role for the invited User.
///
/// The accepted values depend on the organization type. Console and API organizations accept `user`,
/// `developer`, `billing`, and `claude_code_user`; `admin` cannot be assigned through the API. Claude
/// Enterprise organizations accept `user` and `managed`; inviting with the `managed` role requires the
/// `write:rbac_groups` scope in addition to `write:members`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum InviteCreateRole {
    /// Wire value: `billing`.
    Billing,
    /// Wire value: `claude_code_user`.
    ClaudeCodeUser,
    /// Wire value: `developer`.
    Developer,
    /// Wire value: `managed`.
    Managed,
    /// Wire value: `user`.
    User,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl InviteCreateRole {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Billing => "billing",
            Self::ClaudeCodeUser => "claude_code_user",
            Self::Developer => "developer",
            Self::Managed => "managed",
            Self::User => "user",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "billing",
            "claude_code_user",
            "developer",
            "managed",
            "user",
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
            "billing" => Some(Self::Billing),
            "claude_code_user" => Some(Self::ClaudeCodeUser),
            "developer" => Some(Self::Developer),
            "managed" => Some(Self::Managed),
            "user" => Some(Self::User),
            _ => None,
        }
    }
}

impl TryFrom<&str> for InviteCreateRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for InviteCreateRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for InviteCreateRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for InviteCreateRole {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for InviteCreateRole {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for InviteCreateRole {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`Invites::create`](crate::resources::organization::invites::Invites::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Unknown keys in deserialized
/// JSON are kept and sent with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct InviteCreateParams {
    /// Email of the User.
    pub email: String,
    /// Role for the invited User.
    ///
    /// The accepted values depend on the organization type. Console and API organizations accept `user`,
    /// `developer`, `billing`, and `claude_code_user`; `admin` cannot be assigned through the API. Claude
    /// Enterprise organizations accept `user` and `managed`; inviting with the `managed` role requires
    /// the `write:rbac_groups` scope in addition to `write:members`.
    pub role: InviteCreateRole,
    /// RBAC group IDs to assign to the User when the Invite is accepted. A non-empty array is accepted
    /// only for a Claude Enterprise organization with RBAC groups, and requires the key to carry the
    /// `write:rbac_groups` scope.
    pub rbac_group_ids: Option<Vec<String>>,
    pub(crate) rest: Rest,
}

impl InviteCreateParams {
    /// Email of the User.
    #[must_use]
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = value.into();
        self.rest.reset(Self::SHAPE, "email");
        self
    }

    /// Role for the invited User.
    ///
    /// See the [`role`](field@Self::role) field for details.
    #[must_use]
    pub fn role(mut self, value: impl Into<InviteCreateRole>) -> Self {
        self.role = value.into();
        self.rest.reset(Self::SHAPE, "role");
        self
    }

    /// RBAC group IDs to assign to the User when the Invite is accepted. A non-empty array is accepted
    /// only for a Claude Enterprise organization with RBAC groups, and requires the key to carry the
    /// `write:rbac_groups` scope.
    #[must_use]
    pub fn rbac_group_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.rbac_group_ids = value.into_option();
        self
    }

    /// Appends to [`rbac_group_ids`](field@Self::rbac_group_ids).
    #[must_use]
    pub fn add_rbac_group_id(mut self, value: impl Into<String>) -> Self {
        self.rbac_group_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }
}

/// A builder for [`InviteCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `email`
/// - `role`
#[must_use]
pub struct InviteCreateParamsBuilder<_S>(InviteCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum email {}

    #[derive(Debug)]
    pub enum role {}

    impl InviteCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](InviteCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> InviteCreateParamsBuilder<(Unset<email>, Unset<role>)> {
            let blank = Self {
                email: Wire::empty(),
                role: Wire::empty(),
                rbac_group_ids: Wire::empty(),
                rest: Rest::NONE,
            };
            InviteCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> InviteCreateParamsBuilder<(_S1, _S2)> {
    /// Email of the User.
    #[inline]
    pub fn email(mut self, value: impl Into<String>) -> InviteCreateParamsBuilder<(Set, _S2)> {
        self.0 = self.0.email(value);
        InviteCreateParamsBuilder(self.0, PhantomData)
    }

    /// Role for the invited User.
    #[inline]
    pub fn role(
        mut self,
        value: impl Into<InviteCreateRole>,
    ) -> InviteCreateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.role(value);
        InviteCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> InviteCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> InviteCreateParamsBuilder<_S> {
    /// RBAC group IDs to assign to the User when the Invite is accepted. A non-empty array is accepted
    /// only for a Claude Enterprise organization with RBAC groups, and requires the key to carry the
    /// `write:rbac_groups` scope.
    #[inline]
    pub fn rbac_group_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.rbac_group_ids(value);
        self
    }

    /// Appends to [`rbac_group_ids`](field@InviteCreateParams::rbac_group_ids).
    #[inline]
    pub fn add_rbac_group_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_rbac_group_id(value);
        self
    }

    /// Sets a field by its JSON name, as [`InviteCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for InviteCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for InviteCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("InviteCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Invites::retrieve`](crate::resources::organization::invites::Invites::retrieve).
///
/// `invite_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. This
/// struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InviteRetrieveParams {
    /// ID of the Invite.
    pub invite_id: String,
}

impl InviteRetrieveParams {
    /// Creates the params from the required `invite_id`.
    #[must_use]
    pub fn new(invite_id: impl Into<String>) -> Self {
        Self {
            invite_id: invite_id.into(),
        }
    }
}

impl IntoParams<InviteRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<InviteRetrieveParams> {
        InviteRetrieveParams::new(self)
    }
}

impl IntoParams<InviteRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<InviteRetrieveParams> {
        InviteRetrieveParams::new(self)
    }
}

impl IntoParams<InviteRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<InviteRetrieveParams> {
        InviteRetrieveParams::new(self)
    }
}

/// The element type of the `statuses` parameter of [`InviteListParams`].
///
/// [`InviteListParams`]: crate::types::organization::invites::InviteListParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum InviteListStatus {
    /// Wire value: `accepted`.
    Accepted,
    /// Wire value: `expired`.
    Expired,
    /// Wire value: `pending`.
    Pending,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl InviteListStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Accepted => "accepted",
            Self::Expired => "expired",
            Self::Pending => "pending",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["accepted", "expired", "pending"]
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
            "accepted" => Some(Self::Accepted),
            "expired" => Some(Self::Expired),
            "pending" => Some(Self::Pending),
            _ => None,
        }
    }
}

impl TryFrom<&str> for InviteListStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for InviteListStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for InviteListStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for InviteListStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for InviteListStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for InviteListStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`Invites::list`](crate::resources::organization::invites::Invites::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct InviteListParams {
    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately after this object.
    ///
    /// Sent as the `after_id` query parameter.
    pub after_id: Option<String>,
    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately before this object.
    ///
    /// Sent as the `before_id` query parameter.
    pub before_id: Option<String>,
    /// Filter by the email address the Invite was sent to. Matches the same way as the Users list's
    /// `email` filter (normalized, case-insensitive).
    ///
    /// Sent as the `email` query parameter.
    pub email: Option<String>,
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `1000`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Filter to items whose `role` equals one of the supplied values. Repeatable; values are OR'ed together.
    ///
    /// Accepted values depend on the organization type: Console and API organizations accept `user`,
    /// `developer`, `billing`, `admin`, and `claude_code_user`; Claude Enterprise organizations accept
    /// `user`, `owner`, `primary_owner`, `membership_admin`, and `managed`.
    ///
    /// Sent as the `roles[]` query parameter, once for each item.
    pub roles: Option<Vec<String>>,
    /// Filter by Invite status. Repeatable; values are OR'ed together. Omit to return `pending`, `accepted`,
    /// and `expired` Invites alike.
    ///
    /// Sent as the `statuses[]` query parameter, once for each item.
    pub statuses: Option<Vec<InviteListStatus>>,
}

impl InviteListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately after this object.
    #[must_use]
    pub fn after_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.after_id = value.into_option();
        self
    }

    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately before this object.
    #[must_use]
    pub fn before_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.before_id = value.into_option();
        self
    }

    /// Filter by the email address the Invite was sent to. Matches the same way as the Users list's
    /// `email` filter (normalized, case-insensitive).
    #[must_use]
    pub fn email(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.email = value.into_option();
        self
    }

    /// Number of items to return per page.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Filter to items whose `role` equals one of the supplied values. Repeatable; values are OR'ed together.
    ///
    /// See the [`roles`](field@Self::roles) field for details.
    #[must_use]
    pub fn roles(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.roles = value.into_option();
        self
    }

    /// Filter by Invite status. Repeatable; values are OR'ed together. Omit to return `pending`, `accepted`,
    /// and `expired` Invites alike.
    #[must_use]
    pub fn statuses(mut self, value: impl crate::IntoOption<Vec<InviteListStatus>>) -> Self {
        self.statuses = value.into_option();
        self
    }

    /// Appends to [`roles`](field@Self::roles).
    #[must_use]
    pub fn add_role(mut self, value: impl Into<String>) -> Self {
        self.roles.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`statuses`](field@Self::statuses).
    #[must_use]
    pub fn add_status(mut self, value: impl Into<InviteListStatus>) -> Self {
        self.statuses.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`Invites::delete`](crate::resources::organization::invites::Invites::delete).
///
/// `invite_id` is the only required value, so the method also accepts it alone: `delete("…")`. This struct
/// exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InviteDeleteParams {
    /// ID of the Invite.
    pub invite_id: String,
}

impl InviteDeleteParams {
    /// Creates the params from the required `invite_id`.
    #[must_use]
    pub fn new(invite_id: impl Into<String>) -> Self {
        Self {
            invite_id: invite_id.into(),
        }
    }
}

impl IntoParams<InviteDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<InviteDeleteParams> {
        InviteDeleteParams::new(self)
    }
}

impl IntoParams<InviteDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<InviteDeleteParams> {
        InviteDeleteParams::new(self)
    }
}

impl IntoParams<InviteDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<InviteDeleteParams> {
        InviteDeleteParams::new(self)
    }
}

impl InviteCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.invites.create",
                    "/v1/organizations/invites",
                )
                .created_id("anthropic.organization.invite.id", "id")
            },
            http::Method::POST,
            "/v1/organizations/invites",
        )
        .json(self)
    }
}

impl InviteRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/invites/{}",
            crate::dispatch::path_segment("invite_id", &self.invite_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.invites.retrieve",
                    "/v1/organizations/invites/{invite_id}",
                )
                .path_ids(&["anthropic.organization.invite.id"])
            },
            http::Method::GET,
            path,
        ))
    }
}

impl InviteListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.invites.list",
                    "/v1/organizations/invites",
                )
                .query(&[
                    "after_id",
                    "before_id",
                    "email",
                    "limit",
                    "roles",
                    "statuses",
                ])
            },
            http::Method::GET,
            "/v1/organizations/invites",
        )
        .query("after_id", &self.after_id)
        .query("before_id", &self.before_id)
        .query("email", &self.email)
        .query("limit", &self.limit)
        .query("roles", &self.roles)
        .query("statuses", &self.statuses)
    }
}

impl InviteDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/invites/{}",
            crate::dispatch::path_segment("invite_id", &self.invite_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.invites.delete",
                    "/v1/organizations/invites/{invite_id}",
                )
                .path_ids(&["anthropic.organization.invite.id"])
            },
            http::Method::DELETE,
            path,
        ))
    }
}

#[doc(no_inline)]
pub use crate::types::shared::AlreadyMemberErrorDetails;

#[doc(no_inline)]
pub use crate::types::shared::CannotInviteEmailsWithUnverifiedDomainsErrorDetails;

#[doc(no_inline)]
pub use crate::types::shared::EmailDomainNotAllowedErrorDetails;

#[doc(no_inline)]
pub use crate::types::shared::InviteAlreadyExistsErrorDetails;
