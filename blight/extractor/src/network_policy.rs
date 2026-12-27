//! Destination-address policy for the future Blight employer fetch transport.
//!
//! This is a pre-connect policy check, not a network client. A transport must
//! validate every DNS answer with this module and connect to one of those exact
//! validated socket addresses. It must not resolve the hostname again between
//! validation and connection.

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestinationError {
    NoAddresses,
    NonPublicAddress(IpAddr),
}

/// Rejects empty DNS results and any answer that is not globally routable.
///
/// The whole answer set is rejected if even one address is non-public. This
/// prevents a caller from silently selecting a public answer while ignoring a
/// private answer returned for the same hostname.
pub fn validate_dns_answers(addresses: &[IpAddr]) -> Result<(), DestinationError> {
    if addresses.is_empty() {
        return Err(DestinationError::NoAddresses);
    }

    for &address in addresses {
        if !is_public_destination(address) {
            return Err(DestinationError::NonPublicAddress(address));
        }
    }

    Ok(())
}

/// Returns whether an address is eligible for an outbound employer connection.
///
/// This deliberately uses a conservative global-unicast allowlist for IPv6
/// and rejects special-purpose IPv4 ranges. It does not establish domain
/// ownership, TLS identity, or application-level authorization.
pub fn is_public_destination(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => is_public_ipv4(address),
        IpAddr::V6(address) => match address.to_ipv4_mapped() {
            Some(mapped) => is_public_ipv4(mapped),
            None => is_public_ipv6(address),
        },
    }
}

fn is_public_ipv4(address: Ipv4Addr) -> bool {
    let value = u32::from(address);
    const DENIED: &[(u32, u8)] = &[
        (0x0000_0000, 8),  // "This" network
        (0x0a00_0000, 8),  // RFC 1918
        (0x6440_0000, 10), // Shared address space
        (0x7f00_0000, 8),  // Loopback
        (0xa9fe_0000, 16), // Link-local
        (0xac10_0000, 12), // RFC 1918
        (0xc000_0000, 24), // IETF protocol assignments
        (0xc000_0200, 24), // Documentation
        (0xc01f_c400, 24), // AS112-v4 special-purpose anycast
        (0xc034_c100, 24), // AMT special-purpose anycast
        (0xc0af_3000, 24), // Direct Delegation AS112 service
        (0xc058_6300, 24), // Deprecated 6to4 relay anycast
        (0xc0a8_0000, 16), // RFC 1918
        (0xc612_0000, 15), // Benchmarking
        (0xc633_6400, 24), // Documentation
        (0xcb00_7100, 24), // Documentation
        (0xe000_0000, 4),  // Multicast
        (0xf000_0000, 4),  // Reserved / limited broadcast
    ];

    !DENIED
        .iter()
        .any(|&(network, prefix)| in_ipv4_prefix(value, network, prefix))
}

fn in_ipv4_prefix(address: u32, network: u32, prefix: u8) -> bool {
    let mask = if prefix == 0 {
        0
    } else {
        u32::MAX << (32 - prefix)
    };
    address & mask == network & mask
}

fn is_public_ipv6(address: Ipv6Addr) -> bool {
    let segments = address.segments();

    // Only 2000::/3 global-unicast space is eligible.
    if segments[0] & 0xe000 != 0x2000 {
        return false;
    }

    // Exclude IETF special-purpose assignments, 6to4, and documentation space.
    let in_2001_special =
        segments[0] == 0x2001 && (segments[1] & 0xfe00 == 0 || segments[1] == 0x0db8);
    let in_6to4 = segments[0] == 0x2002;
    let in_documentation = segments[0] == 0x3fff && segments[1] & 0xf000 == 0;

    !in_2001_special && !in_6to4 && !in_documentation
}


/// A DNS result set that has passed the destination policy.
///
/// The socket addresses are retained verbatim so callers connect to these
/// numeric addresses instead of resolving the hostname a second time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedDestinations {
    addresses: Vec<SocketAddr>,
}

impl ValidatedDestinations {
    /// Validates and retains a non-empty set of public socket addresses.
    ///
    /// Duplicate socket addresses are removed while preserving resolver order.
    pub fn new(addresses: &[SocketAddr]) -> Result<Self, DestinationError> {
        validate_dns_answers(
            &addresses.iter().map(SocketAddr::ip).collect::<Vec<_>>(),
        )?;

        let mut unique = Vec::with_capacity(addresses.len());
        for &address in addresses {
            if !unique.contains(&address) {
                unique.push(address);
            }
        }

        Ok(Self { addresses: unique })
    }

    /// Returns the exact numeric endpoints that passed validation.
    pub fn addresses(&self) -> &[SocketAddr] {
        &self.addresses
    }

    /// Connects to retained numeric endpoints without performing DNS again.
    ///
    /// The duration is a total deadline across all candidate addresses, not a
    /// per-address timeout. The returned peer address is the address reported
    /// by the connected socket and must still be used for transport auditing.
    pub fn connect_timeout(
        &self,
        timeout: Duration,
    ) -> io::Result<(TcpStream, SocketAddr)> {
        if timeout.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "connection timeout must be non-zero",
            ));
        }

        let started = Instant::now();
        let mut last_error = None;

        for &address in &self.addresses {
            let remaining = timeout.saturating_sub(started.elapsed());
            if remaining.is_zero() {
                break;
            }

            match TcpStream::connect_timeout(&address, remaining) {
                Ok(stream) => {
                    let peer = stream.peer_addr()?;
                    if peer != address {
                        return Err(io::Error::new(
                            io::ErrorKind::AddrNotAvailable,
                            "connected peer differs from validated destination",
                        ));
                    }
                    return Ok((stream, peer));
                }
                Err(error) => last_error = Some(error),
            }
        }

        Err(last_error.unwrap_or_else(|| {
            io::Error::new(
                io::ErrorKind::TimedOut,
                "connection deadline elapsed before a destination connected",
            )
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(value: &str) -> IpAddr {
        value.parse().expect("test IP address is valid")
    }


    #[test]
    fn validated_destinations_reject_mixed_dns_answers() {
        let addresses = [
            "8.8.8.8:443".parse().unwrap(),
            "127.0.0.1:443".parse().unwrap(),
        ];
        assert_eq!(
            ValidatedDestinations::new(&addresses),
            Err(DestinationError::NonPublicAddress(ip("127.0.0.1")))
        );
    }

    #[test]
    fn validated_destinations_retain_numeric_endpoints_and_deduplicate() {
        let address: SocketAddr = "8.8.8.8:443".parse().unwrap();
        let destinations = ValidatedDestinations::new(&[address, address]).unwrap();
        assert_eq!(destinations.addresses(), &[address]);
    }

    #[test]
    fn pinned_connect_rejects_zero_timeout() {
        let address: SocketAddr = "8.8.8.8:443".parse().unwrap();
        let destinations = ValidatedDestinations::new(&[address]).unwrap();
        let error = destinations.connect_timeout(Duration::ZERO).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn accepts_public_ipv4_and_ipv6_destinations() {
        for address in [
            ip("8.8.8.8"),
            ip("1.1.1.1"),
            ip("2606:4700::1111"),
            ip("2001:4860:4860::8888"),
        ] {
            assert!(is_public_destination(address), "{address}");
        }
    }

    #[test]
    fn rejects_private_and_special_ipv4_destinations() {
        for address in [
            "0.1.2.3",
            "10.0.0.1",
            "100.64.0.1",
            "127.0.0.1",
            "169.254.169.254",
            "172.16.0.1",
            "192.0.0.8",
            "192.0.2.1",
            "192.168.1.1",
            "198.18.0.1",
            "198.51.100.1",
            "203.0.113.1",
            "224.0.0.1",
            "240.0.0.1",
        ] {
            let address = ip(address);
            assert!(
                !is_public_destination(address),
                "unexpectedly accepted {address}"
            );
        }
    }

    #[test]
    fn rejects_iana_special_purpose_ipv4_anycast_ranges() {
        for address in ["192.31.196.1", "192.52.193.1", "192.175.48.1"] {
            let address = ip(address);
            assert!(
                !is_public_destination(address),
                "unexpectedly accepted {address}"
            );
        }
    }

    #[test]
    fn rejects_non_global_ipv6_and_transition_ranges() {
        for address in [
            "::",
            "::1",
            "fc00::1",
            "fe80::1",
            "ff02::1",
            "2001:db8::1",
            "2001:10::1",
            "2002:c000:0201::1",
            "3fff::1",
        ] {
            let address = ip(address);
            assert!(
                !is_public_destination(address),
                "unexpectedly accepted {address}"
            );
        }
    }

    #[test]
    fn rejects_ipv4_mapped_private_ipv6_addresses() {
        let address = ip("::ffff:127.0.0.1");
        assert_eq!(
            validate_dns_answers(&[address]),
            Err(DestinationError::NonPublicAddress(address))
        );
    }

    #[test]
    fn rejects_empty_dns_answer_sets() {
        assert_eq!(
            validate_dns_answers(&[]),
            Err(DestinationError::NoAddresses)
        );
    }

    #[test]
    fn rejects_mixed_public_and_private_dns_answers() {
        let public = ip("8.8.8.8");
        let private = ip("10.0.0.8");
        assert_eq!(
            validate_dns_answers(&[public, private]),
            Err(DestinationError::NonPublicAddress(private))
        );
    }

    #[test]
    fn accepts_only_all_public_dns_answer_sets() {
        assert_eq!(
            validate_dns_answers(&[ip("8.8.8.8"), ip("2606:4700::1111")]),
            Ok(())
        );
    }
}
