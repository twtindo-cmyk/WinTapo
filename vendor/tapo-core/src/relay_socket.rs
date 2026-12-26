//! A single bidirectional TLS connection to a relay host.
//!
//! The relay is one long HTTP/1.1 POST: the request body carries upstream parts
//! (`----client-stream-boundary--`: playback requests, talk audio) while the response body
//! carries the camera's `----device-stream-boundary--` parts. reqwest sends the whole body
//! before reading the response, so live/playback/talk use this manual socket instead.

use crate::error::{Error, Result};
use crate::relay::{RelayInfo, Route};
use rustls::crypto::ring;
use rustls::pki_types::{CertificateDer, ServerName};
use rustls::{ClientConfig, ClientConnection, RootCertStore, Stream};
use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex, OnceLock,
};
use std::time::Duration;

/// One handle per worker, shared by the UI and every connection attempt.
/// The duplicate is removed when the connection ends, including failed TLS.
#[derive(Default, Clone)]
pub struct RelayCancel(Arc<CancelState>);
#[derive(Default)]
struct CancelState {
    stopped: AtomicBool,
    socket: Mutex<Option<TcpStream>>,
}
impl RelayCancel {
    pub fn cancelled(&self) -> bool {
        self.0.stopped.load(Ordering::Acquire)
    }
    pub fn cancel(&self) {
        self.0.stopped.store(true, Ordering::Release);
        if let Some(s) = self.0.socket.lock().unwrap().take() {
            let _ = s.shutdown(Shutdown::Both);
        }
    }
    pub(crate) fn check(&self) -> Result<()> {
        if self.cancelled() {
            Err(Error::Cloud("cancelled".into()))
        } else {
            Ok(())
        }
    }
    fn watch(&self, socket: &TcpStream) -> Result<()> {
        let mut current = self.0.socket.lock().unwrap();
        self.check()?;
        *current = Some(socket.try_clone()?);
        Ok(())
    }
}

fn tls_config() -> Arc<ClientConfig> {
    static CONFIG: OnceLock<Arc<ClientConfig>> = OnceLock::new();
    CONFIG.get_or_init(build_config).clone()
}

fn build_config() -> Arc<ClientConfig> {
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    // TP-Link's private CA, for the direct `*.i.tplinkcloud.com` relay hosts.
    for cert in rustls_pemfile::certs(&mut &include_bytes!("../tplink_ca.pem")[..]).flatten() {
        let _ = roots.add(CertificateDer::from(cert));
    }
    // rustls needs an explicit provider when several are compiled in (reqwest pulls one too).
    Arc::new(
        ClientConfig::builder_with_provider(Arc::new(ring::default_provider()))
            .with_safe_default_protocol_versions()
            .expect("tls versions")
            .with_root_certificates(roots)
            .with_no_client_auth(),
    )
}

pub struct RelaySocket {
    conn: ClientConnection,
    sock: Transport,
}

// Windows may leave an already pending Winsock recv blocked after shutdown
// on a duplicate handle. Poll only at the TCP layer, preserving the TLS state
// and any partial HTTP line or multipart body across socket timeouts.
struct Transport {
    raw: TcpStream,
    cancel: RelayCancel,
}
impl Transport {
    fn new(raw: TcpStream, cancel: &RelayCancel) -> Result<Self> {
        raw.set_read_timeout(Some(Duration::from_millis(250)))?;
        raw.set_write_timeout(Some(Duration::from_secs(4)))?;
        raw.set_nodelay(true)?;
        cancel.watch(&raw)?;
        Ok(Self {
            raw,
            cancel: cancel.clone(),
        })
    }
}
impl Read for Transport {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        use std::io::ErrorKind;
        let start = std::time::Instant::now();
        loop {
            if self.cancel.cancelled() {
                return Err(ErrorKind::ConnectionAborted.into());
            }
            match self.raw.read(buf) {
                Err(err)
                    if matches!(err.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock)
                        && start.elapsed() < Duration::from_secs(15) =>
                {
                    continue
                }
                result => return result,
            }
        }
    }
}
impl Write for Transport {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.cancel.cancelled() {
            return Err(std::io::ErrorKind::ConnectionAborted.into());
        }
        self.raw.write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.raw.flush()
    }
}
impl Drop for Transport {
    fn drop(&mut self) {
        self.cancel.0.socket.lock().unwrap().take();
    }
}

impl RelaySocket {
    pub(crate) fn connect(
        route: Route<'_>,
        info: &RelayInfo,
        model: &str,
        cancel: &RelayCancel,
        first: Option<(&[(&str, String)], &[u8])>,
    ) -> Result<Self> {
        let Route {
            host,
            path: path_and_query,
            origin: cdn_origin,
        } = route;
        let client_uuid = &info.player_id;
        let token = &info.token;
        let cookie = info.cookie.as_deref();
        let model = if !model.is_empty()
            && model.len() < 96
            && model.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
        {
            model
        } else {
            "pc"
        };
        let host = host.strip_suffix(":443").unwrap_or(host);
        if host.is_empty()
            || token.is_empty()
            || !path_and_query.starts_with('/')
            || !path_and_query.bytes().all(|b| b.is_ascii_graphic())
            || [
                path_and_query,
                host,
                cdn_origin.unwrap_or(""),
                token,
                client_uuid,
            ]
            .iter()
            .any(|x| x.contains(['\r', '\n']))
        {
            return Err(Error::Cloud("invalid relay configuration".into()));
        }
        let server = ServerName::try_from(host.to_string())
            .map_err(|_| Error::Cloud("invalid relay host".into()))?;
        let conn = ClientConnection::new(tls_config(), server)
            .map_err(|e| Error::Cloud(format!("tls: {e}")))?;
        cancel.check()?;
        let sock = (host, 443)
            .to_socket_addrs()?
            .take(3)
            .take_while(|_| !cancel.cancelled())
            .find_map(|a| TcpStream::connect_timeout(&a, Duration::from_secs(5)).ok())
            .ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::TimedOut, "relay unavailable")
            })?;
        let mut s = RelaySocket {
            conn,
            sock: Transport::new(sock, cancel)?,
        };
        let length = if cdn_origin.is_some() {
            "21474836470"
        } else {
            "9223372036854775807"
        };

        let separator = if path_and_query.contains('?') {
            '&'
        } else {
            '?'
        };
        let mut req = format!(
            "POST {path_and_query}{separator}retryTime=0 HTTP/1.1\r\n\
             Host: {host}\r\n\
             User-Agent: Client=TP-Link_Tapo_Android Android 3.22.503/1.3\r\n\
             Keep-Relay: 3600\r\nAccept: */*\r\n\
             Content-Type: multipart/mixed;boundary=--client-stream-boundary--\r\n\
             Connection: Keep-Alive\r\n\
             Content-Length: {length}\r\n\
             X-token: {token}\r\nX-Client-Model: {model}\r\n\
             X-Client-UUID: {client_uuid}\r\nX-Track-Id: {track}\r\n\
             X-Redirect-Times: 0\r\nX-Pull-Mode: 2\r\nX-Compete: 1\r\n\
             X-Version: 2.0\r\nX-Arrive-Latency: 95\r\n",
            track = &info.track_id
        );
        if let Some(c) = cookie.filter(|c| !c.contains(['\r', '\n'])) {
            req.push_str(&format!("Cookie: {c}\r\n"));
        }
        if let Some(o) = cdn_origin {
            req.push_str(&format!("X-CDN-Origin: {o}\r\n"));
        }
        req.push_str("\r\n");
        s.tls().write_all(req.as_bytes())?;
        // Some playback relays wait for a request part before returning HTTP 200.
        if let Some((headers, body)) = first {
            s.write_part(headers, body)?;
        } else {
            s.tls().flush()?;
        }

        let status = s.read_line()?;
        let code = status
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(0);
        if code != 200 {
            return Err(Error::Cloud(format!("relay refused stream {code}")));
        }
        for _ in 0..64 {
            let line = s.read_line()?;
            if line.is_empty() {
                return Err(Error::Cloud("incomplete relay headers".into()));
            }
            if line.trim().is_empty() {
                return Ok(s);
            }
        }
        Err(Error::Cloud("too many response headers".into()))
    }

    fn tls(&mut self) -> Stream<'_, ClientConnection, Transport> {
        Stream::new(&mut self.conn, &mut self.sock)
    }

    fn read_line(&mut self) -> Result<String> {
        let mut line = Vec::new();
        let mut byte = [0u8; 1];
        loop {
            if self.tls().read(&mut byte)? == 0 {
                break;
            }
            line.push(byte[0]);
            if line.len() > 8192 {
                return Err(Error::Cloud("relay line too long".into()));
            }
            if byte[0] == b'\n' {
                break;
            }
        }
        Ok(String::from_utf8_lossy(&line).into_owned())
    }

    /// Send an upstream `----client-stream-boundary--` part.
    pub fn write_part(&mut self, headers: &[(&str, String)], body: &[u8]) -> Result<()> {
        let mut head = String::from("----client-stream-boundary--\r\n");
        for (k, v) in headers {
            if v.contains(['\r', '\n']) {
                return Err(Error::Cloud("invalid header".into()));
            }
            head.push_str(&format!("{k}: {v}\r\n"));
        }
        head.push_str(&format!("Content-Length: {}\r\n\r\n", body.len()));
        let mut tls = self.tls();
        tls.write_all(head.as_bytes())?;
        tls.write_all(body)?;
        tls.write_all(b"\r\n")?;
        tls.flush()?;
        Ok(())
    }
}

impl Read for RelaySocket {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.tls().read(buf)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slow_receives_do_not_drop_partial_bytes() {
        use std::net::TcpListener;
        let server = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let client = TcpStream::connect(server.local_addr().unwrap()).unwrap();
        let (mut peer, _) = server.accept().unwrap();
        let mut sock = Transport::new(client, &RelayCancel::default()).unwrap();
        let tx = std::thread::spawn(move || {
            peer.write_all(b"abc").unwrap();
            std::thread::sleep(Duration::from_millis(400));
            peer.write_all(b"def").unwrap();
        });
        let mut bytes = [0u8; 6];
        sock.read_exact(&mut bytes).unwrap();
        tx.join().unwrap();
        assert_eq!(&bytes, b"abcdef");
    }
    #[test]
    fn cancelling_a_worker_interrupts_a_waiting_socket() {
        use std::net::TcpListener;
        let server = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let client = TcpStream::connect(server.local_addr().unwrap()).unwrap();
        let (_peer, _) = server.accept().unwrap();
        let token = RelayCancel::default();
        let mut client = Transport::new(client, &token).unwrap();
        let waiter = std::thread::spawn(move || client.read(&mut [0; 1]));
        std::thread::sleep(Duration::from_millis(30));
        let now = std::time::Instant::now();
        token.cancel();
        let _ = waiter.join().unwrap();
        assert!(now.elapsed() < Duration::from_secs(2));
        assert!(token.check().is_err());
    }
}
