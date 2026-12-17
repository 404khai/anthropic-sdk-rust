// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// An MCP server needs a person to act before it can finish a tool call, for example to sign in or give
/// consent at a link. MCP calls this an elicitation. The person is the one who signed in through an identity
/// provider and created the session: the `person_actor` in the session's `created_by`. The service sends
/// this event only on a session that a person created and whose agent names a gateway that takes the
/// person's token. On any other session, for example one whose `created_by` is a `role_actor`, a tool
/// call whose MCP server asks ends with an error result.
///
/// Show the request to the person, then send a `user.mcp_elicitation_response` event. Until then, or
/// until a `user.interrupt` reaches the thread, the call waits. Such an interrupt ends the tool call
/// with an error result, and the service applies no answer after it. The wait has no default answer
/// and no time limit, but you can answer only while the session accepts events: a terminated or archived
/// session accepts none. If the person needs a new link, send `accept`. A new link comes only if the
/// MCP server asks again.
///
/// Act on this event when it arrives. Do not wait for `session.status_idle`, which comes only when every
/// thread is idle. The `session.thread_status_idle` event of the waiting thread has `stop_reason.type`
/// `requires_action`, and its `stop_reason.event_ids` holds this event's id.
///
/// On the wire: a JSON object with `"type": "agent.mcp_elicitation"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.mcp_elicitation")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockAgentMcpElicitationEvent {
    /// Identifier for this event. A child thread's event has two copies, one in each stream, with the
    /// same id. A `user.mcp_elicitation_response` names it in `mcp_elicitation_id`.
    pub id: String,
    /// Name of the MCP server that asks. It is the same name as on the `agent.mcp_tool_use` event of
    /// the waiting call, and it names an entry of `mcp_servers` on the agent whose thread made the call.
    pub mcp_server_name: String,
    /// The id of the `agent.mcp_tool_use` event of the waiting call. That event has the tool's name.
    /// If a child thread made the call, that event may be in the child thread's stream and not in the
    /// primary thread's stream. On the primary thread's copy of this event, `session_thread_id` names
    /// that thread.
    pub mcp_tool_use_id: String,
    /// Timestamp when this event was processed.
    pub processed_at: Timestamp,
    /// What the MCP server asks the person to do.
    #[wire(lazy)]
    pub request: BetaManagedAgentsBedrockMcpElicitationRequest,
    /// The id of the child thread that made the call. It has a value only on the copy of this event in
    /// the primary thread's stream. Null on the child thread's own stream, and when the primary thread
    /// made the call. Both copies have the same `id`, so answer once.
    #[wire(required)]
    pub session_thread_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Event representing the result of an MCP tool execution.
///
/// On the wire: a JSON object with `"type": "agent.mcp_tool_result"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.mcp_tool_result")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockAgentMcpToolResultEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// The result content returned by the tool.
    #[wire(lazy)]
    pub content: Vec<BetaManagedAgentsToolResultContentBlock>,
    /// Whether the tool execution resulted in an error.
    pub is_error: bool,
    /// The id of the `agent.mcp_tool_use` event this result corresponds to.
    pub mcp_tool_use_id: String,
    /// Timestamp when this event was processed. Null while the result is queued.
    #[wire(required)]
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// The result of a tool call that the service ran or ended itself, such as a memory tool call, or a built-in
/// tool call that was interrupted or denied. A call that goes to the sandbox normally gets a `user.tool_result`
/// event instead, even when the sandbox does not start or stops answering. Clients cannot send either event.
///
/// On the wire: a JSON object with `"type": "agent.tool_result"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.tool_result")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockAgentToolResultEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// The result content returned by the tool.
    #[wire(lazy)]
    pub content: Vec<BetaManagedAgentsToolResultContentBlock>,
    /// Whether the tool execution resulted in an error.
    pub is_error: bool,
    /// Timestamp when this event was processed. Null while the result is queued.
    #[wire(required)]
    pub processed_at: Option<Timestamp>,
    /// The id of the `agent.tool_use` event this result corresponds to.
    pub tool_use_id: String,
    pub(crate) rest: Rest,
}

/// Document content, specified directly as base64 data or as text. Amazon Bedrock does not take a document
/// by URL or by file ID. A base64 document must be a PDF, with `media_type` set to `application/pdf`.
///
/// On the wire: a JSON object with `"type": "document"`.
#[derive(Clone, Object)]
#[wire(request, tag = "document")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockDocumentBlock {
    /// The source of the document data.
    pub source: BetaManagedAgentsBedrockDocumentSource,
    /// Additional context about the document for the model.
    pub context: Nullable<String>,
    /// The title of the document.
    pub title: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBedrockDocumentBlock {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(source: impl Into<BetaManagedAgentsBedrockDocumentSource>) -> Self {
        Self {
            source: source.into(),
            context: Nullable::Unset,
            title: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Additional context about the document for the model.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn context(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.context = value.into();
        self
    }

    /// The title of the document.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn title(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.title = value.into();
        self
    }
}

/// Union type for document source variants on Amazon Bedrock.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockDocumentSource {
    /// Base64-encoded document data.
    ///
    /// `"type": "base64"`
    #[wire("base64")]
    Base64(BetaManagedAgentsBase64DocumentSource),
    /// Plain text document content.
    ///
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaManagedAgentsPlainTextDocumentSource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockDocumentSource {
    /// Creates a value whose `type` field is `text`.
    ///
    /// Plain text document content.
    #[must_use]
    pub fn text(data: impl Into<String>) -> Self {
        Self::Text(BetaManagedAgentsPlainTextDocumentSource::new(data))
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
            Self::Base64(_) => "base64",
            Self::Text(_) => "text",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `data` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn data(&self) -> Option<&str> {
        match self {
            Self::Base64(value) => Some(value.data.as_str()),
            Self::Text(value) => Some(value.data.as_str()),
            Self::Unknown(value) => value.as_json()["data"].as_str(),
        }
    }

    /// Returns the variant's `media_type` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn media_type(&self) -> Option<&str> {
        match self {
            Self::Base64(value) => Some(value.media_type.as_str()),
            Self::Text(_) => Some("text/plain"),
            Self::Unknown(value) => value.as_json()["media_type"].as_str(),
        }
    }
}

impl From<BetaManagedAgentsBase64DocumentSource> for BetaManagedAgentsBedrockDocumentSource {
    #[inline]
    fn from(value: BetaManagedAgentsBase64DocumentSource) -> Self {
        Self::Base64(value)
    }
}

impl From<BetaManagedAgentsPlainTextDocumentSource> for BetaManagedAgentsBedrockDocumentSource {
    #[inline]
    fn from(value: BetaManagedAgentsPlainTextDocumentSource) -> Self {
        Self::Text(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsBedrockDocumentSource {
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

/// Union type for event parameters that can be sent to a session on Amazon Bedrock.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockEventParams {
    /// Parameters for sending a user message to the session.
    ///
    /// `"type": "user.message"`
    #[doc(alias = "user.message")]
    #[wire("user.message")]
    UserMessage(BetaManagedAgentsBedrockUserMessageEventParams),
    /// Parameters for sending an interrupt to pause the agent.
    ///
    /// `"type": "user.interrupt"`
    #[doc(alias = "user.interrupt")]
    #[wire("user.interrupt")]
    UserInterrupt(BetaManagedAgentsUserInterruptEventParams),
    /// Parameters for confirming or denying a tool execution request.
    ///
    /// `"type": "user.tool_confirmation"`
    #[doc(alias = "user.tool_confirmation")]
    #[wire("user.tool_confirmation")]
    UserToolConfirmation(BetaManagedAgentsUserToolConfirmationEventParams),
    /// Parameters for providing the result of a custom tool execution.
    ///
    /// `"type": "user.custom_tool_result"`
    #[doc(alias = "user.custom_tool_result")]
    #[wire("user.custom_tool_result")]
    UserCustomToolResult(BetaManagedAgentsUserCustomToolResultEventParams),
    /// Privileged context for the accompanying turn and all subsequent turns, appended to the session's
    /// system context as a `role: "system"` turn rather than replacing the top-level system prompt. At
    /// most one per request: it must be the final event and immediately follow the `user.message`, `user.tool_result`,
    /// or `user.custom_tool_result` it accompanies. Only supported on models that accept mid-conversation
    /// system messages.
    ///
    /// `"type": "system.message"`
    #[doc(alias = "system.message")]
    #[wire("system.message")]
    SystemMessage(BetaManagedAgentsSystemMessageEventParams),
    /// Parameters for answering an `agent.mcp_elicitation` event. Your application must send it while
    /// signed in as the person who created the session. Signing in at the link does not complete a consent:
    /// after it, the browser returns to your application, and your application reports that return on
    /// a route that AWS defines, with the credentials of whoever is signed in to your application in
    /// that browser.
    ///
    /// `"type": "user.mcp_elicitation_response"`
    #[doc(alias = "user.mcp_elicitation_response")]
    #[wire("user.mcp_elicitation_response")]
    UserMcpElicitationResponse(BetaManagedAgentsBedrockUserMcpElicitationResponseEventParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockEventParams {
    /// Creates a value whose `type` field is `user.message`.
    ///
    /// Parameters for sending a user message to the session.
    #[must_use]
    pub fn user_message(
        content: impl crate::types::TextOrList<BetaManagedAgentsBedrockUserContentBlock>,
    ) -> Self {
        Self::UserMessage(BetaManagedAgentsBedrockUserMessageEventParams::new(content))
    }

    /// Creates a value whose `type` field is `user.interrupt`.
    ///
    /// Parameters for sending an interrupt to pause the agent.
    #[must_use]
    #[inline]
    pub fn user_interrupt() -> Self {
        Self::UserInterrupt(BetaManagedAgentsUserInterruptEventParams::new())
    }

    /// Creates a value whose `type` field is `user.tool_confirmation`.
    ///
    /// Parameters for confirming or denying a tool execution request.
    #[must_use]
    pub fn user_tool_confirmation(
        tool_use_id: impl Into<String>,
        result: impl Into<BetaManagedAgentsUserToolConfirmationResult>,
    ) -> Self {
        Self::UserToolConfirmation(
            BetaManagedAgentsUserToolConfirmationEventParams::builder()
                .tool_use_id(tool_use_id)
                .result(result)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `user.custom_tool_result`.
    ///
    /// Parameters for providing the result of a custom tool execution.
    #[must_use]
    pub fn user_custom_tool_result(
        custom_tool_use_id: impl Into<String>,
        content: impl crate::IntoOption<Vec<BetaManagedAgentsToolResultContentBlock>>,
    ) -> Self {
        Self::UserCustomToolResult(
            BetaManagedAgentsUserCustomToolResultEventParams::new(custom_tool_use_id)
                .content(content),
        )
    }

    /// Creates a value whose `type` field is `system.message`.
    ///
    /// Privileged context for the accompanying turn and all subsequent turns, appended to the session's
    /// system context as a `role: "system"` turn rather than replacing the top-level system prompt. At
    /// most one per request: it must be the final event and immediately follow the `user.message`, `user.tool_result`,
    /// or `user.custom_tool_result` it accompanies. Only supported on models that accept mid-conversation
    /// system messages.
    #[must_use]
    pub fn system_message(
        content: impl crate::types::TextOrList<BetaManagedAgentsSystemContentBlock>,
    ) -> Self {
        Self::SystemMessage(BetaManagedAgentsSystemMessageEventParams::new(content))
    }

    /// Creates a value whose `type` field is `user.mcp_elicitation_response`.
    ///
    /// Parameters for answering an `agent.mcp_elicitation` event. Your application must send it while
    /// signed in as the person who created the session. Signing in at the link does not complete a consent:
    /// after it, the browser returns to your application, and your application reports that return on
    /// a route that AWS defines, with the credentials of whoever is signed in to your application in
    /// that browser.
    #[must_use]
    pub fn user_mcp_elicitation_response(
        mcp_elicitation_id: impl Into<String>,
        response: impl Into<BetaManagedAgentsBedrockMcpElicitationResponse>,
    ) -> Self {
        Self::UserMcpElicitationResponse(
            BetaManagedAgentsBedrockUserMcpElicitationResponseEventParams::builder()
                .mcp_elicitation_id(mcp_elicitation_id)
                .response(response)
                .build(),
        )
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
            Self::UserMessage(_) => "user.message",
            Self::UserInterrupt(_) => "user.interrupt",
            Self::UserToolConfirmation(_) => "user.tool_confirmation",
            Self::UserCustomToolResult(_) => "user.custom_tool_result",
            Self::SystemMessage(_) => "system.message",
            Self::UserMcpElicitationResponse(_) => "user.mcp_elicitation_response",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsBedrockUserMessageEventParams> for BetaManagedAgentsBedrockEventParams {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserMessageEventParams) -> Self {
        Self::UserMessage(value)
    }
}

impl From<BetaManagedAgentsUserInterruptEventParams> for BetaManagedAgentsBedrockEventParams {
    #[inline]
    fn from(value: BetaManagedAgentsUserInterruptEventParams) -> Self {
        Self::UserInterrupt(value)
    }
}

impl From<BetaManagedAgentsUserToolConfirmationEventParams>
    for BetaManagedAgentsBedrockEventParams
{
    #[inline]
    fn from(value: BetaManagedAgentsUserToolConfirmationEventParams) -> Self {
        Self::UserToolConfirmation(value)
    }
}

impl From<BetaManagedAgentsUserCustomToolResultEventParams>
    for BetaManagedAgentsBedrockEventParams
{
    #[inline]
    fn from(value: BetaManagedAgentsUserCustomToolResultEventParams) -> Self {
        Self::UserCustomToolResult(value)
    }
}

impl From<BetaManagedAgentsSystemMessageEventParams> for BetaManagedAgentsBedrockEventParams {
    #[inline]
    fn from(value: BetaManagedAgentsSystemMessageEventParams) -> Self {
        Self::SystemMessage(value)
    }
}

impl From<BetaManagedAgentsBedrockUserMcpElicitationResponseEventParams>
    for BetaManagedAgentsBedrockEventParams
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserMcpElicitationResponseEventParams) -> Self {
        Self::UserMcpElicitationResponse(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsBedrockEventParams {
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

/// Image content, specified directly as base64 data. Amazon Bedrock does not take an image by URL or
/// by file ID.
///
/// On the wire: a JSON object with `"type": "image"`.
#[derive(Clone, Object)]
#[wire(request, tag = "image")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockImageBlock {
    /// The source of the image data.
    pub source: BetaManagedAgentsBedrockImageSource,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBedrockImageBlock {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(source: impl Into<BetaManagedAgentsBedrockImageSource>) -> Self {
        Self {
            source: source.into(),
            rest: Rest::NONE,
        }
    }
}

/// Union type for image source variants on Amazon Bedrock.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockImageSource {
    /// Base64-encoded image data.
    ///
    /// `"type": "base64"`
    #[wire("base64")]
    Base64(BetaManagedAgentsBase64ImageSource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockImageSource {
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
            Self::Base64(_) => "base64",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsBase64ImageSource> for BetaManagedAgentsBedrockImageSource {
    #[inline]
    fn from(value: BetaManagedAgentsBase64ImageSource) -> Self {
        Self::Base64(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsBedrockImageSource {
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

/// Union type for events that can be sent to a session on Amazon Bedrock, as the server returns them.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockInputEvent {
    /// A user message event in the session conversation.
    ///
    /// `"type": "user.message"`
    #[doc(alias = "user.message")]
    #[wire("user.message")]
    UserMessage(BetaManagedAgentsBedrockUserMessageEvent),
    /// An interrupt event that pauses agent execution and returns control to the user.
    ///
    /// `"type": "user.interrupt"`
    #[doc(alias = "user.interrupt")]
    #[wire("user.interrupt")]
    UserInterrupt(BetaManagedAgentsBedrockUserInterruptEvent),
    /// A tool confirmation event that approves or denies a pending tool execution.
    ///
    /// `"type": "user.tool_confirmation"`
    #[doc(alias = "user.tool_confirmation")]
    #[wire("user.tool_confirmation")]
    UserToolConfirmation(BetaManagedAgentsBedrockUserToolConfirmationEvent),
    /// Event sent by the client providing the result of a custom tool execution.
    ///
    /// `"type": "user.custom_tool_result"`
    #[doc(alias = "user.custom_tool_result")]
    #[wire("user.custom_tool_result")]
    UserCustomToolResult(BetaManagedAgentsBedrockUserCustomToolResultEvent),
    /// A mid-conversation system message event. Carries system-role content that is appended to the session
    /// as a `role: "system"` turn.
    ///
    /// `"type": "system.message"`
    #[doc(alias = "system.message")]
    #[wire("system.message")]
    SystemMessage(BetaManagedAgentsBedrockSystemMessageEvent),
    /// An answer to an `agent.mcp_elicitation`, as the service returns it. The event list holds only
    /// the answer that the service applied. The response to your send-events request holds this event
    /// for every answer, even for an answer that the service did not apply.
    ///
    /// `"type": "user.mcp_elicitation_response"`
    #[doc(alias = "user.mcp_elicitation_response")]
    #[wire("user.mcp_elicitation_response")]
    UserMcpElicitationResponse(BetaManagedAgentsBedrockUserMcpElicitationResponseEvent),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockInputEvent {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::UserMessage(_) => "user.message",
            Self::UserInterrupt(_) => "user.interrupt",
            Self::UserToolConfirmation(_) => "user.tool_confirmation",
            Self::UserCustomToolResult(_) => "user.custom_tool_result",
            Self::SystemMessage(_) => "system.message",
            Self::UserMcpElicitationResponse(_) => "user.mcp_elicitation_response",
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
            Self::UserMessage(value) => Some(value.id.as_str()),
            Self::UserInterrupt(value) => Some(value.id.as_str()),
            Self::UserToolConfirmation(value) => Some(value.id.as_str()),
            Self::UserCustomToolResult(value) => Some(value.id.as_str()),
            Self::SystemMessage(value) => Some(value.id.as_str()),
            Self::UserMcpElicitationResponse(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
        }
    }

    /// Returns the variant's `sent_by` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn sent_by(&self) -> Option<Cow<'_, BetaManagedAgentsCallerIdentity>> {
        match self {
            Self::UserMessage(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::UserInterrupt(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::UserToolConfirmation(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::UserCustomToolResult(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::SystemMessage(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::UserMcpElicitationResponse(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["sent_by"]).map(Cow::Owned)
            }
        }
    }

    /// Returns the variant's `processed_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn processed_at(&self) -> Option<Timestamp> {
        match self {
            Self::UserMessage(value) => value.processed_at,
            Self::UserInterrupt(value) => value.processed_at,
            Self::UserToolConfirmation(value) => value.processed_at,
            Self::UserCustomToolResult(value) => value.processed_at,
            Self::SystemMessage(value) => value.processed_at,
            Self::UserMcpElicitationResponse(value) => value.processed_at,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["processed_at"]),
        }
    }

    /// Returns the variant's `session_thread_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn session_thread_id(&self) -> Option<&str> {
        match self {
            Self::UserInterrupt(value) => value.session_thread_id.as_deref(),
            Self::UserToolConfirmation(value) => value.session_thread_id.as_deref(),
            Self::UserCustomToolResult(value) => value.session_thread_id.as_deref(),
            Self::UserMcpElicitationResponse(value) => value.session_thread_id.as_deref(),
            Self::Unknown(value) => value.as_json()["session_thread_id"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsBedrockUserMessageEvent> for BetaManagedAgentsBedrockInputEvent {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserMessageEvent) -> Self {
        Self::UserMessage(value)
    }
}

impl From<BetaManagedAgentsBedrockUserInterruptEvent> for BetaManagedAgentsBedrockInputEvent {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserInterruptEvent) -> Self {
        Self::UserInterrupt(value)
    }
}

impl From<BetaManagedAgentsBedrockUserToolConfirmationEvent>
    for BetaManagedAgentsBedrockInputEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserToolConfirmationEvent) -> Self {
        Self::UserToolConfirmation(value)
    }
}

impl From<BetaManagedAgentsBedrockUserCustomToolResultEvent>
    for BetaManagedAgentsBedrockInputEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserCustomToolResultEvent) -> Self {
        Self::UserCustomToolResult(value)
    }
}

impl From<BetaManagedAgentsBedrockSystemMessageEvent> for BetaManagedAgentsBedrockInputEvent {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSystemMessageEvent) -> Self {
        Self::SystemMessage(value)
    }
}

impl From<BetaManagedAgentsBedrockUserMcpElicitationResponseEvent>
    for BetaManagedAgentsBedrockInputEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserMcpElicitationResponseEvent) -> Self {
        Self::UserMcpElicitationResponse(value)
    }
}

/// Send this in any of three cases: your application has completed the consent (see the parameters of
/// `user.mcp_elicitation_response`), the person has already given the same consent at a different link,
/// or the person needs a new link. The service then makes the tool call again with the same input, and
/// writes no second `agent.mcp_tool_use` event. If the tool is by then removed or disabled, or the `mcp_servers`
/// entry of that name has changed, the service does not make the call, and the tool call ends with an
/// error result. If the first call already changed something, that change can happen twice. `accept`
/// does not show that the consent succeeded: only the MCP server knows that, and it can ask again with
/// a new `agent.mcp_elicitation`.
///
/// On the wire: a JSON object with `"type": "accept"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "accept")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockMcpElicitationAccept {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBedrockMcpElicitationAccept {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The person left without choosing. The tool call ends with an error result.
///
/// On the wire: a JSON object with `"type": "cancel"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "cancel")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockMcpElicitationCancel {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBedrockMcpElicitationCancel {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The person said no. The tool call ends with an error result.
///
/// On the wire: a JSON object with `"type": "decline"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "decline")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockMcpElicitationDecline {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBedrockMcpElicitationDecline {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// A request from an MCP server to the person who created the session.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockMcpElicitationRequest {
    /// A link that the MCP server asks the person to open. The MCP server writes both the link and the
    /// message, and the service checks the form of the link and its host, not the page that it leads
    /// to. Every AWS account shares that host, so the host does not show who made the link or where
    /// it leads. Treat the link and the message as untrusted content from the MCP server. Show the person
    /// the whole link and which MCP server asks (`mcp_server_name` on the `agent.mcp_elicitation` event).
    /// Do not fetch or open the link until the person chooses to. Open it in a browser view that neither
    /// your application nor a model can read.
    ///
    /// `"type": "url"`
    #[wire("url")]
    Url(BetaManagedAgentsBedrockMcpElicitationUrlRequest),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockMcpElicitationRequest {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Url(_) => "url",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsBedrockMcpElicitationUrlRequest>
    for BetaManagedAgentsBedrockMcpElicitationRequest
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockMcpElicitationUrlRequest) -> Self {
        Self::Url(value)
    }
}

/// An answer to an MCP server's request.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockMcpElicitationResponse {
    /// Send this in any of three cases: your application has completed the consent (see the parameters
    /// of `user.mcp_elicitation_response`), the person has already given the same consent at a different
    /// link, or the person needs a new link. The service then makes the tool call again with the same
    /// input, and writes no second `agent.mcp_tool_use` event. If the tool is by then removed or disabled,
    /// or the `mcp_servers` entry of that name has changed, the service does not make the call, and the
    /// tool call ends with an error result. If the first call already changed something, that change
    /// can happen twice. `accept` does not show that the consent succeeded: only the MCP server knows
    /// that, and it can ask again with a new `agent.mcp_elicitation`.
    ///
    /// `"type": "accept"`
    #[wire("accept")]
    Accept(BetaManagedAgentsBedrockMcpElicitationAccept),
    /// The person said no. The tool call ends with an error result.
    ///
    /// `"type": "decline"`
    #[wire("decline")]
    Decline(BetaManagedAgentsBedrockMcpElicitationDecline),
    /// The person left without choosing. The tool call ends with an error result.
    ///
    /// `"type": "cancel"`
    #[wire("cancel")]
    Cancel(BetaManagedAgentsBedrockMcpElicitationCancel),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockMcpElicitationResponse {
    /// Creates a value whose `type` field is `accept`.
    ///
    /// Send this in any of three cases: your application has completed the consent (see the parameters
    /// of `user.mcp_elicitation_response`), the person has already given the same consent at a different
    /// link, or the person needs a new link. The service then makes the tool call again with the same
    /// input, and writes no second `agent.mcp_tool_use` event. If the tool is by then removed or disabled,
    /// or the `mcp_servers` entry of that name has changed, the service does not make the call, and the
    /// tool call ends with an error result. If the first call already changed something, that change
    /// can happen twice. `accept` does not show that the consent succeeded: only the MCP server knows
    /// that, and it can ask again with a new `agent.mcp_elicitation`.
    #[must_use]
    #[inline]
    pub fn accept() -> Self {
        Self::Accept(BetaManagedAgentsBedrockMcpElicitationAccept::new())
    }

    /// Creates a value whose `type` field is `decline`.
    ///
    /// The person said no. The tool call ends with an error result.
    #[must_use]
    #[inline]
    pub fn decline() -> Self {
        Self::Decline(BetaManagedAgentsBedrockMcpElicitationDecline::new())
    }

    /// Creates a value whose `type` field is `cancel`.
    ///
    /// The person left without choosing. The tool call ends with an error result.
    #[must_use]
    #[inline]
    pub fn cancel() -> Self {
        Self::Cancel(BetaManagedAgentsBedrockMcpElicitationCancel::new())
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
            Self::Accept(_) => "accept",
            Self::Decline(_) => "decline",
            Self::Cancel(_) => "cancel",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsBedrockMcpElicitationAccept>
    for BetaManagedAgentsBedrockMcpElicitationResponse
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockMcpElicitationAccept) -> Self {
        Self::Accept(value)
    }
}

impl From<BetaManagedAgentsBedrockMcpElicitationDecline>
    for BetaManagedAgentsBedrockMcpElicitationResponse
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockMcpElicitationDecline) -> Self {
        Self::Decline(value)
    }
}

impl From<BetaManagedAgentsBedrockMcpElicitationCancel>
    for BetaManagedAgentsBedrockMcpElicitationResponse
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockMcpElicitationCancel) -> Self {
        Self::Cancel(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsBedrockMcpElicitationResponse {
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

/// A link that the MCP server asks the person to open. The MCP server writes both the link and the message,
/// and the service checks the form of the link and its host, not the page that it leads to. Every AWS
/// account shares that host, so the host does not show who made the link or where it leads. Treat the
/// link and the message as untrusted content from the MCP server. Show the person the whole link and
/// which MCP server asks (`mcp_server_name` on the `agent.mcp_elicitation` event). Do not fetch or open
/// the link until the person chooses to. Open it in a browser view that neither your application nor
/// a model can read.
///
/// On the wire: a JSON object with `"type": "url"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "url")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockMcpElicitationUrlRequest {
    /// Plain text from the MCP server, at most 10,000 characters. Empty when the MCP server gave none.
    /// The service takes the link out of this text: a word that holds the link's host reads `[link removed]`,
    /// and the whole text reads `[link removed]` when another word holds a part of the link that can
    /// be secret. Show it as plain text. Do not turn any address in it into a clickable link.
    pub message: String,
    /// The link, an `https` address of at most 8,192 bytes on the host `bedrock-agentcore.{region}.amazonaws.com`,
    /// where `{region}` is the AWS Region in the gateway's `gateway_arn`, with no port, user name or
    /// password. Only the person who created the session can read it. Every other caller gets null:
    /// to get the link, your application must read this event while signed in as that person.
    #[wire(required)]
    pub url: Option<String>,
    pub(crate) rest: Rest,
}

/// An error event indicating a problem occurred during session execution.
///
/// On the wire: a JSON object with `"type": "session.error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session.error")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockSessionErrorEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// The `error` field.
    #[wire(lazy)]
    pub error: BetaManagedAgentsBedrockSessionErrorEventError,
    /// Timestamp when the error occurred.
    pub processed_at: Timestamp,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaManagedAgentsBedrockSessionErrorEvent::error`] field.
///
/// [`BetaManagedAgentsBedrockSessionErrorEvent::error`]: field@crate::types::beta::bedrock::sessions::events::BetaManagedAgentsBedrockSessionErrorEvent::error
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockSessionErrorEventError {
    /// An unknown or unexpected error occurred during session execution. A fallback variant; clients
    /// that don't recognize a new error code can match on `retry_status` and `message` alone.
    ///
    /// `"type": "unknown_error"`
    #[wire("unknown_error")]
    UnknownError(BetaManagedAgentsUnknownErrorObject),
    /// The model is currently overloaded. Emitted after automatic retries are exhausted.
    ///
    /// `"type": "model_overloaded_error"`
    #[doc(alias = "model_overloaded_error")]
    #[wire("model_overloaded_error")]
    ModelOverloaded(BetaManagedAgentsModelOverloadedErrorObject),
    /// The model request was rate-limited.
    ///
    /// `"type": "model_rate_limited_error"`
    #[doc(alias = "model_rate_limited_error")]
    #[wire("model_rate_limited_error")]
    ModelRateLimited(BetaManagedAgentsModelRateLimitedErrorObject),
    /// A model request failed for a reason other than overload or rate-limiting.
    ///
    /// `"type": "model_request_failed_error"`
    #[doc(alias = "model_request_failed_error")]
    #[wire("model_request_failed_error")]
    ModelRequestFailed(BetaManagedAgentsModelRequestFailedErrorObject),
    /// Failed to connect to an MCP server.
    ///
    /// `"type": "mcp_connection_failed_error"`
    #[doc(alias = "mcp_connection_failed_error")]
    #[wire("mcp_connection_failed_error")]
    McpConnectionFailed(BetaManagedAgentsMcpConnectionFailedErrorObject),
    /// Authentication to an MCP server failed.
    ///
    /// `"type": "mcp_authentication_failed_error"`
    #[doc(alias = "mcp_authentication_failed_error")]
    #[wire("mcp_authentication_failed_error")]
    McpAuthenticationFailed(BetaManagedAgentsMcpAuthenticationFailedErrorObject),
    /// The turn stopped at one of two limits on tool use, not because a request failed. One limit is
    /// on tool-use rounds (one model response that calls tools, plus running those tools, is one round).
    /// The other is on model responses in a row that each request a single tool call and are cut off
    /// by the model's output or context limit before the call is complete. None of those calls runs.
    /// `message` states the limit that applied. The thread goes idle with `stop_reason: retries_exhausted`
    /// (a child thread then terminates); the next `user.message` starts a new turn. If the session has
    /// `async_tools` enabled, the thread can stay `running` first. It can also go idle with `requires_action`,
    /// without terminating, if a tool call still waits on the client.
    ///
    /// `"type": "tool_use_limit_reached_error"`
    #[doc(alias = "tool_use_limit_reached_error")]
    #[wire("tool_use_limit_reached_error")]
    ToolUseLimitReached(BetaManagedAgentsToolUseLimitReachedErrorObject),
    /// The turn stopped because the context was compacted the maximum number of times in a row without
    /// the model producing a message or a tool call, not because a request failed. The thread goes idle
    /// with `stop_reason: retries_exhausted` (a child thread then terminates); the next `user.message`
    /// starts a new turn. If the session has `async_tools` enabled, the thread can stay `running` first.
    /// It can also go idle with `requires_action`, without terminating, if a tool call still waits on
    /// the client.
    ///
    /// `"type": "compaction_limit_reached_error"`
    #[doc(alias = "compaction_limit_reached_error")]
    #[wire("compaction_limit_reached_error")]
    CompactionLimitReached(BetaManagedAgentsCompactionLimitReachedErrorObject),
    /// S3 refused the sandbox's execution role, or the bucket does not belong to the account that created
    /// the session. No tool runs in the sandbox until it starts successfully.
    ///
    /// `"type": "s3_access_denied_error"`
    #[doc(alias = "s3_access_denied_error")]
    #[wire("s3_access_denied_error")]
    S3AccessDenied(BetaManagedAgentsS3AccessDeniedErrorObject),
    /// The bucket of a mount, or the object of a copy, does not exist. No tool runs in the sandbox until
    /// it starts successfully.
    ///
    /// `"type": "s3_not_found_error"`
    #[doc(alias = "s3_not_found_error")]
    #[wire("s3_not_found_error")]
    S3NotFound(BetaManagedAgentsS3NotFoundErrorObject),
    /// A mount failed, and no more specific error type describes the cause. It can also be sent, with
    /// a null `path`, when the sandbox is not ready in time. No tool runs in the sandbox until it starts successfully.
    ///
    /// `"type": "s3_mount_error"`
    #[doc(alias = "s3_mount_error")]
    #[wire("s3_mount_error")]
    S3Mount(BetaManagedAgentsS3MountErrorObject),
    /// A copy failed, and no more specific error type describes the cause. An object over the `s3_object`
    /// size limits is one such cause. No tool runs in the sandbox until it starts successfully.
    ///
    /// `"type": "s3_copy_error"`
    #[doc(alias = "s3_copy_error")]
    #[wire("s3_copy_error")]
    S3Copy(BetaManagedAgentsS3CopyErrorObject),
    /// The `mount_path` of an `s3_mount` or `s3_object` is at, above, or under a mount the sandbox already
    /// holds. An `s3_object` under storage kept for this session alone, such as AgentCore session storage,
    /// is not a conflict. A retry cannot clear the conflict: create a new session with another path,
    /// or change the sandbox.
    ///
    /// `"type": "mount_path_conflict_error"`
    #[doc(alias = "mount_path_conflict_error")]
    #[wire("mount_path_conflict_error")]
    MountPathConflict(BetaManagedAgentsMountPathConflictErrorObject),
    /// `working_directory` does not exist, and the user the session's tools run as may not create it.
    /// A retry cannot clear it: create a new session with another path, or change the sandbox.
    ///
    /// `"type": "working_directory_error"`
    #[doc(alias = "working_directory_error")]
    #[wire("working_directory_error")]
    WorkingDirectory(BetaManagedAgentsWorkingDirectoryErrorObject),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockSessionErrorEventError {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::UnknownError(_) => "unknown_error",
            Self::ModelOverloaded(_) => "model_overloaded_error",
            Self::ModelRateLimited(_) => "model_rate_limited_error",
            Self::ModelRequestFailed(_) => "model_request_failed_error",
            Self::McpConnectionFailed(_) => "mcp_connection_failed_error",
            Self::McpAuthenticationFailed(_) => "mcp_authentication_failed_error",
            Self::ToolUseLimitReached(_) => "tool_use_limit_reached_error",
            Self::CompactionLimitReached(_) => "compaction_limit_reached_error",
            Self::S3AccessDenied(_) => "s3_access_denied_error",
            Self::S3NotFound(_) => "s3_not_found_error",
            Self::S3Mount(_) => "s3_mount_error",
            Self::S3Copy(_) => "s3_copy_error",
            Self::MountPathConflict(_) => "mount_path_conflict_error",
            Self::WorkingDirectory(_) => "working_directory_error",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `message` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn message(&self) -> Option<&str> {
        match self {
            Self::UnknownError(value) => Some(value.message.as_str()),
            Self::ModelOverloaded(value) => Some(value.message.as_str()),
            Self::ModelRateLimited(value) => Some(value.message.as_str()),
            Self::ModelRequestFailed(value) => Some(value.message.as_str()),
            Self::McpConnectionFailed(value) => Some(value.message.as_str()),
            Self::McpAuthenticationFailed(value) => Some(value.message.as_str()),
            Self::ToolUseLimitReached(value) => Some(value.message.as_str()),
            Self::CompactionLimitReached(value) => Some(value.message.as_str()),
            Self::S3AccessDenied(value) => Some(value.message.as_str()),
            Self::S3NotFound(value) => Some(value.message.as_str()),
            Self::S3Mount(value) => Some(value.message.as_str()),
            Self::S3Copy(value) => Some(value.message.as_str()),
            Self::MountPathConflict(value) => Some(value.message.as_str()),
            Self::WorkingDirectory(value) => Some(value.message.as_str()),
            Self::Unknown(value) => value.as_json()["message"].as_str(),
        }
    }

    /// Returns the variant's `retry_status` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn retry_status(&self) -> Option<Cow<'_, BetaManagedAgentsRetryStatus>> {
        match self {
            Self::UnknownError(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::ModelOverloaded(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::ModelRateLimited(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::ModelRequestFailed(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::McpConnectionFailed(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::McpAuthenticationFailed(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::ToolUseLimitReached(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::CompactionLimitReached(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::S3AccessDenied(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::S3NotFound(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::S3Mount(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::S3Copy(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::MountPathConflict(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::WorkingDirectory(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["retry_status"]).map(Cow::Owned)
            }
        }
    }

    /// Returns the variant's `mcp_server_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mcp_server_name(&self) -> Option<&str> {
        match self {
            Self::McpConnectionFailed(value) => Some(value.mcp_server_name.as_str()),
            Self::McpAuthenticationFailed(value) => Some(value.mcp_server_name.as_str()),
            Self::Unknown(value) => value.as_json()["mcp_server_name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `path` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn path(&self) -> Option<&str> {
        match self {
            Self::S3AccessDenied(value) => value.path.as_deref(),
            Self::S3NotFound(value) => value.path.as_deref(),
            Self::S3Mount(value) => value.path.as_deref(),
            Self::S3Copy(value) => value.path.as_deref(),
            Self::MountPathConflict(value) => value.path.as_deref(),
            Self::WorkingDirectory(value) => value.path.as_deref(),
            Self::Unknown(value) => value.as_json()["path"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsUnknownErrorObject> for BetaManagedAgentsBedrockSessionErrorEventError {
    #[inline]
    fn from(value: BetaManagedAgentsUnknownErrorObject) -> Self {
        Self::UnknownError(value)
    }
}

impl From<BetaManagedAgentsModelOverloadedErrorObject>
    for BetaManagedAgentsBedrockSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsModelOverloadedErrorObject) -> Self {
        Self::ModelOverloaded(value)
    }
}

impl From<BetaManagedAgentsModelRateLimitedErrorObject>
    for BetaManagedAgentsBedrockSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsModelRateLimitedErrorObject) -> Self {
        Self::ModelRateLimited(value)
    }
}

impl From<BetaManagedAgentsModelRequestFailedErrorObject>
    for BetaManagedAgentsBedrockSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsModelRequestFailedErrorObject) -> Self {
        Self::ModelRequestFailed(value)
    }
}

impl From<BetaManagedAgentsMcpConnectionFailedErrorObject>
    for BetaManagedAgentsBedrockSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsMcpConnectionFailedErrorObject) -> Self {
        Self::McpConnectionFailed(value)
    }
}

impl From<BetaManagedAgentsMcpAuthenticationFailedErrorObject>
    for BetaManagedAgentsBedrockSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsMcpAuthenticationFailedErrorObject) -> Self {
        Self::McpAuthenticationFailed(value)
    }
}

impl From<BetaManagedAgentsToolUseLimitReachedErrorObject>
    for BetaManagedAgentsBedrockSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsToolUseLimitReachedErrorObject) -> Self {
        Self::ToolUseLimitReached(value)
    }
}

impl From<BetaManagedAgentsCompactionLimitReachedErrorObject>
    for BetaManagedAgentsBedrockSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsCompactionLimitReachedErrorObject) -> Self {
        Self::CompactionLimitReached(value)
    }
}

impl From<BetaManagedAgentsS3AccessDeniedErrorObject>
    for BetaManagedAgentsBedrockSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsS3AccessDeniedErrorObject) -> Self {
        Self::S3AccessDenied(value)
    }
}

impl From<BetaManagedAgentsS3NotFoundErrorObject>
    for BetaManagedAgentsBedrockSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsS3NotFoundErrorObject) -> Self {
        Self::S3NotFound(value)
    }
}

impl From<BetaManagedAgentsS3MountErrorObject> for BetaManagedAgentsBedrockSessionErrorEventError {
    #[inline]
    fn from(value: BetaManagedAgentsS3MountErrorObject) -> Self {
        Self::S3Mount(value)
    }
}

impl From<BetaManagedAgentsS3CopyErrorObject> for BetaManagedAgentsBedrockSessionErrorEventError {
    #[inline]
    fn from(value: BetaManagedAgentsS3CopyErrorObject) -> Self {
        Self::S3Copy(value)
    }
}

impl From<BetaManagedAgentsMountPathConflictErrorObject>
    for BetaManagedAgentsBedrockSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsMountPathConflictErrorObject) -> Self {
        Self::MountPathConflict(value)
    }
}

impl From<BetaManagedAgentsWorkingDirectoryErrorObject>
    for BetaManagedAgentsBedrockSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsWorkingDirectoryErrorObject) -> Self {
        Self::WorkingDirectory(value)
    }
}

/// Union type for all event types in a session on Amazon Bedrock.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockSessionEvent {
    /// A user message event in the session conversation.
    ///
    /// `"type": "user.message"`
    #[doc(alias = "user.message")]
    #[wire("user.message")]
    UserMessage(BetaManagedAgentsBedrockUserMessageEvent),
    /// An interrupt event that pauses agent execution and returns control to the user.
    ///
    /// `"type": "user.interrupt"`
    #[doc(alias = "user.interrupt")]
    #[wire("user.interrupt")]
    UserInterrupt(BetaManagedAgentsBedrockUserInterruptEvent),
    /// A tool confirmation event that approves or denies a pending tool execution.
    ///
    /// `"type": "user.tool_confirmation"`
    #[doc(alias = "user.tool_confirmation")]
    #[wire("user.tool_confirmation")]
    UserToolConfirmation(BetaManagedAgentsBedrockUserToolConfirmationEvent),
    /// Event sent by the client providing the result of a custom tool execution.
    ///
    /// `"type": "user.custom_tool_result"`
    #[doc(alias = "user.custom_tool_result")]
    #[wire("user.custom_tool_result")]
    UserCustomToolResult(BetaManagedAgentsBedrockUserCustomToolResultEvent),
    /// A stored `user.define_outcome` event. It holds the server-generated `outcome_id` that the `span.outcome_evaluation_*`
    /// events reference. Amazon Bedrock does not support outcomes: a request that sends this event fails
    /// with a 400 error. When the error has details, `error.details.error_code` is `feature_unsupported_on_platform`.
    ///
    /// `"type": "user.define_outcome"`
    #[doc(alias = "user.define_outcome")]
    #[wire("user.define_outcome")]
    UserDefineOutcome(BetaManagedAgentsBedrockUserDefineOutcomeEvent),
    /// Event sent by the client providing the result of an agent-toolset tool execution. Only valid on
    /// `self_hosted` environments, where sandbox-routed tools are executed by the client rather than
    /// the server.
    ///
    /// `"type": "user.tool_result"`
    #[doc(alias = "user.tool_result")]
    #[wire("user.tool_result")]
    UserToolResult(BetaManagedAgentsUserToolResultEvent),
    /// A mid-conversation system message event. Carries system-role content that is appended to the session
    /// as a `role: "system"` turn.
    ///
    /// `"type": "system.message"`
    #[doc(alias = "system.message")]
    #[wire("system.message")]
    SystemMessage(BetaManagedAgentsBedrockSystemMessageEvent),
    /// Event emitted when the agent calls a custom tool. When `evaluated_permission` is present, act
    /// on it as soon as this event arrives, without waiting for `session.status_idle`: on `allow`, run
    /// the tool and send `user.custom_tool_result`; on `ask`, send `user.tool_confirmation`; on `deny`,
    /// do not run the tool. The session stays `running` while it has other work to do, so an idle event
    /// for this call can come much later, or never. When `evaluated_permission` is absent, no decision
    /// is shown and the server may have refused the call: run it only once a `session.status_idle` lists
    /// its id in `stop_reason.event_ids`, even if that takes a long time or never happens. In either
    /// case, the server can close a call before the client answers it, for example at an interrupt: a
    /// result for this event's id that the client did not send then appears on the thread that made
    /// the call. The call is then over: do not start the tool, stop it if it is running, and send nothing
    /// more for this id.
    ///
    /// `"type": "agent.custom_tool_use"`
    #[doc(alias = "agent.custom_tool_use")]
    #[wire("agent.custom_tool_use")]
    AgentCustomToolUse(BetaManagedAgentsAgentCustomToolUseEvent),
    /// An agent response event in the session conversation.
    ///
    /// `"type": "agent.message"`
    #[doc(alias = "agent.message")]
    #[wire("agent.message")]
    AgentMessage(BetaManagedAgentsAgentMessageEvent),
    /// Indicates the agent is making forward progress via extended thinking. A progress signal, not
    /// a content carrier.
    ///
    /// `"type": "agent.thinking"`
    #[doc(alias = "agent.thinking")]
    #[wire("agent.thinking")]
    AgentThinking(BetaManagedAgentsAgentThinkingEvent),
    /// Event emitted when the agent invokes a tool provided by an MCP server.
    ///
    /// `"type": "agent.mcp_tool_use"`
    #[doc(alias = "agent.mcp_tool_use")]
    #[wire("agent.mcp_tool_use")]
    AgentMcpToolUse(BetaManagedAgentsAgentMcpToolUseEvent),
    /// Event representing the result of an MCP tool execution.
    ///
    /// `"type": "agent.mcp_tool_result"`
    #[doc(alias = "agent.mcp_tool_result")]
    #[wire("agent.mcp_tool_result")]
    AgentMcpToolResult(BetaManagedAgentsBedrockAgentMcpToolResultEvent),
    /// Event emitted when the agent invokes a built-in agent tool.
    ///
    /// `"type": "agent.tool_use"`
    #[doc(alias = "agent.tool_use")]
    #[wire("agent.tool_use")]
    AgentToolUse(BetaManagedAgentsAgentToolUseEvent),
    /// The result of a tool call that the service ran or ended itself, such as a memory tool call, or
    /// a built-in tool call that was interrupted or denied. A call that goes to the sandbox normally
    /// gets a `user.tool_result` event instead, even when the sandbox does not start or stops answering.
    /// Clients cannot send either event.
    ///
    /// `"type": "agent.tool_result"`
    #[doc(alias = "agent.tool_result")]
    #[wire("agent.tool_result")]
    AgentToolResult(BetaManagedAgentsBedrockAgentToolResultEvent),
    /// Delivery event written to the target thread's input stream when an agent-to-agent message arrives.
    ///
    /// `"type": "agent.thread_message_received"`
    #[doc(alias = "agent.thread_message_received")]
    #[wire("agent.thread_message_received")]
    AgentThreadMessageReceived(BetaManagedAgentsAgentThreadMessageReceivedEvent),
    /// Observability event emitted to the sender's output stream when an agent-to-agent message is sent.
    ///
    /// `"type": "agent.thread_message_sent"`
    #[doc(alias = "agent.thread_message_sent")]
    #[wire("agent.thread_message_sent")]
    AgentThreadMessageSent(BetaManagedAgentsAgentThreadMessageSentEvent),
    /// Indicates that context compaction (summarization) occurred during the session.
    ///
    /// `"type": "agent.thread_context_compacted"`
    #[doc(alias = "agent.thread_context_compacted")]
    #[wire("agent.thread_context_compacted")]
    AgentThreadContextCompacted(BetaManagedAgentsAgentThreadContextCompactedEvent),
    /// An error event indicating a problem occurred during session execution.
    ///
    /// `"type": "session.error"`
    #[doc(alias = "session.error")]
    #[wire("session.error")]
    SessionError(BetaManagedAgentsBedrockSessionErrorEvent),
    /// Indicates the session is recovering from an error state and is rescheduled for execution.
    ///
    /// `"type": "session.status_rescheduled"`
    #[doc(alias = "session.status_rescheduled")]
    #[wire("session.status_rescheduled")]
    SessionStatusRescheduled(BetaManagedAgentsSessionStatusRescheduledEvent),
    /// Indicates the session is actively running and the agent is working.
    ///
    /// `"type": "session.status_running"`
    #[doc(alias = "session.status_running")]
    #[wire("session.status_running")]
    SessionStatusRunning(BetaManagedAgentsSessionStatusRunningEvent),
    /// Indicates the agent has paused and is awaiting user input.
    ///
    /// `"type": "session.status_idle"`
    #[doc(alias = "session.status_idle")]
    #[wire("session.status_idle")]
    SessionStatusIdle(BetaManagedAgentsSessionStatusIdleEvent),
    /// Indicates the session has terminated, either due to an error or completion.
    ///
    /// `"type": "session.status_terminated"`
    #[doc(alias = "session.status_terminated")]
    #[wire("session.status_terminated")]
    SessionStatusTerminated(BetaManagedAgentsSessionStatusTerminatedEvent),
    /// Emitted when a child thread is created. Written to the parent thread's output stream so clients
    /// observing the session see child creation.
    ///
    /// `"type": "session.thread_created"`
    #[doc(alias = "session.thread_created")]
    #[wire("session.thread_created")]
    SessionThreadCreated(BetaManagedAgentsSessionThreadCreatedEvent),
    /// A session thread has begun executing. Emitted on the thread's own stream and cross-posted to the
    /// primary stream for child threads.
    ///
    /// `"type": "session.thread_status_running"`
    #[doc(alias = "session.thread_status_running")]
    #[wire("session.thread_status_running")]
    SessionThreadStatusRunning(BetaManagedAgentsSessionThreadStatusRunningEvent),
    /// A session thread has yielded and is awaiting input. Emitted on the thread's own stream and cross-posted
    /// to the primary stream for child threads.
    ///
    /// `"type": "session.thread_status_idle"`
    #[doc(alias = "session.thread_status_idle")]
    #[wire("session.thread_status_idle")]
    SessionThreadStatusIdle(BetaManagedAgentsSessionThreadStatusIdleEvent),
    /// A session thread has terminated and will accept no further input. Emitted on the thread's own
    /// stream and cross-posted to the primary stream for child threads.
    ///
    /// `"type": "session.thread_status_terminated"`
    #[doc(alias = "session.thread_status_terminated")]
    #[wire("session.thread_status_terminated")]
    SessionThreadStatusTerminated(BetaManagedAgentsSessionThreadStatusTerminatedEvent),
    /// A session thread hit a transient error and is retrying automatically. Emitted on the thread's
    /// own stream and cross-posted to the primary stream for child threads.
    ///
    /// `"type": "session.thread_status_rescheduled"`
    #[doc(alias = "session.thread_status_rescheduled")]
    #[wire("session.thread_status_rescheduled")]
    SessionThreadStatusRescheduled(BetaManagedAgentsSessionThreadStatusRescheduledEvent),
    /// Emitted when a session update changed at least one field. The new configuration applies from the
    /// next turn.
    ///
    /// `"type": "session.updated"`
    #[doc(alias = "session.updated")]
    #[wire("session.updated")]
    SessionUpdated(BetaManagedAgentsBedrockSessionUpdatedEvent),
    /// Emitted when a session has been deleted. Terminates any active event stream — no further events
    /// will be emitted for this session.
    ///
    /// `"type": "session.deleted"`
    #[doc(alias = "session.deleted")]
    #[wire("session.deleted")]
    SessionDeleted(BetaManagedAgentsSessionDeletedEvent),
    /// Periodic snapshot of the session's cumulative usage and tracked list cost.
    ///
    /// `"type": "session.usage"`
    #[doc(alias = "session.usage")]
    #[wire("session.usage")]
    SessionUsage(BetaManagedAgentsSessionUsageEvent),
    /// An MCP server needs a person to act before it can finish a tool call, for example to sign in
    /// or give consent at a link. MCP calls this an elicitation. The person is the one who signed in
    /// through an identity provider and created the session: the `person_actor` in the session's `created_by`.
    /// The service sends this event only on a session that a person created and whose agent names a gateway
    /// that takes the person's token. On any other session, for example one whose `created_by` is a
    /// `role_actor`, a tool call whose MCP server asks ends with an error result.
    ///
    /// `"type": "agent.mcp_elicitation"`
    #[doc(alias = "agent.mcp_elicitation")]
    #[wire("agent.mcp_elicitation")]
    AgentMcpElicitation(BetaManagedAgentsBedrockAgentMcpElicitationEvent),
    /// An answer to an `agent.mcp_elicitation`, as the service returns it. The event list holds only
    /// the answer that the service applied. The response to your send-events request holds this event
    /// for every answer, even for an answer that the service did not apply.
    ///
    /// `"type": "user.mcp_elicitation_response"`
    #[doc(alias = "user.mcp_elicitation_response")]
    #[wire("user.mcp_elicitation_response")]
    UserMcpElicitationResponse(BetaManagedAgentsBedrockUserMcpElicitationResponseEvent),
    /// Emitted when a model request is initiated by the agent.
    ///
    /// `"type": "span.model_request_start"`
    #[doc(alias = "span.model_request_start")]
    #[wire("span.model_request_start")]
    SpanModelRequestStart(BetaManagedAgentsSpanModelRequestStartEvent),
    /// Emitted when a model request completes.
    ///
    /// `"type": "span.model_request_end"`
    #[doc(alias = "span.model_request_end")]
    #[wire("span.model_request_end")]
    SpanModelRequestEnd(BetaManagedAgentsSpanModelRequestEndEvent),
    /// Emitted when an outcome evaluation cycle begins.
    ///
    /// `"type": "span.outcome_evaluation_start"`
    #[doc(alias = "span.outcome_evaluation_start")]
    #[wire("span.outcome_evaluation_start")]
    SpanOutcomeEvaluationStart(BetaManagedAgentsSpanOutcomeEvaluationStartEvent),
    /// Periodic heartbeat emitted while an outcome evaluation cycle is in progress. Distinguishes 'evaluation
    /// is actively running' from 'evaluation is stuck' between the corresponding `span.outcome_evaluation_start`
    /// and `span.outcome_evaluation_end` events.
    ///
    /// `"type": "span.outcome_evaluation_ongoing"`
    #[doc(alias = "span.outcome_evaluation_ongoing")]
    #[wire("span.outcome_evaluation_ongoing")]
    SpanOutcomeEvaluationOngoing(BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent),
    /// Emitted when an outcome evaluation cycle completes. Carries the verdict and aggregate token usage.
    /// A verdict of `needs_revision` means another evaluation cycle follows; `satisfied`, `max_iterations_reached`,
    /// `failed`, or `interrupted` are terminal — no further evaluation cycles follow.
    ///
    /// `"type": "span.outcome_evaluation_end"`
    #[doc(alias = "span.outcome_evaluation_end")]
    #[wire("span.outcome_evaluation_end")]
    SpanOutcomeEvaluationEnd(BetaManagedAgentsSpanOutcomeEvaluationEndEvent),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockSessionEvent {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::UserMessage(_) => "user.message",
            Self::UserInterrupt(_) => "user.interrupt",
            Self::UserToolConfirmation(_) => "user.tool_confirmation",
            Self::UserCustomToolResult(_) => "user.custom_tool_result",
            Self::UserDefineOutcome(_) => "user.define_outcome",
            Self::UserToolResult(_) => "user.tool_result",
            Self::SystemMessage(_) => "system.message",
            Self::AgentCustomToolUse(_) => "agent.custom_tool_use",
            Self::AgentMessage(_) => "agent.message",
            Self::AgentThinking(_) => "agent.thinking",
            Self::AgentMcpToolUse(_) => "agent.mcp_tool_use",
            Self::AgentMcpToolResult(_) => "agent.mcp_tool_result",
            Self::AgentToolUse(_) => "agent.tool_use",
            Self::AgentToolResult(_) => "agent.tool_result",
            Self::AgentThreadMessageReceived(_) => "agent.thread_message_received",
            Self::AgentThreadMessageSent(_) => "agent.thread_message_sent",
            Self::AgentThreadContextCompacted(_) => "agent.thread_context_compacted",
            Self::SessionError(_) => "session.error",
            Self::SessionStatusRescheduled(_) => "session.status_rescheduled",
            Self::SessionStatusRunning(_) => "session.status_running",
            Self::SessionStatusIdle(_) => "session.status_idle",
            Self::SessionStatusTerminated(_) => "session.status_terminated",
            Self::SessionThreadCreated(_) => "session.thread_created",
            Self::SessionThreadStatusRunning(_) => "session.thread_status_running",
            Self::SessionThreadStatusIdle(_) => "session.thread_status_idle",
            Self::SessionThreadStatusTerminated(_) => "session.thread_status_terminated",
            Self::SessionThreadStatusRescheduled(_) => "session.thread_status_rescheduled",
            Self::SessionUpdated(_) => "session.updated",
            Self::SessionDeleted(_) => "session.deleted",
            Self::SessionUsage(_) => "session.usage",
            Self::AgentMcpElicitation(_) => "agent.mcp_elicitation",
            Self::UserMcpElicitationResponse(_) => "user.mcp_elicitation_response",
            Self::SpanModelRequestStart(_) => "span.model_request_start",
            Self::SpanModelRequestEnd(_) => "span.model_request_end",
            Self::SpanOutcomeEvaluationStart(_) => "span.outcome_evaluation_start",
            Self::SpanOutcomeEvaluationOngoing(_) => "span.outcome_evaluation_ongoing",
            Self::SpanOutcomeEvaluationEnd(_) => "span.outcome_evaluation_end",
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
            Self::UserMessage(value) => Some(value.id.as_str()),
            Self::UserInterrupt(value) => Some(value.id.as_str()),
            Self::UserToolConfirmation(value) => Some(value.id.as_str()),
            Self::UserCustomToolResult(value) => Some(value.id.as_str()),
            Self::UserDefineOutcome(value) => Some(value.id.as_str()),
            Self::UserToolResult(value) => Some(value.id.as_str()),
            Self::SystemMessage(value) => Some(value.id.as_str()),
            Self::AgentCustomToolUse(value) => Some(value.id.as_str()),
            Self::AgentMessage(value) => Some(value.id.as_str()),
            Self::AgentThinking(value) => Some(value.id.as_str()),
            Self::AgentMcpToolUse(value) => Some(value.id.as_str()),
            Self::AgentMcpToolResult(value) => Some(value.id.as_str()),
            Self::AgentToolUse(value) => Some(value.id.as_str()),
            Self::AgentToolResult(value) => Some(value.id.as_str()),
            Self::AgentThreadMessageReceived(value) => Some(value.id.as_str()),
            Self::AgentThreadMessageSent(value) => Some(value.id.as_str()),
            Self::AgentThreadContextCompacted(value) => Some(value.id.as_str()),
            Self::SessionError(value) => Some(value.id.as_str()),
            Self::SessionStatusRescheduled(value) => Some(value.id.as_str()),
            Self::SessionStatusRunning(value) => Some(value.id.as_str()),
            Self::SessionStatusIdle(value) => Some(value.id.as_str()),
            Self::SessionStatusTerminated(value) => Some(value.id.as_str()),
            Self::SessionThreadCreated(value) => Some(value.id.as_str()),
            Self::SessionThreadStatusRunning(value) => Some(value.id.as_str()),
            Self::SessionThreadStatusIdle(value) => Some(value.id.as_str()),
            Self::SessionThreadStatusTerminated(value) => Some(value.id.as_str()),
            Self::SessionThreadStatusRescheduled(value) => Some(value.id.as_str()),
            Self::SessionUpdated(value) => Some(value.id.as_str()),
            Self::SessionDeleted(value) => Some(value.id.as_str()),
            Self::SessionUsage(value) => Some(value.id.as_str()),
            Self::AgentMcpElicitation(value) => Some(value.id.as_str()),
            Self::UserMcpElicitationResponse(value) => Some(value.id.as_str()),
            Self::SpanModelRequestStart(value) => Some(value.id.as_str()),
            Self::SpanModelRequestEnd(value) => Some(value.id.as_str()),
            Self::SpanOutcomeEvaluationStart(value) => Some(value.id.as_str()),
            Self::SpanOutcomeEvaluationOngoing(value) => Some(value.id.as_str()),
            Self::SpanOutcomeEvaluationEnd(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
        }
    }

    /// Returns the variant's `sent_by` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn sent_by(&self) -> Option<Cow<'_, BetaManagedAgentsCallerIdentity>> {
        match self {
            Self::UserMessage(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::UserInterrupt(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::UserToolConfirmation(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::UserCustomToolResult(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::UserDefineOutcome(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::SystemMessage(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::SessionUpdated(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::UserMcpElicitationResponse(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["sent_by"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `processed_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn processed_at(&self) -> Option<Timestamp> {
        match self {
            Self::UserMessage(value) => value.processed_at,
            Self::UserInterrupt(value) => value.processed_at,
            Self::UserToolConfirmation(value) => value.processed_at,
            Self::UserCustomToolResult(value) => value.processed_at,
            Self::UserDefineOutcome(value) => Some(value.processed_at),
            Self::UserToolResult(value) => value.processed_at,
            Self::SystemMessage(value) => value.processed_at,
            Self::AgentCustomToolUse(value) => value.processed_at,
            Self::AgentMessage(value) => value.processed_at,
            Self::AgentThinking(value) => value.processed_at,
            Self::AgentMcpToolUse(value) => value.processed_at,
            Self::AgentMcpToolResult(value) => value.processed_at,
            Self::AgentToolUse(value) => value.processed_at,
            Self::AgentToolResult(value) => value.processed_at,
            Self::AgentThreadMessageReceived(value) => value.processed_at,
            Self::AgentThreadMessageSent(value) => value.processed_at,
            Self::AgentThreadContextCompacted(value) => value.processed_at,
            Self::SessionError(value) => Some(value.processed_at),
            Self::SessionStatusRescheduled(value) => value.processed_at,
            Self::SessionStatusRunning(value) => value.processed_at,
            Self::SessionStatusIdle(value) => value.processed_at,
            Self::SessionStatusTerminated(value) => value.processed_at,
            Self::SessionThreadCreated(value) => value.processed_at,
            Self::SessionThreadStatusRunning(value) => value.processed_at,
            Self::SessionThreadStatusIdle(value) => value.processed_at,
            Self::SessionThreadStatusTerminated(value) => value.processed_at,
            Self::SessionThreadStatusRescheduled(value) => value.processed_at,
            Self::SessionUpdated(value) => Some(value.processed_at),
            Self::SessionDeleted(value) => value.processed_at,
            Self::SessionUsage(value) => value.processed_at,
            Self::AgentMcpElicitation(value) => Some(value.processed_at),
            Self::UserMcpElicitationResponse(value) => value.processed_at,
            Self::SpanModelRequestStart(value) => value.processed_at,
            Self::SpanModelRequestEnd(value) => value.processed_at,
            Self::SpanOutcomeEvaluationStart(value) => value.processed_at,
            Self::SpanOutcomeEvaluationOngoing(value) => value.processed_at,
            Self::SpanOutcomeEvaluationEnd(value) => value.processed_at,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["processed_at"]),
        }
    }

    /// Returns the variant's `session_thread_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn session_thread_id(&self) -> Option<&str> {
        match self {
            Self::UserInterrupt(value) => value.session_thread_id.as_deref(),
            Self::UserToolConfirmation(value) => value.session_thread_id.as_deref(),
            Self::UserCustomToolResult(value) => value.session_thread_id.as_deref(),
            Self::UserToolResult(value) => value.session_thread_id.as_deref(),
            Self::AgentCustomToolUse(value) => value.session_thread_id.as_deref(),
            Self::AgentMcpToolUse(value) => value.session_thread_id.as_deref(),
            Self::AgentToolUse(value) => value.session_thread_id.as_deref(),
            Self::SessionThreadCreated(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadStatusRunning(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadStatusIdle(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadStatusTerminated(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadStatusRescheduled(value) => Some(value.session_thread_id.as_str()),
            Self::AgentMcpElicitation(value) => value.session_thread_id.as_deref(),
            Self::UserMcpElicitationResponse(value) => value.session_thread_id.as_deref(),
            Self::Unknown(value) => value.as_json()["session_thread_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `tool_use_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn tool_use_id(&self) -> Option<&str> {
        match self {
            Self::UserToolConfirmation(value) => Some(value.tool_use_id.as_str()),
            Self::UserToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::AgentToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::Unknown(value) => value.as_json()["tool_use_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `is_error` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn is_error(&self) -> Option<bool> {
        match self {
            Self::UserCustomToolResult(value) => value.is_error,
            Self::UserToolResult(value) => value.is_error,
            Self::AgentMcpToolResult(value) => Some(value.is_error),
            Self::AgentToolResult(value) => Some(value.is_error),
            Self::SpanModelRequestEnd(value) => value.is_error,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["is_error"]),
            _ => None,
        }
    }

    /// Returns the variant's `outcome_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn outcome_id(&self) -> Option<&str> {
        match self {
            Self::UserDefineOutcome(value) => Some(value.outcome_id.as_str()),
            Self::SpanOutcomeEvaluationStart(value) => Some(value.outcome_id.as_str()),
            Self::SpanOutcomeEvaluationOngoing(value) => Some(value.outcome_id.as_str()),
            Self::SpanOutcomeEvaluationEnd(value) => Some(value.outcome_id.as_str()),
            Self::Unknown(value) => value.as_json()["outcome_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `input` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn input(&self) -> Option<&Value> {
        match self {
            Self::AgentCustomToolUse(value) => Some(&value.input),
            Self::AgentMcpToolUse(value) => Some(&value.input),
            Self::AgentToolUse(value) => Some(&value.input),
            Self::Unknown(value) => value.as_json().get("input"),
            _ => None,
        }
    }

    /// Returns the variant's `name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::AgentCustomToolUse(value) => Some(value.name.as_str()),
            Self::AgentMcpToolUse(value) => Some(value.name.as_str()),
            Self::AgentToolUse(value) => Some(value.name.as_str()),
            Self::Unknown(value) => value.as_json()["name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `evaluated_permission` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn evaluated_permission(
        &self,
    ) -> Option<Cow<'_, BetaManagedAgentsAgentEvaluatedPermission>> {
        match self {
            Self::AgentCustomToolUse(value) => {
                value.evaluated_permission.as_ref().map(Cow::Borrowed)
            }
            Self::AgentMcpToolUse(value) => value.evaluated_permission.as_ref().map(Cow::Borrowed),
            Self::AgentToolUse(value) => value.evaluated_permission.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["evaluated_permission"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `evaluation` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn evaluation(&self) -> Option<Cow<'_, BetaManagedAgentsAgentToolEvaluation>> {
        match self {
            Self::AgentCustomToolUse(value) => value.evaluation.as_ref().map(Cow::Borrowed),
            Self::AgentMcpToolUse(value) => value.evaluation.as_ref().map(Cow::Borrowed),
            Self::AgentToolUse(value) => value.evaluation.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["evaluation"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `mcp_server_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mcp_server_name(&self) -> Option<&str> {
        match self {
            Self::AgentMcpToolUse(value) => Some(value.mcp_server_name.as_str()),
            Self::AgentMcpElicitation(value) => Some(value.mcp_server_name.as_str()),
            Self::Unknown(value) => value.as_json()["mcp_server_name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `mcp_tool_use_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mcp_tool_use_id(&self) -> Option<&str> {
        match self {
            Self::AgentMcpToolResult(value) => Some(value.mcp_tool_use_id.as_str()),
            Self::AgentMcpElicitation(value) => Some(value.mcp_tool_use_id.as_str()),
            Self::Unknown(value) => value.as_json()["mcp_tool_use_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `stop_details` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn stop_details(&self) -> Option<Cow<'_, BetaManagedAgentsSessionStopDetails>> {
        match self {
            Self::SessionStatusIdle(value) => value.stop_details.as_ref().map(Cow::Borrowed),
            Self::SessionThreadStatusIdle(value) => value.stop_details.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["stop_details"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `agent_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn agent_name(&self) -> Option<&str> {
        match self {
            Self::SessionThreadCreated(value) => Some(value.agent_name.as_str()),
            Self::SessionThreadStatusRunning(value) => Some(value.agent_name.as_str()),
            Self::SessionThreadStatusIdle(value) => Some(value.agent_name.as_str()),
            Self::SessionThreadStatusTerminated(value) => Some(value.agent_name.as_str()),
            Self::SessionThreadStatusRescheduled(value) => Some(value.agent_name.as_str()),
            Self::Unknown(value) => value.as_json()["agent_name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `budget` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn budget(&self) -> Option<Cow<'_, BetaManagedAgentsBudget>> {
        match self {
            Self::SessionUpdated(value) => value.budget.as_ref().map(Cow::Borrowed),
            Self::SessionUsage(value) => value.budget.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["budget"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `iteration` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn iteration(&self) -> Option<i32> {
        match self {
            Self::SpanOutcomeEvaluationStart(value) => Some(value.iteration),
            Self::SpanOutcomeEvaluationOngoing(value) => Some(value.iteration),
            Self::SpanOutcomeEvaluationEnd(value) => Some(value.iteration),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["iteration"]),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsBedrockUserMessageEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserMessageEvent) -> Self {
        Self::UserMessage(value)
    }
}

impl From<BetaManagedAgentsBedrockUserInterruptEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserInterruptEvent) -> Self {
        Self::UserInterrupt(value)
    }
}

impl From<BetaManagedAgentsBedrockUserToolConfirmationEvent>
    for BetaManagedAgentsBedrockSessionEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserToolConfirmationEvent) -> Self {
        Self::UserToolConfirmation(value)
    }
}

impl From<BetaManagedAgentsBedrockUserCustomToolResultEvent>
    for BetaManagedAgentsBedrockSessionEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserCustomToolResultEvent) -> Self {
        Self::UserCustomToolResult(value)
    }
}

impl From<BetaManagedAgentsBedrockUserDefineOutcomeEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserDefineOutcomeEvent) -> Self {
        Self::UserDefineOutcome(value)
    }
}

impl From<BetaManagedAgentsUserToolResultEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsUserToolResultEvent) -> Self {
        Self::UserToolResult(value)
    }
}

impl From<BetaManagedAgentsBedrockSystemMessageEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSystemMessageEvent) -> Self {
        Self::SystemMessage(value)
    }
}

impl From<BetaManagedAgentsAgentCustomToolUseEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentCustomToolUseEvent) -> Self {
        Self::AgentCustomToolUse(value)
    }
}

impl From<BetaManagedAgentsAgentMessageEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMessageEvent) -> Self {
        Self::AgentMessage(value)
    }
}

impl From<BetaManagedAgentsAgentThinkingEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentThinkingEvent) -> Self {
        Self::AgentThinking(value)
    }
}

impl From<BetaManagedAgentsAgentMcpToolUseEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMcpToolUseEvent) -> Self {
        Self::AgentMcpToolUse(value)
    }
}

impl From<BetaManagedAgentsBedrockAgentMcpToolResultEvent>
    for BetaManagedAgentsBedrockSessionEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockAgentMcpToolResultEvent) -> Self {
        Self::AgentMcpToolResult(value)
    }
}

impl From<BetaManagedAgentsAgentToolUseEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolUseEvent) -> Self {
        Self::AgentToolUse(value)
    }
}

impl From<BetaManagedAgentsBedrockAgentToolResultEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockAgentToolResultEvent) -> Self {
        Self::AgentToolResult(value)
    }
}

impl From<BetaManagedAgentsAgentThreadMessageReceivedEvent>
    for BetaManagedAgentsBedrockSessionEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadMessageReceivedEvent) -> Self {
        Self::AgentThreadMessageReceived(value)
    }
}

impl From<BetaManagedAgentsAgentThreadMessageSentEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadMessageSentEvent) -> Self {
        Self::AgentThreadMessageSent(value)
    }
}

impl From<BetaManagedAgentsAgentThreadContextCompactedEvent>
    for BetaManagedAgentsBedrockSessionEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadContextCompactedEvent) -> Self {
        Self::AgentThreadContextCompacted(value)
    }
}

impl From<BetaManagedAgentsBedrockSessionErrorEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSessionErrorEvent) -> Self {
        Self::SessionError(value)
    }
}

impl From<BetaManagedAgentsSessionStatusRescheduledEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusRescheduledEvent) -> Self {
        Self::SessionStatusRescheduled(value)
    }
}

impl From<BetaManagedAgentsSessionStatusRunningEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusRunningEvent) -> Self {
        Self::SessionStatusRunning(value)
    }
}

impl From<BetaManagedAgentsSessionStatusIdleEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusIdleEvent) -> Self {
        Self::SessionStatusIdle(value)
    }
}

impl From<BetaManagedAgentsSessionStatusTerminatedEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusTerminatedEvent) -> Self {
        Self::SessionStatusTerminated(value)
    }
}

impl From<BetaManagedAgentsSessionThreadCreatedEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadCreatedEvent) -> Self {
        Self::SessionThreadCreated(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusRunningEvent>
    for BetaManagedAgentsBedrockSessionEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusRunningEvent) -> Self {
        Self::SessionThreadStatusRunning(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusIdleEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusIdleEvent) -> Self {
        Self::SessionThreadStatusIdle(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusTerminatedEvent>
    for BetaManagedAgentsBedrockSessionEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusTerminatedEvent) -> Self {
        Self::SessionThreadStatusTerminated(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusRescheduledEvent>
    for BetaManagedAgentsBedrockSessionEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusRescheduledEvent) -> Self {
        Self::SessionThreadStatusRescheduled(value)
    }
}

impl From<BetaManagedAgentsBedrockSessionUpdatedEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSessionUpdatedEvent) -> Self {
        Self::SessionUpdated(value)
    }
}

impl From<BetaManagedAgentsSessionDeletedEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionDeletedEvent) -> Self {
        Self::SessionDeleted(value)
    }
}

impl From<BetaManagedAgentsSessionUsageEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionUsageEvent) -> Self {
        Self::SessionUsage(value)
    }
}

impl From<BetaManagedAgentsBedrockAgentMcpElicitationEvent>
    for BetaManagedAgentsBedrockSessionEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockAgentMcpElicitationEvent) -> Self {
        Self::AgentMcpElicitation(value)
    }
}

impl From<BetaManagedAgentsBedrockUserMcpElicitationResponseEvent>
    for BetaManagedAgentsBedrockSessionEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserMcpElicitationResponseEvent) -> Self {
        Self::UserMcpElicitationResponse(value)
    }
}

impl From<BetaManagedAgentsSpanModelRequestStartEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSpanModelRequestStartEvent) -> Self {
        Self::SpanModelRequestStart(value)
    }
}

impl From<BetaManagedAgentsSpanModelRequestEndEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSpanModelRequestEndEvent) -> Self {
        Self::SpanModelRequestEnd(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationStartEvent>
    for BetaManagedAgentsBedrockSessionEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationStartEvent) -> Self {
        Self::SpanOutcomeEvaluationStart(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent>
    for BetaManagedAgentsBedrockSessionEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent) -> Self {
        Self::SpanOutcomeEvaluationOngoing(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationEndEvent> for BetaManagedAgentsBedrockSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationEndEvent) -> Self {
        Self::SpanOutcomeEvaluationEnd(value)
    }
}

/// The `type` of a session event on Amazon Bedrock.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockSessionEventType {
    /// Wire value: `user.message`.
    UserMessage,
    /// Wire value: `user.interrupt`.
    UserInterrupt,
    /// Wire value: `user.tool_confirmation`.
    UserToolConfirmation,
    /// Wire value: `user.custom_tool_result`.
    UserCustomToolResult,
    /// Wire value: `user.define_outcome`.
    UserDefineOutcome,
    /// Wire value: `user.tool_result`.
    UserToolResult,
    /// Wire value: `system.message`.
    SystemMessage,
    /// Wire value: `agent.custom_tool_use`.
    AgentCustomToolUse,
    /// Wire value: `agent.message`.
    AgentMessage,
    /// Wire value: `agent.thinking`.
    AgentThinking,
    /// Wire value: `agent.mcp_tool_use`.
    AgentMcpToolUse,
    /// Wire value: `agent.mcp_tool_result`.
    AgentMcpToolResult,
    /// Wire value: `agent.tool_use`.
    AgentToolUse,
    /// Wire value: `agent.tool_result`.
    AgentToolResult,
    /// Wire value: `agent.thread_message_received`.
    AgentThreadMessageReceived,
    /// Wire value: `agent.thread_message_sent`.
    AgentThreadMessageSent,
    /// Wire value: `agent.thread_context_compacted`.
    AgentThreadContextCompacted,
    /// Wire value: `session.error`.
    SessionError,
    /// Wire value: `session.status_rescheduled`.
    SessionStatusRescheduled,
    /// Wire value: `session.status_running`.
    SessionStatusRunning,
    /// Wire value: `session.status_idle`.
    SessionStatusIdle,
    /// Wire value: `session.status_terminated`.
    SessionStatusTerminated,
    /// Wire value: `session.thread_created`.
    SessionThreadCreated,
    /// Wire value: `session.thread_status_running`.
    SessionThreadStatusRunning,
    /// Wire value: `session.thread_status_idle`.
    SessionThreadStatusIdle,
    /// Wire value: `session.thread_status_terminated`.
    SessionThreadStatusTerminated,
    /// Wire value: `session.thread_status_rescheduled`.
    SessionThreadStatusRescheduled,
    /// Wire value: `session.updated`.
    SessionUpdated,
    /// Wire value: `session.usage`.
    SessionUsage,
    /// Wire value: `agent.mcp_elicitation`.
    AgentMcpElicitation,
    /// Wire value: `user.mcp_elicitation_response`.
    UserMcpElicitationResponse,
    /// Wire value: `span.model_request_start`.
    SpanModelRequestStart,
    /// Wire value: `span.model_request_end`.
    SpanModelRequestEnd,
    /// Wire value: `span.outcome_evaluation_start`.
    SpanOutcomeEvaluationStart,
    /// Wire value: `span.outcome_evaluation_ongoing`.
    SpanOutcomeEvaluationOngoing,
    /// Wire value: `span.outcome_evaluation_end`.
    SpanOutcomeEvaluationEnd,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsBedrockSessionEventType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::UserMessage => "user.message",
            Self::UserInterrupt => "user.interrupt",
            Self::UserToolConfirmation => "user.tool_confirmation",
            Self::UserCustomToolResult => "user.custom_tool_result",
            Self::UserDefineOutcome => "user.define_outcome",
            Self::UserToolResult => "user.tool_result",
            Self::SystemMessage => "system.message",
            Self::AgentCustomToolUse => "agent.custom_tool_use",
            Self::AgentMessage => "agent.message",
            Self::AgentThinking => "agent.thinking",
            Self::AgentMcpToolUse => "agent.mcp_tool_use",
            Self::AgentMcpToolResult => "agent.mcp_tool_result",
            Self::AgentToolUse => "agent.tool_use",
            Self::AgentToolResult => "agent.tool_result",
            Self::AgentThreadMessageReceived => "agent.thread_message_received",
            Self::AgentThreadMessageSent => "agent.thread_message_sent",
            Self::AgentThreadContextCompacted => "agent.thread_context_compacted",
            Self::SessionError => "session.error",
            Self::SessionStatusRescheduled => "session.status_rescheduled",
            Self::SessionStatusRunning => "session.status_running",
            Self::SessionStatusIdle => "session.status_idle",
            Self::SessionStatusTerminated => "session.status_terminated",
            Self::SessionThreadCreated => "session.thread_created",
            Self::SessionThreadStatusRunning => "session.thread_status_running",
            Self::SessionThreadStatusIdle => "session.thread_status_idle",
            Self::SessionThreadStatusTerminated => "session.thread_status_terminated",
            Self::SessionThreadStatusRescheduled => "session.thread_status_rescheduled",
            Self::SessionUpdated => "session.updated",
            Self::SessionUsage => "session.usage",
            Self::AgentMcpElicitation => "agent.mcp_elicitation",
            Self::UserMcpElicitationResponse => "user.mcp_elicitation_response",
            Self::SpanModelRequestStart => "span.model_request_start",
            Self::SpanModelRequestEnd => "span.model_request_end",
            Self::SpanOutcomeEvaluationStart => "span.outcome_evaluation_start",
            Self::SpanOutcomeEvaluationOngoing => "span.outcome_evaluation_ongoing",
            Self::SpanOutcomeEvaluationEnd => "span.outcome_evaluation_end",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "user.message",
            "user.interrupt",
            "user.tool_confirmation",
            "user.custom_tool_result",
            "user.define_outcome",
            "user.tool_result",
            "system.message",
            "agent.custom_tool_use",
            "agent.message",
            "agent.thinking",
            "agent.mcp_tool_use",
            "agent.mcp_tool_result",
            "agent.tool_use",
            "agent.tool_result",
            "agent.thread_message_received",
            "agent.thread_message_sent",
            "agent.thread_context_compacted",
            "session.error",
            "session.status_rescheduled",
            "session.status_running",
            "session.status_idle",
            "session.status_terminated",
            "session.thread_created",
            "session.thread_status_running",
            "session.thread_status_idle",
            "session.thread_status_terminated",
            "session.thread_status_rescheduled",
            "session.updated",
            "session.usage",
            "agent.mcp_elicitation",
            "user.mcp_elicitation_response",
            "span.model_request_start",
            "span.model_request_end",
            "span.outcome_evaluation_start",
            "span.outcome_evaluation_ongoing",
            "span.outcome_evaluation_end",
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
            "user.message" => Some(Self::UserMessage),
            "user.interrupt" => Some(Self::UserInterrupt),
            "user.tool_confirmation" => Some(Self::UserToolConfirmation),
            "user.custom_tool_result" => Some(Self::UserCustomToolResult),
            "user.define_outcome" => Some(Self::UserDefineOutcome),
            "user.tool_result" => Some(Self::UserToolResult),
            "system.message" => Some(Self::SystemMessage),
            "agent.custom_tool_use" => Some(Self::AgentCustomToolUse),
            "agent.message" => Some(Self::AgentMessage),
            "agent.thinking" => Some(Self::AgentThinking),
            "agent.mcp_tool_use" => Some(Self::AgentMcpToolUse),
            "agent.mcp_tool_result" => Some(Self::AgentMcpToolResult),
            "agent.tool_use" => Some(Self::AgentToolUse),
            "agent.tool_result" => Some(Self::AgentToolResult),
            "agent.thread_message_received" => Some(Self::AgentThreadMessageReceived),
            "agent.thread_message_sent" => Some(Self::AgentThreadMessageSent),
            "agent.thread_context_compacted" => Some(Self::AgentThreadContextCompacted),
            "session.error" => Some(Self::SessionError),
            "session.status_rescheduled" => Some(Self::SessionStatusRescheduled),
            "session.status_running" => Some(Self::SessionStatusRunning),
            "session.status_idle" => Some(Self::SessionStatusIdle),
            "session.status_terminated" => Some(Self::SessionStatusTerminated),
            "session.thread_created" => Some(Self::SessionThreadCreated),
            "session.thread_status_running" => Some(Self::SessionThreadStatusRunning),
            "session.thread_status_idle" => Some(Self::SessionThreadStatusIdle),
            "session.thread_status_terminated" => Some(Self::SessionThreadStatusTerminated),
            "session.thread_status_rescheduled" => Some(Self::SessionThreadStatusRescheduled),
            "session.updated" => Some(Self::SessionUpdated),
            "session.usage" => Some(Self::SessionUsage),
            "agent.mcp_elicitation" => Some(Self::AgentMcpElicitation),
            "user.mcp_elicitation_response" => Some(Self::UserMcpElicitationResponse),
            "span.model_request_start" => Some(Self::SpanModelRequestStart),
            "span.model_request_end" => Some(Self::SpanModelRequestEnd),
            "span.outcome_evaluation_start" => Some(Self::SpanOutcomeEvaluationStart),
            "span.outcome_evaluation_ongoing" => Some(Self::SpanOutcomeEvaluationOngoing),
            "span.outcome_evaluation_end" => Some(Self::SpanOutcomeEvaluationEnd),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsBedrockSessionEventType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsBedrockSessionEventType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsBedrockSessionEventType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsBedrockSessionEventType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsBedrockSessionEventType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsBedrockSessionEventType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Content block in a user message. Can be `text`, `image`, or `document`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockUserContentBlock {
    /// Regular text content.
    ///
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaManagedAgentsTextBlock),
    /// Image content, specified directly as base64 data. Amazon Bedrock does not take an image by URL
    /// or by file ID.
    ///
    /// `"type": "image"`
    #[wire("image")]
    Image(BetaManagedAgentsBedrockImageBlock),
    /// Document content, specified directly as base64 data or as text. Amazon Bedrock does not take a
    /// document by URL or by file ID. A base64 document must be a PDF, with `media_type` set to `application/pdf`.
    ///
    /// `"type": "document"`
    #[wire("document")]
    Document(BetaManagedAgentsBedrockDocumentBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockUserContentBlock {
    /// Creates a value whose `type` field is `text`.
    ///
    /// Regular text content.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(BetaManagedAgentsTextBlock::new(text))
    }

    /// Creates a value whose `type` field is `image`.
    ///
    /// Image content, specified directly as base64 data. Amazon Bedrock does not take an image by URL
    /// or by file ID.
    #[must_use]
    pub fn image(source: impl Into<BetaManagedAgentsBedrockImageSource>) -> Self {
        Self::Image(BetaManagedAgentsBedrockImageBlock::new(source))
    }

    /// Creates a value whose `type` field is `document`.
    ///
    /// Document content, specified directly as base64 data or as text. Amazon Bedrock does not take a
    /// document by URL or by file ID. A base64 document must be a PDF, with `media_type` set to `application/pdf`.
    #[must_use]
    pub fn document(source: impl Into<BetaManagedAgentsBedrockDocumentSource>) -> Self {
        Self::Document(BetaManagedAgentsBedrockDocumentBlock::new(source))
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
            Self::Text(_) => "text",
            Self::Image(_) => "image",
            Self::Document(_) => "document",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<String> for BetaManagedAgentsBedrockUserContentBlock {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value.into())
    }
}

impl From<&str> for BetaManagedAgentsBedrockUserContentBlock {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for BetaManagedAgentsBedrockUserContentBlock {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl From<BetaManagedAgentsTextBlock> for BetaManagedAgentsBedrockUserContentBlock {
    #[inline]
    fn from(value: BetaManagedAgentsTextBlock) -> Self {
        Self::Text(value)
    }
}

impl From<BetaManagedAgentsBedrockImageBlock> for BetaManagedAgentsBedrockUserContentBlock {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockImageBlock) -> Self {
        Self::Image(value)
    }
}

impl From<BetaManagedAgentsBedrockDocumentBlock> for BetaManagedAgentsBedrockUserContentBlock {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockDocumentBlock) -> Self {
        Self::Document(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsBedrockUserContentBlock {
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

/// Event sent by the client providing the result of a custom tool execution.
///
/// On the wire: a JSON object with `"type": "user.custom_tool_result"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user.custom_tool_result")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockUserCustomToolResultEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// The id of the `agent.custom_tool_use` event this result corresponds to. A `session.status_idle`
    /// event's `stop_reason.event_ids` field can also list the id, but that event can come much later,
    /// or never.
    pub custom_tool_use_id: String,
    /// The caller that sent this event. Null when no sender was recorded.
    #[wire(required, lazy)]
    pub sent_by: Option<BetaManagedAgentsCallerIdentity>,
    /// The result content returned by the tool.
    #[wire(lazy)]
    pub content: Option<Vec<BetaManagedAgentsToolResultContentBlock>>,
    /// Whether the tool execution resulted in an error.
    pub is_error: Option<bool>,
    /// Timestamp when this result was processed. Omitted while the event is queued.
    pub processed_at: Option<Timestamp>,
    /// Set by the server to the subagent thread this result was routed to. Omitted when it was routed
    /// to the primary thread.
    pub session_thread_id: Option<String>,
    pub(crate) rest: Rest,
}

/// A stored `user.define_outcome` event. It holds the server-generated `outcome_id` that the `span.outcome_evaluation_*`
/// events reference. Amazon Bedrock does not support outcomes: a request that sends this event fails
/// with a 400 error. When the error has details, `error.details.error_code` is `feature_unsupported_on_platform`.
///
/// On the wire: a JSON object with `"type": "user.define_outcome"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user.define_outcome")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockUserDefineOutcomeEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// What the agent should produce. Copied from the input event.
    pub description: String,
    /// Evaluate-then-revise cycles before giving up. Null when the input event set none.
    #[wire(required)]
    pub max_iterations: Option<i32>,
    /// Server-generated `outc_` ID for this outcome. Referenced by `span.outcome_evaluation_*` events
    /// and the session's `outcome_evaluations` list.
    pub outcome_id: String,
    /// The arrival time while the outcome waits, then the time the server processed the event.
    pub processed_at: Timestamp,
    /// How to grade the outcome.
    #[wire(lazy)]
    pub rubric: BetaManagedAgentsRubric,
    /// The caller that sent this event. Null when no sender was recorded.
    #[wire(required, lazy)]
    pub sent_by: Option<BetaManagedAgentsCallerIdentity>,
    pub(crate) rest: Rest,
}

/// An interrupt event that pauses agent execution and returns control to the user.
///
/// On the wire: a JSON object with `"type": "user.interrupt"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user.interrupt")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockUserInterruptEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// The caller that sent this event. Null when no sender was recorded.
    #[wire(required, lazy)]
    pub sent_by: Option<BetaManagedAgentsCallerIdentity>,
    /// Timestamp when the interrupt was processed. Omitted while the event is queued.
    pub processed_at: Option<Timestamp>,
    /// If absent, interrupts every non-archived thread in a multiagent session (or the primary alone
    /// in a single-agent session). If present, interrupts only the named thread.
    pub session_thread_id: Option<String>,
    pub(crate) rest: Rest,
}

/// An answer to an `agent.mcp_elicitation`, as the service returns it. The event list holds only the
/// answer that the service applied. The response to your send-events request holds this event for every
/// answer, even for an answer that the service did not apply.
///
/// On the wire: a JSON object with `"type": "user.mcp_elicitation_response"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user.mcp_elicitation_response")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockUserMcpElicitationResponseEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// The id of the `agent.mcp_elicitation` event that this answers.
    pub mcp_elicitation_id: String,
    /// Timestamp when the service applied the answer. Null until then, so it is always null in the response
    /// to your send-events request.
    #[wire(required)]
    pub processed_at: Option<Timestamp>,
    /// The answer. More types can be added: if you read a type that you do not recognize, treat the elicitation
    /// as answered.
    #[wire(lazy)]
    pub response: BetaManagedAgentsBedrockMcpElicitationResponse,
    /// The caller that sent this event. Null when no sender was recorded.
    #[wire(required, lazy)]
    pub sent_by: Option<BetaManagedAgentsCallerIdentity>,
    /// The id of the child thread that waited. Null if the primary thread made the call. It can also
    /// be null in the response to your send-events request, for an answer that the service did not apply.
    /// This event is in the primary thread's stream.
    #[wire(required)]
    pub session_thread_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Parameters for answering an `agent.mcp_elicitation` event. Your application must send it while signed
/// in as the person who created the session. Signing in at the link does not complete a consent: after
/// it, the browser returns to your application, and your application reports that return on a route
/// that AWS defines, with the credentials of whoever is signed in to your application in that browser.
///
/// Send `accept` after that step, or in the other cases that `accept` lists. Amazon Bedrock can also
/// send `accept` after that step, as the person. A second answer has no effect, so your application
/// can always send its own. Send `decline` if the person says no, and `cancel` if the person leaves
/// without choosing. An answer, an interrupt, an archive or a delete does not disable the link or take
/// back a consent.
///
/// The service applies only the first answer. A 200 response does not show that the service applied your
/// answer. On a session that accepts events, a repeated answer gets a 200 response, and so does an answer
/// after the call has ended. To find the applied answer, look in the session's event list, not a child
/// thread's, for an event with this `mcp_elicitation_id`. If there is none, the elicitation still waits
/// only if its id is in `stop_reason.event_ids` of the latest status event of a thread that is not `terminated`.
///
/// A send-events request that holds this event can also hold other `user.mcp_elicitation_response` events
/// and `user.interrupt` events, and fails with a 400 error if it holds any other type. Events apply
/// in the order sent, so an `accept` followed by a `user.interrupt` that reaches the thread makes no
/// tool call. If the service does not support MCP elicitation, a request that holds this event fails
/// with a 400 error.
///
/// On the wire: a JSON object with `"type": "user.mcp_elicitation_response"`.
#[derive(Clone, Object)]
#[wire(request, tag = "user.mcp_elicitation_response")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockUserMcpElicitationResponseEventParams {
    /// The id of the `agent.mcp_elicitation` event to answer. 1-128 characters, starting with `sevt_`.
    /// An id that matches no such event in the session fails with a 400 error. When the error has details,
    /// `error.details.error_code` is `mcp_elicitation_not_found`.
    pub mcp_elicitation_id: String,
    /// The answer, as an object with `type` set to `accept`, `decline` or `cancel`, for example `{"type": "accept"}`.
    pub response: BetaManagedAgentsBedrockMcpElicitationResponse,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaManagedAgentsBedrockUserMcpElicitationResponseEventParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `mcp_elicitation_id`
/// - `response`
#[must_use]
pub struct BetaManagedAgentsBedrockUserMcpElicitationResponseEventParamsBuilder<_S>(
    BetaManagedAgentsBedrockUserMcpElicitationResponseEventParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum mcp_elicitation_id {}

    #[derive(Debug)]
    pub enum response {}

    impl BetaManagedAgentsBedrockUserMcpElicitationResponseEventParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsBedrockUserMcpElicitationResponseEventParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaManagedAgentsBedrockUserMcpElicitationResponseEventParamsBuilder<(
            Unset<mcp_elicitation_id>,
            Unset<response>,
        )> {
            let blank = Self {
                mcp_elicitation_id: Wire::empty(),
                response: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsBedrockUserMcpElicitationResponseEventParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaManagedAgentsBedrockUserMcpElicitationResponseEventParamsBuilder<(_S1, _S2)> {
    /// The id of the `agent.mcp_elicitation` event to answer. 1-128 characters, starting with `sevt_`.
    /// An id that matches no such event in the session fails with a 400 error. When the error has details,
    /// `error.details.error_code` is `mcp_elicitation_not_found`.
    #[inline]
    pub fn mcp_elicitation_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsBedrockUserMcpElicitationResponseEventParamsBuilder<(Set, _S2)> {
        self.0.mcp_elicitation_id = value.into();
        BetaManagedAgentsBedrockUserMcpElicitationResponseEventParamsBuilder(self.0, PhantomData)
    }

    /// The answer, as an object with `type` set to `accept`, `decline` or `cancel`, for example `{"type": "accept"}`.
    #[inline]
    pub fn response(
        mut self,
        value: impl Into<BetaManagedAgentsBedrockMcpElicitationResponse>,
    ) -> BetaManagedAgentsBedrockUserMcpElicitationResponseEventParamsBuilder<(_S1, Set)> {
        self.0.response = value.into();
        BetaManagedAgentsBedrockUserMcpElicitationResponseEventParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsBedrockUserMcpElicitationResponseEventParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsBedrockUserMcpElicitationResponseEventParamsBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaManagedAgentsBedrockUserMcpElicitationResponseEventParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone
    for BetaManagedAgentsBedrockUserMcpElicitationResponseEventParamsBuilder<_S>
{
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug
    for BetaManagedAgentsBedrockUserMcpElicitationResponseEventParamsBuilder<_S>
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsBedrockUserMcpElicitationResponseEventParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// A user message event in the session conversation.
///
/// On the wire: a JSON object with `"type": "user.message"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user.message")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockUserMessageEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Array of content blocks comprising the user message.
    #[wire(lazy)]
    pub content: Vec<BetaManagedAgentsUserContentBlock>,
    /// The caller that sent this event. Null when no sender was recorded.
    #[wire(required, lazy)]
    pub sent_by: Option<BetaManagedAgentsCallerIdentity>,
    /// Timestamp when the agent finished processing this message. Omitted while the event is queued.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// Parameters for sending a user message to the session.
///
/// On the wire: a JSON object with `"type": "user.message"`.
#[derive(Clone, Object)]
#[wire(request, tag = "user.message")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockUserMessageEventParams {
    /// Array of content blocks for the user message.
    pub content: Vec<BetaManagedAgentsBedrockUserContentBlock>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBedrockUserMessageEventParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        content: impl crate::types::TextOrList<BetaManagedAgentsBedrockUserContentBlock>,
    ) -> Self {
        Self {
            content: content.into_list(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`content`](field@Self::content).
    #[must_use]
    pub fn add_content(
        mut self,
        value: impl Into<BetaManagedAgentsBedrockUserContentBlock>,
    ) -> Self {
        self.content.push(value.into());
        self
    }
}

/// A tool confirmation event that approves or denies a pending tool execution.
///
/// On the wire: a JSON object with `"type": "user.tool_confirmation"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user.tool_confirmation")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockUserToolConfirmationEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// The confirmation result: 'allow' or 'deny'.
    pub result: BetaManagedAgentsUserToolConfirmationResult,
    /// The caller that sent this event. Null when no sender was recorded.
    #[wire(required, lazy)]
    pub sent_by: Option<BetaManagedAgentsCallerIdentity>,
    /// The id of the `agent.tool_use`, `agent.mcp_tool_use` or `agent.custom_tool_use` event this confirmation
    /// answers. That event has `evaluated_permission` `ask`. A `session.status_idle` event's `stop_reason.event_ids`
    /// field can also list the id, but that event can come much later, or never.
    pub tool_use_id: String,
    /// Message providing context for a 'deny' decision.
    pub deny_message: Option<String>,
    /// Timestamp when the confirmation was processed. Omitted while the event is queued.
    pub processed_at: Option<Timestamp>,
    /// Set by the server to the subagent thread this confirmation was routed to. Omitted when it was
    /// routed to the primary thread.
    pub session_thread_id: Option<String>,
    pub(crate) rest: Rest,
}
