// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::ConfigError;

use super::*;

#[tokio::test]
async fn a_proxy_gets_plain_requests_whole() {
    let (proxy, seen) = serve(vec![answer(200, "", "1")]);
    let with_password = proxy.replace("http://", "http://user:pass%20word@");
    let client = builder("http://api.invalid")
        .proxy(with_password)
        .build()
        .unwrap();
    get(&client).await.unwrap();
    let seen = seen.lock().unwrap();
    assert_eq!(seen[0].lines[0], "GET http://api.invalid/x HTTP/1.1");
    assert_eq!(
        seen[0].header("proxy-authorization"),
        Some("Basic dXNlcjpwYXNzIHdvcmQ=")
    );
}

#[cfg(any(feature = "rustls", feature = "native-tls"))]
#[tokio::test]
async fn a_proxy_is_asked_for_a_tunnel_to_an_https_host() {
    let (proxy, seen) = serve(vec![answer(403, "", "")]);
    let client = builder("https://api.invalid")
        .proxy(proxy)
        .max_retries(0)
        .build()
        .unwrap();
    let error = get(&client).await.unwrap_err();
    assert!(error.is_connect(), "{error:?}");
    let seen = seen.lock().unwrap();
    assert_eq!(seen[0].lines[0], "CONNECT api.invalid:443 HTTP/1.1");
    assert_eq!(seen[0].header("authorization"), None);
}

#[cfg(not(any(
    feature = "rustls",
    feature = "rustls-no-provider",
    feature = "native-tls"
)))]
#[tokio::test]
async fn without_tls_nothing_is_sent_for_an_https_url() {
    let refused = builder("https://api.invalid").build().unwrap_err();
    assert!(
        matches!(refused, ConfigError::Transport { .. }),
        "{refused:?}"
    );

    let (proxy, seen) = serve(vec![answer(403, "", "")]);
    let plain = builder("http://api.invalid").proxy(proxy).build().unwrap();
    let copy = plain.to_builder().base_url("https://api.invalid");
    let error = get(&copy.max_retries(0).build().unwrap()).await;
    assert!(error.unwrap_err().to_string().contains("needs TLS"));
    assert!(seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn the_proxy_variables_are_obeyed() {
    const TARGET: &str = "PROXY_TEST_TARGET";
    if let Ok(target) = std::env::var(TARGET) {
        let client = builder(&target).max_retries(0).build().unwrap();
        get(&client).await.unwrap_err();
        return;
    }
    // The server is the proxy and the API too: a proxy is asked for the whole URL.
    let (url, seen) = serve((0..6).map(|_| answer(403, "", "")).collect());
    let (url, whole) = (url.as_str(), format!("GET {url}/x HTTP/1.1"));
    let (whole, direct) = (whole.as_str(), "GET /x HTTP/1.1");
    let mut cases = vec![
        ("HTTP_PROXY", "other.invalid", url, whole),
        ("http_proxy", "other.invalid", url, whole),
        ("HTTP_PROXY", "other.invalid,127.0.0.1", url, direct),
    ];
    // Elsewhere, a proxy of the system fills in for the variable that is not set.
    if cfg!(target_os = "linux") {
        cases.push(("ALL_PROXY", "other.invalid", url, whole));
        cases.push(("HTTPS_PROXY", "other.invalid", url, direct));
    }
    if cfg!(any(feature = "rustls", feature = "native-tls")) {
        let tunnel = "CONNECT api.invalid:443 HTTP/1.1";
        cases.push((
            "HTTPS_PROXY",
            "other.invalid",
            "https://api.invalid",
            tunnel,
        ));
    }
    for (number, (variable, no_proxy, target, line)) in cases.into_iter().enumerate() {
        // A process of its own, because the variables hold for all of one.
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().to_lowercase().ends_with("_proxy") {
                child.env_remove(name);
            }
        }
        child.args([
            "network::proxies::the_proxy_variables_are_obeyed",
            "--exact",
        ]);
        child.envs([(variable, url), ("NO_PROXY", no_proxy), (TARGET, target)]);
        let output = child.output().unwrap();
        assert!(output.status.success(), "{variable}: {output:?}");
        let seen = seen.lock().unwrap();
        assert_eq!(seen[number].lines[0], line, "{variable}, not {no_proxy}");
    }
}

#[tokio::test]
async fn no_proxy_outranks_the_proxy_variables() {
    const TARGET: &str = "DIRECT_TEST_TARGET";
    if let Ok(target) = std::env::var(TARGET) {
        let client = builder(&target).no_proxy().build().unwrap();
        get(&client).await.unwrap();
        return;
    }
    let (url, seen) = serve(vec![answer(200, "", "1")]);
    // A process of its own, because the variables hold for all of one.
    let mut child = std::process::Command::new(std::env::current_exe().unwrap());
    child.args([
        "network::proxies::no_proxy_outranks_the_proxy_variables",
        "--exact",
    ]);
    child.env_remove("NO_PROXY").env_remove("no_proxy");
    child.envs(["HTTP_PROXY", "http_proxy", TARGET].map(|name| (name, &url)));
    let output = child.output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(seen.lock().unwrap()[0].lines[0], "GET /x HTTP/1.1");
}

// Without TLS, reqwest refuses the scheme of a SOCKS proxy.
#[cfg(any(feature = "rustls", feature = "native-tls"))]
#[tokio::test]
async fn a_socks_proxy_is_greeted_in_its_protocol() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let proxy = format!("socks5h://{}", listener.local_addr().unwrap());
    let greeting = std::thread::spawn(move || {
        let mut version = [0];
        std::io::Read::read_exact(&mut listener.accept().unwrap().0, &mut version).unwrap();
        version
    });
    let client = builder("http://api.invalid")
        .proxy(proxy)
        .max_retries(0)
        .build()
        .unwrap();
    get(&client).await.unwrap_err();
    assert_eq!(greeting.join().unwrap(), [5]);
}

#[tokio::test]
async fn a_copy_keeps_the_proxy_or_takes_another() {
    let (first, seen_first) = serve(vec![answer(200, "", "1"), answer(200, "", "1")]);
    let (second, seen_second) = serve(vec![answer(200, "", "1")]);
    let client = builder("http://api.invalid").proxy(first).build().unwrap();
    get(&client.to_builder().build().unwrap()).await.unwrap();
    let slower = client
        .to_builder()
        .connect_timeout(Duration::from_secs(9))
        .build()
        .unwrap();
    get(&slower).await.unwrap();
    get(&client.to_builder().proxy(second).build().unwrap())
        .await
        .unwrap();
    assert_eq!(
        (
            seen_first.lock().unwrap().len(),
            seen_second.lock().unwrap().len()
        ),
        (2, 1)
    );
    client
        .to_builder()
        .http_client(ReqwestClient::new())
        .build()
        .unwrap();
}

#[tokio::test]
async fn a_copy_without_a_proxy_connects_directly() {
    // The server is the proxy and the API too: a proxy is asked for the whole URL.
    let (url, seen) = serve(vec![answer(200, "", "1")]);
    let client = builder(&url).proxy(&url).build().unwrap();
    get(&client.to_builder().no_proxy().build().unwrap())
        .await
        .unwrap();
    assert_eq!(seen.lock().unwrap()[0].lines[0], "GET /x HTTP/1.1");
}

#[test]
fn a_proxy_can_speak_http_or_socks() {
    for scheme in ["http", "https", "socks4", "socks4a", "socks5", "socks5h"] {
        let proxy = format!("{scheme}://127.0.0.1:9");
        let built = builder("http://api.invalid").proxy(proxy).build();
        assert!(built.is_ok(), "{scheme}: {built:?}");
    }
}

#[test]
fn a_proxy_that_cannot_be_used_fails_the_build_without_showing_it() {
    for proxy in [
        "",
        "hunter2@proxy:8080",
        "ftp://user:hunter2@proxy",
        "http://user:hunter2@",
        "http://hunter2 host",
        "http://user:hunter2@{proxy}:8080",
        "socks5h://user:hunter2@prøxy",
    ] {
        let builder = builder("http://api.invalid").proxy(proxy);
        assert!(!format!("{builder:?}").contains("hunter2"), "{proxy}");
        let error = builder.build().unwrap_err();
        assert!(matches!(error, ConfigError::InvalidUrl { .. }), "{proxy}");
        assert!(!format!("{error} {error:?}").contains("hunter2"), "{proxy}");
    }
}

#[test]
fn a_proxy_beside_an_http_client_fails_the_build() {
    let own = builder("http://api.invalid").http_client(ReqwestClient::new());
    let client = own.clone().build().unwrap();
    let on_default = builder("http://api.invalid").build().unwrap();
    let given_one = on_default.to_builder().http_client(ReqwestClient::new());
    for builder in [own, client.to_builder(), given_one] {
        let error = builder.proxy("http://proxy.invalid").build().unwrap_err();
        assert!(
            matches!(error, ConfigError::ConflictingSettings { .. }),
            "{error:?}"
        );
    }
}
