// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The cloud platforms, through the public API: what goes on the wire, and what is refused.

// AWS
#[cfg(all(feature = "aws", feature = "bedrock"))]
mod aws;
#[cfg(all(feature = "aws", feature = "bedrock"))]
mod aws_credentials;
#[cfg(all(feature = "aws", feature = "bedrock"))]
mod aws_env;
#[cfg(all(feature = "aws", feature = "bedrock"))]
mod aws_profiles;
#[cfg(all(feature = "aws", feature = "bedrock"))]
mod aws_profiles_env;
#[cfg(all(feature = "aws", feature = "bedrock"))]
mod aws_redaction;
#[cfg(all(feature = "aws", feature = "bedrock"))]
mod aws_signing;

// Amazon Bedrock
#[cfg(all(feature = "aws", feature = "bedrock"))]
mod bedrock;
#[cfg(all(feature = "aws", feature = "bedrock"))]
mod bedrock_streams;

// Bedrock Mantle
#[cfg(all(feature = "aws", feature = "bedrock"))]
mod bedrock_mantle;

// Google Cloud
#[cfg(all(feature = "vertex", feature = "reqwest"))]
mod google_auth;
#[cfg(all(feature = "vertex", feature = "reqwest"))]
mod google_auth_env;
#[cfg(feature = "google-cloud-no-google-auth")]
mod google_cloud;
#[cfg(all(feature = "google-cloud", feature = "vertex", feature = "reqwest"))]
mod google_cloud_env;
#[cfg(feature = "vertex-no-google-auth")]
mod vertex;
#[cfg(feature = "vertex-no-google-auth")]
mod vertex_env;

// Microsoft
#[cfg(feature = "foundry")]
mod foundry;
#[cfg(feature = "foundry")]
mod foundry_env;

// Shared
pub mod every_platform;
#[cfg(all(
    feature = "aws",
    feature = "bedrock",
    feature = "foundry",
    feature = "google-cloud-no-google-auth",
    feature = "schemars",
    feature = "vertex-no-google-auth"
))]
mod parse;
#[cfg(feature = "rt-tokio")]
mod providers;
#[cfg(feature = "opentelemetry-0_33")]
mod spans;
