// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Replies that are sent back as turns.

use anthropic::types::{
    beta::messages as beta,
    messages::{
        ContentBlock, ContentBlockParam, Message, MessageContentParam, MessageParam, TextBlock,
        TextCitation,
    },
};
use serde_json::{Value, json};

use crate::messages::support::*;

fn stable_param(block: &Value) -> Value {
    json!(ContentBlockParam::from(read::<ContentBlock>(block)))
}

fn beta_param(block: &Value) -> Value {
    let block: beta::BetaContentBlock = read(block);
    json!(beta::BetaContentBlockParam::from(block))
}

/// Returns blocks of every kind, with the empty lists and missing fields that the API sends.
fn blocks() -> Vec<Value> {
    let result = |of: &str, content: Value| {
        json!({
            "type": format!("{of}_tool_result"),
            "tool_use_id": "a",
            "content": content,
        })
    };
    let error = |of: &str| {
        let error = json!({
            "type": format!("{of}_tool_result_error"),
            "error_code": "unavailable",
        });
        result(of, error)
    };
    let caller = json!({ "type": "code_execution_20250825", "tool_id": "a" });
    let ran = |of: &str| {
        let ran = json!({
            "type": format!("{of}_result"),
            "stdout": "",
            "stderr": "",
            "return_code": 0,
            "content": [],
        });
        result(of, ran)
    };
    vec![
        json!({
            "type": "fallback",
            "from": { "model": "a" },
            "to": { "model": "b" },
            "trigger": { "type": "refusal" },
        }),
        json!({ "type": "text", "text": "a" }),
        json!({ "type": "text", "text": "a", "citations": [] }),
        json!({
            "type": "text",
            "text": "a",
            "citations": [{ "type": "future_location", "n": null }],
        }),
        json!({ "type": "thinking", "thinking": "", "signature": "" }),
        json!({ "type": "thinking", "thinking": "", "signature": "c2ln" }),
        json!({ "type": "redacted_thinking", "data": "ZGF0YQ==" }),
        json!({ "type": "tool_use", "id": "a", "name": "a", "input": {} }),
        json!({
            "type": "tool_use",
            "id": "a",
            "name": "a",
            "input": { "a": [], "b": {} },
            "caller": caller,
        }),
        json!({
            "type": "tool_use",
            "id": "a",
            "name": "a",
            "input": {},
            "caller": { "type": "later" },
        }),
        json!({
            "type": "server_tool_use",
            "id": "a",
            "name": "web_search",
            "input": { "query": "q" },
        }),
        json!({ "type": "server_tool_use", "id": "a", "name": "future", "input": { "a": null } }),
        result("web_search", json!([])),
        error("web_search"),
        error("web_fetch"),
        error("advisor"),
        ran("code_execution"),
        ran("bash_code_execution"),
        result(
            "bash_code_execution",
            json!({ "type": "future_result", "stdout": "", "return_code": 0, "content": [] }),
        ),
        error("text_editor_code_execution"),
        result(
            "tool_search",
            json!({ "type": "tool_search_tool_search_result", "tool_references": [] }),
        ),
        json!({ "type": "mcp_tool_use", "id": "a", "name": "a", "server_name": "a", "input": {} }),
        json!({ "type": "mcp_tool_result", "tool_use_id": "a", "content": [] }),
        json!({ "type": "mcp_tool_result", "tool_use_id": "a", "is_error": false, "content": [] }),
        json!({ "type": "mcp_tool_result", "tool_use_id": "a", "is_error": true, "content": "no" }),
        json!({ "type": "mcp_tool_listing", "mcp_server_name": "a", "tools": [] }),
        json!({ "type": "container_upload", "file_id": "a" }),
        json!({ "type": "compaction", "content": "a" }),
        json!({ "type": "compaction", "content": "", "encrypted_content": "e" }),
        json!({ "type": "future_block", "list": [], "map": {}, "none": null }),
    ]
}

#[test]
fn a_block_converts_into_the_param_with_the_same_fields() {
    for block in blocks() {
        assert_eq!(stable_param(&block), block);
        assert_eq!(beta_param(&block), block);
    }
}

#[test]
fn a_null_in_a_block_is_sent_back() {
    for block in [
        json!({ "type": "text", "text": "a", "citations": null }),
        json!({
            "type": "compaction",
            "content": null,
            "encrypted_content": null,
            "signature": null,
        }),
    ] {
        assert_eq!(stable_param(&block), block);
        assert_eq!(beta_param(&block), block);
    }
}

#[test]
fn no_block_of_a_reply_is_left_out() {
    let content = json!([
        { "type": "text", "text": "" },
        { "type": "tool_use", "id": "toolu_1", "name": "a", "input": {} },
        {
            "type": "fallback",
            "from": { "model": "a" },
            "to": { "model": "b" },
            "trigger": { "type": "refusal", "category": null },
        },
        { "type": "text", "text": "\n" },
        { "type": "thinking", "thinking": "Hm", "signature": "" },
    ]);
    let usage = json!({ "input_tokens": 1, "output_tokens": 1 });
    let reply = json!({ "id": "m", "model": "b", "usage": usage, "content": content });
    let beta = read::<beta::BetaMessage>(&reply);
    let beta = beta::BetaMessageParam::from(beta);
    assert_eq!(json!(beta)["content"], reply["content"]);
    let stable = read::<Message>(&reply);
    assert_eq!(
        json!(MessageParam::from(stable))["content"],
        reply["content"]
    );
}

#[test]
fn an_unknown_field_of_a_block_becomes_the_field_of_its_param() {
    let text = json!({ "type": "text", "text": "a", "cache_control": { "type": "ephemeral" } });
    let params = ContentBlockParam::from(read::<ContentBlock>(&text));
    assert!(
        variant!(params, ContentBlockParam::Text)
            .cache_control
            .is_some()
    );
    assert_eq!(json!(params), text);
}

#[test]
fn a_field_that_a_reply_lacks_is_not_sent_back() {
    let bare = json!({
        "type": "text",
        "text": "a",
        "citations": [
            {
                "type": "char_location",
                "cited_text": "a",
                "document_index": 0,
                "document_title": "b",
                "start_char_index": 0,
                "end_char_index": 1,
            },
        ],
    });
    assert_eq!(stable_param(&bare), bare);
    assert_eq!(beta_param(&bare), bare);
}

#[test]
fn a_reply_is_sent_back_with_the_changes_made_to_it() {
    let mut reply: Message = read(&json!({
        "id": "m",
        "model": "m",
        "usage": { "input_tokens": 1, "output_tokens": 1 },
        "content": [{ "type": "text", "text": "Hi", "later": 1 }, { "type": "later", "a": 1 }],
    }));
    let ContentBlock::Text(block) = &mut reply.content[0] else {
        panic!("{:?}", reply.content[0]);
    };
    block.text = "Hello".to_owned();
    block.citations = Some(vec![read::<TextCitation>(&json!({ "type": "later" }))]);
    let mut made = TextBlock::default();
    made.text = "made".to_owned();
    reply.content[1] = made.into();
    let changed = json!([
        { "type": "text", "text": "Hello", "citations": [{ "type": "later" }], "later": 1 },
        { "type": "text", "text": "made", "citations": null },
    ]);
    assert_eq!(json!(reply)["content"], changed);
    assert_eq!(json!(MessageParam::from(reply))["content"], changed);
}

#[test]
fn a_stored_turn_keeps_its_unknown_blocks() {
    let later = json!({ "type": "later", "text": "a", "page": null });
    let text = json!({ "type": "text", "text": "b" });
    let content = json!([
        { "type": "tool_result", "tool_use_id": "t", "content": [later, text] },
        { "type": "document", "source": { "type": "content", "content": [later, text] } },
        { "type": "document", "source": later },
        later,
    ]);
    let stored = json!({ "role": "user", "content": content });
    let turn: MessageParam = read(&stored);
    let user = variant!(turn, MessageParam::User);
    assert_eq!(variant!(user.content, MessageContentParam::Blocks).len(), 4);
    assert_eq!(json!(turn), stored);
}

#[test]
fn an_invalid_block_in_a_stored_turn_is_an_error() {
    let later = json!({ "type": "later", "text": "a", "page": null });
    let invalid = json!({ "role": "user", "content": [later, { "type": "text", "text": 1 }] });
    let error = serde_json::from_value::<MessageParam>(invalid).unwrap_err();
    assert!(
        error.to_string().starts_with("content[1].text: "),
        "{error}"
    );
}
