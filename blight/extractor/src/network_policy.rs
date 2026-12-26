//! Destination-address policy for the future Blight employer fetch transport.
//!
//! This is a pre-connect policy check, not a network client. A transport must
//! validate every DNS answer with this module and connect to one of those exact
//! validated socket addresses. It must not resolve the hostname again between
//! validation and connection.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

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

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(value: &str) -> IpAddr {
        value.parse().expect("test IP address is valid")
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
        for address in [
            "192.31.196.1",
            "192.52.193.1",
            "192.175.48.1",
        ] {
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
