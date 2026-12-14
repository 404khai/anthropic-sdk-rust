// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The warnings about deprecated models and settings. Retired models leave the generated tables,
//! so the tests take their models from the tables.

use std::{
    io,
    sync::{Arc, LazyLock, Mutex},
};

use futures_util::{FutureExt, future::BoxFuture};
use serde::de::DeserializeOwned;
use serde_json::json;
use tracing::{Dispatch, Level, instrument::WithSubscriber, subscriber::NoSubscriber};

use crate::{
    Client,
    data::{DEPRECATED_MODELS, MODELS_TO_WARN_WITH_THINKING_ENABLED},
    transport::mock::{InstantSleep, MockHttpClient},
    types::{
        beta,
        messages::{Message, MessageCountTokensParams, MessageCreateParams},
    },
};

fn params<P: DeserializeOwned>(model: &str, thinking: &str) -> P {
    serde_json::from_value(json!({
        "model": model,
        "max_tokens": 2048,
        "messages": [{ "role": "user", "content": "Hello" }],
        "thinking": { "type": thinking, "budget_tokens": 1024 },
    }))
    .unwrap()
}

async fn create(client: &Client, mock: &MockHttpClient, model: &str, thinking: &str) {
    mock.push_message(Message::default());
    let params: MessageCreateParams = params(model, thinking);
    client.messages().create(params).await.unwrap();
}

#[tokio::test]
async fn a_deprecation_is_warned_of_once_by_a_client() {
    let of_model = |model: &str| -> Vec<String> {
        let rows = DEPRECATED_MODELS.iter();
        rows.filter(|(name, _)| *name == model)
            .map(|(_, date)| {
                format!("The model '{model}' is deprecated and will reach end-of-life on {date}")
            })
            .collect()
    };
    let mut cases = vec![("claude-other", "enabled", vec![])];
    for (model, _) in DEPRECATED_MODELS {
        cases.push((model, "adaptive", of_model(model)));
    }
    for model in MODELS_TO_WARN_WITH_THINKING_ENABLED {
        let mut warnings = of_model(model);
        cases.push((model, "adaptive", warnings.clone()));
        warnings.push(format!(
            "Using Claude with {model} and 'thinking.type=enabled' is deprecated"
        ));
        cases.push((model, "enabled", warnings));
    }
    let mock = MockHttpClient::new();
    for (model, thinking, warnings) in cases {
        let client = client(&mock);
        for expected in [warnings, vec![]] {
            let call = create(&client, &mock, model, thinking);
            let ((), log) = logged(Level::WARN, call).await;

            assert_eq!(log.lines().count(), expected.len(), "{model}: {log}");
            for (line, text) in log.lines().zip(expected) {
                assert!(line.contains("WARN") && line.contains(&text), "{line}");
                assert!(line.ends_with(&format!("model={model:?}")), "{line}");
            }
        }
    }
}

#[tokio::test]
async fn a_second_client_warns_again() {
    let Some(&(model, _)) = DEPRECATED_MODELS.last() else {
        return;
    };
    let mock = MockHttpClient::new();
    for _ in 0..2 {
        let client = client(&mock);
        let ((), log) = logged(Level::WARN, create(&client, &mock, model, "adaptive")).await;
        assert!(log.contains(&format!("model={model:?}")), "{log}");
    }
}

#[tokio::test]
async fn a_warning_that_no_subscriber_takes_is_given_later() {
    let Some(&(model, _)) = DEPRECATED_MODELS.last() else {
        return;
    };
    let mock = MockHttpClient::new();
    let client = client(&mock);
    for (level, lines) in [(Level::ERROR, 0), (Level::WARN, 1)] {
        let ((), log) = logged(level, create(&client, &mock, model, "adaptive")).await;
        assert_eq!(log.lines().count(), lines, "{log}");
    }
}

#[tokio::test]
async fn every_method_that_creates_a_message_warns() {
    type Method = fn(Client, MockHttpClient, &str) -> BoxFuture<'static, ()>;
    let Some(&(model, _)) = DEPRECATED_MODELS.last() else {
        return;
    };
    let methods: [(&str, Method, usize); 5] = [
        (
            "create_stream",
            |client, mock, model| {
                mock.push_message_stream(Message::default());
                let params: MessageCreateParams = params(model, "disabled");
                let call = client.messages().create_stream(params);
                async move { drop(call.await.unwrap()) }.boxed()
            },
            1,
        ),
        (
            "beta create",
            |client, mock, model| {
                mock.push_message(Message::default());
                let params: beta::messages::MessageCreateParams = params(model, "disabled");
                let call = client.beta().messages().create(params);
                async move { drop(call.await.unwrap()) }.boxed()
            },
            1,
        ),
        (
            "beta create_stream",
            |client, mock, model| {
                mock.push_message_stream(Message::default());
                let params: beta::messages::MessageCreateParams = params(model, "disabled");
                let call = client.beta().messages().create_stream(params);
                async move { drop(call.await.unwrap()) }.boxed()
            },
            1,
        ),
        (
            "count_tokens",
            |client, mock, model| {
                mock.push_json(200, r#"{"input_tokens":1}"#);
                let params: MessageCountTokensParams = params(model, "enabled");
                let call = client.messages().count_tokens(params);
                async move { drop(call.await.unwrap()) }.boxed()
            },
            0,
        ),
        (
            "count_tokens with thinking",
            |client, mock, model| {
                mock.push_json(200, r#"{"input_tokens":1}"#);
                let model = MODELS_TO_WARN_WITH_THINKING_ENABLED
                    .first()
                    .unwrap_or(&model);
                let params: MessageCountTokensParams = params(model, "enabled");
                let call = client.messages().count_tokens(params);
                async move { drop(call.await.unwrap()) }.boxed()
            },
            0,
        ),
    ];
    for (name, method, lines) in methods {
        let mock = MockHttpClient::new();
        let ((), log) = logged(Level::WARN, method(client(&mock), mock.clone(), model)).await;
        assert_eq!(log.lines().count(), lines, "{name}: {log}");
        assert_eq!(
            log.matches(&format!("model={model:?}")).count(),
            lines,
            "{name}: {log}"
        );
    }
}

#[tokio::test]
async fn the_beta_method_warns_of_enabled_thinking() {
    let Some(&model) = MODELS_TO_WARN_WITH_THINKING_ENABLED.first() else {
        return;
    };
    let mock = MockHttpClient::new();
    let client = client(&mock);
    for (thinking, warns) in [("adaptive", false), ("enabled", true)] {
        mock.push_message(Message::default());
        let params: beta::messages::MessageCreateParams = params(model, thinking);
        let call = client.beta().messages().create(params);

        let (reply, log) = logged(Level::WARN, call).await;

        reply.unwrap();
        assert_eq!(log.contains("'thinking.type=enabled'"), warns, "{log}");
    }
}

fn client(mock: &MockHttpClient) -> Client {
    Client::builder()
        .api_key("my-api-key")
        .http_client(mock.clone())
        .async_sleep(InstantSleep::new())
        .build()
        .unwrap()
}

/// Returns the output of `work` and what the SDK logs meanwhile at `level` and above.
async fn logged<F: IntoFuture>(level: Level, work: F) -> (F::Output, String) {
    // While there is only one subscriber, a thread without it disables each callsite that it is
    // the first to reach, for all threads.
    static TWO: LazyLock<[Dispatch; 2]> =
        LazyLock::new(|| [(); 2].map(|()| Dispatch::new(NoSubscriber::new())));
    LazyLock::force(&TWO);

    let lines = Lines::default();
    let writer = lines.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(format!("anthropic={level}"))
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .without_time()
        .finish();
    let output = work.into_future().with_subscriber(subscriber).await;
    let text = String::from_utf8(lines.0.lock().unwrap().clone()).unwrap();
    (output, text)
}

#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);

impl io::Write for Lines {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
