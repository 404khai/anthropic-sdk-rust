// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Requests share neither the calls of a token provider nor its tokens.

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use anthropic::{
    BoxError, Client,
    credentials::{AccessToken, Credentials, TokenRequest},
    platforms::{Builder, Platform},
    transport::{TokioSleep, mock::MockHttpClient},
};
use tokio::{task::JoinHandle, time::sleep};

use crate::{
    common::{mocked::headers, platforms::*},
    platforms::every_platform::with_provider,
};

const SECOND: Duration = Duration::from_secs(1);
const HOUR: Duration = Duration::from_secs(3600);

tokio::task_local! {
    /// Who is calling, as a web server keeps it for each task.
    static USER: &'static str;
}

fn on_clock<P: Platform>(builder: Builder<P>) -> (Client, MockHttpClient) {
    let mock = MockHttpClient::new();
    let client = builder
        .http_client(mock.clone())
        .async_sleep(TokioSleep::new())
        .build();
    (client.unwrap().into(), mock)
}

fn platforms(provider: impl Credentials + Clone) -> Vec<(Client, MockHttpClient)> {
    with_provider(&provider).into_iter().map(on_clock).collect()
}

/// Sends a message in a task of `user`, and returns whether it was answered.
fn send_as(user: &'static str, client: &Client) -> JoinHandle<bool> {
    let call = client.messages().create(hello("claude-sonnet-4-5"));
    let call = call.header("x-user", user);
    tokio::spawn(USER.scope(user, async { call.await.is_ok() }))
}

/// Takes two seconds, and returns the name of the user before and after that time as the token.
/// The tokens have this lifetime.
#[derive(Clone)]
struct OfUser(Option<Duration>);

impl Credentials for OfUser {
    async fn token(&self, _request: TokenRequest) -> Result<AccessToken, BoxError> {
        let before = USER.get();
        sleep(2 * SECOND).await;
        if before == "stranger" {
            return Err("not signed in".into());
        }
        let token = AccessToken::new(format!("{before}-{}", USER.get()));
        Ok(self.0.into_iter().fold(token, AccessToken::expires_in))
    }
}

#[track_caller]
fn assert_own_tokens(mock: &MockHttpClient, requests: &[&str]) {
    let tokens = headers(mock, "authorization").into_iter().flatten();
    let users = headers(mock, "x-user").into_iter().flatten();
    let mut sent: Vec<_> = users.zip(tokens).collect();
    sent.sort();
    let own = |user: &&str| (user.to_string(), format!("Bearer {user}-{user}"));
    assert_eq!(sent, requests.iter().map(own).collect::<Vec<_>>());
}

#[tokio::test(start_paused = true)]
async fn calls_at_the_same_time_get_their_own_tokens() {
    for lifetime in [None, Some(Duration::ZERO), Some(HOUR)] {
        for (client, mock) in platforms(OfUser(lifetime)) {
            for users in [["ada", "bo"], ["ada", "stranger"], ["stranger", "bo"]] {
                mock.push_json(200, MESSAGE).push_json(200, MESSAGE);
                let first = send_as(users[0], &client);
                sleep(SECOND).await;
                let second = send_as(users[1], &client);

                let answered = [first.await.unwrap(), second.await.unwrap()];
                assert_eq!(answered, users.map(|user| user != "stranger"));
            }
            assert_own_tokens(&mock, &["ada", "ada", "bo", "bo"]);
        }
    }
}

#[tokio::test(start_paused = true)]
async fn an_aborted_call_leaves_no_token_to_the_next() {
    for lifetime in [None, Some(Duration::ZERO), Some(HOUR)] {
        for (client, mock) in platforms(OfUser(lifetime)) {
            mock.push_json(200, MESSAGE);
            let aborted = send_as("ada", &client);
            sleep(SECOND).await;
            aborted.abort();
            sleep(10 * SECOND).await;

            assert!(send_as("bo", &client).await.unwrap());
            assert_own_tokens(&mock, &["bo"]);
        }
    }
}

/// Records which rejected token each call was told about.
struct Told(Option<Duration>, Mutex<Vec<Option<String>>>);

impl Credentials for Told {
    async fn token(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
        let mut told = self.1.lock().unwrap();
        told.push(request.refused().map(|token| token.value().to_owned()));
        let token = AccessToken::new(USER.get());
        Ok(self.0.into_iter().fold(token, AccessToken::expires_in))
    }
}

#[tokio::test]
async fn the_provider_is_not_told_of_a_rejected_token() {
    for lifetime in [None, Some(HOUR)] {
        let told = Arc::new(Told(lifetime, Mutex::default()));
        for (client, mock) in platforms(Arc::clone(&told)) {
            mock.push_json(401, "{}").push_json(200, MESSAGE);

            assert!(!send_as("ada", &client).await.unwrap());
            assert!(send_as("bo", &client).await.unwrap());

            let told = std::mem::take(&mut *told.1.lock().unwrap());
            assert_eq!(told, [None, None]);
        }
    }
}
