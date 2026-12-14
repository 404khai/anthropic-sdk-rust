// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum};

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownValue,
        beta::{AnthropicBeta, organization::BetaOrganizationRole},
    },
    wire::{Rest, Wire},
};

/// Returned by [`Users::retrieve`], [`Users::update`], and [`Users::sign_out`].
///
/// Also the item type of pages returned by [`Users::list`].
///
/// On the wire: a JSON object with `"type": "user"`.
///
/// [`Users::retrieve`]: crate::resources::beta::organization::users::Users::retrieve
/// [`Users::update`]: crate::resources::beta::organization::users::Users::update
/// [`Users::sign_out`]: crate::resources::beta::organization::users::Users::sign_out
/// [`Users::list`]: crate::resources::beta::organization::users::Users::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "user")]
#[non_exhaustive]
pub struct BetaOrganizationUser {
    /// ID of the User.
    pub id: String,
    /// RFC 3339 datetime string indicating when the User joined the Organization.
    pub added_at: Timestamp,
    /// Email of the User.
    pub email: String,
    /// Name of the User.
    pub name: String,
    /// Organization role of the User.
    pub role: BetaOrganizationRole,
    pub(crate) rest: Rest,
}

impl BetaOrganizationUser {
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

/// Returned by [`Users::remove`].
///
/// On the wire: a JSON object with `"type": "user_deleted"`.
///
/// [`Users::remove`]: crate::resources::beta::organization::users::Users::remove
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "user_deleted")]
#[non_exhaustive]
pub struct UserRemoveResponse {
    /// ID of the User.
    #[deprecated(note = "Use `user_id` instead; `id` always has the same value.")]
    pub id: String,
    /// ID of the User.
    pub user_id: String,
    pub(crate) rest: Rest,
}

impl UserRemoveResponse {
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

/// Parameters for [`Users::retrieve`](crate::resources::beta::organization::users::Users::retrieve).
///
/// `user_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. This struct
/// exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UserRetrieveParams {
    /// ID of the User.
    pub user_id: String,
}

impl UserRetrieveParams {
    /// Creates the params from the required `user_id`.
    #[must_use]
    pub fn new(user_id: impl Into<String>) -> Self {
        Self {
            user_id: user_id.into(),
        }
    }
}

impl IntoParams<UserRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<UserRetrieveParams> {
        UserRetrieveParams::new(self)
    }
}

impl IntoParams<UserRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<UserRetrieveParams> {
        UserRetrieveParams::new(self)
    }
}

impl IntoParams<UserRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<UserRetrieveParams> {
        UserRetrieveParams::new(self)
    }
}

/// New role for the User.
///
/// The accepted values depend on the organization type. Console and API organizations accept `user`,
/// `developer`, `billing`, and `claude_code_user`; `admin` cannot be assigned through the API. Claude
/// Enterprise organizations accept `user` and `managed`; changing a User's role to `managed` requires
/// the `write:rbac_groups` scope in addition to `write:members`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum UserUpdateRole {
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

impl UserUpdateRole {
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

impl TryFrom<&str> for UserUpdateRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for UserUpdateRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for UserUpdateRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for UserUpdateRole {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for UserUpdateRole {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for UserUpdateRole {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`Users::update`](crate::resources::beta::organization::users::Users::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct UserUpdateParams {
    /// ID of the User.
    #[wire(beside)]
    pub user_id: String,
    /// New role for the User.
    ///
    /// The accepted values depend on the organization type. Console and API organizations accept `user`,
    /// `developer`, `billing`, and `claude_code_user`; `admin` cannot be assigned through the API. Claude
    /// Enterprise organizations accept `user` and `managed`; changing a User's role to `managed` requires
    /// the `write:rbac_groups` scope in addition to `write:members`.
    pub role: UserUpdateRole,
    pub(crate) rest: Rest,
}

impl UserUpdateParams {
    /// New role for the User.
    ///
    /// See the [`role`](field@Self::role) field for details.
    #[must_use]
    pub fn role(mut self, value: impl Into<UserUpdateRole>) -> Self {
        self.role = value.into();
        self.rest.reset(Self::SHAPE, "role");
        self
    }
}

/// A builder for [`UserUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `user_id`
/// - `role`
#[must_use]
pub struct UserUpdateParamsBuilder<_S>(UserUpdateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum user_id {}

    #[derive(Debug)]
    pub enum role {}

    impl UserUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](UserUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> UserUpdateParamsBuilder<(Unset<user_id>, Unset<role>)> {
            let blank = Self {
                user_id: Wire::empty(),
                role: Wire::empty(),
                rest: Rest::NONE,
            };
            UserUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> UserUpdateParamsBuilder<(_S1, _S2)> {
    /// Sets [`user_id`](field@UserUpdateParams::user_id).
    #[inline]
    pub fn user_id(mut self, value: impl Into<String>) -> UserUpdateParamsBuilder<(Set, _S2)> {
        self.0.user_id = value.into();
        UserUpdateParamsBuilder(self.0, PhantomData)
    }

    /// New role for the User.
    #[inline]
    pub fn role(mut self, value: impl Into<UserUpdateRole>) -> UserUpdateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.role(value);
        UserUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> UserUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> UserUpdateParamsBuilder<_S> {
    /// Sets a field by its JSON name, as [`UserUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for UserUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for UserUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("UserUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Users::list`](crate::resources::beta::organization::users::Users::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct UserListParams {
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
    /// Filter by user email.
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
}

impl UserListParams {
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

    /// Filter by user email.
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

    /// Appends to [`roles`](field@Self::roles).
    #[must_use]
    pub fn add_role(mut self, value: impl Into<String>) -> Self {
        self.roles.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`Users::remove`](crate::resources::beta::organization::users::Users::remove).
///
/// `user_id` is the only required value, so the method also accepts it alone: `remove("…")`. This struct
/// exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UserRemoveParams {
    /// ID of the User.
    pub user_id: String,
}

impl UserRemoveParams {
    /// Creates the params from the required `user_id`.
    #[must_use]
    pub fn new(user_id: impl Into<String>) -> Self {
        Self {
            user_id: user_id.into(),
        }
    }
}

impl IntoParams<UserRemoveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<UserRemoveParams> {
        UserRemoveParams::new(self)
    }
}

impl IntoParams<UserRemoveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<UserRemoveParams> {
        UserRemoveParams::new(self)
    }
}

impl IntoParams<UserRemoveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<UserRemoveParams> {
        UserRemoveParams::new(self)
    }
}

/// Parameters for [`Users::sign_out`](crate::resources::beta::organization::users::Users::sign_out).
///
/// `user_id` is the only required value, so the method also accepts it alone: `sign_out("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UserSignOutParams {
    /// ID of the User.
    pub user_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `admin-user-sign-out-2026-10-08`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl UserSignOutParams {
    /// Creates the params from the required `user_id`.
    #[must_use]
    pub fn new(user_id: impl Into<String>) -> Self {
        Self {
            user_id: user_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `admin-user-sign-out-2026-10-08`.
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

impl IntoParams<UserSignOutParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<UserSignOutParams> {
        UserSignOutParams::new(self)
    }
}

impl IntoParams<UserSignOutParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<UserSignOutParams> {
        UserSignOutParams::new(self)
    }
}

impl IntoParams<UserSignOutParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<UserSignOutParams> {
        UserSignOutParams::new(self)
    }
}

impl UserRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/users/{}",
            crate::dispatch::path_segment("user_id", &self.user_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.users.retrieve",
                    "/v1/organizations/users/{user_id}",
                )
                .path_ids(&["anthropic.organization.user.id"])
            },
            http::Method::GET,
            path,
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl UserUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/users/{}",
            crate::dispatch::path_segment("user_id", &self.user_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.users.update",
                    "/v1/organizations/users/{user_id}",
                )
                .path_ids(&["anthropic.organization.user.id"])
            },
            http::Method::POST,
            path,
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl UserListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.users.list",
                    "/v1/organizations/users",
                )
                .query(&["after_id", "before_id", "email", "limit", "roles"])
            },
            http::Method::GET,
            "/v1/organizations/users",
        )
        .query("after_id", &self.after_id)
        .query("before_id", &self.before_id)
        .query("email", &self.email)
        .query("limit", &self.limit)
        .query("roles", &self.roles)
        .qualifiers(&[("beta", "true")])
    }
}

impl UserRemoveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/users/{}",
            crate::dispatch::path_segment("user_id", &self.user_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.users.remove",
                    "/v1/organizations/users/{user_id}",
                )
                .path_ids(&["anthropic.organization.user.id"])
            },
            http::Method::DELETE,
            path,
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl UserSignOutParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/users/{}/sign_out",
            crate::dispatch::path_segment("user_id", &self.user_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.users.sign_out",
                    "/v1/organizations/users/{user_id}/sign_out",
                )
                .path_ids(&["anthropic.organization.user.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "admin-user-sign-out-2026-10-08",
        )
        .qualifiers(&[("beta", "true")]))
    }
}

#[doc(no_inline)]
pub use crate::types::beta::BetaCannotSignOutManagedMemberErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaCannotSignOutMembershipAdminErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaCannotSignOutOwnerErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaCannotSignOutPrimaryOwnerErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaCannotSignOutPrivilegedMemberErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaCannotSignOutSelfErrorDetails;
