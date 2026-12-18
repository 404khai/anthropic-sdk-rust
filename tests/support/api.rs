// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Facts about this API for the tests: its headers, and a method of each kind.

use std::fmt::Debug;

use anthropic::{Call, Client, ClientBuilder};

pub const CREDENTIAL_HEADER: &str = "authorization";
pub const CREDENTIAL_PREFIX: &str = "Bearer ";
pub const CREDENTIAL_HEADERS: &[&str] = &["authorization"];
/// The headers whose value takes the place of a token.
pub const CREDENTIAL_CARRIERS: &[&str] = &["authorization", "api-key", "x-api-key"];
pub const OPTION_HEADERS: &[&str] = &[];

pub fn with_key(builder: ClientBuilder, key: &str) -> ClientBuilder {
    builder.api_key(key)
}

/// Sets the options that are sent in `OPTION_HEADERS`.
pub fn with_header_options(builder: ClientBuilder) -> ClientBuilder {
    builder
}

pub const TOKEN_PREFIX: &str = "Bearer ";

pub const ACCEPT: &str = "application/json";
pub const DEFAULT_HEADERS: &[(&str, &str)] = &[
    ("anthropic-version", "2026-10-21"),
    ("accept", ACCEPT),
    (
        "user-agent",
        concat!("Anthropic/Rust ", env!("CARGO_PKG_VERSION")),
    ),
];
/// A header that the SDK sets and a caller can replace, and its value.
pub const VERSION_HEADER: &str = "anthropic-version";
pub const VERSION: &str = "2026-10-21";
pub const REQUEST_ID_HEADER: &str = "request-id";
pub const RESPONSE_HEADERS: [&str; 1] = ["anthropic-workspace-id"];

/// Calls the accessors of `RESPONSE_HEADERS`.
macro_rules! response_headers {
    ($response:expr) => {
        [$response.request_workspace_id()]
    };
}
pub(crate) use response_headers;

/// Bytes of an event stream that yield no event.
pub const QUIET_FRAME: &str = "event: ping\ndata: {}\n\n";
pub const ERROR_EVENT: &str = "error";

/// The span of `call`.
pub const SPAN_NAME: &str = "anthropic.messages.create";
pub const SPAN_ROUTE: &str = "/v1/messages";
pub const SPAN_SCOPE: &str = "com.anthropic.sdk.rust";
/// Attribute and response header.
pub const SPAN_HEADERS: [(&str, &str); 3] = [
    ("anthropic.request.id", "request-id"),
    ("anthropic.organization.id", "anthropic-organization-id"),
    ("anthropic.workspace.id", "anthropic-workspace-id"),
];

/// An error whose type is `teapot_error`.
pub const TEAPOT_ERROR: &str = "{\"error\":{\"type\":\"teapot_error\"}}";

/// An attribute, and its value in `REPLY` and `INVALID_REPLY`.
pub const REPLY_ATTRIBUTE: (&str, &str) = ("gen_ai.response.id", "msg_013Zva2CMHLNnXjNJJKqJ2EF");
pub const INVALID_REPLY: &str = "{\"id\":\"msg_013Zva2CMHLNnXjNJJKqJ2EF\",\"content\":{}}";

/// An attribute that lists the entries of a request header, and the header.
pub const LIST_HEADER_ATTRIBUTE: (&str, &str) = ("anthropic.beta", "anthropic-beta");

pub const RECORDED_QUERY: &str = "after_id";

pub fn with_recorded_query(client: &Client) -> Call<impl Debug + use<>> {
    client
        .messages()
        .batches()
        .list(anthropic::types::messages::batches::BatchListParams::new())
}

pub const SHARED_CONTENT_QUERY: &str = "email";

pub fn with_shared_content_query(client: &Client) -> Call<impl Debug + use<>> {
    client
        .organization()
        .invites()
        .list(anthropic::types::organization::invites::InviteListParams::new())
}

pub const OWN_CONTENT_QUERY: &str = "page";

pub fn with_own_content_query(client: &Client) -> Call<impl Debug + use<>> {
    client
        .organization()
        .analytics()
        .users()
        .list(anthropic::types::organization::analytics::users::UserListParams::new())
}

pub const PATH_ID_ATTRIBUTE: &str = "anthropic.message.batch.id";

pub fn by_id(client: &Client, id: &str) -> Call<impl Debug + use<>> {
    client
        .messages()
        .batches()
        .retrieve(anthropic::types::messages::batches::BatchRetrieveParams::new(id))
}

/// An attribute, and the id in `CREATED` and `INVALID_CREATED`.
pub const CREATED_ATTRIBUTE: (&str, &str) = (
    "anthropic.user_profile.id",
    "uprof_011CZkZCu8hGbp5mYRQgUmz9",
);
pub const CREATED: &str = "{\"id\":\"uprof_011CZkZCu8hGbp5mYRQgUmz9\",\"access_type\":\"application\",\"created_at\":\"2026-03-15T10:00:00Z\",\"enforcement_actions\":[],\"enforcement_status\":\"unrestricted\",\"external_user_details\":{\"account_status\":\"active\",\"country\":\"US\",\"email_hash\":null,\"entity_type\":\"business\",\"name_hash\":null,\"onboarded_at\":\"2024-11-02T08:15:00Z\",\"reference_id\":\"user_12345\"},\"metadata\":{},\"name\":\"Example User\",\"programs\":{\"cyber\":{\"requirements\":null,\"status\":\"active\",\"tiers\":{\"a\":{\"status\":\"inactive\"},\"b\":{\"status\":\"inactive\"},\"c\":{\"status\":\"inactive\"}}},\"efs\":null},\"type\":\"user_profile\",\"updated_at\":\"2026-03-15T10:00:00Z\"}";
pub const INVALID_CREATED: &str =
    "{\"id\":\"uprof_011CZkZCu8hGbp5mYRQgUmz9\",\"enforcement_actions\":{}}";

pub fn create(client: &Client) -> Call<impl Debug + use<>> {
    client
        .user_profiles()
        .create(anthropic::types::user_profiles::UserProfileCreateParams::new())
}

pub const ENV_PREFIX: &str = "ANTHROPIC_";
pub const BASE_URL_ENV: &str = "ANTHROPIC_BASE_URL";
pub const CUSTOM_HEADERS_ENV: &str = "ANTHROPIC_CUSTOM_HEADERS";
/// Variable, setter, header, and the text before the value.
pub const CREDENTIAL_ENVS: &[[&str; 4]] = &[
    ["ANTHROPIC_API_KEY", "api_key", "authorization", "Bearer "],
    [
        "ANTHROPIC_AUTH_TOKEN",
        "auth_token",
        "authorization",
        "Bearer ",
    ],
];
/// Variable and setter.
pub const WEBHOOK_KEY_ENVS: &[(&str, &str)] = &[("ANTHROPIC_WEBHOOK_SIGNING_KEY", "webhook_key")];

/// A reply to `call`.
pub const REPLY: &str = "{\"id\":\"msg_013Zva2CMHLNnXjNJJKqJ2EF\",\"container\":{\"id\":\"container_011CpZohnwH4vuy7gazohgSP\",\"expires_at\":\"2019-12-27T18:11:19.117Z\",\"skills\":[{\"skill_id\":\"pdf\",\"type\":\"anthropic\",\"version\":\"latest\"}]},\"content\":[{\"citations\":null,\"text\":\"Hi! My name is Claude.\",\"type\":\"text\"}],\"diagnostics\":null,\"model\":\"claude-opus-5-5\",\"role\":\"assistant\",\"stop_details\":null,\"stop_reason\":\"end_turn\",\"stop_sequence\":null,\"type\":\"message\",\"usage\":{\"cache_creation\":{\"ephemeral_1h_input_tokens\":0,\"ephemeral_5m_input_tokens\":0},\"cache_creation_input_tokens\":2051,\"cache_read_input_tokens\":2051,\"inference_geo\":\"global\",\"input_tokens\":2095,\"output_tokens\":503,\"output_tokens_details\":{\"thinking_tokens\":0},\"server_tool_use\":{\"web_fetch_requests\":2,\"web_search_requests\":0},\"service_tier\":\"standard\",\"speed\":\"standard\"}}";

pub fn call(client: &Client) -> Call<impl Debug + use<>> {
    client
        .messages()
        .create(anthropic::types::messages::MessageCreateParams::new(
            anthropic::types::messages::Model::ClaudeOpus5_5,
            [anthropic::types::messages::MessageParam::user(
                "Hello, world",
            )],
            1024,
        ))
}

/// What a copy of the reply to `call` has of its response: the request id, then `RESPONSE_HEADERS`.
pub async fn headers_of_reply(client: &Client) -> Vec<Option<String>> {
    let reply = client
        .messages()
        .create(anthropic::types::messages::MessageCreateParams::new(
            anthropic::types::messages::Model::ClaudeOpus5_5,
            [anthropic::types::messages::MessageParam::user(
                "Hello, world",
            )],
            1024,
        ))
        .await
        .expect("a reply")
        .clone();
    [reply.request_id(), reply.request_workspace_id()]
        .map(|header| header.map(str::to_owned))
        .into()
}

pub const STREAM_PARAM: &str = "stream";

pub fn open_stream(client: &Client) -> Call<anthropic::streaming::EventStream<impl Debug + use<>>> {
    client
        .messages()
        .create_stream(anthropic::types::messages::MessageCreateParams::new(
            anthropic::types::messages::Model::ClaudeOpus5_5,
            [anthropic::types::messages::MessageParam::user(
                "Hello, world",
            )],
            1024,
        ))
}

pub const EVENT_FEED: super::Expected = super::Expected {
    method: "GET",
    target: Some("/v1/sessions/sesn_011CZkZAtmR3yMPDzynEDxu7/events/stream"),
    headers: &[("anthropic-beta", "managed-agents-2026-04-01")],
    json_body: false,
};

pub fn open_event_feed(
    client: &Client,
) -> Call<anthropic::streaming::EventStream<impl Debug + use<>>> {
    client.beta().sessions().events().stream(
        anthropic::types::beta::sessions::events::EventStreamParams::new(
            "sesn_011CZkZAtmR3yMPDzynEDxu7",
        ),
    )
}

pub const JSONL: super::Expected = super::Expected {
    method: "GET",
    target: Some("/v1/messages/batches/message_batch_id/results"),
    headers: &[],
    json_body: false,
};

pub const JSONL_ACCEPT: &str = "application/x-jsonl";
pub const JSONL_LINE: &str = "{\"custom_id\":\"my-custom-id-1\",\"result\":{\"message\":{\"id\":\"msg_013Zva2CMHLNnXjNJJKqJ2EF\",\"container\":{\"id\":\"container_011CpZohnwH4vuy7gazohgSP\",\"expires_at\":\"2019-12-27T18:11:19.117Z\",\"skills\":[{\"skill_id\":\"pdf\",\"type\":\"anthropic\",\"version\":\"latest\"}]},\"content\":[{\"citations\":null,\"text\":\"Hi! My name is Claude.\",\"type\":\"text\"}],\"diagnostics\":null,\"model\":\"claude-opus-5-5\",\"role\":\"assistant\",\"stop_details\":null,\"stop_reason\":\"end_turn\",\"stop_sequence\":null,\"type\":\"message\",\"usage\":{\"cache_creation\":{\"ephemeral_1h_input_tokens\":0,\"ephemeral_5m_input_tokens\":0},\"cache_creation_input_tokens\":2051,\"cache_read_input_tokens\":2051,\"inference_geo\":\"global\",\"input_tokens\":2095,\"output_tokens\":503,\"output_tokens_details\":{\"thinking_tokens\":0},\"server_tool_use\":{\"web_fetch_requests\":2,\"web_search_requests\":0},\"service_tier\":\"standard\",\"speed\":\"standard\"}},\"type\":\"succeeded\"}}";

pub fn open_jsonl(client: &Client) -> Call<anthropic::streaming::JsonlStream<impl Debug + use<>>> {
    client
        .messages()
        .batches()
        .results(anthropic::types::messages::batches::BatchResultsParams::new("message_batch_id"))
}

pub const DOWNLOAD: super::Expected = super::Expected {
    method: "GET",
    target: Some("/v1/files/file_id/content"),
    headers: &[],
    json_body: false,
};

pub const DOWNLOAD_ACCEPT: &str = "application/binary";

pub fn open_download(client: &Client) -> Call<anthropic::streaming::ByteStream> {
    client
        .files()
        .download(anthropic::types::files::FileDownloadParams::new("file_id"))
}

pub const UPLOAD: super::Expected = super::Expected {
    method: "POST",
    target: Some("/v1/files"),
    headers: &[],
    json_body: false,
};

pub const UPLOAD_PART: &str = "file";

pub fn send_upload(client: &Client, upload: anthropic::Upload) -> Call<impl Debug + use<>> {
    client
        .files()
        .upload(anthropic::types::files::FileUploadParams::new(upload))
}

pub const UPLOADS: super::Expected = super::Expected {
    method: "POST",
    target: Some("/v1/organizations/plugins"),
    headers: &[],
    json_body: false,
};

pub const UPLOADS_PARTS: [&str; 2] = ["files[]", "files[]"];
pub const UPLOADS_TEXT_PART: Option<(&str, &str)> =
    Some(("marketplace_id", "named by the wire tests"));

pub fn send_uploads(client: &Client, uploads: Vec<anthropic::Upload>) -> Call<impl Debug + use<>> {
    client.beta().organization().plugins().create(
        anthropic::types::beta::organization::plugins::PluginCreateParams::new(uploads)
            .marketplace_id("named by the wire tests"),
    )
}

pub const HEADER_PARAM: (&str, &str) = ("anthropic-workspace-id", "from-params");
pub const QUERY_PARAM: (&str, &str) = ("after_id", "from-params");

pub fn with_header_and_query_params(client: &Client) -> Call<impl Debug + use<>> {
    client.messages().batches().list(
        anthropic::types::messages::batches::BatchListParams::new()
            .after_id("from-params")
            .workspace_id("from-params"),
    )
}

pub fn unsafe_to_repeat(client: &Client) -> Call<impl Debug + use<>> {
    client
        .messages()
        .batches()
        .create(anthropic::types::messages::batches::BatchCreateParams::new(
            [
                anthropic::types::messages::batches::BatchCreateRequest::builder()
                    .custom_id("my-custom-id-1")
                    .params(
                        anthropic::types::messages::batches::BatchCreateRequestParams::new(
                            anthropic::types::messages::Model::ClaudeOpus5_5,
                            [anthropic::types::messages::MessageParam::user(
                                "Hello, world",
                            )],
                            1024,
                        ),
                    )
                    .build(),
            ],
        ))
}

pub fn optional(client: &Client) -> Call<Option<impl Debug + use<>>> {
    client.beta().environments().work().poll(
        anthropic::types::beta::environments::work::WorkPollParams::new(
            "env_011CZkZ9X2dpNyB7HsEFoRfW",
        ),
    )
}

pub const BODY_PARAM: &str = "model";

pub fn with_body_param_replaced_by(client: &Client, value: &str) -> Call<impl Debug + use<>> {
    client.messages().create(
        anthropic::types::messages::MessageCreateParams::new(
            anthropic::types::messages::Model::ClaudeOpus5_5,
            [anthropic::types::messages::MessageParam::user(
                "Hello, world",
            )],
            1024,
        )
        .extra_field(BODY_PARAM, value),
    )
}

pub const LIST: super::List = super::List {
    method: "GET",
    path: "/v1/messages/batches",
    items_field: "data",
    has_more_field: Some("has_more"),
    next_field: "last_id",
    next_param: "after_id",
    other_param: Some(("limit", "2")),
    passes_over_empty_pages: true,
    item: "{\"id\":\"msgbatch_013Zva2CMHLNnXjNJJKqJ2EF\",\"archived_at\":\"2024-08-20T18:37:24.100435Z\",\"cancel_initiated_at\":\"2024-08-20T18:37:24.100435Z\",\"created_at\":\"2024-08-20T18:37:24.100435Z\",\"ended_at\":\"2024-08-20T18:37:24.100435Z\",\"expires_at\":\"2024-08-20T18:37:24.100435Z\",\"processing_status\":\"in_progress\",\"request_counts\":{\"canceled\":10,\"errored\":30,\"expired\":10,\"processing\":100,\"succeeded\":50},\"results_url\":\"https://api.anthropic.com/v1/messages/batches/msgbatch_013Zva2CMHLNnXjNJJKqJ2EF/results\",\"type\":\"message_batch\"}",
};

pub fn list(
    client: &Client,
) -> Call<anthropic::Page<impl Debug + serde::Serialize + Send + Sync + use<>>> {
    client
        .messages()
        .batches()
        .list(anthropic::types::messages::batches::BatchListParams::new().limit(2))
}

pub const PREVIOUS_FIELD: &str = "first_id";
pub const PREVIOUS_PARAM: &str = "before_id";

pub fn list_before(
    client: &Client,
    cursor: &str,
) -> Call<anthropic::Page<impl Debug + serde::Serialize + Send + Sync + use<>>> {
    client.messages().batches().list(
        anthropic::types::messages::batches::BatchListParams::new()
            .limit(2)
            .before_id(cursor),
    )
}

pub const NESTED_LIST: super::List = super::List {
    method: "GET",
    path: "/v1/sessions/pager_arg_0/threads/pager_arg_1/events",
    items_field: "data",
    has_more_field: None,
    next_field: "next_page",
    next_param: "page",
    other_param: Some(("limit", "2")),
    passes_over_empty_pages: true,
    item: "{\"id\":\"sevt_011CZkZGPp1iBcp4kaQSihUm\",\"content\":[{\"text\":\"Where is my order #1234?\",\"type\":\"text\"}],\"type\":\"user.message\",\"processed_at\":\"2026-03-15T10:00:00Z\"}",
};

pub fn nested_list(
    client: &Client,
) -> Call<anthropic::Page<impl Debug + serde::Serialize + Send + Sync + use<>>> {
    client.beta().sessions().threads().events().list(
        anthropic::types::beta::sessions::threads::events::EventListParams::builder()
            .session_id("pager_arg_0")
            .thread_id("pager_arg_1")
            .build()
            .limit(2),
    )
}
