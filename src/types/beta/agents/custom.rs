// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// A resolved user-created custom skill.
///
/// On the wire: a JSON object with `"type": "custom"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "custom")]
#[non_exhaustive]
pub struct BetaManagedAgentsCustomSkill {
    /// The `skill_id` field.
    pub skill_id: String,
    /// The `version` field.
    pub version: String,
    pub(crate) rest: Rest,
}

/// A user-created custom skill.
///
/// On the wire: a JSON object with `"type": "custom"`.
#[derive(Clone, Object)]
#[wire(request, tag = "custom")]
#[non_exhaustive]
pub struct BetaManagedAgentsCustomSkillParams {
    /// Tagged ID of the custom skill (e.g., "skill_01XJ5...").
    pub skill_id: String,
    /// Version to pin. Defaults to latest if omitted.
    pub version: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsCustomSkillParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(skill_id: impl Into<String>) -> Self {
        Self {
            skill_id: skill_id.into(),
            version: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Version to pin. Defaults to latest if omitted.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn version(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.version = value.into();
        self
    }
}

/// A custom tool as returned in API responses.
///
/// On the wire: a JSON object with `"type": "custom"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "custom")]
#[non_exhaustive]
pub struct BetaManagedAgentsCustomTool {
    /// The `description` field.
    pub description: String,
    /// JSON Schema for custom tool input parameters.
    #[wire(lazy)]
    pub input_schema: BetaManagedAgentsCustomToolInputSchema,
    /// The `name` field.
    pub name: String,
    /// Permission policy for this tool. Can be absent when none was set, which means always_allow.
    #[wire(lazy)]
    pub permission_policy: Option<BetaManagedAgentsPermissionPolicy>,
    pub(crate) rest: Rest,
}

/// JSON Schema for custom tool input parameters.
///
/// On the wire: a JSON object with `"type": "object"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "object")]
#[non_exhaustive]
pub struct BetaManagedAgentsCustomToolInputSchema {
    /// The `properties` field.
    pub properties: Nullable<Value>,
    /// The `required` field.
    pub required: Nullable<Vec<String>>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsCustomToolInputSchema {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`properties`](field@Self::properties).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn properties(mut self, value: impl crate::IntoNullable<Value>) -> Self {
        self.properties = value.into();
        self
    }

    /// Sets [`required`](field@Self::required).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn required(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.required = value.into();
        self
    }

    /// Accepts any JSON as the schema and keeps all of its keys. Nothing is checked: a field that
    /// does not fit reads as empty, and is sent as given until it is set. A missing `type` is sent as
    /// `object`. JSON that is not an object becomes the value of `type`: `5` is sent as `{"type": 5}`.
    #[inline]
    #[must_use]
    pub fn from_raw(schema: Value) -> Self {
        let mut keys = match schema {
            Value::Object(keys) => keys,
            other => serde_json::Map::from_iter([("type".to_owned(), other)]),
        };
        keys.entry("type").or_insert_with(|| "object".into());
        crate::wire::from_value(keys.into())
    }
}

impl TryFrom<Value> for BetaManagedAgentsCustomToolInputSchema {
    type Error = crate::error::ParseJsonError;

    /// Fails unless the JSON is an object whose keys fit the fields of this type. It does not
    /// check that the schema is valid, and keeps other keys. A missing `type` is sent as `object`,
    /// and another `type` fails. To accept any JSON, use [`from_raw`](Self::from_raw).
    fn try_from(mut schema: Value) -> Result<Self, crate::error::ParseJsonError> {
        if let Some(keys) = schema.as_object_mut() {
            keys.entry("type").or_insert_with(|| "object".into());
        }
        crate::wire::try_from_value(&schema)
    }
}

/// A custom tool that the API client runs rather than the agent. Calls reach the client as `agent.custom_tool_use`
/// events, and each event says what the client does next. The tool's `permission_policy` sets how the
/// server decides each call: it allows the call (`always_allow`), asks for a `user.tool_confirmation`
/// first (`always_ask`), or judges each call and can allow it, ask or refuse it (`auto`).
///
/// On the wire: a JSON object with `"type": "custom"`.
#[derive(Clone, Object)]
#[wire(request, tag = "custom")]
#[non_exhaustive]
pub struct BetaManagedAgentsCustomToolParams {
    /// Description of what the tool does, shown to the agent to help it decide when to use the tool.
    pub description: String,
    /// JSON Schema defining the expected input parameters for the tool.
    pub input_schema: BetaManagedAgentsCustomToolInputSchema,
    /// Unique name for the tool. 1-128 characters; letters, digits, underscores, and hyphens.
    pub name: String,
    /// Permission policy for this tool, evaluated by the server for each call. The decision is in `evaluated_permission`
    /// on the call's `agent.custom_tool_use` event. On allow the client runs the tool and sends `user.custom_tool_result`.
    /// On ask the client first answers with `user.tool_confirmation` naming the event id and, if it allowed
    /// the call, runs the tool and sends `user.custom_tool_result` for the same id. On deny the client
    /// does not run the tool: the server closes the call with an error result itself, any result the
    /// client sends for that id has no effect, and the agent continues. Defaults to always_allow.
    pub permission_policy: Nullable<BetaManagedAgentsPermissionPolicy>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsCustomToolParams {
    /// Permission policy for this tool, evaluated by the server for each call. The decision is in `evaluated_permission`
    /// on the call's `agent.custom_tool_use` event. On allow the client runs the tool and sends `user.custom_tool_result`.
    /// On ask the client first answers with `user.tool_confirmation` naming the event id and, if it allowed
    /// the call, runs the tool and sends `user.custom_tool_result` for the same id. On deny the client
    /// does not run the tool: the server closes the call with an error result itself, any result the
    /// client sends for that id has no effect, and the agent continues. Defaults to always_allow.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn permission_policy(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsPermissionPolicy>,
    ) -> Self {
        self.permission_policy = value.into();
        self
    }
}

/// A builder for [`BetaManagedAgentsCustomToolParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `name`
/// - `description`
/// - `input_schema`
#[must_use]
pub struct BetaManagedAgentsCustomToolParamsBuilder<_S>(
    BetaManagedAgentsCustomToolParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum name {}

    #[derive(Debug)]
    pub enum description {}

    #[derive(Debug)]
    pub enum input_schema {}

    impl BetaManagedAgentsCustomToolParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsCustomToolParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaManagedAgentsCustomToolParamsBuilder<(
            Unset<name>,
            Unset<description>,
            Unset<input_schema>,
        )> {
            let blank = Self {
                description: Wire::empty(),
                input_schema: Wire::empty(),
                name: Wire::empty(),
                permission_policy: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsCustomToolParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> BetaManagedAgentsCustomToolParamsBuilder<(_S1, _S2, _S3)> {
    /// Description of what the tool does, shown to the agent to help it decide when to use the tool.
    #[inline]
    pub fn description(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsCustomToolParamsBuilder<(_S1, Set, _S3)> {
        self.0.description = value.into();
        BetaManagedAgentsCustomToolParamsBuilder(self.0, PhantomData)
    }

    /// JSON Schema defining the expected input parameters for the tool.
    #[inline]
    pub fn input_schema(
        mut self,
        value: impl Into<BetaManagedAgentsCustomToolInputSchema>,
    ) -> BetaManagedAgentsCustomToolParamsBuilder<(_S1, _S2, Set)> {
        self.0.input_schema = value.into();
        BetaManagedAgentsCustomToolParamsBuilder(self.0, PhantomData)
    }

    /// Unique name for the tool. 1-128 characters; letters, digits, underscores, and hyphens.
    #[inline]
    pub fn name(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsCustomToolParamsBuilder<(Set, _S2, _S3)> {
        self.0.name = value.into();
        BetaManagedAgentsCustomToolParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsCustomToolParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsCustomToolParamsBuilder<_S> {
    /// Permission policy for this tool, evaluated by the server for each call. The decision is in `evaluated_permission`
    /// on the call's `agent.custom_tool_use` event. On allow the client runs the tool and sends `user.custom_tool_result`.
    /// On ask the client first answers with `user.tool_confirmation` naming the event id and, if it allowed
    /// the call, runs the tool and sends `user.custom_tool_result` for the same id. On deny the client
    /// does not run the tool: the server closes the call with an error result itself, any result the
    /// client sends for that id has no effect, and the agent continues. Defaults to always_allow.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn permission_policy(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsPermissionPolicy>,
    ) -> Self {
        self.0 = self.0.permission_policy(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaManagedAgentsCustomToolParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsCustomToolParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsCustomToolParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsCustomToolParamsBuilder")
            .field(&self.0)
            .finish()
    }
}
