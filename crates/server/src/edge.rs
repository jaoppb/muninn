//! What the server knows about where it is reached from.

use muninn_shared::config::{Config, TrustedProxies};

/// The app's origin and the proxies in front of it.
#[derive(Debug, Clone)]
pub struct Edge {
    origin: String,
    proxies: TrustedProxies,
}

impl Edge {
    /// As configured: the origin of `MUNINN_PUBLIC_URL` as a browser writes it.
    #[must_use]
    pub fn new(config: &Config) -> Self {
        let url = config.server().public_url().as_str();
        Self {
            origin: url.trim_end_matches('/').to_owned(),
            proxies: config.proxies().clone(),
        }
    }

    pub(super) fn origin(&self) -> &str {
        &self.origin
    }

    pub(super) fn secure(&self) -> bool {
        self.origin.starts_with("https://")
    }

    pub(super) const fn proxies(&self) -> &TrustedProxies {
        &self.proxies
    }
}
