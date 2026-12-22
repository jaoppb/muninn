//! Which address a request came from, with and without trusted proxies.

use std::ffi::OsString;
use std::io;
use std::net::IpAddr;

use axum::http::HeaderMap;
use muninn_shared::config::{Config, ConfigError, ConfigErrors, InvalidValue};
use muninn_shared::http::ClientAddress;

/// The configuration with `MUNINN_TRUSTED_PROXIES` set to `proxies`, when there is one.
fn load(proxies: Option<&str>) -> io::Result<Result<Config, ConfigErrors>> {
    let lookup = |name: &str| -> Option<OsString> {
        match name {
            "MUNINN_DATABASE_PATH" => Some("muninn.db".into()),
            "MUNINN_PUBLIC_URL" => Some("http://localhost".into()),
            "MUNINN_MASTER_KEY_FILE" => Some("master.key".into()),
            "MUNINN_TRUSTED_PROXIES" => proxies.map(OsString::from),
            _ => None,
        }
    };
    let runtime = tokio::runtime::Runtime::new()?;
    Ok(runtime.block_on(Config::from_lookup(lookup)))
}

/// The client made of a peer and its `X-Forwarded-For` headers.
fn client(proxies: Option<&str>, peer: &str, forwarded: &[&str]) -> io::Result<String> {
    let config = load(proxies)?.map_err(io::Error::other)?;
    let peer: IpAddr = peer.parse().map_err(io::Error::other)?;
    let mut headers = HeaderMap::new();
    for value in forwarded {
        let value = value.parse().map_err(io::Error::other)?;
        headers.append("x-forwarded-for", value);
    }
    Ok(config
        .proxies()
        .client(peer, &headers)
        .address()
        .to_string())
}

#[test]
fn no_proxy_is_trusted_by_default() {
    let found = client(None, "127.0.0.1", &["203.0.113.9"]).unwrap();
    assert_eq!(found, "127.0.0.1");
}

#[test]
fn the_client_is_the_nearest_address_that_is_not_a_trusted_proxy() {
    let proxies = "10.0.0.0/8, 2001:db8::1";
    let cases: [(&str, &[&str], &str); 7] = [
        ("192.0.2.1", &["203.0.113.9"], "192.0.2.1"),
        ("10.0.0.1", &["203.0.113.9"], "203.0.113.9"),
        ("::ffff:10.0.0.1", &["203.0.113.9:443"], "203.0.113.9"),
        (
            "10.0.0.1",
            &["6.6.6.6, 203.0.113.9", "10.1.1.1"],
            "203.0.113.9",
        ),
        ("2001:db8::1", &["[2001:db8::2]:80"], "2001:db8::2"),
        ("10.0.0.1", &["6.6.6.6, nonsense"], "10.0.0.1"),
        ("10.0.0.1", &[], "10.0.0.1"),
    ];
    for (peer, forwarded, expected) in cases {
        let found = client(Some(proxies), peer, forwarded).unwrap();
        assert_eq!(found, expected, "{peer} {forwarded:?}");
    }
}

#[test]
fn trusted_proxies_must_be_addresses_or_ranges() {
    for wrong in ["proxy.local", "10.0.0.0/33", "10.0.0.1,", "::/129"] {
        let errors = load(Some(wrong)).unwrap().unwrap_err();
        let expected = ConfigError::Invalid {
            variable: "MUNINN_TRUSTED_PROXIES",
            reason: InvalidValue::TrustedProxies,
        };
        assert_eq!(errors.errors(), [expected], "{wrong}");
    }
}

#[test]
fn rate_limits_count_an_ipv4_address_and_an_ipv6_network() {
    let network = |text: &str| ClientAddress::new(text.parse().unwrap()).network();
    assert_eq!(network("2001:db8:1:2::1"), network("2001:db8:1:2:ffff::9"));
    assert_ne!(network("2001:db8:1:2::1"), network("2001:db8:1:3::1"));
    assert_ne!(network("192.0.2.1"), network("192.0.2.2"));
    assert_eq!(network("::ffff:192.0.2.1"), network("192.0.2.1"));
}
