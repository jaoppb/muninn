//! Which peers may say whom they forward for (`MUNINN_TRUSTED_PROXIES`).

use std::net::{IpAddr, SocketAddr};
use std::ops::ControlFlow;

use axum::http::HeaderMap;

use super::error::InvalidValue;
use super::source::Source;
use crate::http::ClientAddress;

const FORWARDED_FOR: &str = "x-forwarded-for";

/// An address range: an address and how many of its leading bits count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Network {
    address: IpAddr,
    prefix: u32,
}

/// The bits of an address, and how many there are.
#[derive(Debug, Clone, Copy)]
struct Bits {
    value: u128,
    width: u32,
}

const fn bits(address: IpAddr) -> Bits {
    let (value, width) = match address {
        IpAddr::V4(address) => (u128::from_be_bytes(address.to_ipv6_mapped().octets()), 32),
        IpAddr::V6(address) => (address.to_bits(), 128),
    };
    Bits { value, width }
}

impl Network {
    fn parse(text: &str) -> Option<Self> {
        let (address, prefix) = match text.split_once('/') {
            Some((address, prefix)) => (address, Some(prefix)),
            None => (text, None),
        };
        let address: IpAddr = address.parse().ok()?;
        let width = bits(address).width;
        let prefix = prefix.map_or(Some(width), |prefix| prefix.parse().ok())?;
        (prefix <= width).then_some(Self { address, prefix })
    }

    fn contains(self, other: IpAddr) -> bool {
        let (own, theirs) = (bits(self.address), bits(other));
        let differing = own.value ^ theirs.value;
        let ignored = own.width.saturating_sub(self.prefix);
        own.width == theirs.width && differing.checked_shr(ignored).unwrap_or(0) == 0
    }
}

/// The reverse proxies whose `X-Forwarded-For` is believed. Empty by default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrustedProxies(Vec<Network>);

impl TrustedProxies {
    pub(super) fn read(source: &mut Source<'_>) -> Option<Self> {
        source.optional("MUNINN_TRUSTED_PROXIES", Self::parse)
    }

    fn parse(value: &str) -> Result<Self, InvalidValue> {
        let networks = value.split(',').map(|part| Network::parse(part.trim()));
        let networks: Option<Vec<_>> = networks.collect();
        networks.map(Self).ok_or(InvalidValue::TrustedProxies)
    }

    fn trusts(&self, address: IpAddr) -> bool {
        self.0.iter().any(|network| network.contains(address))
    }

    /// The client behind `peer`. Each trusted proxy appended who it heard from, so the list is
    /// read from the right up to the first address that is not a proxy.
    #[must_use]
    pub fn client(&self, peer: IpAddr, headers: &HeaderMap) -> ClientAddress {
        let mut hops = forwarded(headers).into_iter().rev().map_while(|hop| hop);
        let named = |client, hop| self.step(client, hop);
        match hops.try_fold(ClientAddress::new(peer), named) {
            ControlFlow::Continue(client) | ControlFlow::Break(client) => client,
        }
    }

    /// Moves on to `hop` only when `client`, who named it, is a trusted proxy.
    fn step(
        &self,
        client: ClientAddress,
        hop: IpAddr,
    ) -> ControlFlow<ClientAddress, ClientAddress> {
        let trusted = self
            .trusts(client.address())
            .then_some(ClientAddress::new(hop));
        trusted.map_or(ControlFlow::Break(client), ControlFlow::Continue)
    }
}

/// Every hop of every `X-Forwarded-For` header, nearest last; `None` for one that cannot be read.
fn forwarded(headers: &HeaderMap) -> Vec<Option<IpAddr>> {
    let values = headers.get_all(FORWARDED_FOR).iter();
    values
        .flat_map(|value| value.to_str().unwrap_or("unreadable").split(','))
        .map(|hop| address(hop.trim()))
        .collect()
}

/// An address, with or without a port.
fn address(hop: &str) -> Option<IpAddr> {
    let bare = hop.parse().ok();
    bare.or_else(|| hop.parse::<SocketAddr>().ok().map(|socket| socket.ip()))
}
