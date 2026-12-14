// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Request and response types, one module for each resource. Types that several resources use are in [`shared`].
//!
//! # Forward compatibility
//!
//! The API can change between releases of this crate, so data that the SDK does not know is preserved:
//!
//! - An unknown **field** is kept. On structs that mirror a JSON object and on unions (enums whose variants contain data), `field(name)` returns a field by its JSON name, whether the SDK knows it or not. Such structs also have `extra_field(name, value)` if they are used in requests, which adds a field to the JSON or replaces one.
//! - An unknown **value** of a string enum, or an unknown **variant** of a union, becomes `Unknown`. To inspect it, compare a string enum with a string (`value == "new"`), call `kind()` on a union that is tagged by a field such as `type`, or serialize the value with `serde_json::to_value(&value)`. To send such a value, call `from_raw()`, which takes a string for a string enum and a [`serde_json::Value`] for a union that is used in requests. For such a union, `try_from()` checks that the JSON fits. A few unions have `From` instead, which turns the `Value` into their text variant and checks nothing.
//! - A deserialized value serializes back unchanged, except that a timestamp is written in one form, such as `2026-11-01T12:00:00.120Z`.
//!
//! To check a string, such as input from a user, convert it into the enum with `try_from()`. This fails
//! if the string is not one of the enum's `values()`. Where the API takes any string beside the listed
//! ones, the enum converts from a string with `From` instead, and has `Other` in place of `Unknown`.
//! What these docs say about `Unknown` holds for `Other` too.
//!
//! # Validation
//!
//! Responses are validated when they are deserialized:
//!
//! - An `Option` field that is missing or null is `None`. A [`Nullable`](crate::Nullable) field tells the two apart. Any other field that is missing or null gets the default that the API declares for it, if there is one.
//! - A string enum is `Unknown` for a string that it does not list. A union is `Unknown` for an object of a kind that it has no variant for, and a union without a tag also for such a string or list.
//! - A struct has no `Unknown` variant. If the `type` field of a JSON object differs from the one that the struct expects, the enclosing enum becomes `Unknown` or the enclosing `Option` becomes `None`, whichever is nearest. This does not apply to the types that API methods, pages and streams return, or to a struct whose `type` is `error`.
//! - A field with one fixed value, such as a struct's `type`, may be missing.
//! - A [`serde_json::Value`] field accepts any JSON.
//!
//! A call to an API method fails with [`CallError::Decode`](crate::CallError::Decode), which names the
//! field and contains the response, if:
//!
//! - a field is missing, has the wrong type or holds an invalid date, and no rule above covers it,
//! - an object has an unexpected `type`, and no rule above covers it, or
//! - a JSON object for a union lacks the field that names the variant, usually `type`.
//!
//! To read a response that is not valid, use [`Unvalidated`](crate::Unvalidated), which validates a field
//! only when it is accessed.
//!
//! The `Deserialize` impls apply the same rules when you deserialize a value yourself, from JSON or
//! any other self-describing format. Types that are used only in requests differ in details. Fields of
//! params that are sent as headers or in the URL are not part of the JSON, so set them again after you
//! deserialize saved params. Params that require such a field, contain a file or have no JSON object
//! as their body have no `Deserialize`.
#![allow(deprecated)] // the API deprecates some of these; the warning is for callers, not for this crate's own uses
#![allow(rustdoc::redundant_explicit_links)] // links name the full path, even where a shorter one resolves
#![allow(clippy::disallowed_names)] // the field names come from the API
/// Types that several resources use, such as error bodies.
pub mod shared;
mod text_or_list;
mod text_or_null;
mod unknown;

/// Params and responses of `client.beta()`.
///
/// **Beta:** this covers Anthropic beta features, and may change in a minor release. See the [versioning policy](crate#versioning-and-stability).
pub mod beta;
/// Params and responses of `client.files()`.
///
/// - [`list`](crate::resources::files::Files::list) takes [`FileListParams`](crate::types::files::FileListParams) and returns pages of [`FileMetadata`](crate::types::files::FileMetadata).
/// - [`delete`](crate::resources::files::Files::delete) takes [`FileDeleteParams`](crate::types::files::FileDeleteParams) and returns [`DeletedFile`](crate::types::files::DeletedFile).
/// - [`download`](crate::resources::files::Files::download) takes [`FileDownloadParams`](crate::types::files::FileDownloadParams) and returns a [`ByteStream`](crate::streaming::ByteStream).
/// - [`retrieve_metadata`](crate::resources::files::Files::retrieve_metadata) takes [`FileRetrieveMetadataParams`](crate::types::files::FileRetrieveMetadataParams) and returns [`FileMetadata`](crate::types::files::FileMetadata).
/// - [`upload`](crate::resources::files::Files::upload) takes [`FileUploadParams`](crate::types::files::FileUploadParams) and returns [`FileMetadata`](crate::types::files::FileMetadata).
pub mod files;
/// Params and responses of `client.messages()`.
///
/// - [`create`](crate::resources::messages::Messages::create) takes [`MessageCreateParams`](crate::types::messages::MessageCreateParams) and returns [`Message`](crate::types::messages::Message).
/// - [`create_stream`](crate::resources::messages::Messages::create_stream) takes [`MessageCreateParams`](crate::types::messages::MessageCreateParams) and returns a stream of [`MessageStreamEvent`](crate::types::messages::MessageStreamEvent).
/// - [`count_tokens`](crate::resources::messages::Messages::count_tokens) takes [`MessageCountTokensParams`](crate::types::messages::MessageCountTokensParams) and returns [`MessageTokensCount`](crate::types::messages::MessageTokensCount).
pub mod messages;
/// Params and responses of `client.models()`.
///
/// - [`retrieve`](crate::resources::models::Models::retrieve) takes [`ModelRetrieveParams`](crate::types::models::ModelRetrieveParams) and returns [`ModelInfo`](crate::types::models::ModelInfo).
/// - [`list`](crate::resources::models::Models::list) takes [`ModelListParams`](crate::types::models::ModelListParams) and returns pages of [`ModelInfo`](crate::types::models::ModelInfo).
pub mod models;
/// Params and responses of `client.organization()`.
///
/// - [`retrieve`](crate::resources::organization::Organization::retrieve) takes [`OrganizationRetrieveParams`](crate::types::organization::OrganizationRetrieveParams) and returns [`OrganizationInfo`](crate::types::organization::OrganizationInfo).
#[cfg(feature = "admin")]
pub mod organization;
/// Params and responses of `client.skills()`.
///
/// - [`create`](crate::resources::skills::Skills::create) takes [`SkillCreateParams`](crate::types::skills::SkillCreateParams) and returns [`Skill`](crate::types::skills::Skill).
/// - [`retrieve`](crate::resources::skills::Skills::retrieve) takes [`SkillRetrieveParams`](crate::types::skills::SkillRetrieveParams) and returns [`Skill`](crate::types::skills::Skill).
/// - [`list`](crate::resources::skills::Skills::list) takes [`SkillListParams`](crate::types::skills::SkillListParams) and returns pages of [`Skill`](crate::types::skills::Skill).
/// - [`delete`](crate::resources::skills::Skills::delete) takes [`SkillDeleteParams`](crate::types::skills::SkillDeleteParams) and returns [`DeletedSkill`](crate::types::skills::DeletedSkill).
pub mod skills;
/// Params and responses of `client.user_profiles()`.
///
/// - [`create`](crate::resources::user_profiles::UserProfiles::create) takes [`UserProfileCreateParams`](crate::types::user_profiles::UserProfileCreateParams) and returns [`UserProfile`](crate::types::user_profiles::UserProfile).
/// - [`retrieve`](crate::resources::user_profiles::UserProfiles::retrieve) takes [`UserProfileRetrieveParams`](crate::types::user_profiles::UserProfileRetrieveParams) and returns [`UserProfile`](crate::types::user_profiles::UserProfile).
/// - [`update`](crate::resources::user_profiles::UserProfiles::update) takes [`UserProfileUpdateParams`](crate::types::user_profiles::UserProfileUpdateParams) and returns [`UserProfile`](crate::types::user_profiles::UserProfile).
/// - [`list`](crate::resources::user_profiles::UserProfiles::list) takes [`UserProfileListParams`](crate::types::user_profiles::UserProfileListParams) and returns pages of [`UserProfile`](crate::types::user_profiles::UserProfile).
/// - [`delete`](crate::resources::user_profiles::UserProfiles::delete) takes [`UserProfileDeleteParams`](crate::types::user_profiles::UserProfileDeleteParams) and returns [`DeletedUserProfile`](crate::types::user_profiles::DeletedUserProfile).
pub mod user_profiles;

pub use crate::unvalidated::Reply;
pub use text_or_list::TextOrList;
pub use text_or_null::TextOrNull;
pub use unknown::{OtherValue, UnknownValue, UnknownVariant};
