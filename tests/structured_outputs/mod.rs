// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Structured outputs.

/// The value inside a variant, or a panic that shows what came instead.
macro_rules! variant {
    ($value:expr, $variant:path) => {
        match &$value {
            $variant(inner) => inner,
            other => panic!("{other:?}"),
        }
    };
}

#[cfg(feature = "schemars")]
mod limits;
#[cfg(feature = "schemars")]
mod parse;

use anthropic::{
    Error,
    error::ParseJsonError,
    transport::mock::MockHttpClient,
    types::{
        beta::messages::{BetaMessage, BetaStopReason},
        messages::{ContentBlock, Message, OutputError},
    },
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::common::{events, messages::*};

#[derive(Debug, PartialEq, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
struct Order {
    item: String,
    count: u32,
}

const ORDER: &str = r#"{"item": "tea", "count": 2}"#;

fn tea() -> Order {
    Order {
        item: "tea".into(),
        count: 2,
    }
}

fn message(stop_reason: &str, content: impl IntoIterator<Item = Value>) -> Message {
    serde_json::from_value(reply("msg_1", stop_reason, content)).unwrap()
}

/// Parses the reply as a stable and as a beta message, which have to agree.
fn output_of(stop_reason: &str, content: Vec<Value>) -> Result<Value, String> {
    let reply = reply("msg_1", stop_reason, content);
    let beta: BetaMessage = serde_json::from_value(reply.clone()).unwrap();
    let stable: Message = serde_json::from_value(reply).unwrap();
    let output = stable.parse_output().map_err(|error| error.to_string());
    assert_eq!(
        beta.parse_output().map_err(|error| error.to_string()),
        output
    );
    output
}

fn mismatch<T: std::fmt::Debug, R: AsRef<str> + std::fmt::Debug>(
    output: Result<T, OutputError<R>>,
) -> ParseJsonError {
    variant!(output.unwrap_err(), OutputError::Mismatch).clone()
}

#[test]
fn the_output_is_the_last_text_block_that_is_not_blank() {
    let thinking = json!({ "type": "thinking", "thinking": "{}", "signature": "s" });
    let content = vec![
        text_block("[1]"),
        text_block("[2]"),
        text_block("\n"),
        thinking,
    ];
    assert_eq!(output_of("end_turn", content), Ok(json!([2])));

    let message = message("end_turn", [ORDER, "{}"].map(text_block));
    assert_eq!(mismatch(message.parse_output::<Order>()).raw_text(), "{}");
    let first = variant!(message.content[0], ContentBlock::Text);
    assert_eq!(first.parse_output::<Order>().unwrap(), tea());
}

#[test]
fn a_lone_surrogate_in_the_output_is_replaced() {
    let content = vec![text_block(r#"{"item": "tea \ud83d", "count": 2}"#)];
    let output = output_of("end_turn", content);
    assert_eq!(output, Ok(json!({ "item": "tea \u{fffd}", "count": 2 })));
}

#[test]
fn a_message_without_text_has_no_output() {
    let fallback = json!({
        "type": "fallback",
        "from": { "model": "a" },
        "to": { "model": "b" },
        "trigger": { "type": "refusal" },
    });
    for content in [
        vec![],
        vec![text_block(" ")],
        vec![text_block(ORDER), fallback],
    ] {
        let error = output_of("end_turn", content).unwrap_err();
        assert!(error.starts_with("the reply has no text"), "{error}");
    }
    let output = message("end_turn", []).parse_output::<Order>();
    assert!(matches!(output, Err(OutputError::NoText { .. })));
}

#[test]
fn an_unfinished_message_has_no_output_even_if_its_text_parses() {
    for reason in [
        "max_tokens",
        "tool_use",
        "pause_turn",
        "server_timeout",
        "model_context_window_exceeded",
        "compaction",
        "schema_enforcement_failed",
    ] {
        let error = output_of(reason, vec![text_block("[1]")]).unwrap_err();
        assert!(
            error.ends_with(&format!("(stop reason: {reason})")),
            "{error}"
        );
    }
}

#[test]
fn a_refusal_has_no_output_even_if_its_text_parses() {
    let error = output_of("refusal", vec![text_block("[1]")]).unwrap_err();
    assert_eq!(error, "the model refused to answer");
}

#[test]
fn a_new_stop_reason_has_an_output_only_if_the_last_block_is_whole() {
    let output = output_of("added_later", vec![text_block("[1]"), text_block(" ")]);
    assert_eq!(output, Ok(json!([1])));
    for content in [
        vec![],
        vec![text_block("[1")],
        vec![text_block("12")],
        vec![text_block("[1]"), tool_use("toolu_1", "n", json!({}))],
    ] {
        let error = output_of("added\nlater", content).unwrap_err();
        assert!(error.ends_with(r"(stop reason: added\nlater)"), "{error}");
    }
}

#[test]
#[ignore = "a tripwire: ./scripts/tripwires runs it"]
fn tripwire_known_stop_reasons() {
    let known = [
        "end_turn",
        "max_tokens",
        "stop_sequence",
        "tool_use",
        "pause_turn",
        "server_timeout",
        "compaction",
        "refusal",
        "model_context_window_exceeded",
        "schema_enforcement_failed",
    ];
    let what_to_do = "sort the reason in `output` in helpers/messages/parsed/mod.rs";
    assert_eq!(BetaStopReason::values(), known, "{what_to_do}");
}

#[test]
fn a_missing_output_becomes_the_variant_that_fits() {
    let lifted = |reason, text| {
        let message = message(reason, [text_block(text)]);
        <Error>::from(message.parse_output::<u32>().unwrap_err())
    };
    assert!(matches!(lifted("end_turn", "x"), Error::ParseJson(_)));
    let boxed = message("end_turn", [text_block("x")]).parse_output::<u32>();
    assert!(matches!(
        Error::other(boxed.unwrap_err()),
        Error::ParseJson(_)
    ));
    let refusal = message("refusal", []).parse_output::<u32>().unwrap_err();
    assert!(matches!(lifted("refusal", "1"), Error::Refusal(_)));
    let inner = variant!(refusal, OutputError::Refusal).clone();
    assert!(matches!(Error::other(inner), Error::Refusal(_)));
    assert!(matches!(Error::other(refusal), Error::Refusal(_)));
    for error in [lifted("max_tokens", "1"), lifted("end_turn", "")] {
        assert!(matches!(error, Error::Other(_)), "{error:?}");
        assert!(error.is::<OutputError>() && !error.is_retryable());
    }
}

#[test]
fn a_message_without_a_stop_reason_is_parsed() {
    let without_reason = |text| {
        let mut message = message("end_turn", [text_block(text)]);
        message.stop_reason = None;
        message
    };
    let output = without_reason(ORDER).parse_output::<Order>();
    assert_eq!(output.unwrap(), tea());
    mismatch(without_reason("not JSON").parse_output::<Order>());
    let cut = without_reason(r#"{"item":"te"#).parse_output::<Order>();
    assert!(matches!(cut, Err(OutputError::Incomplete { .. })));
    mismatch(without_reason("the answer is 4").parse_output::<Order>());
    for text in ["12", "12.", "-", r#"{"count": 12."#] {
        let cut = without_reason(text).parse_output::<f64>();
        assert!(matches!(cut, Err(OutputError::Incomplete { .. })), "{text}");
    }
    for next in [tool_use("toolu_1", "n", json!({})), text_block("")] {
        let mut draft = message("end_turn", [text_block(ORDER), next]);
        draft.stop_reason = None;
        let draft = draft.parse_output::<Order>();
        assert!(matches!(draft, Err(OutputError::Incomplete { .. })));
    }
}

#[tokio::test]
async fn the_error_for_a_stream_that_breaks_off_has_the_request_id() {
    let mock = MockHttpClient::new();
    let reply = reply("msg_1", "end_turn", [text_block(ORDER)]);
    for _ in 0..2 {
        // The last event that arrives is the first word of the text.
        let received = events::frames(&events::events_of(&reply)[..3]);
        mock.push_response(events::event_stream(events::then_reset(received)));
    }
    let client = mock.client();
    let call = client.messages().create_stream(params()).accumulate();
    let mut stable = call.await.unwrap();
    while let Ok(Some(_)) = stable.try_next().await {}
    let output = stable.message_so_far().unwrap().parse_output::<Order>();
    let stable = output.unwrap_err();
    let beta = client.beta().messages().create_stream(beta_params());
    let mut beta = beta.accumulate().await.unwrap();
    while let Ok(Some(_)) = beta.try_next().await {}
    let output = beta.message_so_far().unwrap().parse_output::<Order>();
    let beta = output.unwrap_err();

    assert!(matches!(&stable, OutputError::Incomplete { .. }));
    assert!(matches!(&beta, OutputError::Incomplete { .. }));
    for error in [<Error>::from(stable), beta.into()] {
        assert_eq!(error.request_id(), Some("req_1"));
        assert!(
            error.to_string().ends_with("(request_id: req_1)"),
            "{error}"
        );
    }
}

#[test]
fn a_text_that_does_not_parse_is_an_error() {
    for (stop_reason, output, reason) in [
        ("end_turn", "not JSON", "expected ident"),
        (
            "stop_sequence",
            r#"{"item": "tea"}"#,
            "missing field `count`",
        ),
        (
            "end_turn",
            r#"{"item": "tea", "count": -1}"#,
            "count: invalid value",
        ),
        (
            "end_turn",
            r#"{"item": "tea", "count": 2} x"#,
            "trailing characters",
        ),
        (
            "end_turn",
            r#"{"item": "tea", "count": 2, "$serde_json::private::RawValue": ""}"#,
            "serde_json reserves the key",
        ),
    ] {
        let message = message(stop_reason, [text_block(output)]);
        let error = mismatch(message.parse_output::<Order>());
        let expected = format!("could not parse the structured output: {reason}");
        assert!(error.to_string().starts_with(&expected), "{error}");
        assert_eq!(error.raw_text(), output);
    }
}

#[test]
fn a_parse_error_has_the_serde_json_error_as_its_source() {
    let message = message("end_turn", [text_block("not JSON")]);
    let error = message.parse_output::<Order>().unwrap_err();
    let error = <Error>::from(error);
    let source: &serde_json::Error = error.downcast_ref().unwrap();
    assert!(source.is_syntax());
    assert_eq!((source.line(), source.column()), (1, 2));
}
