// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::SystemTime,
};

use tokio::time::{sleep, timeout};

use super::*;
use crate::transport::{TokioSleep, mock::MockHttpClient};

#[tokio::test(start_paused = true)]
async fn a_shared_token_that_a_dropped_call_asked_for_is_used_only_if_still_valid() {
    let [second, hour] = [1, 3600].map(Duration::from_secs);
    for (pause, expiry, used) in [
        (second, None, "token-1"),
        (hour, None, "token-2"),
        (hour, Some(SystemTime::now() - hour), "token-2"),
        (hour, Some(SystemTime::now() + hour * 2), "token-1"),
    ] {
        let asked = Arc::new(AtomicUsize::new(0));
        let source = move || {
            let number = asked.fetch_add(1, Ordering::SeqCst) + 1;
            let token = AccessToken::new(format!("token-{number}"));
            async move {
                sleep(5 * second).await;
                std::io::Result::Ok(expiry.into_iter().fold(token, AccessToken::expires_at))
            }
        };
        let tokens = Tokens::new(source, "no token");
        let client = Client::builder()
            .without_auth()
            .http_client(MockHttpClient::new())
            .async_sleep(TokioSleep::new())
            .build()
            .unwrap();

        assert!(timeout(second, tokens.lease(&client)).await.is_err());
        sleep(pause).await;
        let (lease, _) = tokens.lease(&client).await.unwrap();

        assert_eq!(lease.token.value(), used, "{pause:?} {expiry:?}");
    }
}
