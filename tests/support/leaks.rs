// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Finds values that print a secret.

use std::{
    error::Error,
    fmt::Debug,
    sync::{Arc, Mutex},
};

use anthropic::{
    ClientBuilder,
    middleware::{Next, Request, from_fn},
};

use super::*;

pub const SECRET: &str = "hunter2";
/// `SECRET` as text, as bytes, and as the password of `user` in a Basic header.
const FORMS: [&str; 3] = [SECRET, "104,117,110,116,101,114,50", "dXNlcjpodW50ZXIy"];

/// The outputs that contained `SECRET`, each with the name of its case.
#[derive(Default)]
pub struct Leaks(Vec<String>);

impl Leaks {
    pub fn debug(&mut self, case: &str, value: &dyn Debug) {
        self.text(case, format!("{value:?}"));
        self.text(case, format!("{value:#?}"));
    }

    /// Checks the error and each of its sources.
    pub fn error(&mut self, case: &str, error: &(dyn Error + 'static)) {
        for cause in std::iter::successors(Some(error), |&cause| cause.source()) {
            self.text(case, cause.to_string());
            self.debug(case, &cause);
        }
    }

    /// Checks what a client with a secret credential prints: itself, its requests and its errors.
    pub async fn credential(&mut self, case: &str, builder: ClientBuilder) {
        self.debug(case, &builder);
        let (client, ..) = mocked(builder.clone());
        self.debug(case, &client);
        self.debug(case, &client.to_builder());
        self.request(case, builder.clone()).await;
        self.failures(case, builder.max_retries(0)).await;
    }

    #[track_caller]
    pub fn assert_none(self) {
        assert!(self.0.is_empty(), "{}", self.0.join("\n\n"));
    }

    fn text(&mut self, case: &str, text: String) {
        let joined: String = text.split_whitespace().collect();
        if FORMS.iter().any(|form| joined.contains(form)) {
            self.0.push(format!("{case}: {text}"));
        }
    }

    async fn request(&mut self, case: &str, builder: ClientBuilder) {
        let seen = Arc::new(Mutex::new(String::new()));
        let note = Arc::clone(&seen);
        let builder = builder.middleware(from_fn(|request: Request, next: Next| async move {
            let asked = format!("{request:?} {next:?}");
            let response = next.run(request).await;
            *note.lock().unwrap() = format!("{asked} {response:?}");
            response
        }));
        let (client, mock, _) = mocked(builder.default_header("x-gateway-token", SECRET));
        mock.push_response(response(200, &[("set-cookie", SECRET)], REPLY));

        let call = call(&client).append_header("x-listed-token", SECRET);
        answered(call).await.expect(case);

        self.text(case, seen.lock().unwrap().clone());
        let sent = mock.last_request().headers;
        let names = [
            CREDENTIAL_CARRIERS,
            CREDENTIAL_HEADERS,
            &[CREDENTIAL_HEADER],
        ]
        .concat();
        assert!(names.iter().any(|name| sent.contains_key(*name)), "{case}");
        self.debug(case, &sent);
    }

    async fn failures(&mut self, case: &str, builder: ClientBuilder) {
        for (status, content_type, body) in [
            (401, "application/json", "{}"),
            (403, "text/plain", "denied"),
            (500, "text/plain", ""),
            (200, "application/json", "{"),
            (200, "text/event-stream", leak(event("broken", "{"))),
            (
                200,
                "text/event-stream",
                leak(format!("event: {ERROR_EVENT}\ndata: {{}}\n\n")),
            ),
        ] {
            let (client, mock, _) = mocked(builder.clone());
            // Two calls, and each is sent again after a refused token.
            for _ in 0..4 {
                mock.push_response(response(status, &[("content-type", content_type)], body));
            }
            match call(&client).await {
                Ok(_) => assert_eq!(status, 200, "{case}"),
                Err(error) => self.error(case, &error),
            }
            match open_stream(&client).await {
                Ok(mut stream) => {
                    self.debug(case, &stream);
                    self.debug(case, &stream.try_next().await);
                }
                Err(error) => self.error(case, &error),
            }
        }
    }
}
