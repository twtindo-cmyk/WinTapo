//! Talk-back: push microphone audio (G.711 µ-law 16 kHz) to the camera speaker.
//!
//! Half-duplex: open a `streamType=2` relay, send a `talk` start request, read the camera's
//! `session_id`, then stream audio parts tagged with it. Dropping the session stops talking.

use crate::client::Cloud;
use crate::error::{Error, Result};
use crate::relay::{control_error, read_part, session_id, StreamType};
use crate::relay_socket::RelaySocket;
use crate::ts_mux::TsMux;
use crate::RelayCancel;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader};

pub struct TalkSession {
    sock: RelaySocket,
    mux: TsMux,
    session_id: String,
}

impl Cloud {
    /// Begin a talk-back session. Fails with the camera's error if the line is busy.
    pub fn start_talk(&self, device_id: &str, cancel: &RelayCancel) -> Result<TalkSession> {
        cancel.check()?;
        let relay = self.relay_request(
            device_id,
            StreamType::Talk,
            json!({"mode": "half_duplex"}),
            true,
        )?;
        let req = serde_json::to_vec(&start_request(device_id, &relay.player_id))?;
        let (sock, session_id) =
            relay.connect_talk("pc", &req, cancel, |s| accept_reply(&mut BufReader::new(s)))?;
        cancel.check()?;
        Ok(TalkSession {
            sock,
            mux: TsMux::new(),
            session_id,
        })
    }
}

fn start_request(device_id: &str, player_id: &str) -> Value {
    json!({
        "type": "request",
        "seq": 1,
        "params": {
            "method": "get",
            "talk": {
                "channel": 0,
                "deviceId": device_id,
                "mode": "half_duplex",
                "playerId": player_id
            }
        }
    })
}

fn stop_request() -> Vec<u8> {
    json!({
        "type": "request",
        "seq": 2,
        "params": {
            "method": "stop",
            "talk": { "channel": 0 }
        }
    })
    .to_string()
    .into_bytes()
}

/// Ignore heartbeat notifications. Never start recording without a positive
/// acknowledgement and the session id actually assigned by this camera.
fn accept_reply(reader: &mut impl BufRead) -> Result<String> {
    for _ in 0..8 {
        let Some(part) = read_part(reader, 65536)? else {
            break;
        };
        if !part.kind.is_empty() && !part.kind.starts_with("application/json") {
            continue;
        }
        let reply: Value = serde_json::from_slice(&part.body)?;
        if reply["params"]["event_type"] == "connection_closed" {
            break;
        }
        match control_error(&reply) {
            Some(0) => {
                if let Some(id) = session_id(&reply).or(part.session.filter(|s| {
                    !s.is_empty() && s.len() <= 256 && s.bytes().all(|b| b.is_ascii_graphic())
                })) {
                    return Ok(id);
                }
            }
            Some(code) => {
                return Err(Error::Camera {
                    method: "talk".into(),
                    code,
                })
            }
            None => continue,
        }
    }
    Err(Error::Cloud("talk session not accepted".into()))
}

impl TalkSession {
    /// Send one chunk of G.711 A-law 8 kHz audio (512 bytes = 64 ms is one part).
    pub fn send(&mut self, pcm: &[u8]) -> Result<()> {
        let ts = self.mux.frame(pcm);
        self.sock.write_part(
            &[
                ("Content-Type", "audio/mp2t".into()),
                ("X-If-Encrypt", "0".into()),
                ("X-Session-Id", self.session_id.clone()),
            ],
            &ts,
        )
    }
}

impl Drop for TalkSession {
    fn drop(&mut self) {
        let _ = self.sock.write_part(
            &[("Content-Type", "application/json".into())],
            &stop_request(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reply(body: Value) -> String {
        let raw = body.to_string();
        format!("----device-stream-boundary--\r\nContent-Type: application/json; charset=utf-8\r\nCONTENT-LENGTH: {}\r\n\r\n{raw}\r\n",raw.len())
    }
    #[test]
    fn talk_request_places_method_inside_params() {
        let req = start_request("dev-1", "player-1");
        assert!(req.get("method").is_none());
        assert_eq!(req["params"]["method"], "get");
        assert_eq!(req["params"]["talk"]["mode"], "half_duplex");
        let stop: Value = serde_json::from_slice(&stop_request()).unwrap();
        assert_eq!(stop["params"]["method"], "stop");
    }
    #[test]
    fn accept_numeric_and_text_sessions_after_heartbeat() {
        let mut wire = reply(json!({"params":{"event_type":"heartbeat"}}));
        wire += &reply(json!({"params":{"error_code":"0","session_id":17823}}));
        assert_eq!(accept_reply(&mut wire.as_bytes()).unwrap(), "17823");
        let wire = reply(json!({"errorCode":0,"sessionId":"alpha-23"}));
        assert_eq!(accept_reply(&mut wire.as_bytes()).unwrap(), "alpha-23");
    }
    #[test]
    fn no_microphone_without_complete_acceptance() {
        for body in [
            json!({"params":{"error_code":0}}),
            json!({"params":{"error_code":-4,"session_id":123}}),
            json!({"params":{"session_id":"123"}}),
            json!({"params":{"sessionId":"\r\nx","error_code":0}}),
            json!({"params":{"event_type":"connection_closed"}}),
        ] {
            assert!(accept_reply(&mut reply(body).as_bytes()).is_err());
        }
        let oversized = b"----device-stream-boundary--\r\nContent-Length: 65537\r\n\r\n";
        assert!(accept_reply(&mut &oversized[..]).is_err());
    }
}
