// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Constants from the SDK configuration.
#![allow(
    dead_code,
    reason = "shared with other SDKs, which may read more of it"
)]

pub(crate) const DEPRECATED_MODELS: &[(&str, &str)] = &[
    ("claude-opus-4-5", "January 22nd, 2027"),
    ("claude-opus-4-5-20251101", "January 22nd, 2027"),
];

pub(crate) const MODELS_TO_WARN_WITH_THINKING_ENABLED: &[&str] = &["claude-opus-4-6"];

#[derive(Debug)]
pub(crate) struct BrowserToolsetMember {
    pub(crate) confirm_required: bool,
    pub(crate) confirmation: Option<&'static str>,
    pub(crate) enabled_by_default: bool,
    pub(crate) result: &'static str,
}

pub(crate) const BROWSER_TOOLSET_MEMBERS: &[(&str, BrowserToolsetMember)] = &[
    (
        "navigate",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: None,
            enabled_by_default: true,
            result: "navigate",
        },
    ),
    (
        "screenshot",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: None,
            enabled_by_default: true,
            result: "screenshot",
        },
    ),
    (
        "zoom",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: None,
            enabled_by_default: true,
            result: "screenshot",
        },
    ),
    (
        "left_click",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Clicked."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "right_click",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Right-clicked."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "middle_click",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Middle-clicked."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "double_click",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Double-clicked."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "triple_click",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Triple-clicked."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "hover",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Hovered."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "left_click_drag",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Dragged."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "left_mouse_down",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Mouse button pressed."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "left_mouse_up",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Mouse button released."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "mouse_move",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Moved the mouse."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "scroll",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Scrolled {scroll_direction}."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "scroll_to",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Scrolled to {ref}."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "type",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Typed."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "key",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Pressed {text}."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "hold_key",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Held {text} for {duration}s."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "form_input",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Set the value of {ref}."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "read_page",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: None,
            enabled_by_default: true,
            result: "text",
        },
    ),
    (
        "find",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: None,
            enabled_by_default: true,
            result: "text",
        },
    ),
    (
        "get_page_text",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: None,
            enabled_by_default: true,
            result: "text",
        },
    ),
    (
        "wait",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: Some("Waited {duration}s."),
            enabled_by_default: true,
            result: "none",
        },
    ),
    (
        "file_upload",
        BrowserToolsetMember {
            confirm_required: true,
            confirmation: Some("Uploaded."),
            enabled_by_default: false,
            result: "none",
        },
    ),
    (
        "read_console",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: None,
            enabled_by_default: false,
            result: "text",
        },
    ),
    (
        "read_network",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: None,
            enabled_by_default: false,
            result: "text",
        },
    ),
    (
        "javascript_exec",
        BrowserToolsetMember {
            confirm_required: true,
            confirmation: None,
            enabled_by_default: false,
            result: "text",
        },
    ),
    (
        "new_tab",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: None,
            enabled_by_default: true,
            result: "tab",
        },
    ),
    (
        "list_tabs",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: None,
            enabled_by_default: true,
            result: "tabs",
        },
    ),
    (
        "switch_tab",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: None,
            enabled_by_default: true,
            result: "tab",
        },
    ),
    (
        "close_tab",
        BrowserToolsetMember {
            confirm_required: false,
            confirmation: None,
            enabled_by_default: true,
            result: "none",
        },
    ),
];
