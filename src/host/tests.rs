// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::sync::{
    Mutex,
    atomic::{AtomicU32, Ordering},
};

use super::*;
use crate::{
    client::Builder,
    error::{ConfigError, RequestError},
    transport::{client_fn, sleep_fn},
};

/// Serves `/things` as `/hosted/things`, signed, and has no `/missing`.
#[derive(Clone, Debug, Default)]
struct Cloud {
    failures: Arc<AtomicU32>,
}

#[derive(Clone, Debug, PartialEq)]
struct Mark;

impl crate::client::Platform for Cloud {
    type Client = Client;
}

impl crate::client::Sealed for Cloud {
    fn settings(&self) -> Option<Arc<dyn PlatformConfig>> {
        Some(Arc::new(self.clone()))
    }

    fn wrap(client: Client) -> Client {
        client
    }
}

impl PlatformConfig for Cloud {
    fn label(&self) -> &'static str {
        "Cloud"
    }

    fn accepts(&self) -> &'static [&'static str] {
        &["api_key"]
    }

    fn authentication(&self) -> &'static str {
        "a cloud key"
    }

    fn resolve(&self, context: &BuildContext<'_>) -> Result<Host, ConfigError> {
        let host = Host::new(
            "cloud",
            "Cloud",
            context.base_url.unwrap_or("https://cloud.test/base"),
            self.clone(),
        )
        .header("x-tenant", "cloud")
        .extension(Mark)
        .adapter(self.clone());
        Ok(match context.credential {
            Some((_, key)) => host.key(key),
            None => host,
        })
    }
}

impl Adapter for Cloud {
    fn prepare<'a>(&'a self, request: &'a mut Request) -> BoxFuture<'a, Result<(), CallError>> {
        Box::pin(async move {
            match request.route() {
                Some("/missing") => {
                    return Err(RequestError::unsupported("not on this cloud").into());
                }
                Some("/stall") => std::future::pending().await,
                Some("/things") => {
                    request.set_route("/hosted/things");
                    if let Some(mut body) = request.json() {
                        let name: Option<String> = body.take("name");
                        body.set_default("hosted", name);
                        request.set_json(&body);
                    }
                }
                Some("/elsewhere") => request.rebase("https://other.test/root")?,
                _ => {}
            }
            let left = self.failures.load(Ordering::Relaxed);
            if left > 0 {
                self.failures.store(left - 1, Ordering::Relaxed);
                return Err(RequestError::no_host_token(
                    "no key yet",
                    crate::transport::BoxError::from("busy").into(),
                )
                .transient(true)
                .into());
            }
            if request.wants_header("authorization") {
                let length = request.bytes().await?.len();
                request.set_secret_header("authorization", &format!("signed {length}"))?;
            }
            request.extensions_mut().insert(Mark);
            Ok(())
        })
    }

    fn authorize<'a>(&'a self, request: &'a mut Request) -> BoxFuture<'a, Result<(), CallError>> {
        Box::pin(async {
            if request.wants_header("authorization") {
                return Err(RequestError::unsupported("each request is signed").into());
            }
            Ok(())
        })
    }

    fn receive(
        &self,
        extensions: &http::Extensions,
        response: http::Response<Body>,
    ) -> http::Response<Body> {
        assert_eq!(extensions.get(), Some(&Mark));
        response.map(|_| Body::from("\"received\""))
    }
}

type Seen = Arc<Mutex<Vec<http::Request<Bytes>>>>;

fn record(seen: &Seen, request: http::Request<Body>) -> http::Request<Body> {
    let request = request.map(|body| body.try_into_bytes().expect("a body in memory"));
    seen.lock().unwrap().push(request.clone());
    request.map(Body::from)
}

fn build<P>(builder: Builder<P>) -> Result<(Client, Seen), ConfigError>
where
    P: crate::client::Platform<Client = Client>,
{
    let seen = Seen::default();
    let wire = Arc::clone(&seen);
    let client = builder
        .http_client(client_fn(move |request, _| {
            drop(record(&wire, request));
            async { Ok(http::Response::new("null")) }
        }))
        .async_sleep(sleep_fn(|_| std::future::ready(())))
        .build()?;
    Ok((client, seen))
}

async fn call(client: &Client, path: &str) -> Result<String, CallError> {
    client
        .post(path)
        .query("q", "1")
        .json_body(&serde_json::json!({ "a": { "b": 1 }, "name": "n" }))
        .await
}

fn header(seen: &Seen, name: &str) -> Option<String> {
    let seen = seen.lock().unwrap();
    let value = seen.last().expect("a request").headers().get(name)?;
    Some(value.to_str().unwrap().to_owned())
}

#[tokio::test]
async fn middleware_sees_the_request_before_the_host_rewrites_and_signs_it() {
    let outside = Seen::default();
    let seen_outside = Arc::clone(&outside);
    let builder = Builder::for_platform(Cloud::default()).middleware(crate::middleware::from_fn(
        move |request, next| {
            let request = record(&seen_outside, request);
            async move { next.run(request).await }
        },
    ));
    let (client, wire) = build(builder).unwrap();

    assert_eq!(call(&client, "/things").await.unwrap(), "received");

    assert_eq!(
        outside.lock().unwrap()[0].uri(),
        "https://cloud.test/base/things?q=1"
    );
    assert_eq!(header(&outside, "authorization"), None);
    assert_eq!(
        wire.lock().unwrap()[0].uri(),
        "https://cloud.test/base/hosted/things?q=1"
    );
    assert_eq!(
        wire.lock().unwrap()[0].body(),
        r#"{"a":{"b":1},"hosted":"n"}"#
    );
    assert_eq!(header(&wire, "authorization").as_deref(), Some("signed 26"));
    assert_eq!(header(&wire, "x-tenant").as_deref(), Some("cloud"));
    assert!(
        header(&wire, "user-agent")
            .unwrap()
            .starts_with("Cloud/Rust ")
    );
}

#[tokio::test]
async fn a_header_of_the_host_replaces_every_value_of_the_default_header() {
    let mut defaults = http::HeaderMap::new();
    for value in ["a", "b"] {
        defaults.append("x-tenant", http::HeaderValue::from_static(value));
    }
    let builder = Builder::for_platform(Cloud::default()).default_headers(defaults);
    let (client, wire) = build(builder).unwrap();
    call(&client, "/things").await.unwrap();
    let wire = wire.lock().unwrap();
    let tenants: Vec<_> = wire[0].headers().get_all("x-tenant").iter().collect();
    assert_eq!(tenants, ["cloud"]);
}

#[tokio::test]
async fn a_request_can_go_to_another_base_url() {
    let (client, wire) = build(Builder::for_platform(Cloud::default())).unwrap();
    call(&client, "/elsewhere").await.unwrap();
    assert_eq!(
        wire.lock().unwrap()[0].uri(),
        "https://other.test/root/elsewhere?q=1"
    );
}

#[tokio::test]
async fn a_call_that_the_host_lacks_is_not_sent() {
    let (client, wire) = build(Builder::for_platform(Cloud::default())).unwrap();
    let error = call(&client, "/missing").await.unwrap_err();
    assert!(
        matches!(&error, CallError::Request(RequestError::Unsupported { .. })),
        "{error:?}"
    );
    assert!(wire.lock().unwrap().is_empty());
}

#[tokio::test]
async fn the_timeout_covers_what_the_host_waits_for() {
    let (client, _) = build(Builder::for_platform(Cloud::default())).unwrap();
    let error = call(&client, "/stall").await.unwrap_err();
    assert!(
        matches!(&error, CallError::Request(RequestError::Credentials(_))),
        "{error:?}"
    );
}

#[tokio::test]
async fn a_body_that_stalls_while_the_host_reads_it_is_a_timeout() {
    let (client, _) = build(Builder::for_platform(Cloud::default())).unwrap();
    let stalled = futures_util::stream::pending::<std::io::Result<Bytes>>();
    let call = client.post::<String>("/things");
    let error = call
        .body("text/plain", Body::from_stream(stalled))
        .await
        .unwrap_err();
    assert!(matches!(error, CallError::Timeout(_)), "{error:?}");
}

#[tokio::test]
async fn an_api_error_of_the_transport_is_retried() {
    let attempts = Arc::new(AtomicU32::new(0));
    let count = Arc::clone(&attempts);
    let client = Builder::for_platform(Cloud::default())
        .http_client(client_fn(move |_, _| {
            count.fetch_add(1, Ordering::Relaxed);
            let status = http::StatusCode::SERVICE_UNAVAILABLE;
            let error = crate::ApiError::new(
                http::Method::GET,
                &http::Uri::from_static("/x"),
                status,
                http::HeaderMap::new(),
                "",
            );
            async { Err::<http::Response<Body>, _>(TransportError::io(CallError::Api(error))) }
        }))
        .async_sleep(sleep_fn(|_| std::future::ready(())))
        .build();
    call(&client.unwrap(), "/things").await.unwrap_err();
    assert_eq!(
        attempts.load(Ordering::Relaxed),
        1 + Client::DEFAULT_MAX_RETRIES
    );
}

#[tokio::test]
async fn a_passing_failure_to_get_credentials_is_retried() {
    for (failures, succeeds) in [(2, true), (3, false)] {
        let cloud = Cloud {
            failures: Arc::new(failures.into()),
        };
        let (client, _) = build(Builder::for_platform(cloud).max_retries(2)).unwrap();
        let outcome = call(&client, "/things").await;
        assert_eq!(outcome.is_ok(), succeeds, "{outcome:?}");
        assert!(outcome.err().is_none_or(|error| error.is_retryable()));
    }
}

#[tokio::test]
async fn an_accepted_credential_is_sent_and_kept_by_a_copy() {
    let (client, _) = build(Builder::for_platform(Cloud::default()).set_api_key("key")).unwrap();
    let (copy, wire) = build(client.to_builder()).unwrap();
    call(&copy, "/things").await.unwrap();
    assert_eq!(
        header(&wire, "authorization").as_deref(),
        Some("Bearer key")
    );
    assert_eq!(copy.platform_extension(), Some(&Mark));
}

#[tokio::test]
async fn only_a_key_is_handed_out_by_a_host_that_signs() {
    let (client, _) = build(Builder::for_platform(Cloud::default())).unwrap();
    let error = client.authorization().await.unwrap_err();
    assert!(
        matches!(error, RequestError::Unsupported { .. }),
        "{error:?}"
    );

    let (client, _) = build(Builder::for_platform(Cloud::default()).set_api_key("key")).unwrap();
    let mut headers = http::HeaderMap::new();
    client.authorization().await.unwrap().apply_to(&mut headers);
    assert_eq!(headers["authorization"], "Bearer key");
}

#[test]
fn a_blank_key_on_a_plain_copy_fails_the_build() {
    let (client, _) = build(Builder::for_platform(Cloud::default())).unwrap();
    let error = build(client.to_builder().set_api_key(" ")).unwrap_err();
    assert!(
        matches!(error, ConfigError::InvalidSetting { .. }),
        "{error:?}"
    );
    assert!(error.to_string().contains("blank"), "{error}");
}

#[test]
fn another_credential_fails_the_build() {
    let (client, _) = build(Builder::for_platform(Cloud::default())).unwrap();
    let builder = client
        .to_builder()
        .credentials(|| async { Ok::<_, std::convert::Infallible>("token") });
    let error = build(builder).unwrap_err();
    assert!(
        matches!(error, ConfigError::UnsupportedCredentials { .. }),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        "ClientBuilder::credentials is not supported with Cloud, which authenticates with a cloud key"
    );
}

#[test]
fn the_host_decides_on_the_base_url_and_its_headers_are_checked_by_the_build() {
    #[derive(Clone, Debug)]
    struct Tenant(&'static str);

    impl crate::client::Sealed for Tenant {
        fn settings(&self) -> Option<Arc<dyn PlatformConfig>> {
            Some(Arc::new(self.clone()))
        }

        fn wrap(client: Client) -> Client {
            client
        }
    }

    impl crate::client::Platform for Tenant {
        type Client = Client;
    }

    impl PlatformConfig for Tenant {
        fn label(&self) -> &'static str {
            "Tenant"
        }

        fn accepts(&self) -> &'static [&'static str] {
            &[]
        }

        fn authentication(&self) -> &'static str {
            "nothing"
        }

        fn resolve(&self, context: &BuildContext<'_>) -> Result<Host, ConfigError> {
            let base_url = format!("{}/tenant", context.base_url.unwrap_or_default());
            Ok(Host::new("tenant", "Tenant", base_url, self.clone()).header("x-tenant", self.0))
        }
    }

    let builder = |tenant| Builder::for_platform(Tenant(tenant)).base_url("https://gateway.test/");
    let (client, _) = build(builder("one")).unwrap();
    assert_eq!(client.base_url(), "https://gateway.test/tenant");
    let error = build(builder("two\nlines")).unwrap_err();
    assert!(
        matches!(error, ConfigError::InvalidHeaderValue { .. }),
        "{error:?}"
    );
}

#[tokio::test]
async fn a_copy_keeps_the_base_url_and_the_key_until_they_are_replaced() {
    let first = Builder::for_platform(Cloud::default())
        .base_url("https://gateway.test")
        .set_api_key("key");
    let (first, _) = build(first).unwrap();
    let (client, wire) = build(first.builder_for(Cloud::default())).unwrap();
    assert_eq!(client.base_url(), "https://gateway.test");
    call(&client, "/things").await.unwrap();
    assert_eq!(
        header(&wire, "authorization").as_deref(),
        Some("Bearer key")
    );

    let mut builder = first.builder_for(Cloud::default());
    builder.drop_copied_credentials();
    builder.drop_copied_base_url();
    let (client, wire) = build(builder).unwrap();
    assert_eq!(client.base_url(), "https://cloud.test/base");
    call(&client, "/things").await.unwrap();
    assert_eq!(header(&wire, "authorization").as_deref(), Some("signed 26"));
}

#[tokio::test]
async fn without_auth_the_host_adds_no_credential() {
    let (client, wire) = build(Builder::for_platform(Cloud::default()).omit_auth()).unwrap();
    call(&client, "/things").await.unwrap();
    assert_eq!(header(&wire, "authorization"), None);
}

#[tokio::test]
async fn a_host_does_not_get_the_query_of_the_base_url_it_replaces() {
    let (own, _) = build(Client::builder().base_url("https://own.test?sig=1")).unwrap();
    let mut builder = own.builder_for(Cloud::default());
    builder.drop_copied_base_url();
    let (client, wire) = build(builder).unwrap();
    call(&client, "/things").await.unwrap();
    assert_eq!(wire.lock().unwrap()[0].uri().query(), Some("q=1"));
}

#[test]
fn a_json_object_keeps_its_order_and_its_values_as_written() {
    let text = r#"{"z":{"b":1.50,"a":[ 1 ]},"y":true,"x":"s"}"#;
    let parse = |text: &'static str| JsonObject::parse(&text.into());
    let mut object = parse(text).unwrap();
    assert_eq!(object.to_vec(), text.as_bytes());
    assert_eq!(object.take::<String>("y"), None);
    object.set_default("x", "ignored");
    object.set("w", 1);
    assert_eq!(
        object.to_vec(),
        br#"{"z":{"b":1.50,"a":[ 1 ]},"x":"s","w":1}"#
    );
    let body = Bytes::from(text.to_owned());
    let _shared = JsonObject::parse(&body).unwrap();
    assert!(!body.is_unique(), "the values are not copied");
    assert_eq!(parse(" { } ").unwrap().to_vec(), b"{}");
    let reserved = parse(r#"{"a":{"$serde_json::private::RawValue":"1"}}"#);
    assert_eq!(reserved.unwrap().get::<serde_json::Value>("a"), None);
    for broken in [
        "",
        "[1]",
        "{",
        "{,}",
        "{}}",
        "{1:1}",
        r#"{"a"}"#,
        r#"{"a":}"#,
        r#"{"a":1,}"#,
        r#"{"a":1"b":2}"#,
        r#"{"a":1}1"#,
        r#"{"a":[}"#,
        r#"{"a":1x}"#,
    ] {
        assert!(parse(broken).is_none(), "{broken}");
    }
}

#[test]
fn text_beside_a_parameter_tells_routes_apart() {
    let matches = |pattern, route| matches_route(pattern, &http::Method::POST, route);
    assert!(matches("POST /jobs/{id}", "/jobs/a:stop"));
    assert!(matches("POST /jobs/{id}:stop", "/jobs/a:stop"));
    assert!(!matches("POST /jobs/{id}:stop", "/jobs/a:start"));
    assert!(matches("POST /jobs/job-{id}", "/jobs/job-a"));
    assert!(!matches("POST /jobs/job-{id}", "/jobs/a"));
}

#[test]
fn a_route_is_the_path_under_the_base_url() {
    assert_eq!(route_under("https://h.test", "/v1/x"), Some("/v1/x"));
    assert_eq!(
        route_under("https://h.test/base", "/base/v1/x"),
        Some("/v1/x")
    );
    assert_eq!(route_under("https://h.test/base", "/basement/x"), None);
    assert_eq!(route_under("https://h.test/base", "/v1/x"), None);
}
