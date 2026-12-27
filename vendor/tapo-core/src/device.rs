//! Camera list and commands, tunnelled through the cloud to each camera's own JSON API.

use crate::client::code_str;
use crate::client::Cloud;
use crate::error::{Error, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Serialize;
use serde_json::{json, Value};
use std::{collections::HashSet, sync::atomic::Ordering};
fn absent(status: u16) -> bool {
    matches!(status, 404 | 405 | 501)
}

const PAGE_SIZE: usize = 100;

// Some gateways omit status, especially for shared devices. Unknown status
// still warrants a real preview. An affirmative signal wins over a stale flag.
fn online_status(d: &Value) -> Option<bool> {
    let parse = |v: &Value| match v {
        Value::Bool(b) => Some(*b),
        Value::String(s) if s.eq_ignore_ascii_case("online") || s.eq_ignore_ascii_case("true") => {
            Some(true)
        }
        Value::String(s)
            if s.eq_ignore_ascii_case("offline") || s.eq_ignore_ascii_case("false") =>
        {
            Some(false)
        }
        _ => match as_count(v) {
            Some(0) => Some(false),
            Some(1) => Some(true),
            _ => None,
        },
    };
    let a = parse(&d["status"]);
    let b = parse(&d["online"]);
    if a == Some(true) || b == Some(true) {
        Some(true)
    } else {
        a.or(b)
    }
}

fn as_count(value: &Value) -> Option<usize> {
    value
        .as_u64()
        .and_then(|v| usize::try_from(v).ok())
        .or_else(|| value.as_str()?.parse().ok())
}

// Some catalogues send "C500 1.0" in deviceModel. Preserve that string for
// relay negotiation. Never interpret a firmware build or a serial as hardware.
fn revision(value: &str) -> Option<&str> {
    let value = value.trim();
    let value = value.strip_prefix(['V', 'v']).unwrap_or(value);
    let digits = |s: &str| (1..=2).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
    let valid = match value.split_once('.') {
        Some((major, minor)) => digits(major) && digits(minor),
        None => digits(value),
    };
    valid.then_some(value)
}

fn model_parts(raw: &str) -> (&str, Option<&str>) {
    let raw = raw.trim();
    let model = raw.strip_prefix("Tapo ").unwrap_or(raw).trim();
    if let Some((family, tail)) = model.rsplit_once(char::is_whitespace) {
        let family = family.trim_end();
        let upper = family.to_ascii_uppercase();
        let camera = ["C", "TC", "D", "TD"].iter().any(|prefix| {
            upper
                .strip_prefix(prefix)
                .is_some_and(|s| s.as_bytes().first().is_some_and(u8::is_ascii_digit))
        });
        if camera
            && !family.contains(char::is_whitespace)
            && (tail.contains('.') || tail.starts_with(['v', 'V']))
        {
            if let Some(version) = revision(tail) {
                return (family, Some(version));
            }
        }
    }
    (model, None)
}

fn hardware_version(d: &Value, raw: &str) -> Option<String> {
    [
        "hwVer",
        "hwVersion",
        "hardwareVersion",
        "hw_ver",
        "hardware_version",
    ]
    .iter()
    .find_map(|&key| match &d[key] {
        Value::String(s) => revision(s).map(str::to_owned),
        Value::Number(n) => revision(&n.to_string()).map(str::to_owned),
        _ => None,
    })
    .or_else(|| model_parts(raw).1.map(str::to_owned))
}

/// The server may lower pageSize. Consume whole pages, ignoring duplicates when
/// a camera is registered while the list is being read.
fn collect_cameras(mut fetch: impl FnMut(usize) -> Result<Value>) -> Result<Vec<Camera>> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for page in 0.. {
        let r = fetch(page)?;
        if r.get("errorCode")
            .or_else(|| r.get("error_code"))
            .is_some_and(|code| code_str(code) != "0")
        {
            return Err(Error::Cloud("camera list denied".into()));
        }
        let rows = r["data"]
            .as_array()
            .or_else(|| r["deviceList"].as_array())
            .ok_or_else(|| Error::Cloud("invalid camera list".into()))?;
        let before = out.len();
        let total = as_count(&r["total"])
            .or_else(|| as_count(&r["totalCount"]))
            .or_else(|| as_count(&r["totalNum"]));
        for d in rows {
            let Some(id) = d["thingName"]
                .as_str()
                .or_else(|| d["deviceId"].as_str())
                .filter(|id| {
                    !id.is_empty()
                        && !id.chars().any(char::is_control)
                        && !matches!(*id, "." | "..")
                })
            else {
                continue;
            };
            if !seen.insert(id.to_owned()) {
                continue;
            }
            let raw = d["nickname"].as_str().unwrap_or_default();
            let alias = d["alias"]
                .as_str()
                .filter(|s| !s.is_empty())
                .or_else(|| d["deviceName"].as_str());
            let model = d["deviceModel"]
                .as_str()
                .or_else(|| d["model"].as_str())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("Tapo")
                .to_owned();
            let name = STANDARD
                .decode(raw)
                .ok()
                .and_then(|b| String::from_utf8(b).ok())
                .filter(|s| !s.chars().any(char::is_control))
                .unwrap_or_else(|| raw.to_owned());
            let name = if name.trim().is_empty() {
                alias.unwrap_or_default().to_owned()
            } else {
                name
            };
            let name = if name.trim().is_empty() {
                format!("{} · {}", model_parts(&model).0, out.len() + 1)
            } else {
                name
            };
            out.push(Camera {
                id: id.to_owned(),
                name,
                online: online_status(d),
                shared: as_count(&d["role"]) == Some(1) || d["isShared"] == true,
                ptz: is_ptz_model(&model),
                hardware_version: hardware_version(d, &model),
                model,
            });
        }
        // A row repeated at a page boundary must not hide the last device.
        if rows.is_empty()
            || before == out.len()
            || total.is_some_and(|n| out.len() >= n)
            || (total.is_none()
                && rows.len()
                    < as_count(&r["pageSize"])
                        .filter(|n| *n > 0)
                        .unwrap_or(PAGE_SIZE))
        {
            break;
        }
    }
    Ok(out)
}

/// Heuristic PTZ recognition covering current and future Tapo pan/tilt series:
/// C2xx (C200..C299), C5xx (C500..C599), C6xx (C600..C699), C84x, TC7x (TC70..TC79), TC4x (TC40..TC49).
pub fn is_ptz_model(model: &str) -> bool {
    let upper = model.to_ascii_uppercase();
    if upper.contains("PTZ") {
        return true;
    }
    has_series(&upper, "C2", 2)
        || has_series(&upper, "C5", 2)
        || has_series(&upper, "C6", 2)
        || has_series(&upper, "C84", 1)
        || has_series(&upper, "TC7", 1)
        || has_series(&upper, "TC4", 1)
}

/// Known fixed-lens Tapo series so capability probes are only sent to unknown future models.
pub fn is_known_fixed_model(model: &str) -> bool {
    let upper = model.to_ascii_uppercase();
    has_series(&upper, "C1", 2)
        || has_series(&upper, "C3", 2)
        || has_series(&upper, "C4", 2)
        || has_series(&upper, "C7", 2)
        || has_series(&upper, "TC6", 1)
        || has_series(&upper, "TC8", 1)
}

fn has_series(upper: &str, prefix: &str, digits: usize) -> bool {
    let bytes = upper.as_bytes();
    let p = prefix.as_bytes();
    for i in 0..bytes.len() {
        if i > 0 && bytes[i - 1].is_ascii_alphanumeric() {
            continue;
        }
        if bytes[i..].starts_with(p) {
            let rest = &bytes[i + p.len()..];
            if rest.len() >= digits && rest[..digits].iter().all(|b| b.is_ascii_digit()) {
                let after = rest.get(digits).copied();
                if !after.is_some_and(|b| b.is_ascii_digit()) {
                    return true;
                }
            }
        }
    }
    false
}

#[derive(Clone, Debug, Serialize)]
pub struct Camera {
    pub id: String,
    pub name: String,
    pub model: String,
    pub hardware_version: Option<String>,
    /// None means no recognised status was reported by the gateway.
    pub online: Option<bool>,
    #[serde(default)]
    pub shared: bool,
    /// Pan/tilt capable (C200/C210 yes, C310 no). Filled from the feature list on demand.
    pub ptz: bool,
}

impl Camera {
    pub fn model_name(&self) -> &str {
        model_parts(&self.model).0
    }
}

impl Cloud {
    /// List the account's Tapo cameras.
    pub fn cameras(&self) -> Result<Vec<Camera>> {
        let modern = collect_cameras(|page| {
            let url = format!(
                "{}/v2/things?page={page}&pageSize={PAGE_SIZE}&deviceTypes=SMART.IPCAMERA",
                self.app_server()?
            );
            let mut req = self
                .http()
                .get(url)
                .header("Authorization", format!("ut|{}", self.token()?));
            for (k, v) in self.app_headers() {
                req = req.header(k, v);
            }
            Ok(req.send()?.error_for_status()?.json()?)
        });
        // A regional gateway may expose only the account-device listing.
        // Permission failures and timeouts must not be treated as empty lists.
        let use_account = match &modern {
            Ok(items) => items.is_empty(),
            Err(Error::Http(e)) => e.status().is_some_and(|s| absent(s.as_u16())),
            Err(Error::Cloud(s)) => s == "invalid camera list",
            _ => false,
        };
        if !use_account {
            return modern;
        }
        let mut offset = 0;
        let account = collect_cameras(|_| {
            let mut response = self.wap_v2(
                "/api/v2/common/getDeviceListByPage",
                json!({
                    "deviceTypeList":["SMART.IPCAMERA"],"index":offset,"limit":20
                }),
            )?;
            if let Some(rows) = response["deviceList"].as_array() {
                offset += rows.len();
                response["pageSize"] = json!(20);
            }
            Ok(response)
        });
        match (modern, account) {
            (_, Ok(rows)) => Ok(rows),
            (Ok(empty), Err(_)) => Ok(empty),
            (_, Err(e)) => Err(e),
        }
    }

    /// Send a request to the camera's own API via the cloud.
    pub fn device_raw(&self, device_id: &str, request_data: Value) -> Result<Value> {
        let body =
            json!({"inputParams": {"requestData": request_data}, "serviceId": "passthrough"});
        let post = |version: &str| -> Result<reqwest::blocking::Response> {
            let mut url = reqwest::Url::parse(self.app_server()?)
                .map_err(|_| Error::Auth("invalid gateway".into()))?;
            url.path_segments_mut()
                .map_err(|_| Error::Auth("invalid gateway".into()))?
                .pop_if_empty()
                .extend([version, "things", device_id, "services-sync"]);
            let mut req = self
                .http()
                .post(url)
                .header("Authorization", format!("ut|{}", self.token()?))
                .header("Content-Type", "application/json; charset=UTF-8");
            for (k, v) in self.app_headers() {
                req = req.header(k, v);
            }
            Ok(req.json(&body).send()?)
        };
        let legacy = self.use_v1.load(Ordering::Relaxed);
        let mut response = post(if legacy { "v1" } else { "v2" })?;
        // A motor command is never replayed after a timeout or camera error.
        if !legacy && absent(response.status().as_u16()) {
            response = post("v1")?;
            if response.status().is_success() {
                self.use_v1.store(true, Ordering::Relaxed);
            }
        }
        let r: Value = response.error_for_status()?.json()?;
        let res = &r["outputParams"]["responseData"];
        if res.get("error_code").map(code_str).as_deref() != Some("0") {
            return Err(Error::Camera {
                method: "services-sync".into(),
                code: res["error_code"].as_i64().unwrap_or(-1),
            });
        }
        Ok(res.clone())
    }

    /// Run one named camera command through `multipleRequest`.
    pub fn passthrough(&self, device_id: &str, method: &str, params: Value) -> Result<Value> {
        let res = self.device_raw(
            device_id,
            json!({
                "method": "multipleRequest",
                "params": {"requests": [{"method": method, "params": params}]}
            }),
        )?;
        let one = &res["result"]["responses"][0];
        if one.get("error_code").map(code_str).as_deref() != Some("0") {
            return Err(Error::Camera {
                method: method.into(),
                code: one["error_code"].as_i64().unwrap_or(-1),
            });
        }
        Ok(one.get("result").cloned().unwrap_or(Value::Null))
    }

    /// Relative pan/tilt step. x: left −/right +, y: down −/up +.
    pub fn move_motor(&self, device_id: &str, x: i32, y: i32) -> Result<()> {
        self.passthrough(
            device_id,
            "motorMove",
            json!({"motor": {"move": {"x_coord": x.to_string(), "y_coord": y.to_string()}}}),
        )?;
        Ok(())
    }

    pub fn set_led(&self, device_id: &str, on: bool) -> Result<()> {
        self.passthrough(
            device_id,
            "setLedStatus",
            json!({"led": {"config": {"enabled": if on {"on"} else {"off"}}}}),
        )?;
        Ok(())
    }

    /// Privacy mode (lens cover). `on` blanks the camera.
    pub fn set_privacy(&self, device_id: &str, on: bool) -> Result<()> {
        self.passthrough(
            device_id,
            "setLensMaskConfig",
            json!({"lens_mask": {"lens_mask_info": {"enabled": if on {"on"} else {"off"}}}}),
        )?;
        Ok(())
    }

    /// Arm/disarm the on-motion siren + light alarm.
    pub fn set_alarm(&self, device_id: &str, on: bool) -> Result<()> {
        self.passthrough(
            device_id,
            "setAlertConfig",
            json!({"msg_alarm": {"chn1_msg_alarm_info": {"enabled": if on {"on"} else {"off"}}}}),
        )?;
        Ok(())
    }

    /// Start continuous patrol/sweep. `horizontal` sweeps pan (x), else tilt (y).
    pub fn cruise(&self, device_id: &str, horizontal: bool) -> Result<()> {
        self.passthrough(
            device_id,
            "cruiseMove",
            json!({"motor": {"cruise": {"coord": if horizontal {"x"} else {"y"}}}}),
        )?;
        Ok(())
    }

    /// Stop an active patrol/sweep.
    pub fn cruise_stop(&self, device_id: &str) -> Result<()> {
        self.passthrough(
            device_id,
            "cruiseStop",
            json!({"motor": {"cruise_stop": {}}}),
        )?;
        Ok(())
    }

    pub fn goto_preset(&self, device_id: &str, preset_id: &str) -> Result<()> {
        self.passthrough(
            device_id,
            "motorMoveToPreset",
            json!({"preset": {"goto_preset": {"id": preset_id}}}),
        )?;
        Ok(())
    }

    /// Preset ids paired with their names.
    pub fn presets(&self, device_id: &str) -> Result<Vec<(String, String)>> {
        let r = self.passthrough(
            device_id,
            "getPresetConfig",
            json!({"preset": {"name": ["preset"]}}),
        )?;
        let p = &r["preset"]["preset"];
        let ids = p["id"].as_array().cloned().unwrap_or_default();
        let names = p["name"].as_array().cloned().unwrap_or_default();
        Ok(ids
            .iter()
            .zip(names.iter())
            .map(|(i, n)| {
                (
                    i.as_str().unwrap_or_default().to_string(),
                    n.as_str().unwrap_or_default().to_string(),
                )
            })
            .collect())
    }

    /// Probe motor/preset capability dynamically for future unknown camera models.
    pub fn probe_ptz(&self, device_id: &str) -> Option<bool> {
        match self.presets(device_id) {
            Ok(_) => Some(true),
            Err(Error::Camera {
                code: -40101 | -40210 | -40209,
                ..
            }) => Some(false),
            Err(_) => None,
        }
    }

    /// Read current `(privacy_enabled, led_enabled)` states without failing on shared-camera denials.
    pub fn device_state(&self, device_id: &str) -> (Option<bool>, Option<bool>) {
        let Ok(res) = self.device_raw(
            device_id,
            json!({
                "method": "multipleRequest",
                "params": {
                    "requests": [
                        {"method": "getLensMaskConfig", "params": {"lens_mask": {"name": ["lens_mask_info"]}}},
                        {"method": "getLedStatus", "params": {"led": {"name": ["config"]}}}
                    ]
                }
            }),
        ) else {
            return (None, None);
        };
        parse_device_state(&res)
    }

    /// Microphone sample rate in Hz (C210 = 8000, C200/C310 = 16000); cameras ignore the relay's request.
    pub fn mic_rate(&self, device_id: &str) -> Result<u32> {
        let r = self.passthrough(
            device_id,
            "getAudioConfig",
            json!({"audio_config": {"name": ["microphone"]}}),
        )?;
        let khz = r["audio_config"]["microphone"]["sampling_rate"]
            .as_str()
            .unwrap_or("16");
        Ok(khz.parse::<u32>().unwrap_or(16) * 1000)
    }
}

fn parse_device_state(res: &Value) -> (Option<bool>, Option<bool>) {
    let parse_on = |v: &Value| match v.as_str() {
        Some("on") => Some(true),
        Some("off") => Some(false),
        _ => None,
    };
    let mut privacy = None;
    let mut led = None;
    if let Some(items) = res["result"]["responses"].as_array() {
        for one in items {
            if one.get("error_code").map(code_str).as_deref() != Some("0") {
                continue;
            }
            let r = &one["result"];
            if privacy.is_none() {
                privacy = parse_on(&r["lens_mask"]["lens_mask_info"]["enabled"]);
            }
            if led.is_none() {
                led = parse_on(&r["led"]["config"]["enabled"]);
            }
        }
    }
    (privacy, led)
}

#[cfg(test)]
mod paging_tests {
    use super::*;
    #[test]
    fn separate_hardware_revision_preserves_raw_relay_model() {
        let list = collect_cameras(|_| {
            Ok(json!({"data":[
                {"thingName":"a","deviceModel":"Tapo C500 1.0"},
                {"thingName":"b","deviceModel":"C100 5.0","hwVer":"5.20"},
                {"thingName":"c","deviceModel":"C520WS V1.0","hwVersion":null},
                {"thingName":"d","model":"C200","hardwareVersion":"V3.0"},
                {"thingName":"e","model":"C100","fwVer":"4.0"},
                {"thingName":"f","model":"TC70(EU) 2.0","hw_ver":"bad"},
                {"thingName":"g","model":"D230","hwVersion":2}
            ]}))
        })
        .unwrap();
        assert_eq!(list[0].model, "Tapo C500 1.0");
        assert_eq!(list[0].name, "C500 · 1");
        assert_eq!(
            list.iter()
                .map(|c| (c.model_name(), c.hardware_version.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("C500", Some("1.0")),
                ("C100", Some("5.20")),
                ("C520WS", Some("1.0")),
                ("C200", Some("3.0")),
                ("C100", None),
                ("TC70(EU)", Some("2.0")),
                ("D230", Some("2"))
            ]
        );
    }
    #[test]
    fn ambiguous_suffix_is_not_a_hardware_version() {
        for raw in [
            "C500 2",
            "Test 3.0",
            "C120 2024.5",
            "C100 1.3.1",
            "C210",
            "Tapo",
            "C500 4.x",
            "C500 vv4.0",
            "C500 firmware 1.0",
            "C100 Pro",
        ] {
            assert_eq!(model_parts(raw), (raw, None));
        }
    }
    #[test]
    fn offline_is_not_the_same_as_unknown() {
        for status in [json!(0), json!("0"), json!("OFFLINE"), json!(false)] {
            assert_eq!(online_status(&json!({"status":status})), Some(false));
        }
        for status in [json!(1), json!("1"), json!("ONLINE"), json!(true)] {
            assert_eq!(online_status(&json!({"status":status})), Some(true));
        }
        assert_eq!(
            online_status(&json!({"status":0,"online":true})),
            Some(true)
        );
        assert_eq!(online_status(&json!({"online":false})), Some(false));
        assert_eq!(online_status(&json!({"status":"busy"})), None);
        assert_eq!(online_status(&json!({})), None);
    }
    #[test]
    fn many_server_pages_and_duplicates() {
        let cameras =
            collect_cameras(|page| {
                assert!(page < 3);
                let items:Vec<_>=(page*99..(page*99+100).min(230)).map(|n|json!({
                "thingName":format!("fixture-{n}"),"status":1,
                "nickname":STANDARD.encode(format!("Kamera {n}")),"deviceModel":"Tapo C500"
            })).collect();
                Ok(json!({"total":230,"data":items}))
            })
            .unwrap();
        assert_eq!(cameras.len(), 230);
        assert_eq!(cameras[229].name, "Kamera 229");
        assert!(cameras[0].ptz);
    }
    #[test]
    fn overlapping_pages_do_not_hide_the_last_paired_camera() {
        let cameras = collect_cameras(|page| {
            let ids: &[&str] = match page {
                0 => &["a", "b"],
                1 => &["b", "c"],
                2 => &["d"],
                _ => panic!("unexpected page"),
            };
            let data: Vec<_> = ids.iter().map(|id| json!({"deviceId": id})).collect();
            Ok(json!({"totalNum":4, "pageSize":2, "deviceList":data}))
        })
        .unwrap();
        assert_eq!(cameras.len(), 4);
        assert_eq!(cameras.last().unwrap().id, "d");
    }
    #[test]
    fn repeated_page_terminates_and_handles_plaintext_name() {
        let mut calls = 0;
        let c = collect_cameras(|_| {
            calls += 1;
            assert!(calls <= 2);
            Ok(json!({
                "data":[{"thingName":"camera","nickname":"Kamera depan","deviceModel":"C100"}],
                "total":"500"
            }))
        })
        .unwrap();
        assert_eq!(c.len(), 1);
        assert_eq!(calls, 2);
        assert!(!c[0].ptz);
        assert_eq!(c[0].name, "Kamera depan");
    }
    #[test]
    fn alternative_device_list_and_reduced_page_size() {
        let list=collect_cameras(|page|{
            let data:Vec<_>=(page*2..(page*2+2).min(13)).map(|i|json!({
                "deviceId":format!("fixture-{i}"),"alias":format!("Room {i}"),"deviceModel":"C200","status":"online",
                "role": if i == 0 { 1 } else { 0 },
                "isShared": i == 1
            })).collect();
            Ok(json!({"totalNum":"13","pageSize":"2","deviceList":data}))
        }).unwrap();
        assert_eq!(list.len(), 13);
        assert_eq!(list[12].name, "Room 12");
        assert!(list[0].online == Some(true) && list[0].ptz);
        assert!(list[0].shared);
        assert!(list[1].shared);
        assert!(!list[2].shared);
        assert!(collect_cameras(|_| Ok(json!({"errorCode":-1,"data":[]}))).is_err());
    }
    #[test]
    fn never_repeat_commands_on_timeouts_or_account_failures() {
        for status in [400, 401, 403, 408, 409, 429, 500, 503, 504] {
            assert!(!absent(status));
        }
        assert!(absent(404));
    }
    #[test]
    fn device_state_parses_owned_and_denied_responses() {
        let full = json!({
            "result": {
                "responses": [
                    {"error_code": 0, "result": {"lens_mask": {"lens_mask_info": {"enabled": "on"}}}},
                    {"error_code": 0, "result": {"led": {"config": {"enabled": "off"}}}}
                ]
            }
        });
        assert_eq!(parse_device_state(&full), (Some(true), Some(false)));
        let partial = json!({
            "result": {
                "responses": [
                    {"error_code": -40101},
                    {"error_code": 0, "result": {"led": {"config": {"enabled": "on"}}}}
                ]
            }
        });
        assert_eq!(parse_device_state(&partial), (None, Some(true)));
    }
    #[test]
    fn permission_failure_not_misread_as_empty_account() {
        assert!(collect_cameras(|_| Ok(json!({"error_code":-1}))).is_err());
    }
    #[test]
    fn future_ptz_and_fixed_series_recognition() {
        for ptz in [
            "C200 3.0",
            "Tapo C216",
            "Tapo C260",
            "C500 1.0",
            "C520WS 1.0",
            "Tapo C560WS",
            "Tapo C660",
            "Tapo C840",
            "TC70",
            "TC73",
            "TC40",
            "TC43",
            "Tapo Outdoor PTZ",
        ] {
            assert!(is_ptz_model(ptz), "expected PTZ: {ptz}");
            assert!(!is_known_fixed_model(ptz), "not fixed: {ptz}");
        }
        for fixed in [
            "C100 4.0",
            "C100 5.0",
            "Tapo C125",
            "Tapo C320WS",
            "Tapo C425",
            "Tapo C720",
            "TC60",
            "TC65",
            "TC85",
        ] {
            assert!(!is_ptz_model(fixed), "expected fixed: {fixed}");
            assert!(is_known_fixed_model(fixed), "expected known fixed: {fixed}");
        }
        // Unknown future brand line triggers runtime probe instead of hardcoding.
        assert!(!is_ptz_model("Tapo X90 1.0"));
        assert!(!is_known_fixed_model("Tapo X90 1.0"));
    }
}
