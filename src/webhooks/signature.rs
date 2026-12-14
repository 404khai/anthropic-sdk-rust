// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::time::{Duration, SystemTime};

use base64::{
    Engine as _,
    engine::general_purpose::{STANDARD as BASE64, URL_SAFE},
};
use hmac::{KeyInit as _, Mac as _};

use super::{WebhookHeader, header::sealed::Sealed as _};
use crate::error::{SignatureError, WebhookKeyError};

pub(super) const HEADER_ID: &str = "webhook-id";
pub(super) const HEADER_TIMESTAMP: &str = "webhook-timestamp";
pub(super) const HEADER_SIGNATURE: &str = "webhook-signature";
const TIMESTAMP_TOLERANCE: Duration = Duration::from_mins(5);
const KEY_PREFIX: &str = "whsec_";

type HmacSha256 = hmac::Hmac<sha2::Sha256>;

/// A signing key, decoded from the configured secret for each verification. An invalid secret
/// is therefore reported when a delivery is verified, not by `ClientBuilder::build`.
pub(crate) struct SigningKey(pub(super) Vec<u8>);

impl SigningKey {
    /// Ignores surrounding whitespace, because a key read from a file often ends in a newline.
    pub(crate) fn from_base64(secret: &str) -> Result<Self, WebhookKeyError> {
        let secret = secret.trim_ascii();
        let encoded = secret.strip_prefix(KEY_PREFIX).unwrap_or(secret);
        // A secret can also use the URL-safe base64 alphabet.
        match BASE64.decode(encoded).or_else(|_| URL_SAFE.decode(encoded)) {
            Ok(bytes) if !bytes.is_empty() => Ok(Self(bytes)),
            _ => Err(WebhookKeyError::Invalid),
        }
    }

    fn mac(&self, id: &[u8], timestamp: u64, payload: &[u8]) -> HmacSha256 {
        let mut mac = HmacSha256::new_from_slice(&self.0).expect("HMAC accepts keys of any length");
        mac.update(id);
        mac.update(b".");
        mac.update(timestamp.to_string().as_bytes());
        mac.update(b".");
        mac.update(payload);
        mac
    }

    #[cfg(any(test, feature = "test-util"))]
    pub(crate) fn sign(&self, id: &str, timestamp: u64, payload: &[u8]) -> String {
        let tag = self
            .mac(id.as_bytes(), timestamp, payload)
            .finalize()
            .into_bytes();
        format!("v1,{}", BASE64.encode(tag))
    }
}

#[cfg(feature = "test-util")]
pub(crate) fn signed_headers(
    key: &SigningKey,
    id: &str,
    signed_at: SystemTime,
    payload: &[u8],
) -> http::HeaderMap {
    let timestamp = unix_seconds(signed_at);
    let value = |text: &str| http::HeaderValue::from_str(text).expect("invalid webhook id");
    let mut headers = http::HeaderMap::new();
    headers.insert(HEADER_ID, value(id));
    headers.insert(HEADER_TIMESTAMP, timestamp.into());
    headers.insert(HEADER_SIGNATURE, value(&key.sign(id, timestamp, payload)));
    headers
}

pub(crate) fn now() -> u64 {
    unix_seconds(crate::time::now())
}

/// Checks the signature first and the timestamp's age second, so that only authentic deliveries
/// are reported as too old. The header can list several `v1,…` signatures while the sender rotates
/// keys, and one match is enough.
pub(crate) fn verify<H>(
    key: &SigningKey,
    payload: &[u8],
    headers: H,
    now: u64,
) -> Result<(), SignatureError>
where
    H: IntoIterator,
    H::Item: WebhookHeader,
{
    let mut id = None;
    let mut timestamp = None;
    let mut signatures = None;
    for header in headers {
        let slot = match header.name() {
            n if n.eq_ignore_ascii_case(HEADER_ID) => &mut id,
            n if n.eq_ignore_ascii_case(HEADER_TIMESTAMP) => &mut timestamp,
            n if n.eq_ignore_ascii_case(HEADER_SIGNATURE) => &mut signatures,
            _ => continue,
        };
        slot.get_or_insert_with(|| header.value().to_vec());
    }
    let required = |value: Option<Vec<u8>>, name| {
        value
            .filter(|value| !value.is_empty())
            .ok_or(SignatureError::MissingHeader(name))
    };
    let id = required(id, HEADER_ID)?;
    let timestamp = required(timestamp, HEADER_TIMESTAMP)?;
    let signatures = required(signatures, HEADER_SIGNATURE)?;

    let timestamp = parse_timestamp(&timestamp).ok_or(SignatureError::InvalidTimestamp)?;
    let expected = key.mac(&id, timestamp, payload);
    let matches = |entry: &[u8]| {
        let encoded = entry.strip_prefix(b"v1,")?;
        let candidate = BASE64.decode(encoded).ok()?;
        // Compares in constant time.
        expected.clone().verify_slice(&candidate).ok()
    };
    if !signatures
        .split(|byte| *byte == b' ')
        .any(|entry| matches(entry).is_some())
    {
        return Err(SignatureError::NoMatchingSignature);
    }

    let allowed = TIMESTAMP_TOLERANCE.as_secs();
    if timestamp < now.saturating_sub(allowed) {
        let seconds = now - timestamp;
        return Err(SignatureError::TimestampTooOld { seconds, allowed });
    }
    if timestamp > now.saturating_add(allowed) {
        let seconds = timestamp - now;
        return Err(SignatureError::TimestampTooNew { seconds, allowed });
    }
    Ok(())
}

fn unix_seconds(time: SystemTime) -> u64 {
    time.duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// Accepts only digits, because `str::parse` alone would accept a leading `+`.
fn parse_timestamp(value: &[u8]) -> Option<u64> {
    if !value.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(value).ok()?.parse().ok()
}
