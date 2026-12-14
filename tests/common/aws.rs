// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Clients of the AWS platforms, and a check of their signatures.

use anthropic::{
    Client,
    platforms::aws::{self, Auth},
    transport::mock::RecordedRequest,
    types::messages::Message,
};
use aws_credential_types::Credentials;
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};

use crate::{
    common::platforms::{any, hello, mocked},
    platforms::every_platform::{Case, SECRET},
};

pub const ACCESS_KEY: &str = "fake-access-key-id";
pub const SECRET_KEY: &str = "fake-secret-access-key";
pub const MODEL: &str = "anthropic.claude-sonnet-4-5-20250929-v1:0";
pub const FILE: &str = r#"{"id":"file_1","type":"file","filename":"pixel.png","mime_type":"image/png","size_bytes":1,"created_at":"2026-01-01T00:00:00Z"}"#;

pub fn key(id: &str, secret: &str) -> Credentials {
    Credentials::new(id, secret, None, None, "test")
}

pub fn test_key() -> Credentials {
    key(ACCESS_KEY, SECRET_KEY)
}

pub fn temporary_key(id: &str, secret: &str, session_token: &str) -> Credentials {
    Credentials::new(id, secret, Some(session_token.to_owned()), None, "test")
}

pub fn aws_platform() -> aws::ClientBuilder {
    aws::ClientBuilder::from_env()
        .region("us-west-2")
        .workspace_id("wrkspc_test")
}

pub fn keyed() -> aws::ClientBuilder {
    aws_platform().auth(Auth::ApiKey("cloud-key".into()))
}

pub fn aws() -> aws::ClientBuilder {
    aws_platform().auth(test_key())
}

/// Uses the builder of each AWS platform, with its required settings, in the same way.
#[rustfmt::skip]
macro_rules! each {
    (|$platform:ident| $use:expr) => {
        vec![
            { let $platform = anthropic::platforms::bedrock::ClientBuilder::from_env().region("us-west-2"); $use },
            { let $platform = aws_platform(); $use },
            { let $platform = anthropic::platforms::bedrock_mantle::ClientBuilder::from_env().region("us-west-2"); $use },
        ]
    };
}
pub(crate) use each;

macro_rules! each_platform {
    (|$platform:ident| $configure:expr) => {
        each!(|$platform| any($configure))
    };
}
pub(crate) use each_platform;

pub async fn create(client: &Client) -> anthropic::Result<Message> {
    Ok(client.messages().create(hello(MODEL)).await?)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn hmac(key: &[u8], data: &str) -> Vec<u8> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("any key");
    mac.update(data.as_bytes());
    mac.finalize().into_bytes().to_vec()
}

fn encode(text: &str) -> String {
    const UNRESERVED: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'_')
        .remove(b'.')
        .remove(b'~');
    percent_encoding::utf8_percent_encode(text, UNRESERVED).to_string()
}

/// The parsed `authorization` header of a signed request.
#[derive(Debug)]
pub struct Signed {
    pub access_key: String,
    pub region: String,
    pub service: String,
    pub headers: Vec<String>,
}

/// Computes the signature from the request as it arrived, as AWS does, and panics if it differs.
pub fn verify(request: &RecordedRequest, secret_key: &str) -> Signed {
    assert_eq!(request.headers.get_all("authorization").iter().count(), 1);
    let authorization = request.header("authorization").expect("a signature");
    let fields = authorization
        .strip_prefix("AWS4-HMAC-SHA256 ")
        .unwrap_or_else(|| panic!("not signed: {authorization}"));
    let field = |name: &str| {
        let field = fields
            .split(", ")
            .find_map(|field| field.strip_prefix(name));
        field.expect("a field of the signature")
    };
    let scope: Vec<&str> = field("Credential=").split('/').collect();
    let [access_key, date, region, service, "aws4_request"] = scope[..] else {
        panic!("a scope: {scope:?}");
    };
    let signed_headers = field("SignedHeaders=");
    let value = |name: &str| match name {
        "host" => request.uri.authority().expect("a host").to_string(),
        _ => {
            let values = request.headers.get_all(name).iter();
            let values = values.map(|value| {
                let value = String::from_utf8_lossy(value.as_bytes());
                value.split_ascii_whitespace().collect::<Vec<_>>().join(" ")
            });
            values.collect::<Vec<_>>().join(",")
        }
    };
    let mut query: Vec<_> = request
        .query_pairs()
        .iter()
        .map(|(name, value)| (encode(name), encode(value)))
        .collect();
    query.sort();
    let join = |parts: Vec<String>, separator: &str| parts.join(separator);
    let canonical = [
        request.method.to_string(),
        join(request.uri.path().split('/').map(encode).collect(), "/"),
        join(query.iter().map(|(n, v)| format!("{n}={v}")).collect(), "&"),
        signed_headers
            .split(';')
            .map(|name| format!("{name}:{}\n", value(name)))
            .collect(),
        signed_headers.to_owned(),
        hex(&Sha256::digest(&request.body)),
    ]
    .join("\n");
    let to_sign = format!(
        "AWS4-HMAC-SHA256\n{}\n{date}/{region}/{service}/aws4_request\n{}",
        value("x-amz-date"),
        hex(&Sha256::digest(&canonical))
    );
    let key = [date, region, service, "aws4_request"]
        .into_iter()
        .fold(format!("AWS4{secret_key}").into_bytes(), |key, part| {
            hmac(&key, part)
        });
    assert_eq!(
        hex(&hmac(&key, &to_sign)),
        field("Signature="),
        "{canonical}"
    );
    Signed {
        access_key: access_key.to_owned(),
        region: region.to_owned(),
        service: service.to_owned(),
        headers: signed_headers.split(';').map(str::to_owned).collect(),
    }
}

/// Asserts where a client that signs with the test key sends a message, and for which service.
pub async fn assert_host(
    builder: anthropic::ClientBuilder,
    url: &str,
    service: &str,
    product: &str,
) {
    let request = crate::common::platforms::sent(builder, hello(MODEL)).await;
    assert_eq!(request.uri.to_string(), url);
    let signed = verify(&request, SECRET_KEY);
    assert_eq!((&*signed.region, &*signed.service), ("us-west-2", service));
    let user_agent = format!("{product}/Rust {}", anthropic::VERSION);
    assert_eq!(request.header("user-agent"), Some(&*user_agent));
}

macro_rules! case {
    ($builder:expr, $host:literal, $span:expr) => {{
        let keyed = || $builder.auth(Auth::ApiKey(SECRET.into()));
        Case {
            builder: any(keyed()),
            header: "authorization",
            credential: "Bearer cloud-secret",
            shown: format!(
                "{:?} {:?} {:?}",
                Auth::ApiKey(SECRET.into()),
                keyed(),
                mocked(keyed()).0
            ),
            without_auth: any($builder.auth(Auth::None)),
            with_provider: None,
            host: $host,
            span: $span,
        }
    }};
}

#[rustfmt::skip]
pub fn cases() -> Vec<Case> {
    vec![
        case!(anthropic::platforms::bedrock::ClientBuilder::from_env().region("r"), "bedrock-runtime.r.amazonaws.com", ("bedrock", "aws.bedrock")),
        case!(aws_platform(), "aws-external-anthropic.us-west-2.api.aws", ("aws", "anthropic")),
        case!(anthropic::platforms::bedrock_mantle::ClientBuilder::from_env().region("r"), "bedrock-mantle.r.api.aws", ("bedrock", "aws.bedrock")),
    ]
}
