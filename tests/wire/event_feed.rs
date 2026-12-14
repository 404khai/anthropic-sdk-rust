// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A method that always answers with server-sent events.

use futures_util::StreamExt;

use super::*;

fn future_event() -> String {
    let data = r#"{"type":"wire_test_future_event","id":"evt_1"}"#;
    event("wire_test_future_event", data)
}

#[tokio::test]
async fn an_always_on_event_feed_asks_for_an_event_stream_and_decodes_frames() {
    let (base_url, handle) = serve(vec![
        Exchange::new(200, format!("{QUIET_FRAME}{}", future_event())).headers(&[
            ("content-type", "text/event-stream"),
            (REQUEST_ID_HEADER, "req_feed"),
        ]),
    ]);
    let client = wire_client(&base_url, 0);
    let mut stream = open_event_feed(&client)
        .await
        .expect("scripted 200 SSE exchange");
    assert_eq!(stream.status(), 200);
    assert_eq!(stream.request_id(), Some("req_feed"));
    let first = stream
        .next()
        .await
        .expect("the unknown event is an item")
        .expect("an unknown event name decodes into the Unknown arm");
    assert!(
        format!("{first:?}").contains("wire_test_future_event"),
        "{first:?}"
    );
    assert!(stream.next().await.is_none(), "one event, then a clean end");
    drop(stream);
    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 1);
    EVENT_FEED.assert_sent(&recorded[0]);
    assert_eq!(recorded[0].header("accept"), Some("text/event-stream"));
    assert!(
        recorded[0]
            .query_pairs()
            .iter()
            .all(|(name, _)| name != "stream"),
        "no stream discriminator: {}",
        recorded[0].target
    );
}
