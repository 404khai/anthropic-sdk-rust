// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, collections::BTreeMap, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownValue, UnknownVariant,
        beta::{
            AnthropicBeta, BetaMonetaryAmount,
            agents::{
                BetaManagedAgentsAdvisor, BetaManagedAgentsExecutionIdentity,
                BetaManagedAgentsModelConfig, BetaManagedAgentsMultiagent20261001,
                BetaManagedAgentsMultiagent20261001Params, BetaManagedAgentsMultiagentAdvisor,
                BetaManagedAgentsMultiagentCoordinator,
                BetaManagedAgentsMultiagentCoordinatorParams,
                BetaManagedAgentsMultiagentInlineAgents, BetaManagedAgentsMultiagentSelfParams,
                BetaManagedAgentsMultiagentSubagentsDisabled,
                BetaManagedAgentsMultiagentWorkflowsDisabled, BetaManagedAgentsSessionThreadAgent,
                BetaManagedAgentsSkillParams,
            },
            sessions::{
                events::{
                    BetaManagedAgentsDocumentBlock, BetaManagedAgentsDocumentSource,
                    BetaManagedAgentsImageBlock, BetaManagedAgentsImageSource,
                    BetaManagedAgentsRubricParams, BetaManagedAgentsSearchResultBlock,
                    BetaManagedAgentsSessionUsageSnapshot, BetaManagedAgentsTextBlock,
                    BetaManagedAgentsUserContentBlock,
                    BetaManagedAgentsUserDefineOutcomeEventParams,
                    BetaManagedAgentsUserMessageEventParams,
                },
                resources::BetaManagedAgentsSessionResource,
            },
        },
    },
    wire::{Rest, Wire},
};

/// Params and responses of `client.beta().sessions().events()`.
///
/// - [`list`](crate::resources::beta::sessions::events::Events::list) takes [`EventListParams`](crate::types::beta::sessions::events::EventListParams) and returns pages of [`BetaManagedAgentsSessionEvent`](crate::types::beta::sessions::events::BetaManagedAgentsSessionEvent).
/// - [`send`](crate::resources::beta::sessions::events::Events::send) takes [`EventSendParams`](crate::types::beta::sessions::events::EventSendParams) and returns [`BetaManagedAgentsSendSessionEvents`](crate::types::beta::sessions::events::BetaManagedAgentsSendSessionEvents).
/// - [`stream`](crate::resources::beta::sessions::events::Events::stream) takes [`EventStreamParams`](crate::types::beta::sessions::events::EventStreamParams) and returns a stream of [`BetaManagedAgentsStreamSessionEvents`](crate::types::beta::sessions::events::BetaManagedAgentsStreamSessionEvents).
pub mod events;
/// Params and responses of `client.beta().sessions().resources()`.
///
/// - [`retrieve`](crate::resources::beta::sessions::resources::Resources::retrieve) takes [`ResourceRetrieveParams`](crate::types::beta::sessions::resources::ResourceRetrieveParams) and returns [`BetaManagedAgentsGetSessionResource`](crate::types::beta::sessions::resources::BetaManagedAgentsGetSessionResource).
/// - [`update`](crate::resources::beta::sessions::resources::Resources::update) takes [`ResourceUpdateParams`](crate::types::beta::sessions::resources::ResourceUpdateParams) and returns [`BetaManagedAgentsUpdateSessionResource`](crate::types::beta::sessions::resources::BetaManagedAgentsUpdateSessionResource).
/// - [`list`](crate::resources::beta::sessions::resources::Resources::list) takes [`ResourceListParams`](crate::types::beta::sessions::resources::ResourceListParams) and returns pages of [`BetaManagedAgentsSessionResource`](crate::types::beta::sessions::resources::BetaManagedAgentsSessionResource).
/// - [`delete`](crate::resources::beta::sessions::resources::Resources::delete) takes [`ResourceDeleteParams`](crate::types::beta::sessions::resources::ResourceDeleteParams) and returns [`BetaManagedAgentsDeleteSessionResource`](crate::types::beta::sessions::resources::BetaManagedAgentsDeleteSessionResource).
/// - [`add`](crate::resources::beta::sessions::resources::Resources::add) takes [`ResourceAddParams`](crate::types::beta::sessions::resources::ResourceAddParams) and returns [`BetaManagedAgentsFileResource`](crate::types::beta::sessions::resources::BetaManagedAgentsFileResource).
pub mod resources;
/// Params and responses of `client.beta().sessions().threads()`.
///
/// - [`retrieve`](crate::resources::beta::sessions::threads::Threads::retrieve) takes [`ThreadRetrieveParams`](crate::types::beta::sessions::threads::ThreadRetrieveParams) and returns [`BetaManagedAgentsSessionThread`](crate::types::beta::sessions::threads::BetaManagedAgentsSessionThread).
/// - [`list`](crate::resources::beta::sessions::threads::Threads::list) takes [`ThreadListParams`](crate::types::beta::sessions::threads::ThreadListParams) and returns pages of [`BetaManagedAgentsSessionThread`](crate::types::beta::sessions::threads::BetaManagedAgentsSessionThread).
/// - [`archive`](crate::resources::beta::sessions::threads::Threads::archive) takes [`ThreadArchiveParams`](crate::types::beta::sessions::threads::ThreadArchiveParams) and returns [`BetaManagedAgentsSessionThread`](crate::types::beta::sessions::threads::BetaManagedAgentsSessionThread).
pub mod threads;

mod agent;
mod delta;
mod multiagent;
mod session;
mod tool;

pub use agent::*;
pub use delta::*;
pub use multiagent::*;
pub use session::*;
pub use tool::*;

/// Platform advisor roster entry: a model the session's primary thread may consult mid-turn. At most
/// one per roster; the entry occupies the roster name `anthropic.advisor`.
///
/// On the wire: a JSON object with `"type": "advisor"`.
#[derive(Clone, Object)]
#[wire(request, tag = "advisor")]
#[non_exhaustive]
pub struct BetaManagedAgentsAdvisorParams {
    /// A Claude model id. The model must be permitted as an advisor for this agent's model.
    pub model: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsAdvisorParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(model: impl Into<String>) -> Self {
        Self {
            model: model.into(),
            rest: Rest::NONE,
        }
    }
}

/// Carried by the [`BetaManagedAgentsRepositoryCheckout::Branch`] variant.
///
/// On the wire: a JSON object with `"type": "branch"`.
///
/// [`BetaManagedAgentsRepositoryCheckout::Branch`]: variant@crate::types::beta::sessions::BetaManagedAgentsRepositoryCheckout::Branch
#[derive(Clone, Object)]
#[wire(both, tag = "branch")]
#[non_exhaustive]
pub struct BetaManagedAgentsBranchCheckout {
    /// Branch name to check out.
    pub name: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBranchCheckout {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            rest: Rest::NONE,
        }
    }
}

/// An enforced spend ceiling on a session. Discriminated on `type`; `limit` is the only kind currently supported.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBudget {
    /// A hard spend ceiling. The session stops issuing new model requests once the tracked list cost
    /// reaches `max_list_cost`.
    ///
    /// `"type": "limit"`
    #[wire("limit")]
    Limit(BetaManagedAgentsBudgetLimit),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBudget {
    /// Creates a value whose `type` field is `limit`.
    ///
    /// A hard spend ceiling. The session stops issuing new model requests once the tracked list cost
    /// reaches `max_list_cost`.
    #[must_use]
    pub fn limit(max_list_cost: impl Into<BetaMonetaryAmount>) -> Self {
        Self::Limit(BetaManagedAgentsBudgetLimit::new(max_list_cost))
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
            Self::Limit(_) => "limit",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsBudgetLimit> for BetaManagedAgentsBudget {
    #[inline]
    fn from(value: BetaManagedAgentsBudgetLimit) -> Self {
        Self::Limit(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsBudget {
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

impl<T: Into<BetaManagedAgentsBudget>> From<T> for Nullable<BetaManagedAgentsBudget> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

crate::optional::values!(BetaManagedAgentsBudget);

/// A hard spend ceiling. The session stops issuing new model requests once the tracked list cost reaches `max_list_cost`.
///
/// On the wire: a JSON object with `"type": "limit"`.
#[derive(Clone, Object)]
#[wire(both, tag = "limit")]
#[non_exhaustive]
pub struct BetaManagedAgentsBudgetLimit {
    /// Maximum list cost the session may accrue. List price is used regardless of any negotiated discount,
    /// so the cap fires at or before the actual charge.
    #[wire(lazy)]
    pub max_list_cost: BetaMonetaryAmount,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBudgetLimit {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(max_list_cost: impl Into<BetaMonetaryAmount>) -> Self {
        Self {
            max_list_cost: max_list_cost.into(),
            rest: Rest::NONE,
        }
    }
}

/// Prompt-cache creation token usage broken down by cache lifetime.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsCacheCreationUsage {
    /// Tokens used to create 1-hour ephemeral cache entries.
    pub ephemeral_1h_input_tokens: Option<i64>,
    /// Tokens used to create 5-minute ephemeral cache entries.
    pub ephemeral_5m_input_tokens: Option<i64>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaManagedAgentsRepositoryCheckout::Commit`] variant.
///
/// On the wire: a JSON object with `"type": "commit"`.
///
/// [`BetaManagedAgentsRepositoryCheckout::Commit`]: variant@crate::types::beta::sessions::BetaManagedAgentsRepositoryCheckout::Commit
#[derive(Clone, Object)]
#[wire(both, tag = "commit")]
#[non_exhaustive]
pub struct BetaManagedAgentsCommitCheckout {
    /// Full commit SHA to check out.
    pub sha: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsCommitCheckout {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(sha: impl Into<String>) -> Self {
        Self {
            sha: sha.into(),
            rest: Rest::NONE,
        }
    }
}

/// The `agent` parameter of [`SessionCreateParams`].
///
/// [`SessionCreateParams`]: crate::types::beta::sessions::SessionCreateParams
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaManagedAgentsCreateSessionAgentParams {
    /// A JSON string.
    String(String),
    /// Specification for an Agent. Provide a specific `version` or use the short-form `agent="agent_id"`
    /// for the most recent version
    Agent(BetaManagedAgentsAgentParams),
    /// Reference to an `agent` plus optional configuration overrides. Each provided field replaces the
    /// agent's value for the caller's use; the agent resource is unchanged.
    AgentWithOverrides(BetaManagedAgentsAgentWithOverridesParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsCreateSessionAgentParams {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant, or `""` if it has none (for example, if the value is not
    /// a JSON object). For `Unknown`, returns the `type` field of the JSON.
    #[must_use]
    #[inline]
    pub fn kind(&self) -> &str {
        match self {
            Self::String(_) => "",
            Self::Agent(_) => "agent",
            Self::AgentWithOverrides(_) => "agent_with_overrides",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Agent(value) => Some(value.id.as_str()),
            Self::AgentWithOverrides(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `version` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn version(&self) -> Option<i32> {
        match self {
            Self::Agent(value) => value.version,
            Self::AgentWithOverrides(value) => value.version,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["version"]),
            _ => None,
        }
    }
}

impl From<String> for BetaManagedAgentsCreateSessionAgentParams {
    #[inline]
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for BetaManagedAgentsCreateSessionAgentParams {
    #[inline]
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}

impl From<&String> for BetaManagedAgentsCreateSessionAgentParams {
    #[inline]
    fn from(value: &String) -> Self {
        Self::String(value.into())
    }
}

impl From<BetaManagedAgentsAgentParams> for BetaManagedAgentsCreateSessionAgentParams {
    #[inline]
    fn from(value: BetaManagedAgentsAgentParams) -> Self {
        Self::Agent(value)
    }
}

impl From<BetaManagedAgentsAgentWithOverridesParams> for BetaManagedAgentsCreateSessionAgentParams {
    #[inline]
    fn from(value: BetaManagedAgentsAgentWithOverridesParams) -> Self {
        Self::AgentWithOverrides(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsCreateSessionAgentParams {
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

/// Confirmation that a `session` has been permanently deleted.
///
/// On the wire: a JSON object with `"type": "session_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "session_deleted")]
#[non_exhaustive]
pub struct BetaManagedAgentsDeletedSession {
    /// The `id` field.
    pub id: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsDeletedSession {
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

/// The type of the [`BetaManagedAgentsDeltaEvent::delta`] field.
///
/// [`BetaManagedAgentsDeltaEvent::delta`]: field@crate::types::beta::sessions::BetaManagedAgentsDeltaEvent::delta
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsEventDelta {
    /// `"type": "content_delta"`
    #[doc(alias = "content_delta")]
    #[wire("content_delta")]
    Content(BetaManagedAgentsDeltaContent),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsEventDelta {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Content(_) => "content_delta",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsDeltaContent> for BetaManagedAgentsEventDelta {
    #[inline]
    fn from(value: BetaManagedAgentsDeltaContent) -> Self {
        Self::Content(value)
    }
}

/// Mount a file uploaded via the Files API into the session.
///
/// On the wire: a JSON object with `"type": "file"`.
#[derive(Clone, Object)]
#[wire(request, tag = "file")]
#[non_exhaustive]
pub struct BetaManagedAgentsFileResourceParams {
    /// ID of a previously uploaded file.
    pub file_id: String,
    /// Mount path in the container. Defaults to `/mnt/session/uploads/<file_id>`.
    pub mount_path: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsFileResourceParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            mount_path: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Mount path in the container. Defaults to `/mnt/session/uploads/<file_id>`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn mount_path(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.mount_path = value.into();
        self
    }
}

/// Mount a GitHub repository into the session's container.
///
/// On the wire: a JSON object with `"type": "github_repository"`.
#[derive(Clone, Object)]
#[wire(request, tag = "github_repository")]
#[non_exhaustive]
pub struct BetaManagedAgentsGitHubRepositoryResourceParams {
    /// Github URL of the repository
    pub url: String,
    /// GitHub authorization token used to clone the repository. Required for private repositories; optional
    /// for public ones.
    #[wire(secret)]
    pub authorization_token: Option<String>,
    /// Branch or commit to check out. Defaults to the repository's default branch.
    pub checkout: Nullable<BetaManagedAgentsRepositoryCheckout>,
    /// Mount path in the container. Defaults to `/workspace/<repo-name>`.
    pub mount_path: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsGitHubRepositoryResourceParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            authorization_token: None,
            checkout: Nullable::Unset,
            mount_path: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// GitHub authorization token used to clone the repository. Required for private repositories; optional
    /// for public ones.
    #[must_use]
    pub fn authorization_token(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.authorization_token = value.into_option();
        self
    }

    /// Branch or commit to check out. Defaults to the repository's default branch.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn checkout(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsRepositoryCheckout>,
    ) -> Self {
        self.checkout = value.into();
        self
    }

    /// Mount path in the container. Defaults to `/workspace/<repo-name>`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn mount_path(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.mount_path = value.into();
        self
    }
}

/// The `order` parameter of [`SessionListParams`], [`EventListParams`], and 2 other params structs.
///
/// [`SessionListParams`]: crate::types::beta::sessions::SessionListParams
/// [`EventListParams`]: crate::types::beta::sessions::events::EventListParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsListOrder {
    /// Wire value: `asc`.
    Asc,
    /// Wire value: `desc`.
    Desc,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsListOrder {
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

impl TryFrom<&str> for BetaManagedAgentsListOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsListOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsListOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsListOrder {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsListOrder {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsListOrder {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaManagedAgentsListOrder);

/// Parameters for attaching a memory store to an agent session.
///
/// On the wire: a JSON object with `"type": "memory_store"`.
#[derive(Clone, Object)]
#[wire(request, tag = "memory_store")]
#[non_exhaustive]
pub struct BetaManagedAgentsMemoryStoreResourceParam {
    /// The memory store ID (memstore_...). Must belong to the caller's organization and workspace.
    pub memory_store_id: String,
    /// Access mode for the mounted store. Defaults to read_write. read_only mounts the store as a read-only filesystem.
    pub access: Nullable<BetaManagedAgentsMountMode>,
    /// Per-attachment guidance for the agent on how to use this store. Rendered into the memory section
    /// of the system prompt. Max 4096 chars.
    pub instructions: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMemoryStoreResourceParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(memory_store_id: impl Into<String>) -> Self {
        Self {
            memory_store_id: memory_store_id.into(),
            access: Nullable::Unset,
            instructions: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Access mode for the mounted store. Defaults to read_write. read_only mounts the store as a read-only filesystem.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn access(mut self, value: impl crate::IntoNullable<BetaManagedAgentsMountMode>) -> Self {
        self.access = value.into();
        self
    }

    /// Per-attachment guidance for the agent on how to use this store. Rendered into the memory section
    /// of the system prompt. Max 4096 chars.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn instructions(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.instructions = value.into();
        self
    }
}

/// Access mode for an attached memory store.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsMountMode {
    /// Wire value: `read_write`.
    ReadWrite,
    /// Wire value: `read_only`.
    ReadOnly,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsMountMode {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ReadWrite => "read_write",
            Self::ReadOnly => "read_only",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["read_write", "read_only"]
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
            "read_write" => Some(Self::ReadWrite),
            "read_only" => Some(Self::ReadOnly),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsMountMode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsMountMode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsMountMode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsMountMode {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsMountMode {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsMountMode {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<BetaManagedAgentsMountMode>> From<T> for Nullable<BetaManagedAgentsMountMode> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Evaluation state for a single outcome defined via a `define_outcome` event.
///
/// On the wire: a JSON object with `"type": "outcome_evaluation"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "outcome_evaluation")]
#[non_exhaustive]
pub struct BetaManagedAgentsOutcomeEvaluationResource {
    /// When the outcome reached a terminal result. Null while `pending`/`running`/`evaluating`.
    #[wire(required)]
    pub completed_at: Option<Timestamp>,
    /// What the agent should produce.
    pub description: String,
    /// Grader's verdict text from the most recent evaluation. For `satisfied`, explains why criteria
    /// are met; for `needs_revision` (intermediate), what's missing; for `failed`, why unrecoverable.
    #[wire(required)]
    pub explanation: Option<String>,
    /// 0-indexed revision cycle the outcome is currently on.
    pub iteration: i32,
    /// Server-generated outc_ ID for this outcome.
    pub outcome_id: String,
    /// Current evaluation state. `pending` before the agent begins work; `running` while producing or
    /// revising; `evaluating` while the grader scores; `satisfied`/`max_iterations_reached`/`failed`/`interrupted`
    /// are terminal.
    pub result: String,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaManagedAgentsGitHubRepositoryResource::checkout`], [`BetaManagedAgentsGitHubRepositoryResourceParams::checkout`],
/// and [`BetaManagedAgentsGitHubRepositoryResourceConfig::checkout`] fields.
///
/// [`BetaManagedAgentsGitHubRepositoryResourceParams::checkout`]: field@crate::types::beta::sessions::BetaManagedAgentsGitHubRepositoryResourceParams::checkout
/// [`BetaManagedAgentsGitHubRepositoryResource::checkout`]: field@crate::types::beta::sessions::resources::BetaManagedAgentsGitHubRepositoryResource::checkout
/// [`BetaManagedAgentsGitHubRepositoryResourceConfig::checkout`]: field@crate::types::beta::deployments::BetaManagedAgentsGitHubRepositoryResourceConfig::checkout
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsRepositoryCheckout {
    /// `"type": "branch"`
    #[wire("branch")]
    Branch(BetaManagedAgentsBranchCheckout),
    /// `"type": "commit"`
    #[wire("commit")]
    Commit(BetaManagedAgentsCommitCheckout),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsRepositoryCheckout {
    /// Creates a value whose `type` field is `branch`.
    #[must_use]
    pub fn branch(name: impl Into<String>) -> Self {
        Self::Branch(BetaManagedAgentsBranchCheckout::new(name))
    }

    /// Creates a value whose `type` field is `commit`.
    #[must_use]
    pub fn commit(sha: impl Into<String>) -> Self {
        Self::Commit(BetaManagedAgentsCommitCheckout::new(sha))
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
            Self::Branch(_) => "branch",
            Self::Commit(_) => "commit",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsBranchCheckout> for BetaManagedAgentsRepositoryCheckout {
    #[inline]
    fn from(value: BetaManagedAgentsBranchCheckout) -> Self {
        Self::Branch(value)
    }
}

impl From<BetaManagedAgentsCommitCheckout> for BetaManagedAgentsRepositoryCheckout {
    #[inline]
    fn from(value: BetaManagedAgentsCommitCheckout) -> Self {
        Self::Commit(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsRepositoryCheckout {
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

impl<T: Into<BetaManagedAgentsRepositoryCheckout>> From<T>
    for Nullable<BetaManagedAgentsRepositoryCheckout>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Cumulative count of server-executed tool invocations, broken down by tool.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsServerToolUsage {
    /// Number of server-executed web fetch requests.
    pub web_fetch_requests: Option<i32>,
    /// Number of server-executed web search requests.
    pub web_search_requests: Option<i32>,
    pub(crate) rest: Rest,
}

/// Opens a preview of a buffered event. Carries the previewed event's type and id only. Followed by zero
/// or more event_delta events with the same event id, normally concluded by the buffered event carrying
/// that id. If the producing model request ends without that event (an error or interrupt mid-stream),
/// its terminal span.model_request_end closes the preview. Only sent on stream connections that opt in
/// via event_deltas; never appears in event history.
///
/// On the wire: a JSON object with `"type": "event_start"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "event_start")]
#[non_exhaustive]
pub struct BetaManagedAgentsStartEvent {
    /// The previewed event's type and id. The event type determines which delta types the preview's event_delta
    /// events carry: agent.message events stream content_delta fragments; agent.thinking previews are
    /// start-only — no deltas follow, and the buffered agent.thinking with the same id concludes them.
    #[wire(lazy)]
    pub event: BetaManagedAgentsStartEventPreview,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaManagedAgentsStartEvent::event`] field.
///
/// [`BetaManagedAgentsStartEvent::event`]: field@crate::types::beta::sessions::BetaManagedAgentsStartEvent::event
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsStartEventPreview {
    /// `"type": "agent.message"`
    #[doc(alias = "agent.message")]
    #[wire("agent.message")]
    AgentMessage(BetaManagedAgentsAgentMessagePreview),
    /// `"type": "agent.thinking"`
    #[doc(alias = "agent.thinking")]
    #[wire("agent.thinking")]
    AgentThinking(BetaManagedAgentsAgentThinkingPreview),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsStartEventPreview {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::AgentMessage(_) => "agent.message",
            Self::AgentThinking(_) => "agent.thinking",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::AgentMessage(value) => Some(value.id.as_str()),
            Self::AgentThinking(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
        }
    }
}

impl From<BetaManagedAgentsAgentMessagePreview> for BetaManagedAgentsStartEventPreview {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMessagePreview) -> Self {
        Self::AgentMessage(value)
    }
}

impl From<BetaManagedAgentsAgentThinkingPreview> for BetaManagedAgentsStartEventPreview {
    #[inline]
    fn from(value: BetaManagedAgentsAgentThinkingPreview) -> Self {
        Self::AgentThinking(value)
    }
}

/// Content block in a mid-conversation system message. Text-only.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSystemContentBlock {
    /// Regular text content.
    ///
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaManagedAgentsTextBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSystemContentBlock {
    /// Creates a value whose `type` field is `text`.
    ///
    /// Regular text content.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(BetaManagedAgentsTextBlock::new(text))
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
            Self::Text(_) => "text",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<String> for BetaManagedAgentsSystemContentBlock {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value.into())
    }
}

impl From<&str> for BetaManagedAgentsSystemContentBlock {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for BetaManagedAgentsSystemContentBlock {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl From<BetaManagedAgentsTextBlock> for BetaManagedAgentsSystemContentBlock {
    #[inline]
    fn from(value: BetaManagedAgentsTextBlock) -> Self {
        Self::Text(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsSystemContentBlock {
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

/// A mid-conversation system message event. Carries system-role content that is appended to the session
/// as a `role: "system"` turn.
///
/// On the wire: a JSON object with `"type": "system.message"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "system.message")]
#[non_exhaustive]
pub struct BetaManagedAgentsSystemMessageEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// System content blocks. Text-only.
    #[wire(lazy)]
    pub content: Vec<BetaManagedAgentsSystemContentBlock>,
    /// Timestamp when this system message was processed.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// Event sent by the client providing the result of an agent-toolset tool execution. Only valid on `self_hosted`
/// environments, where sandbox-routed tools are executed by the client rather than the server.
///
/// On the wire: a JSON object with `"type": "user.tool_result"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user.tool_result")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserToolResultEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// The id of the `agent.tool_use` event this result corresponds to, which can be found in the last
    /// `session.status_idle` [event's](https://platform.claude.com/docs/en/api/beta/sessions/events/list#beta_managed_agents_session_requires_action.event_ids)
    /// `stop_reason.event_ids` field. If the session has `async_tools` enabled, the session may never
    /// enter the idle state, so watch for `agent.tool_use` events and not session status. Run a call
    /// only if its `evaluated_permission` is `allow`, or after a `user.tool_confirmation` allows it.
    pub tool_use_id: String,
    /// The result content returned by the tool.
    #[wire(lazy)]
    pub content: Option<Vec<BetaManagedAgentsToolResultContentBlock>>,
    /// Whether the tool execution resulted in an error.
    pub is_error: Option<bool>,
    /// Timestamp when this result was processed.
    pub processed_at: Option<Timestamp>,
    /// Set by the server to the subagent thread this result was routed to. Omitted when it was routed
    /// to the primary thread.
    pub session_thread_id: Option<String>,
    pub(crate) rest: Rest,
}

#[doc(no_inline)]
pub use crate::types::beta::agents::BetaManagedAgentsModelParams;

#[doc(no_inline)]
pub use crate::types::beta::agents::BetaManagedAgentsAgentToolParams;

#[doc(no_inline)]
pub use crate::types::beta::agents::BetaManagedAgentsMcpServerParams;

#[doc(no_inline)]
pub use crate::types::beta::agents::BetaManagedAgentsAgentTool;

#[doc(no_inline)]
pub use crate::types::beta::agents::BetaManagedAgentsMcpServer;

#[doc(no_inline)]
pub use crate::types::beta::agents::BetaManagedAgentsSkill;
