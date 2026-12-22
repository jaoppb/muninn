//! The address a request came from, after the trusted proxies.

use std::net::{IpAddr, Ipv6Addr};

/// The client address the server resolved for a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientAddress(IpAddr);

impl ClientAddress {
    /// An address, with IPv4 written as IPv4.
    #[must_use]
    pub const fn new(address: IpAddr) -> Self {
        Self(address.to_canonical())
    }

    /// The address.
    #[must_use]
    pub const fn address(self) -> IpAddr {
        self.0
    }

    /// What rate limits count: an IPv4 address, or the /64 of an IPv6 one, which one host
    /// normally owns whole.
    #[must_use]
    pub const fn network(self) -> [u8; 16] {
        match self.0 {
            IpAddr::V4(address) => address.to_ipv6_mapped().octets(),
            IpAddr::V6(address) => prefix(address),
        }
    }
}

const fn prefix(address: Ipv6Addr) -> [u8; 16] {
    let kept = address.to_bits() & (u128::MAX << 64);
    kept.to_be_bytes()
}
