// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Tells the crate which compiler builds it, for the `x-stainless-runtime-version` header.

use std::process::Command;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    // As in "rustc 1.88.0 (6b00bc388 2025-06-23)".
    let output = std::env::var_os("RUSTC").and_then(|rustc| {
        let output = Command::new(rustc).arg("--version").output().ok()?;
        String::from_utf8(output.stdout).ok()
    });
    if let Some(version) = output.as_deref().and_then(|text| text.split(' ').nth(1)) {
        println!(
            "cargo::rustc-env=STAINLESS_RUNTIME_VERSION={}",
            version.trim()
        );
    }
}
