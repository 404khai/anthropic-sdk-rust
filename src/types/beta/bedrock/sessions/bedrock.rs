// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Parameters for [`Sessions::create`](crate::resources::beta::bedrock::sessions::Sessions::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BedrockSessionCreateParams {
    /// Agent identifier. Accepts the `agent` ID string, which pins the latest version for the session,
    /// or an `agent` object with both id and version specified.
    pub agent: BetaManagedAgentsCreateBedrockSessionAgentParams,
    /// ARN of the sandbox where the session's built-in tools run. Up to 2048 printable ASCII characters,
    /// with no space and no `#`.
    pub environment_id: String,
    /// Enforced spend ceiling for the session. Omit to create an uncapped session. Every model the session
    /// can run (the agent's model and the model of each agent in its `multiagent` roster) must have a
    /// list price, or the request fails with a 400 error. If the service does not support this field,
    /// the request fails with a 400 error that says `budget` is an unknown field, and the session is
    /// not created. A retry does not help. A session created without this field has no spend ceiling,
    /// so send the request again without it only if you accept that.
    pub budget: Option<BetaManagedAgentsBudget>,
    /// The IAM role that the session runs as, in your account, as an object: `{"type": "aws_role", "role_arn": "<role ARN>"}`.
    /// It is not the execution role of the sandbox that `environment_id` names. `role_arn` is the older
    /// name for this field. New code uses this field. A request with both fails with a 400 error. If
    /// the agent has a list of allowed roles, which no response shows, the role must be in that list,
    /// also when the session takes the agent's role, or the request fails with a 400 error. If that happens,
    /// use a new agent, which has no list.
    ///
    /// If you sign in as an IAM role, name the role here. If you leave out this field and `role_arn`,
    /// Amazon Bedrock can add a role, the session can take the agent's `execution_identity`, or the request
    /// can fail with a 400 error. To be sure of the role, name it.
    ///
    /// If you signed in through an identity provider (`person_actor`), you cannot name a role: a request
    /// that holds this field or `role_arn` fails. Amazon Bedrock can also refuse every agent operation,
    /// such as create agent and list agents. Leave out this field and `role_arn`, and send in `agent`
    /// only the ID of an agent that has an `execution_identity`. Only a caller that signs in as an IAM
    /// role can create that agent and give you its ID. The session runs as the agent's role. A create-session
    /// request on an agent with no role fails with a 400 error.
    pub execution_identity: Option<BetaManagedAgentsBedrockExecutionIdentityParams>,
    /// Initial events to send to the `session` at creation, processed in order. Supports only `user.message`
    /// events. Maximum 50 events. Null is treated as absent.
    pub initial_events: Nullable<Vec<BetaManagedAgentsBedrockSessionInitialEventParams>>,
    /// Arbitrary key-value metadata attached to the session. Maximum 16 pairs, keys up to 64 chars, values
    /// up to 512 chars.
    pub metadata: Option<BTreeMap<String, String>>,
    /// Resources for the session's sandbox. Maximum 8 `memory_store` entries, and 20 of the other types
    /// together. Null is treated as absent.
    pub resources: Nullable<Vec<BetaManagedAgentsBedrockSessionResourceParams>>,
    /// IAM role the session runs as, in your account. Up to 2048 characters. This is the older name
    /// for `execution_identity`, and every rule in that field's text applies to it. A request with both
    /// fields fails with a 400 error. An empty string does not leave this field out: the request fails
    /// with a 400 error.
    pub role_arn: Option<String>,
    /// Human-readable session title.
    pub title: Nullable<String>,
    /// Absolute path in the sandbox where the session's built-in tools start. Up to 1024 printable ASCII
    /// characters, with no ".." segment. Defaults to `/mnt/workspace`, which null and an empty string
    /// also select.
    pub working_directory: Nullable<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl BedrockSessionCreateParams {
    /// Agent identifier. Accepts the `agent` ID string, which pins the latest version for the session,
    /// or an `agent` object with both id and version specified.
    #[must_use]
    pub fn agent(
        mut self,
        value: impl Into<BetaManagedAgentsCreateBedrockSessionAgentParams>,
    ) -> Self {
        self.agent = value.into();
        self.rest.reset(Self::SHAPE, "agent");
        self
    }

    /// ARN of the sandbox where the session's built-in tools run. Up to 2048 printable ASCII characters,
    /// with no space and no `#`.
    #[must_use]
    pub fn environment_id(mut self, value: impl Into<String>) -> Self {
        self.environment_id = value.into();
        self.rest.reset(Self::SHAPE, "environment_id");
        self
    }

    /// Enforced spend ceiling for the session. Omit to create an uncapped session. Every model the session
    /// can run (the agent's model and the model of each agent in its `multiagent` roster) must have a
    /// list price, or the request fails with a 400 error. If the service does not support this field,
    /// the request fails with a 400 error that says `budget` is an unknown field, and the session is
    /// not created. A retry does not help. A session created without this field has no spend ceiling,
    /// so send the request again without it only if you accept that.
    #[must_use]
    pub fn budget(mut self, value: impl crate::IntoOption<BetaManagedAgentsBudget>) -> Self {
        self.budget = value.into_option();
        self
    }

    /// The IAM role that the session runs as, in your account, as an object: `{"type": "aws_role", "role_arn": "<role ARN>"}`.
    /// It is not the execution role of the sandbox that `environment_id` names. `role_arn` is the older
    /// name for this field. New code uses this field. A request with both fails with a 400 error. If
    /// the agent has a list of allowed roles, which no response shows, the role must be in that list,
    /// also when the session takes the agent's role, or the request fails with a 400 error. If that happens,
    /// use a new agent, which has no list.
    ///
    /// See the [`execution_identity`](field@Self::execution_identity) field for details.
    #[must_use]
    pub fn execution_identity(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsBedrockExecutionIdentityParams>,
    ) -> Self {
        self.execution_identity = value.into_option();
        self
    }

    /// Initial events to send to the `session` at creation, processed in order. Supports only `user.message`
    /// events. Maximum 50 events. Null is treated as absent.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn initial_events(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsBedrockSessionInitialEventParams>>,
    ) -> Self {
        self.initial_events = value.into();
        self
    }

    /// Arbitrary key-value metadata attached to the session. Maximum 16 pairs, keys up to 64 chars, values
    /// up to 512 chars.
    #[must_use]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.metadata = value.into_option();
        self
    }

    /// Resources for the session's sandbox. Maximum 8 `memory_store` entries, and 20 of the other types
    /// together. Null is treated as absent.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn resources(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsBedrockSessionResourceParams>>,
    ) -> Self {
        self.resources = value.into();
        self
    }

    /// IAM role the session runs as, in your account. Up to 2048 characters. This is the older name
    /// for `execution_identity`, and every rule in that field's text applies to it. A request with both
    /// fields fails with a 400 error. An empty string does not leave this field out: the request fails
    /// with a 400 error.
    #[must_use]
    pub fn role_arn(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.role_arn = value.into_option();
        self
    }

    /// Human-readable session title.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn title(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.title = value.into();
        self
    }

    /// Absolute path in the sandbox where the session's built-in tools start. Up to 1024 printable ASCII
    /// characters, with no ".." segment. Defaults to `/mnt/workspace`, which null and an empty string
    /// also select.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn working_directory(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.working_directory = value.into();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`initial_events`](field@Self::initial_events).
    #[must_use]
    pub fn add_initial_event(
        mut self,
        value: impl Into<BetaManagedAgentsBedrockSessionInitialEventParams>,
    ) -> Self {
        self.initial_events
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`resources`](field@Self::resources).
    #[must_use]
    pub fn add_resource(
        mut self,
        value: impl Into<BetaManagedAgentsBedrockSessionResourceParams>,
    ) -> Self {
        self.resources.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`BedrockSessionCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `agent`
/// - `environment_id`
#[must_use]
pub struct BedrockSessionCreateParamsBuilder<_S>(
    BedrockSessionCreateParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum agent {}

    #[derive(Debug)]
    pub enum environment_id {}

    impl BedrockSessionCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BedrockSessionCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BedrockSessionCreateParamsBuilder<(Unset<agent>, Unset<environment_id>)>
        {
            let blank = Self {
                agent: Wire::empty(),
                environment_id: Wire::empty(),
                budget: Wire::empty(),
                execution_identity: Wire::empty(),
                initial_events: Wire::empty(),
                metadata: Wire::empty(),
                resources: Wire::empty(),
                role_arn: Wire::empty(),
                title: Wire::empty(),
                working_directory: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            BedrockSessionCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BedrockSessionCreateParamsBuilder<(_S1, _S2)> {
    /// Agent identifier. Accepts the `agent` ID string, which pins the latest version for the session,
    /// or an `agent` object with both id and version specified.
    #[inline]
    pub fn agent(
        mut self,
        value: impl Into<BetaManagedAgentsCreateBedrockSessionAgentParams>,
    ) -> BedrockSessionCreateParamsBuilder<(Set, _S2)> {
        self.0 = self.0.agent(value);
        BedrockSessionCreateParamsBuilder(self.0, PhantomData)
    }

    /// ARN of the sandbox where the session's built-in tools run. Up to 2048 printable ASCII characters,
    /// with no space and no `#`.
    #[inline]
    pub fn environment_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockSessionCreateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.environment_id(value);
        BedrockSessionCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BedrockSessionCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BedrockSessionCreateParamsBuilder<_S> {
    /// Enforced spend ceiling for the session. Omit to create an uncapped session. Every model the session
    /// can run (the agent's model and the model of each agent in its `multiagent` roster) must have a
    /// list price, or the request fails with a 400 error. If the service does not support this field,
    /// the request fails with a 400 error that says `budget` is an unknown field, and the session is
    /// not created. A retry does not help. A session created without this field has no spend ceiling,
    /// so send the request again without it only if you accept that.
    #[inline]
    pub fn budget(mut self, value: impl crate::IntoOption<BetaManagedAgentsBudget>) -> Self {
        self.0 = self.0.budget(value);
        self
    }

    /// The IAM role that the session runs as, in your account, as an object: `{"type": "aws_role", "role_arn": "<role ARN>"}`.
    /// It is not the execution role of the sandbox that `environment_id` names. `role_arn` is the older
    /// name for this field. New code uses this field. A request with both fails with a 400 error. If
    /// the agent has a list of allowed roles, which no response shows, the role must be in that list,
    /// also when the session takes the agent's role, or the request fails with a 400 error. If that happens,
    /// use a new agent, which has no list.
    #[inline]
    pub fn execution_identity(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsBedrockExecutionIdentityParams>,
    ) -> Self {
        self.0 = self.0.execution_identity(value);
        self
    }

    /// Initial events to send to the `session` at creation, processed in order. Supports only `user.message`
    /// events. Maximum 50 events. Null is treated as absent.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn initial_events(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsBedrockSessionInitialEventParams>>,
    ) -> Self {
        self.0 = self.0.initial_events(value);
        self
    }

    /// Arbitrary key-value metadata attached to the session. Maximum 16 pairs, keys up to 64 chars, values
    /// up to 512 chars.
    #[inline]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.0 = self.0.metadata(value);
        self
    }

    /// Resources for the session's sandbox. Maximum 8 `memory_store` entries, and 20 of the other types
    /// together. Null is treated as absent.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn resources(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsBedrockSessionResourceParams>>,
    ) -> Self {
        self.0 = self.0.resources(value);
        self
    }

    /// IAM role the session runs as, in your account. Up to 2048 characters. This is the older name
    /// for `execution_identity`, and every rule in that field's text applies to it. A request with both
    /// fields fails with a 400 error. An empty string does not leave this field out: the request fails
    /// with a 400 error.
    #[inline]
    pub fn role_arn(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.role_arn(value);
        self
    }

    /// Human-readable session title.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn title(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.title(value);
        self
    }

    /// Absolute path in the sandbox where the session's built-in tools start. Up to 1024 printable ASCII
    /// characters, with no ".." segment. Defaults to `/mnt/workspace`, which null and an empty string
    /// also select.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn working_directory(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.working_directory(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`initial_events`](field@BedrockSessionCreateParams::initial_events).
    #[inline]
    pub fn add_initial_event(
        mut self,
        value: impl Into<BetaManagedAgentsBedrockSessionInitialEventParams>,
    ) -> Self {
        self.0 = self.0.add_initial_event(value);
        self
    }

    /// Appends to [`resources`](field@BedrockSessionCreateParams::resources).
    #[inline]
    pub fn add_resource(
        mut self,
        value: impl Into<BetaManagedAgentsBedrockSessionResourceParams>,
    ) -> Self {
        self.0 = self.0.add_resource(value);
        self
    }

    /// Appends to [`betas`](field@BedrockSessionCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`BedrockSessionCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BedrockSessionCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BedrockSessionCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BedrockSessionCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Sessions::retrieve`](crate::resources::beta::bedrock::sessions::Sessions::retrieve).
///
/// `session_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockSessionRetrieveParams {
    /// Unique identifier of the session to retrieve.
    pub session_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockSessionRetrieveParams {
    /// Creates the params from the required `session_id`.
    #[must_use]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl IntoParams<BedrockSessionRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockSessionRetrieveParams> {
        BedrockSessionRetrieveParams::new(self)
    }
}

impl IntoParams<BedrockSessionRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockSessionRetrieveParams> {
        BedrockSessionRetrieveParams::new(self)
    }
}

impl IntoParams<BedrockSessionRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockSessionRetrieveParams> {
        BedrockSessionRetrieveParams::new(self)
    }
}

/// Parameters for [`Sessions::update`](crate::resources::beta::bedrock::sessions::Sessions::update).
///
/// `session_id` is the only required value, so the method also accepts it alone: `update("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct BedrockSessionUpdateParams {
    /// Unique identifier of the session to update.
    #[wire(beside)]
    pub session_id: String,
    /// Agent configuration update. Only `tools` and `mcp_servers` are updatable mid-session. The session
    /// must not be running. Null is treated as absent.
    pub agent: Nullable<BetaManagedAgentsBedrockSessionAgentUpdate>,
    /// Enforced spend ceiling for the session. Set an object to replace the budget of a session that
    /// was created with one, or `null` to remove it; omit this field to keep the budget. A budget cannot
    /// be added to a session created without one, and a removed budget cannot be re-added. You can change
    /// the budget until the session is terminated. An object fails with a 400 error if its `max_list_cost`
    /// is at or below the session's consumed list cost, or if the session has used a model that has
    /// no list price. `null` skips those two checks, and changes nothing on a session that has no budget.
    /// A change restarts the work that the budget stopped, with no new event from the client. In a session
    /// that has an `s3_mount` or `s3_object` resource, restarting the work also starts the sandbox if
    /// none is running. If the sandbox does not start, the update still succeeds. In such a session,
    /// `session.error` events report a failed mount or copy, or a `working_directory` that cannot be
    /// created, and can report other causes. If the service does not support this field, the request
    /// fails, even with `null`, with a 400 error that says `budget` is an unknown field, and nothing
    /// is saved. A retry does not help. To make the other changes, send the request again without this
    /// field. The session's budget then stays as it was.
    pub budget: Nullable<BetaManagedAgentsBudget>,
    /// Changes to the metadata. Set a key to a string to add or replace it, or to null to delete it.
    /// Omit this field to keep the metadata as it is. Do not set the whole field to null. It does not
    /// clear the metadata: the service either ignores the null or fails the request with a 400 error
    /// and saves nothing. To clear the metadata, set each key to null.
    pub metadata: Nullable<BTreeMap<String, Option<String>>>,
    /// Human-readable session title.
    pub title: Nullable<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl BedrockSessionUpdateParams {
    /// Creates the params from the required `session_id`.
    #[must_use]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            agent: Nullable::Unset,
            budget: Nullable::Unset,
            metadata: Nullable::Unset,
            title: Nullable::Unset,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// Agent configuration update. Only `tools` and `mcp_servers` are updatable mid-session. The session
    /// must not be running. Null is treated as absent.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn agent(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsBedrockSessionAgentUpdate>,
    ) -> Self {
        self.agent = value.into();
        self
    }

    /// Enforced spend ceiling for the session. Set an object to replace the budget of a session that
    /// was created with one, or `null` to remove it; omit this field to keep the budget. A budget cannot
    /// be added to a session created without one, and a removed budget cannot be re-added. You can change
    /// the budget until the session is terminated. An object fails with a 400 error if its `max_list_cost`
    /// is at or below the session's consumed list cost, or if the session has used a model that has
    /// no list price. `null` skips those two checks, and changes nothing on a session that has no budget.
    /// A change restarts the work that the budget stopped, with no new event from the client. In a session
    /// that has an `s3_mount` or `s3_object` resource, restarting the work also starts the sandbox if
    /// none is running. If the sandbox does not start, the update still succeeds. In such a session,
    /// `session.error` events report a failed mount or copy, or a `working_directory` that cannot be
    /// created, and can report other causes. If the service does not support this field, the request
    /// fails, even with `null`, with a 400 error that says `budget` is an unknown field, and nothing
    /// is saved. A retry does not help. To make the other changes, send the request again without this
    /// field. The session's budget then stays as it was.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn budget(mut self, value: impl crate::IntoNullable<BetaManagedAgentsBudget>) -> Self {
        self.budget = value.into();
        self
    }

    /// Changes to the metadata. Set a key to a string to add or replace it, or to null to delete it.
    /// Omit this field to keep the metadata as it is. Do not set the whole field to null. It does not
    /// clear the metadata: the service either ignores the null or fails the request with a 400 error
    /// and saves nothing. To clear the metadata, set each key to null.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn metadata(
        mut self,
        value: impl crate::IntoNullable<BTreeMap<String, Option<String>>>,
    ) -> Self {
        self.metadata = value.into();
        self
    }

    /// Human-readable session title.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn title(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.title = value.into();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl IntoParams<BedrockSessionUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockSessionUpdateParams> {
        BedrockSessionUpdateParams::new(self)
    }
}

impl IntoParams<BedrockSessionUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockSessionUpdateParams> {
        BedrockSessionUpdateParams::new(self)
    }
}

impl IntoParams<BedrockSessionUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockSessionUpdateParams> {
        BedrockSessionUpdateParams::new(self)
    }
}

/// Parameters for [`Sessions::list`](crate::resources::beta::bedrock::sessions::Sessions::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct BedrockSessionListParams {
    /// Filter sessions created with this agent ID.
    ///
    /// Sent as the `agent_id` query parameter.
    pub agent_id: Option<String>,
    /// Filter by agent version. Only applies when `agent_id` is also set.
    ///
    /// Sent as the `agent_version` query parameter.
    pub agent_version: Option<i32>,
    /// Return sessions created after this time (exclusive).
    ///
    /// Sent as the `created_at[gt]` query parameter.
    pub created_at_gt: Option<Timestamp>,
    /// Return sessions created at or after this time (inclusive).
    ///
    /// Sent as the `created_at[gte]` query parameter.
    pub created_at_gte: Option<Timestamp>,
    /// Return sessions created before this time (exclusive).
    ///
    /// Sent as the `created_at[lt]` query parameter.
    pub created_at_lt: Option<Timestamp>,
    /// Return sessions created at or before this time (inclusive).
    ///
    /// Sent as the `created_at[lte]` query parameter.
    pub created_at_lte: Option<Timestamp>,
    /// When true, returns only sessions that the caller created. Default: false.
    ///
    /// Sent as the `created_by_me` query parameter.
    pub created_by_me: Option<bool>,
    /// When true, includes archived sessions. Default: false (exclude archived).
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// Maximum results per page. Default 100, maximum 100\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Filter sessions whose resources contain a `memory_store` with this memory store ID.
    ///
    /// Sent as the `memory_store_id` query parameter.
    pub memory_store_id: Option<String>,
    /// Sort direction for results, ordered by `created_at`. Defaults to `desc` (newest first).
    ///
    /// Sent as the `order` query parameter.
    pub order: Option<BetaManagedAgentsListOrder>,
    /// Opaque pagination cursor from a previous response.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Filter by session status. Repeat the parameter to match any of multiple statuses.
    ///
    /// Sent as the `statuses[]` query parameter, once for each item.
    pub statuses: Option<Vec<BetaManagedAgentsSessionStatus>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockSessionListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter sessions created with this agent ID.
    #[must_use]
    pub fn agent_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.agent_id = value.into_option();
        self
    }

    /// Filter by agent version. Only applies when `agent_id` is also set.
    #[must_use]
    pub fn agent_version(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.agent_version = value.into_option();
        self
    }

    /// Return sessions created after this time (exclusive).
    #[must_use]
    pub fn created_at_gt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gt = value.into_option();
        self
    }

    /// Return sessions created at or after this time (inclusive).
    #[must_use]
    pub fn created_at_gte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gte = value.into_option();
        self
    }

    /// Return sessions created before this time (exclusive).
    #[must_use]
    pub fn created_at_lt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lt = value.into_option();
        self
    }

    /// Return sessions created at or before this time (inclusive).
    #[must_use]
    pub fn created_at_lte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lte = value.into_option();
        self
    }

    /// When true, returns only sessions that the caller created. Default: false.
    #[must_use]
    pub fn created_by_me(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.created_by_me = value.into_option();
        self
    }

    /// When true, includes archived sessions. Default: false (exclude archived).
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// Maximum results per page. Default 100, maximum 100\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Filter sessions whose resources contain a `memory_store` with this memory store ID.
    #[must_use]
    pub fn memory_store_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.memory_store_id = value.into_option();
        self
    }

    /// Sort direction for results, ordered by `created_at`. Defaults to `desc` (newest first).
    #[must_use]
    pub fn order(mut self, value: impl crate::IntoOption<BetaManagedAgentsListOrder>) -> Self {
        self.order = value.into_option();
        self
    }

    /// Opaque pagination cursor from a previous response.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Filter by session status. Repeat the parameter to match any of multiple statuses.
    #[must_use]
    pub fn statuses(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsSessionStatus>>,
    ) -> Self {
        self.statuses = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`statuses`](field@Self::statuses).
    #[must_use]
    pub fn add_status(mut self, value: impl Into<BetaManagedAgentsSessionStatus>) -> Self {
        self.statuses.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`Sessions::delete`](crate::resources::beta::bedrock::sessions::Sessions::delete).
///
/// `session_id` is the only required value, so the method also accepts it alone: `delete("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockSessionDeleteParams {
    /// Unique identifier of the session to delete.
    pub session_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockSessionDeleteParams {
    /// Creates the params from the required `session_id`.
    #[must_use]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl IntoParams<BedrockSessionDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockSessionDeleteParams> {
        BedrockSessionDeleteParams::new(self)
    }
}

impl IntoParams<BedrockSessionDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockSessionDeleteParams> {
        BedrockSessionDeleteParams::new(self)
    }
}

impl IntoParams<BedrockSessionDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockSessionDeleteParams> {
        BedrockSessionDeleteParams::new(self)
    }
}

/// Parameters for [`Sessions::archive`](crate::resources::beta::bedrock::sessions::Sessions::archive).
///
/// `session_id` is the only required value, so the method also accepts it alone: `archive("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockSessionArchiveParams {
    /// Unique identifier of the session to archive.
    pub session_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockSessionArchiveParams {
    /// Creates the params from the required `session_id`.
    #[must_use]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl IntoParams<BedrockSessionArchiveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockSessionArchiveParams> {
        BedrockSessionArchiveParams::new(self)
    }
}

impl IntoParams<BedrockSessionArchiveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockSessionArchiveParams> {
        BedrockSessionArchiveParams::new(self)
    }
}

impl IntoParams<BedrockSessionArchiveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockSessionArchiveParams> {
        BedrockSessionArchiveParams::new(self)
    }
}

impl BedrockSessionCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.sessions.create", "/v1/sessions")
                    .created_id("anthropic.session.id", "id")
            },
            http::Method::POST,
            "/v1/sessions",
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")])
        .json(self)
    }
}

impl BedrockSessionRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}",
            crate::dispatch::path_segment("session_id", &self.session_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.retrieve",
                    "/v1/sessions/{session_id}",
                )
                .path_ids(&["anthropic.session.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}

impl BedrockSessionUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}",
            crate::dispatch::path_segment("session_id", &self.session_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.update",
                    "/v1/sessions/{session_id}",
                )
                .path_ids(&["anthropic.session.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")])
        .json(self))
    }
}

impl BedrockSessionListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.sessions.list", "/v1/sessions").query(
                    &[
                        "agent_id",
                        "agent_version",
                        "created_at[gt]",
                        "created_at[gte]",
                        "created_at[lt]",
                        "created_at[lte]",
                        "created_by_me",
                        "include_archived",
                        "limit",
                        "memory_store_id",
                        "order",
                        "page",
                        "statuses",
                    ],
                )
            },
            http::Method::GET,
            "/v1/sessions",
        )
        .query("agent_id", &self.agent_id)
        .query("agent_version", &self.agent_version)
        .query("created_at[gt]", &self.created_at_gt)
        .query("created_at[gte]", &self.created_at_gte)
        .query("created_at[lt]", &self.created_at_lt)
        .query("created_at[lte]", &self.created_at_lte)
        .query("created_by_me", &self.created_by_me)
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("memory_store_id", &self.memory_store_id)
        .query("order", &self.order)
        .query("page", &self.page)
        .query("statuses", &self.statuses)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")])
    }
}

impl BedrockSessionDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}",
            crate::dispatch::path_segment("session_id", &self.session_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.delete",
                    "/v1/sessions/{session_id}",
                )
                .path_ids(&["anthropic.session.id"])
            },
            http::Method::DELETE,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}

impl BedrockSessionArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}/archive",
            crate::dispatch::path_segment("session_id", &self.session_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.archive",
                    "/v1/sessions/{session_id}/archive",
                )
                .path_ids(&["anthropic.session.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}
