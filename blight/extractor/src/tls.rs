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

fn client_config_with_roots(roots: RootCertStore) -> Arc<ClientConfig> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let builder = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("AWS-LC supports the safe TLS 1.2 and TLS 1.3 defaults");
    let mut config = builder.with_root_certificates(roots).with_no_client_auth();
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Arc::new(config)
}

fn client_config() -> Arc<ClientConfig> {
    static CONFIG: OnceLock<Arc<ClientConfig>> = OnceLock::new();

    Arc::clone(CONFIG.get_or_init(|| {
        let roots = RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        client_config_with_roots(roots)
    }))
}

fn complete_tls_handshake(
    mut tcp: TcpStream,
    server_name: &str,
    config: Arc<ClientConfig>,
    timeout: Duration,
    started: Instant,
) -> io::Result<EmployerTlsStream> {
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
    let mut connection = ClientConnection::new(config, server_name)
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
        connection.complete_io(&mut tcp)?;
    }

    tcp.set_read_timeout(None)?;
    tcp.set_write_timeout(None)?;
    Ok(StreamOwned::new(connection, tcp))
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

    let started = Instant::now();
    let (tcp, peer) = destinations.connect_timeout(timeout)?;
    let stream = complete_tls_handshake(tcp, server_name, client_config(), timeout, started)?;
    Ok((stream, peer))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcgen::generate_simple_self_signed;
    use rustls::pki_types::PrivateKeyDer;
    use rustls::{ServerConfig, ServerConnection};
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpListener};
    use std::thread;

    fn test_server_config() -> (Arc<ServerConfig>, RootCertStore) {
        let certified = generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
        let certificate = certified.cert.der().clone();
        let private_key =
            PrivateKeyDer::try_from(certified.signing_key.serialize_der()).unwrap();
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![certificate.clone()], private_key)
            .unwrap();
        let mut roots = RootCertStore::empty();
        roots.add(certificate).unwrap();
        (Arc::new(config), roots)
    }

    fn spawn_tls_server() -> (SocketAddr, thread::JoinHandle<()>, RootCertStore) {
        let (config, roots) = test_server_config();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (tcp, _) = listener.accept().unwrap();
            let connection = ServerConnection::new(config).unwrap();
            let mut stream = StreamOwned::new(connection, tcp);
            stream.write_all(b"verified").unwrap();
            stream.flush().unwrap();
        });
        (address, server, roots)
    }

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

    #[test]
    fn handshake_accepts_trusted_certificate_for_original_hostname() {
        let (address, server, roots) = spawn_tls_server();
        let tcp = TcpStream::connect(address).unwrap();
        let started = Instant::now();
        let mut stream = complete_tls_handshake(
            tcp,
            "localhost",
            client_config_with_roots(roots),
            Duration::from_secs(5),
            started,
        )
        .unwrap();
        let mut response = [0_u8; 8];
        stream.read_exact(&mut response).unwrap();
        assert_eq!(&response, b"verified");
        server.join().unwrap();
    }

    #[test]
    fn handshake_rejects_trusted_certificate_for_wrong_hostname() {
        let (address, server, roots) = spawn_tls_server();
        let tcp = TcpStream::connect(address).unwrap();
        let error = complete_tls_handshake(
            tcp,
            "wrong.example",
            client_config_with_roots(roots),
            Duration::from_secs(5),
            Instant::now(),
        )
        .expect_err("hostname mismatch must fail certificate verification");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        let _ = server.join();
    }
}
