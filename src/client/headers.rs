// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::Client;

impl Client {
    /// Returns the SDK's default headers. If a name occurs twice in the list, the later entry wins.
    pub(crate) fn default_headers(&self) -> Vec<(&'static str, String)> {
        let product = self.inner.tokens.product().unwrap_or("Anthropic");
        let mut headers = vec![
            ("accept", "application/json".to_string()),
            ("user-agent", format!("{product}/Rust {}", crate::VERSION)),
            ("x-stainless-lang", "rust".to_string()),
            ("x-stainless-package-version", crate::VERSION.to_string()),
            ("x-stainless-os", stainless_os(std::env::consts::OS)),
            ("x-stainless-arch", stainless_arch(std::env::consts::ARCH)),
            ("x-stainless-runtime", "rust".to_string()),
            (
                "x-stainless-runtime-version",
                option_env!("STAINLESS_RUNTIME_VERSION")
                    .unwrap_or("unknown")
                    .to_string(),
            ),
            ("anthropic-version", Self::API_VERSION.to_string()),
        ];
        if self.inner.config.allow_browser {
            headers.push((
                "anthropic-dangerous-direct-browser-access",
                "true".to_owned(),
            ));
        }
        let keys = &self.inner.keys;
        let credential = match self.inner.tokens.host {
            Some(_) => self.inner.tokens.key(),
            None => keys.auth_token.as_deref().or(keys.api_key.as_deref()),
        };
        if let Some(value) = credential {
            headers.push(("authorization", format!("Bearer {value}")));
        }
        headers
    }
}

/// Returns the value of `x-stainless-os`.
pub(super) fn stainless_os(os: &str) -> String {
    let known = match os {
        "macos" => "MacOS",
        "linux" => "Linux",
        "windows" => "Windows",
        "freebsd" => "FreeBSD",
        "openbsd" => "OpenBSD",
        "ios" => "iOS",
        "android" => "Android",
        "" => "Unknown", // WebAssembly
        other => return format!("Other:{other}"),
    };
    known.to_owned()
}

/// Returns the value of `x-stainless-arch`.
pub(super) fn stainless_arch(arch: &str) -> String {
    let known = match arch {
        "x86" => "x32",
        "x86_64" => "x64",
        "arm" => "arm",
        "aarch64" => "arm64",
        other => return format!("other:{other}"),
    };
    known.to_owned()
}
