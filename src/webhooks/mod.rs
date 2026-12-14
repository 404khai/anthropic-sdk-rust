// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Webhook signature verification.
//!
//! The method `client.beta().webhooks().verify(…)` verifies a webhook delivery and
//! returns a `Result` with the parsed event. Its `headers` argument accepts any collection of
//! `(name, value)` pairs that implement [`WebhookHeader`].
//!
//! Verification follows the [standard-webhooks] scheme. It fails if the signature does not match,
//! or if the delivery's timestamp is more than five minutes from the current time. The same
//! event can still pass twice, so deduplicate deliveries by their `webhook-id` header.
//!
//! [standard-webhooks]: https://www.standardwebhooks.com/

mod header;
mod signature;
#[cfg(test)]
mod tests;

pub use self::header::WebhookHeader;
#[cfg(feature = "test-util")]
pub(crate) use self::signature::signed_headers;
pub(crate) use self::signature::{SigningKey, now, verify};
use crate::{error::ParseJsonError, unvalidated::JsonSlice};

pub(crate) fn parse<T: crate::wire::Wire>(
    client: &crate::Client,
    payload: &[u8],
) -> Result<T, ParseJsonError> {
    let json = JsonSlice::new(String::from_utf8_lossy(payload).into_owned(), None);
    json.read(client.inner.config.options.lenient_responses == Some(true))
}
