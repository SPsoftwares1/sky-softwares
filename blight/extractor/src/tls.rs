//! TLS handshake over Blight's already validated, numerically pinned TCP destination.
//!
//! The original DNS hostname is supplied separately for SNI and certificate
//! verification. This module never resolves that hostname and never disables
//! certificate or hostname verification.

use crate::network_policy::ValidatedDestinations;
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use std::io;
use std::net::TcpStream;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

pub type EmployerTlsStream = StreamOwned<ClientConnection, TcpStream>;

fn client_config() -> Arc<ClientConfig> {
    static CONFIG: OnceLock<Arc<ClientConfig>> = OnceLock::new();

    Arc::clone(CONFIG.get_or_init(|| {
        let roots = RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let builder = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("AWS-LC supports the safe TLS 1.2 and TLS 1.3 defaults");
        let mut config = builder.with_root_certificates(roots).with_no_client_auth();
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        Arc::new(config)
    }))
}

/// Opens TLS to the original DNS name over a TCP socket selected from the
/// previously validated numeric destinations.
///
/// The timeout is a single deadline covering TCP connection establishment and
/// the TLS handshake. Certificate-chain and hostname verification remain
/// enabled by rustls. The returned stream has no implicit read/write timeout;
/// the HTTP layer must apply its own bounded request deadlines.
pub fn connect_tls(
    destinations: &ValidatedDestinations,
    server_name: &str,
    timeout: Duration,
) -> io::Result<(EmployerTlsStream, std::net::SocketAddr)> {
    if timeout.is_zero() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "TLS connection timeout must be non-zero",
        ));
    }

    let server_name = ServerName::try_from(server_name.to_owned()).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "TLS server name is not a valid DNS name or IP address",
        )
    })?;

    let started = Instant::now();
    let (mut tcp, peer) = destinations.connect_timeout(timeout)?;
    let mut connection = ClientConnection::new(client_config(), server_name)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;

    while connection.is_handshaking() {
        let remaining = timeout.saturating_sub(started.elapsed());
        if remaining.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "TLS handshake deadline elapsed",
            ));
        }
        tcp.set_read_timeout(Some(remaining))?;
        tcp.set_write_timeout(Some(remaining))?;
        connection
            .complete_io(&mut tcp)
            .map_err(|error| io::Error::new(error.kind(), error))?;
    }

    tcp.set_read_timeout(None)?;
    tcp.set_write_timeout(None)?;
    Ok((StreamOwned::new(connection, tcp), peer))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::SocketAddr;

    #[test]
    fn invalid_tls_server_name_is_rejected_before_network_io() {
        let address: SocketAddr = "8.8.8.8:443".parse().unwrap();
        let destinations = ValidatedDestinations::new(&[address]).unwrap();

        let error = connect_tls(&destinations, "bad host name", Duration::from_secs(1))
            .expect_err("invalid DNS name must fail");
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn zero_tls_timeout_is_rejected_before_network_io() {
        let address: SocketAddr = "8.8.8.8:443".parse().unwrap();
        let destinations = ValidatedDestinations::new(&[address]).unwrap();

        let error = connect_tls(&destinations, "example.com", Duration::ZERO)
            .expect_err("zero timeout must fail");
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn client_alpn_is_restricted_to_http_one_point_one() {
        assert_eq!(client_config().alpn_protocols, vec![b"http/1.1".to_vec()]);
    }
}
