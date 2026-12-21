// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::{check, fields};
use crate::types::{beta::messages as beta, messages as stable};

#[test]
#[ignore = "a tripwire: ./scripts/tripwires runs it"]
fn known_fields_that_count_tokens_lacks() {
    let mut stable = fields::<stable::MessageCreateParams>();
    stable.names = &stable.names - &fields::<stable::MessageCountTokensParams>().names;
    let mut beta = fields::<beta::MessageCreateParams>();
    beta.names = &beta.names - &fields::<beta::MessageCountTokensParams>().names;
    for (dropped, known) in [
        (
            stable,
            "max_tokens container diagnostics inference_geo metadata service_tier stop_sequences",
        ),
        (
            beta,
            "max_tokens container diagnostics fallback_credit_token fallbacks inference_geo
             metadata server_timeout_minutes service_tier stop_sequences thread",
        ),
    ] {
        check(
            &dropped,
            known,
            "correct the docs of the conversion into `MessageCountTokensParams` in helpers/conversions.rs",
        );
    }
}
