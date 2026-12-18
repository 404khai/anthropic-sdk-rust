// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The default transport sends nothing to a server whose certificate is not valid.
#![cfg(any(feature = "rustls", feature = "native-tls"))]
// rustc's default is 128, and a large program needs most of that itself. If the calls here go over
// this limit ("queries overflow the depth limit!"), box a future inside the client.
#![recursion_limit = "48"]

mod support;

use std::{
    error::Error as _,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    sync::{Arc, OnceLock},
    thread::JoinHandle,
    time::Duration,
};

use anthropic::{CallError, ClientBuilder};
use rustls::{
    NamedGroup, ServerConfig, ServerConnection, SignatureScheme, StreamOwned,
    crypto::aws_lc_rs::default_provider,
    pki_types::{PrivateKeyDer, PrivateSec1KeyDer},
    sign::SigningKey,
};
use serde_json::Value;
use support::builder_with_key;

#[tokio::test]
async fn a_certificate_that_the_system_does_not_trust_is_refused() {
    let server = Server::start(LOOPBACK, YEAR_2049);
    let builder = builder_with_key("key").no_proxy();
    server.assert_refused(builder, &["certificate"]).await;
}

#[cfg(not(feature = "native-tls"))]
#[tokio::test]
async fn the_key_exchange_is_post_quantum() {
    let server = Server::start(LOOPBACK, YEAR_2049);
    let builder = builder_with_key("key").no_proxy();
    // The key exchange comes before the certificate is refused.
    server.get(builder).await.unwrap_err();
    server.received.join().unwrap();
    assert_eq!(server.group.get(), Some(&NamedGroup::X25519MLKEM768));
}

/// macOS and Windows have rules of their own for certificates that a program adds.
#[cfg(all(feature = "reqwest-0_13", target_os = "linux"))]
mod trusted {
    use anthropic::transport::{ReqwestClient, reqwest};

    use super::*;

    // Tag (a DNS name), length, value.
    const OTHER_HOST: &[u8] = b"\x82\x10api.example.test";
    const YEAR_2021: &[u8] = b"210101000000Z";

    fn trusting(server: &Server) -> ClientBuilder {
        let certificate = reqwest::Certificate::from_der(&server.certificate).unwrap();
        let transport =
            ReqwestClient::configure(|builder| builder.tls_certs_merge([certificate]).no_proxy());
        builder_with_key("key").http_client(transport.unwrap())
    }

    #[tokio::test]
    async fn a_valid_certificate_is_accepted() {
        let server = Server::start(LOOPBACK, YEAR_2049);
        assert_eq!(server.get(trusting(&server)).await.unwrap(), 1);
        assert_eq!(server.received.join().unwrap()[0], "GET /x HTTP/1.1");
    }

    #[tokio::test]
    async fn a_certificate_for_another_host_is_refused() {
        let server = Server::start(OTHER_HOST, YEAR_2049);
        let (builder, reasons) = (trusting(&server), ["not valid for name", "mismatch"]);
        server.assert_refused(builder, &reasons).await;
    }

    #[tokio::test]
    async fn an_expired_certificate_is_refused() {
        let server = Server::start(LOOPBACK, YEAR_2021);
        let builder = trusting(&server);
        server.assert_refused(builder, &["expired"]).await;
    }
}

struct Server {
    url: String,
    #[allow(dead_code, reason = "only some builds can trust it")]
    certificate: Vec<u8>,
    /// The head of the request, if one arrived.
    received: JoinHandle<Vec<String>>,
    #[allow(dead_code, reason = "the system's TLS library makes its own choice")]
    group: Arc<OnceLock<NamedGroup>>,
}

impl Server {
    /// Accepts one connection, and answers its request.
    fn start(host: &[u8], expiry: &[u8]) -> Self {
        let (key, provider) = (new_key(), default_provider());
        let signer = provider.key_provider.load_private_key(key.clone_key());
        let certificate = certificate(&*signer.unwrap(), host, expiry);
        let config = ServerConfig::builder_with_provider(Arc::new(provider))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![certificate.clone().into()], key)
            .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("https://{}", listener.local_addr().unwrap());
        let group = Arc::new(OnceLock::new());
        let agreed = Arc::clone(&group);
        let received = std::thread::spawn(move || {
            let (socket, _) = listener.accept().unwrap();
            let patience = Duration::from_secs(10);
            socket.set_read_timeout(Some(patience)).unwrap();
            let connection = ServerConnection::new(Arc::new(config)).unwrap();
            let mut stream = StreamOwned::new(connection, socket);
            let lines = BufReader::new(&mut stream).lines().map_while(Result::ok);
            let head: Vec<_> = lines.take_while(|line| !line.is_empty()).collect();
            if let Some(group) = stream.conn.negotiated_key_exchange_group() {
                agreed.set(group.name()).unwrap();
            }
            if !head.is_empty() {
                let answer = b"HTTP/1.1 200 OK\r\ncontent-length: 1\r\n\r\n1";
                stream.write_all(answer).unwrap();
                stream.flush().unwrap();
            }
            head
        });
        Self {
            url,
            certificate,
            received,
            group,
        }
    }

    async fn get(&self, builder: ClientBuilder) -> Result<Value, CallError> {
        let builder = builder.base_url(&self.url).max_retries(0);
        builder.build().unwrap().get("/x").await
    }

    /// The error has to give one of these reasons. Each TLS library has its own words.
    async fn assert_refused(self, builder: ClientBuilder, reasons: &[&str]) {
        let error = self.get(builder).await.unwrap_err();
        assert!(error.is_connect(), "{error:?}");
        let causes = std::iter::successors(error.source(), |&cause| cause.source());
        let text = causes.fold(error.to_string(), |text, cause| format!("{text}: {cause}"));
        assert!(reasons.iter().any(|reason| text.contains(reason)), "{text}");
        assert!(self.received.join().unwrap().is_empty());
    }
}

// Tags of DER, the encoding of keys and certificates.
const INTEGER: u8 = 0x02;
const BIT_STRING: u8 = 0x03;
const OCTET_STRING: u8 = 0x04;
const UTF8_STRING: u8 = 0x0c;
const UTC_TIME: u8 = 0x17;
const SEQUENCE: u8 = 0x30;
const SET: u8 = 0x31;
const VERSION: u8 = 0xa0;
const CURVE: u8 = 0xa0;
const EXTENSIONS: u8 = 0xa3;

// Object identifiers, with their tag and length.
const ECDSA_WITH_SHA384: &[u8] = b"\x06\x08\x2a\x86\x48\xce\x3d\x04\x03\x03";
const P384: &[u8] = b"\x06\x05\x2b\x81\x04\x00\x22";
const COMMON_NAME: &[u8] = b"\x06\x03\x55\x04\x03";
const SUBJECT_ALT_NAME: &[u8] = b"\x06\x03\x55\x1d\x11";

// The host that a certificate is for: tag (an IP address), length, value.
const LOOPBACK: &[u8] = b"\x87\x04\x7f\x00\x00\x01";

const YEAR_2049: &[u8] = b"491231000000Z";

fn der(tag: u8, parts: &[&[u8]]) -> Vec<u8> {
    let content = parts.concat();
    let head = match u16::try_from(content.len()).unwrap().to_be_bytes() {
        [0, low @ ..0x80] => vec![tag, low],
        [0, low] => vec![tag, 0x81, low],
        [high, low] => vec![tag, 0x82, high, low],
    };
    [head, content].concat()
}

/// A new key, made here so that the repository holds no private key.
fn new_key() -> PrivateKeyDer<'static> {
    let mut secret = [0; 48];
    default_provider().secure_random.fill(&mut secret).unwrap();
    secret[0] &= 0x7f; // below the order of the curve
    let secret = der(OCTET_STRING, &[&secret]);
    let version = der(INTEGER, &[&[1]]);
    let key = der(SEQUENCE, &[&version, &secret, &der(CURVE, &[P384])]);
    PrivateSec1KeyDer::from(key).into()
}

/// A self-signed certificate.
fn certificate(key: &dyn SigningKey, host: &[u8], expiry: &[u8]) -> Vec<u8> {
    let algorithm = der(SEQUENCE, &[ECDSA_WITH_SHA384]);
    let issuer = der(SEQUENCE, &[COMMON_NAME, &der(UTF8_STRING, &[b"test"])]);
    let issuer = der(SEQUENCE, &[&der(SET, &[&issuer])]);
    // macOS limits the lifetime of certificates that start after June 2019.
    let start = der(UTC_TIME, &[b"190101000000Z"]);
    let hosts = der(OCTET_STRING, &[&der(SEQUENCE, &[host])]);
    let extension = der(SEQUENCE, &[SUBJECT_ALT_NAME, &hosts]);
    let signed = der(
        SEQUENCE,
        &[
            &der(VERSION, &[&der(INTEGER, &[&[2]])]),
            &der(INTEGER, &[&[1]]),
            &algorithm,
            &issuer,
            &der(SEQUENCE, &[&start, &der(UTC_TIME, &[expiry])]),
            &issuer,
            key.public_key().unwrap().as_ref(),
            &der(EXTENSIONS, &[&der(SEQUENCE, &[&extension])]),
        ],
    );
    let signer = key.choose_scheme(&[SignatureScheme::ECDSA_NISTP384_SHA384]);
    let signature = signer.unwrap().sign(&signed).unwrap();
    let signature = der(BIT_STRING, &[&[0], &signature]);
    der(SEQUENCE, &[&signed, &algorithm, &signature])
}
