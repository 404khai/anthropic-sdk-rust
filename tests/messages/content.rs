// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Helper methods on messages, blocks and content.

use anthropic::{
    transport::{http, mock::MockHttpClient},
    types::{
        beta::messages::{
            BetaBase64ImageSourceMediaType, BetaContentBlock, BetaImageBlockParam, BetaMessage,
            BetaMessageStreamEvent, BetaRequestDocumentBlock, BetaToolUseBlock,
            MessageCreateParams as BetaMessageCreateParams,
        },
        messages::{
            Base64ImageSourceMediaType, ContentBlock, DocumentBlockParam, ImageBlockParam, Message,
            MessageCreateParams, MessageStreamEvent, Model, StopReason, TextBlock,
            ToolResultBlockParamContent, ToolUseBlock,
        },
    },
};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::messages::support::{fallback, message, params, read, text_block, tool_use};

#[derive(Debug, Deserialize, PartialEq)]
struct Weather {
    city: String,
}

fn reply<M: DeserializeOwned>(content: &Value, usage: &Value) -> M {
    let mut reply = message();
    reply["content"] = content.clone();
    reply["usage"] = usage.clone();
    read(&reply)
}

fn usage() -> Value {
    json!({ "input_tokens": 9, "output_tokens": 4 })
}

fn call(input: &Value) -> ToolUseBlock {
    read(&tool_use("toolu_1", "weather", input.clone()))
}

#[test]
fn text_joins_the_text_blocks() {
    let cases = [
        (json!([]), ""),
        (json!([{ "type": "text", "text": "Hello" }]), "Hello"),
        (
            json!([
                { "type": "thinking", "thinking": "Hm", "signature": "c2ln" },
                { "type": "text", "text": "The grass is " },
                { "type": "text", "text": "green", "citations": [] },
                { "type": "tool_use", "id": "toolu_1", "name": "weather", "input": {} },
                { "type": "future_block", "text": "not text" },
                { "type": "text", "text": "." },
            ]),
            "The grass is green.",
        ),
    ];
    for (content, text) in cases {
        assert_eq!(reply::<Message>(&content, &usage()).text(), text);
        assert_eq!(reply::<BetaMessage>(&content, &usage()).text(), text);
    }
}

#[test]
fn tool_uses_yields_client_tool_calls() {
    let content = json!([
        { "type": "text", "text": "Let me look." },
        { "type": "tool_use", "id": "toolu_1", "name": "weather", "input": { "city": "Paris" } },
        {
            "type": "server_tool_use",
            "id": "srvtoolu_1",
            "name": "web_search",
            "input": { "query": "rain" },
        },
        {
            "type": "mcp_tool_use",
            "id": "mcptoolu_1",
            "name": "echo",
            "server_name": "s",
            "input": {},
        },
        { "type": "tool_use", "id": "toolu_2", "name": "weather", "input": { "city": "Rome" } },
    ]);
    let message: Message = reply(&content, &usage());
    let cities = message
        .tool_uses()
        .map(|call| call.parse_input::<Weather>().unwrap().city);
    assert_eq!(cities.collect::<Vec<_>>(), ["Paris", "Rome"]);
    assert_eq!(message.tool_uses().next_back().unwrap().id, "toolu_2");

    let message: BetaMessage = reply(&content, &usage());
    let ids: Vec<_> = message.tool_uses().map(|call| call.id.as_str()).collect();
    assert_eq!(ids, ["toolu_1", "toolu_2"]);
}

#[test]
fn tool_uses_ignore_the_calls_before_the_last_fallback() {
    let call = |id: &str| tool_use(id, "weather", json!({}));
    let fallback = fallback("a", "b");
    let cases = [
        (json!([call("1"), fallback, call("2")]), vec!["2"]),
        (
            json!([call("1"), fallback, call("2"), fallback, call("3")]),
            vec!["3"],
        ),
        (json!([call("1"), fallback]), vec![]),
    ];
    for (content, expected) in cases {
        let message: Message = reply(&content, &usage());
        let ids: Vec<_> = message.tool_uses().map(|call| call.id.as_str()).collect();
        assert_eq!(ids, expected);

        let message: BetaMessage = reply(&content, &usage());
        let ids: Vec<_> = message.tool_uses().map(|call| call.id.as_str()).collect();
        assert_eq!(ids, expected);
    }
}

#[test]
fn every_kind_of_call_parses_its_input() {
    let input = json!({ "city": "Paris" });
    let content = json!([
        { "type": "tool_use", "id": "toolu_1", "name": "weather", "input": input },
        { "type": "server_tool_use", "id": "srvtoolu_1", "name": "web_search", "input": input },
        {
            "type": "mcp_tool_use",
            "id": "mcptoolu_1",
            "name": "echo",
            "server_name": "s",
            "input": input,
        },
    ]);
    let stable: Message = reply(&content, &usage());
    let beta: BetaMessage = reply(&content, &usage());
    let inputs: [Weather; 5] = [
        variant!(stable.content[0], ContentBlock::ToolUse).parse_input(),
        variant!(stable.content[1], ContentBlock::ServerToolUse).parse_input(),
        variant!(beta.content[0], BetaContentBlock::ToolUse).parse_input(),
        variant!(beta.content[1], BetaContentBlock::ServerToolUse).parse_input(),
        variant!(beta.content[2], BetaContentBlock::McpToolUse).parse_input(),
    ]
    .map(Result::unwrap);
    assert_eq!(inputs.map(|input| input.city), ["Paris"; 5]);
}

#[test]
fn input_can_be_borrowed() {
    #[derive(Deserialize)]
    struct Borrowed<'a> {
        city: &'a str,
    }

    let call = call(&json!({ "city": "Paris" }));
    assert_eq!(call.parse_input::<Borrowed>().unwrap().city, "Paris");
}

#[test]
fn empty_input_is_not_read_as_null() {
    call(&json!({})).parse_input::<Weather>().unwrap_err();
    call(&json!({}))
        .parse_input::<Option<Weather>>()
        .unwrap_err();
}

#[test]
fn empty_input_is_read_as_a_unit_struct() {
    #[derive(Debug, Deserialize)]
    struct Unit;
    #[derive(Debug, Deserialize)]
    struct Newtype(Unit);

    let empty = call(&json!({}));
    empty.parse_input::<Unit>().unwrap();
    let Newtype(Unit) = empty.parse_input().unwrap();
    empty.parse_input::<()>().unwrap();
    empty.parse_input::<Option<Unit>>().unwrap_err();
    call(&json!({ "city": "Paris" }))
        .parse_input::<Unit>()
        .unwrap_err();
}

#[test]
fn input_of_another_shape_is_an_error_that_names_the_field() {
    for (input, message) in [
        (json!({ "town": "Paris" }), "missing field `city`"),
        (json!({ "city": 7 }), "city: invalid type"),
    ] {
        let parsed = call(&input).parse_input::<Weather>();
        let Err(error) = parsed else {
            panic!("{parsed:?}");
        };
        let expected = format!("could not parse the input of the tool call: {message}");
        assert!(error.to_string().starts_with(&expected), "{error}");
        assert_eq!(error.raw_text(), input.to_string());
    }
}

#[test]
fn input_with_the_key_that_serde_json_reserves_is_an_error() {
    // serde_json would read this object as the list that its text holds.
    let input = json!({ "a": { "$serde_json::private::RawValue": "[1]" } });
    let error = call(&input).parse_input::<Value>().unwrap_err();
    assert_eq!(error.raw_text(), input.to_string());
}

#[test]
fn input_that_is_not_an_object_is_an_error() {
    let cases = [
        (json!("text"), "\"text\""),
        (json!([]), "[]"),
        (json!(null), "null"),
    ];
    for (input, text) in cases {
        let Err(error) = call(&input).parse_input::<Value>() else {
            panic!("{input}");
        };
        assert_eq!(error.raw_text(), text);
    }
}

#[test]
fn from_bytes_encodes_base64() {
    let bytes = [0xfb_u8, 0xff, 0xfe, 0x01];
    let image = json!({
        "type": "image",
        "source": { "type": "base64", "media_type": "image/png", "data": "+//+AQ==" },
    });
    assert_eq!(
        json!(ImageBlockParam::from_bytes(
            bytes,
            Base64ImageSourceMediaType::Png
        )),
        image
    );
    assert_eq!(
        json!(BetaImageBlockParam::from_bytes(
            bytes,
            BetaBase64ImageSourceMediaType::Png
        )),
        image
    );

    let pdf = json!({
        "type": "document",
        "source": { "type": "base64", "media_type": "application/pdf", "data": "+//+AQ==" },
    });
    assert_eq!(json!(DocumentBlockParam::from_pdf_bytes(bytes)), pdf);
    assert_eq!(json!(BetaRequestDocumentBlock::from_pdf_bytes(bytes)), pdf);
}

#[test]
fn from_base64_does_not_encode_again() {
    let (bytes, data) = ([0xfb_u8, 0xff, 0xfe, 0x01], "+//+AQ==");
    assert_eq!(
        ImageBlockParam::from_base64(data, Base64ImageSourceMediaType::Png),
        ImageBlockParam::from_bytes(bytes, Base64ImageSourceMediaType::Png)
    );
    assert_eq!(
        BetaImageBlockParam::from_base64(data, BetaBase64ImageSourceMediaType::Png),
        BetaImageBlockParam::from_bytes(bytes, BetaBase64ImageSourceMediaType::Png)
    );
    assert_eq!(
        DocumentBlockParam::from_pdf_base64(data),
        DocumentBlockParam::from_pdf_bytes(bytes)
    );
    assert_eq!(
        BetaRequestDocumentBlock::from_pdf_base64(data),
        BetaRequestDocumentBlock::from_pdf_bytes(bytes)
    );
}

#[test]
fn image_and_document_constructors_set_the_source() {
    let expected = [
        json!({ "type": "image", "source": { "type": "url", "url": "https://example.com/a.png" } }),
        json!({ "type": "image", "source": { "type": "file", "file_id": "file_1" } }),
        json!({
            "type": "document",
            "source": { "type": "url", "url": "https://example.com/a.pdf" },
        }),
        json!({ "type": "document", "source": { "type": "file", "file_id": "file_1" } }),
        json!({
            "type": "document",
            "source": { "type": "text", "media_type": "text/plain", "data": "Hello" },
        }),
    ];
    let stable = [
        json!(ImageBlockParam::from_url("https://example.com/a.png")),
        json!(ImageBlockParam::from_file_id("file_1")),
        json!(DocumentBlockParam::from_pdf_url(
            "https://example.com/a.pdf"
        )),
        json!(DocumentBlockParam::from_file_id("file_1")),
        json!(DocumentBlockParam::from_text("Hello")),
    ];
    assert_eq!(stable, expected);
    let beta = [
        json!(BetaImageBlockParam::from_url("https://example.com/a.png")),
        json!(BetaImageBlockParam::from_file_id("file_1")),
        json!(BetaRequestDocumentBlock::from_pdf_url(
            "https://example.com/a.pdf"
        )),
        json!(BetaRequestDocumentBlock::from_file_id("file_1")),
        json!(BetaRequestDocumentBlock::from_text("Hello")),
    ];
    assert_eq!(beta, expected);
}

#[test]
fn result_and_error_result_answer_the_call() {
    let mut call = call(&json!({}));
    assert_eq!(
        json!(call.result("Sunny")),
        json!({ "type": "tool_result", "tool_use_id": "toolu_1", "content": "Sunny" })
    );
    call.toolset_name = Some("browser".into());
    assert_eq!(
        json!(call.error_result("No such city")),
        json!({
            "type": "tool_result",
            "tool_use_id": "toolu_1",
            "content": "No such city",
            "is_error": true,
            "toolset_name": "browser",
        })
    );
    let beta: BetaToolUseBlock = read(&json!(call));
    assert_eq!(json!(beta.result("a")), json!(call.result("a")));
    assert_eq!(json!(beta.error_result("a")), json!(call.error_result("a")));
}

#[test]
fn text_delta_is_the_text_of_a_text_delta() {
    let delta = |delta: Value| json!({ "type": "content_block_delta", "index": 0, "delta": delta });
    for (event, text) in [
        (
            delta(json!({ "type": "text_delta", "text": "a" })),
            Some("a"),
        ),
        (
            delta(json!({ "type": "thinking_delta", "thinking": "a" })),
            None,
        ),
        (json!({ "type": "message_stop" }), None),
    ] {
        assert_eq!(read::<MessageStreamEvent>(&event).text_delta(), text);
        assert_eq!(read::<BetaMessageStreamEvent>(&event).text_delta(), text);
    }
}

#[test]
fn a_result_given_as_json_is_sent_as_text() {
    for (given, sent) in [
        (json!("Sunny"), json!("Sunny")),
        (json!({ "degrees": 21 }), json!(r#"{"degrees":21}"#)),
        (json!(null), json!("null")),
    ] {
        assert_eq!(json!(call(&json!({})).result(given))["content"], sent);
    }
}

#[test]
fn tool_result_content_collects_strings() {
    let collected: ToolResultBlockParamContent = ["a", "b"].into_iter().collect();
    assert_eq!(json!(collected), json!([text_block("a"), text_block("b")]));
}

#[tokio::test]
async fn a_message_keeps_its_request_ids() {
    let mock = MockHttpClient::new();
    let response = http::Response::builder()
        .header("request-id", "req_1")
        .header("anthropic-workspace-id", "wrkspc_1");
    mock.push_response(response.body(message().to_string()).unwrap());
    let reply = mock.client().messages().create(params()).await.unwrap();
    assert_eq!(reply.request_id(), Some("req_1"));
    assert_eq!(reply.clone().request_id(), Some("req_1"));
    assert_eq!(reply.request_workspace_id(), Some("wrkspc_1"));
    let stored: Message = read(&message());
    assert_eq!(stored.request_id(), None);
    assert_eq!(stored, reply, "the ids are not compared");
    assert_eq!(json!(reply), message());
}

#[test]
fn a_default_message_is_valid_and_round_trips() {
    let mut text = TextBlock::default();
    text.text = "Hi".to_owned();
    let mut reply = Message::default();
    reply.content.push(text.into());
    reply.stop_reason = Some(StopReason::EndTurn);
    reply.model = Model::ClaudeOpus5_5;
    let written = json!(reply);
    assert_eq!(written["content"][0]["text"], "Hi");
    assert_eq!(written["usage"]["input_tokens"], 0);
    serde_json::from_value::<Message>(written).unwrap();
}

#[test]
fn messages_and_params_are_send_and_sync() {
    fn assert_send_sync<T: Clone + Send + Sync + 'static>() {}
    assert_send_sync::<(
        Message,
        MessageCreateParams,
        BetaMessage,
        BetaMessageCreateParams,
    )>();
}

#[test]
fn debug_prints_the_fields_that_were_received() {
    let block: TextBlock = read(&json!({ "type": "text", "text": "Hi!", "mood": "sunny" }));
    assert_eq!(
        format!("{block:?}"),
        r#"TextBlock { citations: None, text: "Hi!", extra_fields: {"mood": String("sunny")} }"#
    );
}

#[test]
fn debug_prints_the_size_of_base64() {
    let image = ImageBlockParam::from_bytes([0; 300], Base64ImageSourceMediaType::Png);
    let printed = format!("{image:?}");
    assert!(printed.contains("data: <400 bytes of base64>"), "{printed}");
}

#[cfg(feature = "managed-agents")]
#[test]
fn debug_prints_the_size_of_base64_in_session_events() {
    use anthropic::types::beta::sessions::events::{
        BetaManagedAgentsBase64DocumentSource, BetaManagedAgentsBase64ImageSource,
    };

    let image = BetaManagedAgentsBase64ImageSource::builder()
        .media_type("image/png")
        .data("AAAA")
        .build();
    let document = BetaManagedAgentsBase64DocumentSource::builder()
        .media_type("application/pdf")
        .data("AAAA")
        .build();
    for printed in [format!("{image:?}"), format!("{document:?}")] {
        assert!(printed.contains("data: <4 bytes of base64>"), "{printed}");
    }
}

#[test]
fn debug_omits_unset_header_params() {
    let printed = |params| format!("{params:?}");
    let unset = printed(params());
    assert!(!unset.contains("user_profile_id"), "{unset}");
    let set = printed(params().user_profile_id("p"));
    assert!(set.contains("user_profile_id"), "{set}");
}
