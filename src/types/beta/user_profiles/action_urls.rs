// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::marker::PhantomData;

use serde_json::Value;
use wire_derive::{Object, Union};

use crate::{
    Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownVariant, beta::AnthropicBeta},
    wire::{Rest, Wire},
};

/// The action that the person who opens the URL takes, discriminated by `type`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaUserProfileAction {
    /// The end-user that the profile represents enrolls in a program.
    ///
    /// `"type": "enroll_end_user"`
    #[wire("enroll_end_user")]
    EnrollEndUser(BetaUserProfileEnrollEndUserAction),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaUserProfileAction {
    /// Creates a value whose `type` field is `enroll_end_user`.
    ///
    /// The end-user that the profile represents enrolls in a program.
    #[must_use]
    #[inline]
    pub fn enroll_end_user() -> Self {
        Self::EnrollEndUser(BetaUserProfileEnrollEndUserAction::new())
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
            Self::EnrollEndUser(_) => "enroll_end_user",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaUserProfileEnrollEndUserAction> for BetaUserProfileAction {
    #[inline]
    fn from(value: BetaUserProfileEnrollEndUserAction) -> Self {
        Self::EnrollEndUser(value)
    }
}

impl TryFrom<serde_json::Value> for BetaUserProfileAction {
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

/// A URL to give to the person who takes the requested action.
///
/// On the wire: a JSON object with `"type": "user_profile_action_url"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "user_profile_action_url")]
#[non_exhaustive]
pub struct BetaUserProfileActionUrl {
    /// When the URL stops working, in RFC 3339 format.
    pub expires_at: Timestamp,
    /// The URL to give to the person who takes the action. Anyone who holds it can open it until `expires_at`.
    #[wire(secret)]
    pub url: String,
    pub(crate) rest: Rest,
}

impl BetaUserProfileActionUrl {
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

/// The end-user that the profile represents enrolls in a program.
///
/// On the wire: a JSON object with `"type": "enroll_end_user"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "enroll_end_user")]
#[non_exhaustive]
pub struct BetaUserProfileEnrollEndUserAction {
    pub(crate) rest: Rest,
}

impl BetaUserProfileEnrollEndUserAction {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Parameters for [`ActionUrls::create`](crate::resources::beta::user_profiles::action_urls::ActionUrls::create).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct ActionUrlCreateParams {
    /// The ID of the user profile the action is for (`uprof_...`).
    #[wire(beside)]
    pub user_profile_id: String,
    /// The action that the person who opens the URL takes.
    pub action: BetaUserProfileAction,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    #[wire(beside)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl ActionUrlCreateParams {
    /// The action that the person who opens the URL takes.
    #[must_use]
    pub fn action(mut self, value: impl Into<BetaUserProfileAction>) -> Self {
        self.action = value.into();
        self.rest.reset(Self::SHAPE, "action");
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

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`ActionUrlCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `user_profile_id`
/// - `action`
#[must_use]
pub struct ActionUrlCreateParamsBuilder<_S>(ActionUrlCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum user_profile_id {}

    #[derive(Debug)]
    pub enum action {}

    impl ActionUrlCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](ActionUrlCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> ActionUrlCreateParamsBuilder<(Unset<user_profile_id>, Unset<action>)> {
            let blank = Self {
                user_profile_id: Wire::empty(),
                action: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            ActionUrlCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> ActionUrlCreateParamsBuilder<(_S1, _S2)> {
    /// Sets [`user_profile_id`](field@ActionUrlCreateParams::user_profile_id).
    #[inline]
    pub fn user_profile_id(
        mut self,
        value: impl Into<String>,
    ) -> ActionUrlCreateParamsBuilder<(Set, _S2)> {
        self.0.user_profile_id = value.into();
        ActionUrlCreateParamsBuilder(self.0, PhantomData)
    }

    /// The action that the person who opens the URL takes.
    #[inline]
    pub fn action(
        mut self,
        value: impl Into<BetaUserProfileAction>,
    ) -> ActionUrlCreateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.action(value);
        ActionUrlCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> ActionUrlCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> ActionUrlCreateParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Appends to [`betas`](field@ActionUrlCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`ActionUrlCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for ActionUrlCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ActionUrlCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ActionUrlCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl ActionUrlCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/user_profiles/{}/action_urls",
            crate::dispatch::path_segment("user_profile_id", &self.user_profile_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.user_profiles.action_urls.create",
                    "/v1/user_profiles/{user_profile_id}/action_urls",
                )
                .path_ids(&["anthropic.user_profile.id"])
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}
