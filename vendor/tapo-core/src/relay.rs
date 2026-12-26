//! Cloud relay: request a session, open the stream, parse the camera's multipart MPEG-TS.

use crate::client::{code_str, Cloud, APP_VER};
use crate::error::{Error, Result};
use crate::relay_socket::{RelayCancel, RelaySocket};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read};
use uuid::Uuid;

/// Relay purpose (the `streamType` value).
#[derive(Clone, Copy, PartialEq)]
pub enum StreamType {
    Live = 0,
    Playback = 1,
    Talk = 2,
}

pub struct RelayInfo {
    pub business_url: String,
    pub relay_url: String,
    pub cdn_url: String,
    pub token: String,
    pub(crate) cookie: Option<String>,
    pub(crate) player_id: String,
    pub(crate) track_id: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Route<'a> {
    pub host: &'a str,
    pub path: &'a str,
    pub origin: Option<&'a str>,
}

impl RelayInfo {
    /// Preserve the signed query and load-balancer cookie exactly. CDN hosts
    /// need the origin's request path even when the CDN URL has no path.
    fn routes(&self, stream: StreamType) -> Vec<Route<'_>> {
        let (bh, bp) = split_url(&self.business_url);
        let (rh, rp) = split_url(&self.relay_url);
        let (ch, cp) = split_url(&self.cdn_url);
        let direct = Route {
            host: rh,
            path: rp,
            origin: None,
        };
        let business = Route {
            host: bh,
            path: bp,
            origin: None,
        };
        let cdn = Route {
            host: ch,
            path: if bp != "/" {
                bp
            } else if rp != "/" {
                rp
            } else {
                cp
            },
            origin: if !bh.is_empty() {
                Some(bh)
            } else if !rh.is_empty() {
                Some(rh)
            } else {
                None
            },
        };
        let order = if stream == StreamType::Talk {
            [cdn, direct, business]
        } else {
            [direct, business, cdn]
        };
        let mut out = Vec::with_capacity(3);
        for candidate in order {
            if !candidate.host.is_empty() && !out.contains(&candidate) {
                out.push(candidate);
            }
        }
        out
    }
    fn try_routes<T>(
        &self,
        stream: StreamType,
        cancel: &RelayCancel,
        mut open: impl FnMut(Route<'_>) -> Result<T>,
    ) -> Result<T> {
        let mut last = Error::Cloud("relay unavailable".into());
        let mut codes = Vec::new();
        for (i, route) in self.routes(stream).into_iter().enumerate() {
            cancel.check()?;
            match open(route) {
                Ok(value) => return Ok(value),
                Err(e @ Error::Camera { .. }) => return Err(e),
                Err(Error::Cloud(msg)) => {
                    if let Some(code) = msg.strip_prefix("relay refused stream ") {
                        codes.push(format!("r{i}={code}"));
                    } else {
                        codes.push(format!("r{i}=err"));
                    }
                    last = Error::Cloud(msg);
                }
                Err(e) => {
                    codes.push(format!("r{i}=io"));
                    last = e;
                }
            }
        }
        if !codes.is_empty() {
            if let Error::Cloud(ref mut msg) = last {
                if msg.starts_with("relay refused stream ") {
                    *msg = format!("relay refused stream ({})", codes.join(","));
                }
            }
        }
        Err(last)
    }
    /// Try transport alternatives only during setup. Never replay a command
    /// after a camera answers with an application-level refusal.
    pub(crate) fn connect(
        &self,
        stream: StreamType,
        model: &str,
        body: &[u8],
        cancel: &RelayCancel,
    ) -> Result<RelaySocket> {
        let headers = control_headers(None, None);
        self.try_routes(stream, cancel, |route| {
            let upfront = matches!(stream, StreamType::Playback | StreamType::Talk);
            let mut sock = RelaySocket::connect(
                route,
                self,
                model,
                cancel,
                upfront.then_some((&headers[..], body)),
            )?;
            cancel.check()?;
            if !upfront {
                sock.write_part(&headers, body)?;
            }
            Ok(sock)
        })
    }

    pub(crate) fn connect_talk<T>(
        &self,
        model: &str,
        body: &[u8],
        cancel: &RelayCancel,
        mut verify: impl FnMut(&mut RelaySocket) -> Result<T>,
    ) -> Result<(RelaySocket, T)> {
        let headers = control_headers(None, None);
        self.try_routes(StreamType::Talk, cancel, |route| {
            let mut sock =
                RelaySocket::connect(route, self, model, cancel, Some((&headers[..], body)))?;
            cancel.check()?;
            let out = verify(&mut sock)?;
            Ok((sock, out))
        })
    }
}

impl Cloud {
    /// Ask the cloud for a relay session for `device_id`.
    pub fn relay_request(
        &self,
        device_id: &str,
        stream: StreamType,
        custom: Value,
        channel: bool,
    ) -> Result<RelayInfo> {
        self.request_quality(device_id, stream, custom, channel, "HD")
    }

    fn request_quality(
        &self,
        device_id: &str,
        stream: StreamType,
        custom: Value,
        channel: bool,
        resolution: &str,
    ) -> Result<RelayInfo> {
        let player_id = Uuid::new_v4().to_string();
        let track_id = Uuid::new_v4().to_string();
        let mut params = json!({
            "cloudType": 2, "customParams": custom.to_string(), "dataTimeoutCount": 0,
            "deviceId": device_id, "deviceType": "SMART.IPCAMERA", "playerId": player_id,
            "preConnection": 0, "resolution": resolution, "rootCaVer": "1",
            "streamType": stream as i32, "trackId": track_id,
        });
        if channel {
            params["channelId"] = json!("0");
        }
        let body = serde_json::to_vec(&params)?;
        // X-Request-Signature is just a random 10-char request id, not a signature.
        let sig: String = Uuid::new_v4()
            .simple()
            .to_string()
            .chars()
            .take(10)
            .collect();
        let url = format!("{}/v2/relay/request", self.cipc()?);
        let r: Value = self
            .http()
            .post(url)
            .header("X-Request-Signature", sig)
            .header("Authorization", self.token()?)
            .header("X-Client-Id", &player_id)
            .header("X-Source", "tapo-app")
            .header("X-Brand", "TPLINK")
            .header("X-Ca-Type", "cloud-self")
            .header("Content-Type", "application/json; charset=UTF-8")
            .header(
                "User-Agent",
                format!("Tapo_APP/pc/{APP_VER}_Android/Android 14"),
            )
            .body(body)
            .send()?
            .error_for_status()?
            .json()?;
        if control_error(&r) != Some(0) {
            return Err(Error::Cloud(format!("relay/request {}", r["errorCode"])));
        }
        let res = &r["result"];
        Ok(RelayInfo {
            business_url: res["relayBusinessUrl"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            relay_url: res["relayUrl"].as_str().unwrap_or_default().to_string(),
            cdn_url: res["cdnUrl"].as_str().unwrap_or_default().to_string(),
            player_id,
            track_id,
            token: res["relayToken"]
                .as_str()
                .filter(|s| !s.is_empty())
                .or_else(|| res["sessionToken"].as_str())
                .unwrap_or_default()
                .to_string(),
            cookie: res["elbCookie"].as_str().map(str::to_owned),
        })
    }

    /// Open a live stream and return a reader over its multipart MPEG-TS body.
    /// The direct relay host works for live; if it refuses, fall back to the CDN host.
    pub fn open_stream(&self, device_id: &str, custom: Value) -> Result<Mp2tParts<RelaySocket>> {
        self.open_live(device_id, "pc", custom, true, &RelayCancel::default())
    }

    pub fn open_live(
        &self,
        device_id: &str,
        model: &str,
        custom: Value,
        hd: bool,
        cancel: &RelayCancel,
    ) -> Result<Mp2tParts<RelaySocket>> {
        cancel.check()?;
        let quality = if hd { "HD" } else { "SD" };
        let relay = self.request_quality(device_id, StreamType::Live, custom, false, quality)?;
        let sock = relay.connect(StreamType::Live, model, &preview(quality)?, cancel)?;
        Ok(Mp2tParts::with_controls(
            BufReader::new(sock),
            RelaySocket::write_part,
        ))
    }
}

fn preview(quality: &str) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec(
        &json!({"type":"request","seq":1,"params":{"method":"get",
        "preview":{"channels":[0],"resolutions":[quality],"audio":["default"]}}}),
    )?)
}
type Headers = Vec<(&'static str, String)>;
fn control_headers(seq: Option<u64>, ack: Option<(&str, &str)>) -> Headers {
    let mut h = vec![
        ("Content-Type", "application/json".into()),
        ("X-Data-Window-Size", "50".into()),
    ];
    if let Some(q) = seq {
        h.push(("X-Data-Sequence", q.to_string()));
    }
    if let Some((received, id)) = ack {
        h.push(("X-Data-Received", received.to_owned()));
        h.push(("X-Session-Id", id.to_owned()));
    }
    h
}

type SendPart<R> = fn(&mut R, &[(&str, String)], &[u8]) -> Result<()>;
pub struct Mp2tParts<R: Read> {
    reader: BufReader<R>,
    session: String,
    count: u64,
    sequence: u64,
    heartbeat: std::time::Instant,
    send: SendPart<R>,
    pub(crate) playback_user: Option<i64>,
}

fn limited_line(reader: &mut impl BufRead) -> Result<String> {
    let mut line = String::new();
    reader.take(8193).read_line(&mut line)?;
    if line.len() > 8192 {
        return Err(Error::Cloud("relay header too long".into()));
    }
    Ok(line)
}

pub(crate) struct Part {
    pub kind: String,
    pub body: Vec<u8>,
    pub session: Option<String>,
    pub sequence: Option<String>,
}

/// Bounded and case-insensitive for both media and talk replies.
pub(crate) fn read_part(reader: &mut impl BufRead, limit: usize) -> Result<Option<Part>> {
    for _ in 0..64 {
        let line = limited_line(reader)?;
        if line.is_empty() {
            return Ok(None);
        }
        if !line.starts_with("----device-stream-boundary--") {
            continue;
        }
        let mut part = Part {
            kind: String::new(),
            body: Vec::new(),
            session: None,
            sequence: None,
        };
        let mut len = None;
        for i in 0..48 {
            let h = limited_line(reader)?;
            if h.is_empty() || i == 47 {
                return Err(Error::Cloud("malformed part".into()));
            }
            if h.trim().is_empty() {
                break;
            }
            let Some((k, v)) = h.trim().split_once(':') else {
                continue;
            };
            let v = v.trim();
            match k.trim().to_ascii_lowercase().as_str() {
                "content-type" => part.kind = v.to_ascii_lowercase(),
                "content-length" => len = v.parse::<usize>().ok(),
                "x-if-encrypt" if v != "0" => {
                    return Err(Error::Cloud("encrypted media unsupported".into()))
                }
                "x-session-id" if !v.is_empty() => part.session = Some(v.to_owned()),
                "x-data-sequence" if !v.is_empty() => part.sequence = Some(v.to_owned()),
                _ => {}
            }
        }
        let len = len
            .filter(|n| *n <= limit)
            .ok_or_else(|| Error::Cloud("invalid part length".into()))?;
        part.body.resize(len, 0);
        reader.read_exact(&mut part.body)?;
        return Ok(Some(part));
    }
    Err(Error::Cloud("relay boundary missing".into()))
}

pub(crate) fn session_id(v: &Value) -> Option<String> {
    [&v["params"], v]
        .into_iter()
        .filter_map(|src| src.get("session_id").or_else(|| src.get("sessionId")))
        .filter(|id| id.is_string() || id.is_number())
        .map(code_str)
        .find(|s| !s.is_empty() && s.len() <= 256 && s.bytes().all(|b| b.is_ascii_graphic()))
}
pub(crate) fn control_error(v: &Value) -> Option<i64> {
    [&v["params"], v]
        .into_iter()
        .find_map(|src| src.get("error_code").or_else(|| src.get("errorCode")))
        .map(|n| code_str(n).parse().unwrap_or(-1))
}
fn finished(v: &Value) -> bool {
    let states = [
        &v["params"]["event_type"],
        &v["event_type"],
        &v["params"]["status"],
        &v["params"]["playback"]["status"],
        &v["params"]["playback"]["event_type"],
        &v["type"],
    ];
    states
        .iter()
        .filter_map(|v| v.as_str())
        .any(|s| matches!(s, "playback_done" | "playfinished" | "connection_closed"))
}

impl<R: Read> Drop for Mp2tParts<R> {
    fn drop(&mut self) {
        if let Some(id) = self.playback_user.take() {
            let body = crate::playback::stop_request(id, self.sequence);
            let _ = (self.send)(self.reader.get_mut(), &control_headers(None, None), &body);
        }
    }
}

impl<R: Read> Mp2tParts<R> {
    pub fn with_controls(reader: BufReader<R>, send: SendPart<R>) -> Self {
        Self {
            reader,
            send,
            playback_user: None,
            session: String::new(),
            count: 0,
            sequence: 2,
            heartbeat: std::time::Instant::now(),
        }
    }
    #[cfg(test)]
    fn new(reader: BufReader<R>) -> Self {
        Self::with_controls(reader, |_, _, _| Ok(()))
    }

    fn notify(&mut self, received: Option<&str>) -> Result<()> {
        let name = if received.is_some() {
            "stream_sequence"
        } else {
            "heartbeat"
        };
        let body =
            serde_json::to_vec(&json!({"type":"notification","params":{"event_type":name}}))?;
        let headers = control_headers(
            Some(self.sequence),
            received.map(|v| (v, self.session.as_str())),
        );
        self.sequence += 1;
        (self.send)(self.reader.get_mut(), &headers, &body)
    }

    /// Parse bounded multipart bodies. A control-only or silent stream eventually
    /// returns an error so an idle camera does not leave an immortal worker.
    pub fn next_payload(&mut self) -> Result<Option<Vec<u8>>> {
        let started = std::time::Instant::now();
        for _ in 0..256 {
            if started.elapsed().as_secs() > 22 {
                return Err(Error::Cloud("relay idle".into()));
            }
            if self.heartbeat.elapsed().as_secs() >= 12 {
                self.notify(None)?;
                self.heartbeat = std::time::Instant::now();
            }
            let Some(part) = read_part(&mut self.reader, 4 * 1024 * 1024)? else {
                return Ok(None);
            };
            if let Some(id) = part.session {
                self.session = id;
            }
            if part.kind.starts_with("application/json") {
                let v: Value = serde_json::from_slice(&part.body)?;
                if let Some(id) = session_id(&v) {
                    self.session = id;
                }
                if control_error(&v).is_some_and(|code| code != 0) {
                    return Err(Error::Cloud(
                        if self.playback_user.is_some() {
                            "camera rejected playback"
                        } else {
                            "camera rejected preview"
                        }
                        .into(),
                    ));
                }
                if finished(&v) {
                    return Ok(None);
                }
            }
            if part.kind.starts_with("video/mp2t") && !part.body.is_empty() {
                self.count += 1;
                if self.count % 25 == 0 && !self.session.is_empty() {
                    if let Some(seq) = part.sequence {
                        self.notify(Some(&seq))?;
                    }
                }
                return Ok(Some(part.body));
            }
        }
        Err(Error::Cloud("no media found".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn parses_two_mp2t_parts() {
        let part = b"----device-stream-boundary--\r\nContent-Type: video/mp2t\r\nContent-Length: 3\r\nX-If-Encrypt: 0\r\n\r\nG\x00\x01";
        let mut data = Vec::new();
        data.extend_from_slice(part);
        data.extend_from_slice(b"\r\n");
        data.extend_from_slice(part);
        let mut p = Mp2tParts::new(BufReader::new(Cursor::new(data)));
        assert_eq!(p.next_payload().unwrap(), Some(vec![b'G', 0, 1]));
        assert_eq!(p.next_payload().unwrap(), Some(vec![b'G', 0, 1]));
        assert_eq!(p.next_payload().unwrap(), None);
    }

    #[test]
    fn url_helpers() {
        assert_eq!(
            split_url("https://host.example/relayservice?a=1"),
            ("host.example", "/relayservice?a=1")
        );
        assert_eq!(split_url("https://h/x"), ("h", "/x"));
    }
}

/// Split an `https://host/path?query` URL into `(host, "/path?query")`.
pub(crate) fn split_url(url: &str) -> (&str, &str) {
    let rest = match url.split_once("://") {
        Some(("https" | "http", r)) => r,
        Some(_) => return ("", "/"),
        None => url,
    };
    if rest.contains(['#', '@', '\\']) || !rest.bytes().all(|c| c.is_ascii_graphic()) {
        return ("", "/");
    }
    match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    }
}

#[cfg(test)]
mod interoperability {
    use super::*;
    use std::io::Cursor;
    #[derive(Default)]
    struct Server {
        bytes: Cursor<Vec<u8>>,
        sent: Vec<(Headers, Value)>,
    }
    impl Read for Server {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            self.bytes.read(b)
        }
    }
    fn capture(r: &mut Server, h: &[(&str, String)], body: &[u8]) -> Result<()> {
        let headers = h
            .iter()
            .map(|(k, v)| {
                (
                    match *k {
                        "X-Data-Received" => "received",
                        "X-Session-Id" => "id",
                        "X-Data-Sequence" => "sequence",
                        _ => "other",
                    },
                    v.clone(),
                )
            })
            .collect();
        r.sent.push((headers, serde_json::from_slice(body)?));
        Ok(())
    }
    #[test]
    fn explicit_quality_and_camera_preview() {
        for q in ["SD", "HD"] {
            let p: Value = serde_json::from_slice(&preview(q).unwrap()).unwrap();
            assert_eq!(p["params"]["preview"]["resolutions"][0], q);
            assert_eq!(p["params"]["preview"]["channels"][0], 0);
        }
    }
    #[test]
    fn control_json_ack_and_heartbeat() {
        let body = r#"{"params":{"session_id":1234}}"#;
        let mut data=format!("----device-stream-boundary--\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}\r\n",body.len(),body);
        for i in 1..=50 {
            data.push_str(&format!("----device-stream-boundary--\r\nX-Data-Sequence: {i}\r\nContent-Length: 3\r\nContent-Type: video/mp2t\r\n\r\nABC\r\n"));
        }
        let fake = Server {
            bytes: Cursor::new(data.into_bytes()),
            ..Default::default()
        };
        let mut parts = Mp2tParts::with_controls(BufReader::with_capacity(7, fake), capture);
        parts.heartbeat -= std::time::Duration::from_secs(30);
        for _ in 0..50 {
            assert_eq!(parts.next_payload().unwrap().unwrap(), b"ABC");
        }
        assert!(parts.next_payload().unwrap().is_none());
        let sent = &parts.reader.get_ref().sent;
        assert_eq!(sent.len(), 3);
        assert_eq!(sent[0].1["params"]["event_type"], "heartbeat");
        for (n, (headers, body)) in sent[1..].iter().enumerate() {
            assert_eq!(body["params"]["event_type"], "stream_sequence");
            assert!(headers.contains(&("received", ((n + 1) * 25).to_string())));
            assert!(headers.contains(&("id", "1234".into())));
        }
    }
    #[test]
    fn reject_large_encrypted_and_truncated_parts() {
        for header in [
            "Content-Length: 999999999",
            "Content-Length: 3\r\nX-If-Encrypt: 1",
            "Content-Length: 123",
        ] {
            let data = format!(
                "----device-stream-boundary--\r\nContent-Type: video/mp2t\r\n{header}\r\n\r\nABC"
            );
            let mut p = Mp2tParts::new(BufReader::new(Cursor::new(data.into_bytes())));
            assert!(p.next_payload().is_err());
        }
    }
}

#[cfg(test)]
mod route_tests {
    use super::*;
    fn relay() -> RelayInfo {
        RelayInfo {
            business_url: "https://origin.example/relay?opaque=1+X%2Fy".into(),
            relay_url: "https://direct.example/relay?token=opaque".into(),
            cdn_url: "https://cdn.example/".into(),
            token: "dummy".into(),
            cookie: Some("session=example".into()),
            player_id: "p".into(),
            track_id: "t".into(),
        }
    }
    #[test]
    fn transport_fallback_preserves_signed_path_and_origin() {
        for stream in [StreamType::Live, StreamType::Playback, StreamType::Talk] {
            let r = relay();
            let mut hosts = Vec::new();
            let value = r
                .try_routes(stream, &RelayCancel::default(), |route| {
                    hosts.push(route.host.to_owned());
                    if route.host == "cdn.example" {
                        assert_eq!(route.path, "/relay?opaque=1+X%2Fy");
                        assert_eq!(route.origin, Some("origin.example"));
                    }
                    if hosts.len() == 3 {
                        Ok(42)
                    } else {
                        Err(Error::Cloud("fixture timeout".into()))
                    }
                })
                .unwrap();
            assert_eq!(value, 42);
            assert_eq!(
                hosts[0],
                if stream == StreamType::Talk {
                    "cdn.example"
                } else {
                    "direct.example"
                }
            );
        }
    }
    #[test]
    fn no_duplicates_and_no_retry_on_cancellation_or_refusal() {
        let mut r = relay();
        r.business_url = r.relay_url.clone();
        assert_eq!(r.routes(StreamType::Playback).len(), 2);
        r.cdn_url.clear();
        assert_eq!(r.routes(StreamType::Talk).len(), 1);
        let mut n = 0;
        let cancel = RelayCancel::default();
        let _ = relay().try_routes(StreamType::Talk, &cancel, |_| {
            n += 1;
            cancel.cancel();
            Err::<(), _>(Error::Cloud("fixture timeout".into()))
        });
        assert_eq!(n, 1);
        let _ = relay().try_routes(StreamType::Talk, &RelayCancel::default(), |_| {
            n += 1;
            Err::<(), _>(Error::Camera {
                method: "talk".into(),
                code: -2,
            })
        });
        assert_eq!(n, 2);
    }
    #[test]
    fn route_failure_reports_safe_numeric_statuses() {
        let r = relay();
        let statuses = [406, 503, 429];
        let mut i = 0;
        let err = r
            .try_routes(StreamType::Live, &RelayCancel::default(), |_| {
                let code = statuses[i];
                i += 1;
                Err::<(), _>(Error::Cloud(format!("relay refused stream {code}")))
            })
            .unwrap_err();
        assert_eq!(
            err.to_string(),
            "cloud error: relay refused stream (r0=406,r1=503,r2=429)"
        );
    }
    #[test]
    fn end_notification_does_not_read_next_video() {
        for body in [
            json!({"params":{"event_type":"playback_done"}}),
            json!({"params":{"playback":{"status":"playfinished"}}}),
            json!({"event_type":"playfinished"}),
            json!({"params":{"event_type":"connection_closed"}}),
        ] {
            let wire=format!("----device-stream-boundary--\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}\r\n----device-stream-boundary--\r\nContent-Length: 3\r\nContent-Type: video/mp2t\r\n\r\nXYZ",body.to_string().len());
            let mut p = Mp2tParts::new(BufReader::new(wire.as_bytes()));
            assert!(p.next_payload().unwrap().is_none());
        }
    }
    #[test]
    fn drop_sends_one_stop_for_the_playback_user() {
        use std::sync::{Arc, Mutex};
        #[derive(Default)]
        struct Reader(Arc<Mutex<Vec<Value>>>);
        impl Read for Reader {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Ok(0)
            }
        }
        let reader = Reader::default();
        let writes = reader.0.clone();
        let mut parts = Mp2tParts::with_controls(BufReader::new(reader), |r, _, body| {
            r.0.lock().unwrap().push(serde_json::from_slice(body)?);
            Ok(())
        });
        parts.playback_user = Some(124);
        drop(parts);
        let frames = writes.lock().unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0]["params"]["method"], "stop");
        assert_eq!(frames[0]["params"]["playback"]["client_id"], 124);
    }
}
