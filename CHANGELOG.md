# Changelog

## [0.5.0](https://github.com/anthropics/anthropic-sdk-rust/compare/v0.4.0...v0.5.0) (2026-12-22)

### Features

* **api:** add schema_enforcement_failed to the beta stop_details types
* **api:** add support for Claude Tag Bundle credentials and domains
* **api:** add support for creating and renaming Claude Tag Bundles
* **api:** add support for resumption and server timeouts

  Send the `resumption-2026-10-08` beta and enable `resumption` to continue a response that stopped at a limit. `server_timeout_minutes` sets how long the server works on a request. In the beta types, `stop_details` is now a union, so check its type before reading a refusal's fields.

* **client:** add beta_max_resumes and beta_resume_if, which resume a turn that stops early
* **streaming:** build incomplete_content in the beta accumulator


### Bug Fixes

* **bedrock:** fail early when message batches are called on Bedrock Mantle
* **streaming:** keep an API error, and whether an error is retryable, when final_message repeats it
* **streaming:** keep the input of a tool call of an unknown type


### Chores

* **api:** remove an unused duplicate of a beta type
* **docs:** describe how analytics reports round date ranges
* **internal:** fix the lint errors that Rust 1.99 and later report


### Documentation

* **api:** describe who can set Workspace safeguards_storage to none
* **api:** say when analytics reports withhold a former member's email address
* use Claude Opus 5.6 and Sonnet 5.6 in examples

## [0.4.0](https://github.com/anthropics/anthropic-sdk-rust/compare/v0.3.0...v0.4.0) (2026-12-21)

### Features

* **api:** add claude-opus-5-6, claude-sonnet-5-6, the schema_enforcement_failed stop reason, and thinking titles (beta)
* **api:** add resource-named ID fields to more delete responses and deprecate `id`
* **api:** add support for Academy enrollments
* **api:** remove the endpoint that deletes Admin API keys
* **helpers:** add a middleware that sends refused requests to fallback models

  `anthropic::beta::BetaRefusalFallbackMiddleware` handles `client.beta().messages()`, streamed or not. When a model refuses, it sends the request to the next model of your list, and the message gets a `fallback` block for each change of model, as with the API's own `fallbacks` param. Pass a `BetaFallbackState` with `Call::extension` to keep a conversation on the model that accepted.


### Bug Fixes

* **helpers:** require `schemars` 1.2.3, so that the model can pick the right enum variant

  With an older version, the schema of an enum with `#[serde(tag = "…")]` listed the tag after the other fields of the variant. The model writes the keys in that order, so it could end up in the wrong variant, such as `approve` instead of `reject`. Cargo updates `schemars` together with this crate, unless your program pins an older version.

* **helpers:** return no structured output when the stop reason is `schema_enforcement_failed`

  `parse` and `parse_output` returned the output of such a reply if it happened to deserialize into your type. They now return `OutputError::Stopped`.


### Documentation

* **api:** note that adjacent AI research can trigger frontier_llm refusals
* **api:** say which credentials can read a compliance review item
* **api:** update the frontier_llm refusal category description

## [0.3.0](https://github.com/anthropics/anthropic-sdk-rust/compare/v0.2.0...v0.3.0) (2026-12-18)

### Features

* **api:** add Claude Science to the product filter of the usage and cost reports
* **api:** add connector file upload and download counts to user analytics
* **api:** add images in MCP tool results

  Send `mcp-client-2026-11-21` in place of earlier MCP beta headers. In the beta types, the items of `mcp_tool_result` content are now text or image blocks, so code that assumes text needs to check each item's type.

* **api:** add none to Workspace safeguards_storage for zero data retention
* **api:** add resource-named ID fields to Claude Tag delete responses and deprecate `id`
* **api:** add the schema_compilation_rate_limit_exceeded error code
* **api:** remove five webhook events that are never sent
* **client:** remove field() and extra_fields() from the types

  To read a field that the SDK doesn't know, use `serde_json::to_value(&value)?["name"]`, or call `unvalidated()` on the call. Your program then needs the `serde_json` crate. Unknown fields are still kept, and sent back with the value.

  `Unvalidated` has no `field()`, `header()`, `request_id()` and `request_workspace_id()` of its own any more. For headers and the request id, call `with_response()` or `raw()`. Its getters whose names ended in an underscore are now `field()`, `header()`, `request_id()`, `fallback_from()` and `drag_from()`.


### Bug Fixes

* **api:** declare organization_mcp_servers_disabled and organization_media_urls_disabled as 403 errors
* **client:** accept url versions from 2.5.4
* **client:** nest the futures of calls less deeply, so that large programs compile
* **client:** return the kind Conflict for memory conflicts reported in a stream

  `kind()` is now `ApiErrorKind::Conflict`, and `is_client_error()` is `true`, for a `memory_path_conflict_error` or a `memory_precondition_failed_error` inside a successful response, such as an error event in a stream. Neither becomes retryable.

* **client:** say why the JSON of an Unvalidated value could not be parsed
* **client:** stop waiting for a credential function after two minutes
* **helpers:** keep the request ID on a streamed message that is still in progress

  `message_so_far()` on a message stream now returns a message with its `request_id()` and `request_workspace_id()`, also after the stream broke off. Before, only the message from `final_message()` had them. `OutputError::Incomplete` now has a `request_id` too. Its message shows the ID, and `Error::request_id()` returns it.

* **helpers:** leave the calls of a model that refused out of tool_uses()

  `tool_uses()` now returns only the calls after the last `fallback` block. The result is the same as before for messages without one.


### Chores

* **internal:** remove unreleased code
* **internal:** use newer TLS and SSH settings in the dev container
* **tests:** test invalid, unvalidated and cut-off replies
* **tests:** test more conversions between types


### Documentation

* **api:** attaching safeguards storage turns retention on with zero data retention
* change a field in the examples of update methods

## [0.2.0](https://github.com/anthropics/anthropic-sdk-rust/compare/v0.1.0...v0.2.0) (2026-12-16)

### ⚠ BREAKING CHANGES

* **api:** remove deprecated fields from beta telemetry destinations

  The beta telemetry destinations resource no longer sends a beta value by default and has the same fields as the generally available API.

  Read `last_error`, `last_error_at` and `last_success_at` under `delivery_health.traces` instead of directly under `delivery_health`. `BetaDeletedTelemetryDestination` has `telemetry_destination_id` instead of `id`.

* **errors:** keep details only for the error codes that have any

  `ErrorDetails` no longer has a variant for an error code that comes without data, and the types of those variants, such as `AlreadyMemberErrorDetails`, are gone. For such a code, `details()` returns `ErrorDetails::Unknown`. Match on `error_code()` instead, which still returns a variant of `ErrorCode` for each of them, such as `ErrorCode::AlreadyMember`.

* **api:** remove deprecated beta header values

  Delete `message-batches-2024-09-24`, `prompt-caching-2024-07-31`, `pdfs-2024-09-25`, `token-counting-2024-11-01`, `token-efficient-tools-2025-02-19`, `extended-cache-ttl-2025-04-11`, `cache-diagnosis-2026-04-07` and `ce-user-management-2026-07-13` from your requests. `files-api-2025-04-14` and `skills-2025-10-02` select the beta response shapes, so pass them as strings until you have followed the [Files API](https://platform.claude.com/docs/en/build-with-claude/files#migrate-from-files-api-2025-04-14) and [Skills](https://platform.claude.com/docs/en/build-with-claude/skills-guide#migrate-from-skills-2025-10-02) migration guides.

### Features

* **api:** add each user's tagged request count to the analytics users report
* **api:** add IAM user and root user caller types for Amazon Bedrock
* **api:** add organization_mcp_servers_disabled and organization_media_urls_disabled error codes
* **api:** add plugin IDs to organization plugin analytics
* **api:** add support for telemetry destinations outside beta
* **api:** remove deprecated fields from beta telemetry destinations
* **client:** add downcast_ref to ConfigError
* **client:** show the error type and details in the text of an API error
* **errors:** keep details only for the error codes that have any


### Bug Fixes

* **client:** correct the token usage reported on OpenTelemetry spans for server-side fallbacks, streamed or not
* **client:** name the profile in the warning about an unknown key
* **client:** replace a rejected token that a middleware moved or removed

  After a 401 response, the client now gets a new access token even if a middleware moved the old one to another header or removed it, and resends the request if that is safe. To send no token, use `Call::remove_header` instead of a middleware.

* **helpers:** accept a unit struct as the input of a tool without arguments


### Performance Improvements

* **helpers:** parse a structured output once if its type has no limits

  A signed field whose schema is unsigned, such as an `i32` with `#[schemars(with = "u32")]`, now accepts a negative number if the type has no other limits.


### Chores

* **api:** deprecate five webhook event types that are never sent
* **api:** remove deprecated beta header values
* **internal:** set up releases

## 0.1.0 (2026-12-16)

The first public beta release of the Anthropic SDK for Rust.
