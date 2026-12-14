// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

pub(super) const DEFAULT_MEDIA_TYPE: &str = "application/octet-stream";

/// Whether `value` is `type/subtype` with optional parameters.
pub(crate) fn is_media_type(value: &str) -> bool {
    let (essence, parameters) = value.split_once(';').unwrap_or((value, ""));
    let Some((top, sub)) = essence.trim_end_matches([' ', '\t']).split_once('/') else {
        return false;
    };
    is_token(top)
        && is_token(sub)
        && parameters
            .bytes()
            .all(|byte| byte == b'\t' || (0x20..0x7f).contains(&byte))
}

/// Whether `value` is a token as defined in RFC 9110.
fn is_token(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte))
}
