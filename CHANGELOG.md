# Changelog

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
