//! SD-card recordings: list days, list clips, and stream a clip over the relay.

use crate::client::Cloud;
use crate::error::{Error, Result};
use crate::relay::{Mp2tParts, StreamType};
use crate::relay_socket::RelaySocket;
use crate::{client::code_str, RelayCancel};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::io::BufReader;

#[derive(Clone, Debug, Serialize)]
pub struct Clip {
    pub start: i64,
    pub end: i64,
}

impl Cloud {
    /// The camera-assigned user id, required by playback search.
    pub fn user_id(&self, device_id: &str) -> Result<i64> {
        let r = self.passthrough(
            device_id,
            "getUserID",
            json!({"system": {"get_user_id": "null"}}),
        )?;
        parse_uid(&r)
    }

    /// Dates (YYYYMMDD) in `[start_date, end_date]` that have recordings.
    pub fn recording_days(
        &self,
        device_id: &str,
        start_date: &str,
        end_date: &str,
    ) -> Result<Vec<String>> {
        let r = self.passthrough(device_id, "searchDateWithVideo", json!({
            "playback": {"search_year_utility": {"channel": [0], "start_date": start_date, "end_date": end_date}}
        }))?;
        Ok(r["playback"]["search_results"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|o| o.as_object().and_then(|m| m.values().next()))
            .filter_map(|v| v["date"].as_str().map(str::to_string))
            .collect())
    }

    /// Clips on one day (YYYYMMDD).
    pub fn clips(&self, device_id: &str, date: &str) -> Result<Vec<Clip>> {
        if date.len() != 8 || !date.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Error::Cloud("invalid date".into()));
        }
        let uid = self.user_id(device_id)?;
        search(|start, end| {
            self.passthrough(device_id, "searchVideoOfDay", json!({
            "playback": {"search_video_utility": {"channel": 0, "date": date, "start_index": start, "end_index": end, "id": uid}}
        }))
        })
    }

    pub fn open_playback(
        &self,
        device_id: &str,
        clip: &Clip,
        cancel: &RelayCancel,
    ) -> Result<Mp2tParts<RelaySocket>> {
        cancel.check()?;
        if clip.start <= 0 || clip.end <= clip.start {
            return Err(Error::Cloud("invalid recording interval".into()));
        }
        let uid = self.user_id(device_id)?;
        cancel.check()?;
        let relay = self.relay_request(
            device_id,
            StreamType::Playback,
            json!({"audio_config": {"encode_type": "G711ulaw", "sample_rate": "16"}}),
            false,
        )?;
        let body = serde_json::to_vec(&start_request(uid, clip))?;
        let sock = relay.connect(StreamType::Playback, "OnTapo", &body, cancel)?;
        let mut parts = Mp2tParts::with_controls(BufReader::new(sock), RelaySocket::write_part);
        parts.playback_user = Some(uid);
        Ok(parts)
    }
}

fn parse_uid(r: &Value) -> Result<i64> {
    code_str(&r["user_id"])
        .parse()
        .ok()
        .filter(|id| *id > 0)
        .ok_or_else(|| Error::Cloud("missing playback user".into()))
}

// A smaller, inclusive search window is required on recent C200 firmware.
fn search(mut page: impl FnMut(usize, usize) -> Result<Value>) -> Result<Vec<Clip>> {
    const PAGE: usize = 50;
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for from in (0..10000).step_by(PAGE) {
        let data = page(from, from + PAGE - 1)?;
        let Some(rows) = data["playback"]["search_video_results"].as_array() else {
            if data["playback"].is_object() && data["playback"]["search_video_results"].is_null() {
                break;
            }
            return Err(Error::Cloud("invalid clip list".into()));
        };
        let before = out.len();
        for row in rows.iter().filter_map(Value::as_object) {
            for item in row.values() {
                let (Ok(start), Ok(end)) = (
                    code_str(&item["startTime"]).parse::<i64>(),
                    code_str(&item["endTime"]).parse::<i64>(),
                ) else {
                    continue;
                };
                if start > 0 && end > start && seen.insert((start, end)) {
                    out.push(Clip { start, end });
                }
            }
        }
        if rows.len() < PAGE || before == out.len() {
            break;
        }
        if from + PAGE >= 10000 && out.len() >= 10000 {
            return Err(Error::Cloud("too many clips".into()));
        }
    }
    Ok(out)
}

fn start_request(uid: i64, clip: &Clip) -> Value {
    json!({"type":"request","seq":1,"params":{"method":"get",
        "playback":{"client_id":uid,"channels":[0,1],"scale":"1/1","start_time":clip.start.to_string(),
        "end_time":clip.end.to_string(),"event_type":[1,2]}}})
}
pub(crate) fn stop_request(uid: i64, seq: u64) -> Vec<u8> {
    json!({"type":"request","seq":seq,"params":{"method":"stop","playback":{"client_id":uid,"channels":[0,1]}}}).to_string().into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn playback_uses_camera_id_not_a_default() {
        assert_eq!(parse_uid(&json!({"user_id":"72"})).unwrap(), 72);
        assert_eq!(parse_uid(&json!({"user_id":6})).unwrap(), 6);
        assert!(parse_uid(&json!({})).is_err());
        assert!(parse_uid(&json!({"user_id":"0"})).is_err());
        let start = start_request(72, &Clip { start: 5, end: 124 });
        assert_eq!(start["params"]["method"], "get");
        assert_eq!(start["params"]["playback"]["end_time"], "124");
        let stop: Value = serde_json::from_slice(&stop_request(72, 13)).unwrap();
        assert_eq!(stop["params"]["method"], "stop");
        assert_eq!(stop["params"]["playback"]["client_id"], 72);
        assert_eq!(stop["seq"], 13);
    }
    fn batch(first: usize, end: usize) -> Value {
        let rows: Vec<_> = (first..end)
            .map(|n| json!({"a":{"startTime":(n+1).to_string(),"endTime":n+2}}))
            .collect();
        json!({"playback":{"search_video_results":rows}})
    }
    #[test]
    fn pages_inclusive_and_repeated_pages_stop() {
        let mut calls = 0;
        let clips = search(|a, b| {
            assert_eq!(b, a + 49);
            calls += 1;
            Ok(batch(a, (b + 1).min(117)))
        })
        .unwrap();
        assert_eq!((calls, clips.len(), clips[116].end), (3, 117, 118));
        let mut calls = 0;
        let items = search(|_, _| {
            calls += 1;
            Ok(batch(0, 50))
        })
        .unwrap();
        assert_eq!((calls, items.len()), (2, 50));
    }
    #[test]
    fn malformed_clips_and_duplicates_are_skipped() {
        let clips = search(|_, _| {
            Ok(json!({"playback":{"search_video_results":[
            {"a":{"startTime":"19","endTime":"21"},"b":{"startTime":19,"endTime":21}},
            {"c":{"startTime":26,"endTime":24},"d":{"endTime":12}}]}}))
        })
        .unwrap();
        assert_eq!(clips.len(), 1);
    }
}
