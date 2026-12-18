// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    borrow::{Borrow, Cow},
    collections::BTreeMap,
};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant, beta::AnthropicBeta},
    wire::Rest,
};

/// Params and responses of `client.beta().user_profiles().action_urls()`.
///
/// - [`create`](crate::resources::beta::user_profiles::action_urls::ActionUrls::create) takes [`ActionUrlCreateParams`](crate::types::beta::user_profiles::action_urls::ActionUrlCreateParams) and returns [`BetaUserProfileActionUrl`](crate::types::beta::user_profiles::action_urls::BetaUserProfileActionUrl).
pub mod action_urls;
/// Params and responses of `client.beta().user_profiles().eligibility_lists()`.
///
/// - [`retrieve`](crate::resources::beta::user_profiles::eligibility_lists::EligibilityLists::retrieve) takes [`EligibilityListRetrieveParams`](crate::types::beta::user_profiles::eligibility_lists::EligibilityListRetrieveParams) and returns [`BetaEligibilityList`](crate::types::beta::user_profiles::eligibility_lists::BetaEligibilityList).
/// - [`list`](crate::resources::beta::user_profiles::eligibility_lists::EligibilityLists::list) takes [`EligibilityListListParams`](crate::types::beta::user_profiles::eligibility_lists::EligibilityListListParams) and returns pages of [`BetaEligibilityList`](crate::types::beta::user_profiles::eligibility_lists::BetaEligibilityList).
/// - [`download`](crate::resources::beta::user_profiles::eligibility_lists::EligibilityLists::download) takes [`EligibilityListDownloadParams`](crate::types::beta::user_profiles::eligibility_lists::EligibilityListDownloadParams) and returns a [`ByteStream`](crate::streaming::ByteStream).
pub mod eligibility_lists;
/// Params and responses of `client.beta().user_profiles().providers()`.
pub mod providers;

mod user_profile;
mod user_profile_create;
mod user_profile_cyber;
mod user_profile_enforcement;
mod user_profile_external;
mod user_profile_list;
mod user_profile_policy;
mod user_profile_update;

pub use user_profile::*;
pub use user_profile_create::*;
pub use user_profile_cyber::*;
pub use user_profile_enforcement::*;
pub use user_profile_external::*;
pub use user_profile_list::*;
pub use user_profile_policy::*;
pub use user_profile_update::*;

/// Returned by [`UserProfiles::delete`].
///
/// On the wire: a JSON object with `"type": "user_profile_deleted"`.
///
/// [`UserProfiles::delete`]: crate::resources::beta::user_profiles::UserProfiles::delete
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "user_profile_deleted")]
#[non_exhaustive]
pub struct BetaDeletedUserProfile {
    /// Identifier of the deleted user profile, prefixed `uprof_`.
    #[deprecated(note = "Use `user_profile_id` instead; `id` always has the same value.")]
    pub id: String,
    /// Identifier of the deleted user profile, prefixed `uprof_`.
    pub user_profile_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaDeletedUserProfile {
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
