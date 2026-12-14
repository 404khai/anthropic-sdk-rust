// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The direction that a list of user profiles is sorted in.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaUserProfileListOrder {
    /// Oldest first when `order_by` is `created_at`, or names in ascending order when `order_by` is `name`.
    ///
    /// Wire value: `asc`.
    Asc,
    /// Newest first when `order_by` is `created_at`, or names in descending order when `order_by` is
    /// `name`. This is the default.
    ///
    /// Wire value: `desc`.
    Desc,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaUserProfileListOrder {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["asc", "desc"]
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
            "asc" => Some(Self::Asc),
            "desc" => Some(Self::Desc),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaUserProfileListOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaUserProfileListOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaUserProfileListOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaUserProfileListOrder {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaUserProfileListOrder {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaUserProfileListOrder {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaUserProfileListOrder);

/// Sort field for listing user profiles: `created_at` (default) or `name` (case-insensitive; profiles
/// without a name sort last).
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaUserProfileListOrderBy {
    /// Sort by when each user profile was created. This is the default.
    ///
    /// Wire value: `created_at`.
    CreatedAt,
    /// Sort by `name`, ignoring the case of ASCII letters. Profiles without a name come last in either direction.
    ///
    /// Wire value: `name`.
    Name,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaUserProfileListOrderBy {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::CreatedAt => "created_at",
            Self::Name => "name",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["created_at", "name"]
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
            "created_at" => Some(Self::CreatedAt),
            "name" => Some(Self::Name),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaUserProfileListOrderBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaUserProfileListOrderBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaUserProfileListOrderBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaUserProfileListOrderBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaUserProfileListOrderBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaUserProfileListOrderBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaUserProfileListOrderBy);

/// Parameters for [`UserProfiles::list`](crate::resources::beta::user_profiles::UserProfiles::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct UserProfileListParams {
    /// Return only the user profiles whose `enforcement_status` is one of these values: `unrestricted`,
    /// `pending`, `restricted` or `banned`. Repeat the parameter to match any of several. With it set,
    /// a page may hold fewer than `limit` profiles, or none, and still carry a `next_page`: the service
    /// examines a bounded number of profiles per request, and only a null `next_page` means the listing
    /// is complete. Rejected with `invalid_request_error` under the `user-profiles-2026-09-04` and earlier
    /// beta headers. Fails with `overloaded_error` when a profile's enforcement actions cannot be read
    /// for the moment.
    ///
    /// Sent as the `enforcement_status[]` query parameter, once for each item.
    pub enforcement_status: Option<Vec<BetaUserProfileEnforcementStatus>>,
    /// The maximum number of user profiles to return, from 1 to 100\. Defaults to 20\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// The sort direction, applied to the field that `order_by` selects. Defaults to `desc`.
    ///
    /// Sent as the `order` query parameter.
    pub order: Option<BetaUserProfileListOrder>,
    /// The field to sort user profiles by, in the direction that `order` sets. Defaults to `created_at`.
    ///
    /// Sent as the `order_by` query parameter.
    pub order_by: Option<BetaUserProfileListOrderBy>,
    /// The cursor for the page to return, taken from `next_page` in a previous response.
    ///
    /// Leave it out to get the first page.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl UserProfileListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return only the user profiles whose `enforcement_status` is one of these values: `unrestricted`,
    /// `pending`, `restricted` or `banned`. Repeat the parameter to match any of several. With it set,
    /// a page may hold fewer than `limit` profiles, or none, and still carry a `next_page`: the service
    /// examines a bounded number of profiles per request, and only a null `next_page` means the listing
    /// is complete. Rejected with `invalid_request_error` under the `user-profiles-2026-09-04` and earlier
    /// beta headers. Fails with `overloaded_error` when a profile's enforcement actions cannot be read
    /// for the moment.
    #[must_use]
    pub fn enforcement_status(
        mut self,
        value: impl crate::IntoOption<Vec<BetaUserProfileEnforcementStatus>>,
    ) -> Self {
        self.enforcement_status = value.into_option();
        self
    }

    /// The maximum number of user profiles to return, from 1 to 100\. Defaults to 20\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// The sort direction, applied to the field that `order_by` selects. Defaults to `desc`.
    #[must_use]
    pub fn order(mut self, value: impl crate::IntoOption<BetaUserProfileListOrder>) -> Self {
        self.order = value.into_option();
        self
    }

    /// The field to sort user profiles by, in the direction that `order` sets. Defaults to `created_at`.
    #[must_use]
    pub fn order_by(mut self, value: impl crate::IntoOption<BetaUserProfileListOrderBy>) -> Self {
        self.order_by = value.into_option();
        self
    }

    /// The cursor for the page to return, taken from `next_page` in a previous response.
    ///
    /// See the [`page`](field@Self::page) field for details.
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

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`enforcement_status`](field@Self::enforcement_status).
    #[must_use]
    pub fn add_enforcement_status(
        mut self,
        value: impl Into<BetaUserProfileEnforcementStatus>,
    ) -> Self {
        self.enforcement_status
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
