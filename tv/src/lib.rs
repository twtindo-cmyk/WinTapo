//! Android calls these on one serial worker. Only cancellation runs on the UI thread.
use jni::{
    objects::{JClass, JObject, JString, JValue},
    sys::{jint, jlong, jstring},
    JNIEnv,
};
use serde_json::{json, Value};
use std::{
    sync::{
        atomic::{AtomicI64, Ordering},
        Mutex,
    },
    time::Instant,
};
use tapo_core::{
    AudioCodec, Cloud, Error, RelayCancel, Session, TsDemux, Verification, VideoCodec,
};
use zeroize::Zeroizing;

static ACCOUNT: Mutex<Option<Cloud>> = Mutex::new(None);
static STREAM: Mutex<(i64, Option<RelayCancel>)> = Mutex::new((0, None));
// Native audio delivery is opt-in, scoped to the selected phone stream.
static LISTENING: AtomicI64 = AtomicI64::new(0);

fn request(op: i32, arg: &str, secret: &str) -> Result<Value, &'static str> {
    let mut guard = ACCOUNT.lock().map_err(|_| "failed")?;
    match op {
        0 => {
            *guard = None;
            return Ok(json!({"status":"out"}));
        }
        1 | 2 => {
            let mut c = Cloud::new(Session::default()).map_err(|_| "network")?;
            let method = if op == 1 {
                Verification::Email
            } else {
                Verification::App
            };
            match c.login_with_verification(arg.trim(), secret, method) {
                Ok(()) => *guard = Some(c),
                Err(Error::MfaRequired { .. }) => {
                    *guard = Some(c);
                    return Ok(json!({"status":"code"}));
                }
                Err(Error::Http(_) | Error::Io(_)) => return Err("network"),
                Err(_) => return Err("login"),
            }
        }
        3 => {
            let c = guard.as_mut().ok_or("login")?;
            if c.complete_mfa(secret.trim()).is_err() {
                return Err(if c.awaiting_code() {
                    "badcode"
                } else {
                    "login"
                });
            }
        }
        4 => {
            let s: Session = serde_json::from_str(secret).map_err(|_| "session")?;
            if !s.valid() {
                return Err("session");
            }
            *guard = Some(Cloud::new(s).map_err(|_| "session")?);
        }
        5 => {}
        _ => return Err("failed"),
    }
    let c = guard.as_ref().ok_or("session")?;
    if !c.session.valid() {
        return Err("session");
    }
    let mut cameras = c.cameras().map_err(|e| match e {
        Error::Auth(_) => "session",
        Error::Http(e) if e.status().is_some_and(|s| s.as_u16() == 401) => "session",
        _ => "network",
    })?;
    cameras.sort_by_cached_key(|cam| (cam.online == Some(false), cam.name.to_lowercase()));
    let mut result = json!({"status":"ok","cameras":cameras});
    if matches!(op, 1..=3) {
        result["session"] = json!(serde_json::to_string(&c.session).map_err(|_| "session")?);
    }
    Ok(result)
}

#[no_mangle]
pub extern "system" fn Java_io_wintapo_tv_MainActivity_request(
    mut env: JNIEnv,
    _: JClass,
    op: jint,
    arg: JString,
    secret: JString,
) -> jstring {
    let arg: String = env.get_string(&arg).map(Into::into).unwrap_or_default();
    let secret = Zeroizing::new(
        env.get_string(&secret)
            .map(String::from)
            .unwrap_or_default(),
    );
    let result = request(op, &arg, &secret).unwrap_or_else(|code| json!({"status":code}));
    env.new_string(result.to_string())
        .map(JString::into_raw)
        .unwrap_or(std::ptr::null_mut())
}

// Reserve a generation before scheduling work. A queued task cannot reopen
// a stream after Back, Home, surface destruction or a channel change.
fn switch(active: bool) -> i64 {
    let mut slot = STREAM.lock().unwrap();
    LISTENING.store(0, Ordering::Release);
    if let Some(stop) = slot.1.take() {
        stop.cancel();
    }
    slot.0 = slot.0.wrapping_add(1);
    if active {
        slot.1 = Some(RelayCancel::default());
    }
    slot.0
}

#[no_mangle]
pub extern "system" fn Java_io_wintapo_tv_MainActivity_listen(_: JNIEnv, _: JClass, ticket: jlong) {
    listen(ticket);
}

fn listen(ticket: i64) {
    let slot = STREAM.lock().unwrap();
    if ticket == 0 || (slot.0 == ticket && slot.1.is_some()) {
        LISTENING.store(ticket, Ordering::Release);
    }
}

#[no_mangle]
pub extern "system" fn Java_io_wintapo_tv_MainActivity_selectStream(
    _: JNIEnv,
    _: JClass,
    active: jint,
) -> jlong {
    switch(active != 0)
}

fn play(
    env: &mut JNIEnv,
    sink: JObject,
    id: &str,
    model: &str,
    ticket: i64,
    hd: bool,
    stop: RelayCancel,
) -> Result<(), &'static str> {
    let c = ACCOUNT.lock().unwrap().clone().ok_or("session")?;
    let mut stream = c
        .open_live(
            id,
            model,
            json!({"audio_config":{"encode_type":"G711ulaw","sample_rate":"16"}}),
            hd,
            &stop,
        )
        .map_err(|_| "relay")?;
    let mut ts = TsDemux::new();
    let mut last = Instant::now();
    while !stop.cancelled() {
        let Some(part) = stream.next_payload().map_err(|_| "relay")? else {
            return Err("relay");
        };
        let units = ts.feed(&part);
        if ts.video_codec == Some(VideoCodec::Hevc) {
            return Err("codec");
        }
        if LISTENING.load(Ordering::Acquire) == ticket && !units.audio.is_empty() {
            if let Some(codec) = ts.audio_codec {
                let data = env
                    .byte_array_from_slice(&units.audio)
                    .map_err(|_| "codec")?;
                let data = env.auto_local(data);
                env.call_method(
                    &sink,
                    "onAudio",
                    "([BZ)V",
                    &[
                        JValue::Object(data.as_ref()),
                        JValue::Bool((codec == AudioCodec::Mulaw).into()),
                    ],
                )
                .map_err(|_| "codec")?;
            }
        }
        for (frame, pts) in units.frames.into_iter().zip(units.pts) {
            if stop.cancelled() {
                return Ok(());
            }
            if frame.len() > 2 * 1024 * 1024 {
                return Err("codec");
            }
            let data = env.byte_array_from_slice(&frame).map_err(|_| "codec")?;
            let data = env.auto_local(data);
            let ok = env
                .call_method(
                    &sink,
                    "onFrame",
                    "([BJ)Z",
                    &[
                        JValue::Object(data.as_ref()),
                        JValue::Long(pts.map_or(-1, |p| p as i64)),
                    ],
                )
                .and_then(|v| v.z())
                .map_err(|_| "codec")?;
            if !ok {
                return Err("codec");
            }
            last = Instant::now();
        }
        if last.elapsed().as_secs() > 18 {
            return Err("relay");
        }
    }
    Ok(())
}

#[no_mangle]
pub extern "system" fn Java_io_wintapo_tv_MainActivity_watch(
    mut env: JNIEnv,
    _: JClass,
    ticket: jlong,
    id: JString,
    model: JString,
    sink: JObject,
    hd: jni::sys::jboolean,
) -> jint {
    let stop = {
        let slot = STREAM.lock().unwrap();
        if slot.0 != ticket {
            return 0;
        }
        let Some(s) = slot.1.clone() else { return 0 };
        s
    };
    let id: String = env.get_string(&id).map(Into::into).unwrap_or_default();
    let model: String = env.get_string(&model).map(Into::into).unwrap_or_default();
    match play(&mut env, sink, &id, &model, ticket, hd != 0, stop.clone()) {
        _ if stop.cancelled() => 0,
        Err("codec") => 2,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn channel_switch_and_home_interrupt_every_ticket() {
        let first = switch(true);
        let old = STREAM.lock().unwrap().1.clone().unwrap();
        listen(first);
        assert_eq!(LISTENING.load(Ordering::Acquire), first);
        let next = switch(true);
        assert_ne!(first, next);
        listen(first); // a stale tap cannot unmute the next camera
        assert_eq!(LISTENING.load(Ordering::Acquire), 0);
        listen(next);
        assert_eq!(LISTENING.load(Ordering::Acquire), next);
        listen(0);
        assert_eq!(LISTENING.load(Ordering::Acquire), 0);
        listen(next);
        assert!(old.cancelled());
        let second = STREAM.lock().unwrap().1.clone().unwrap();
        switch(false);
        assert!(second.cancelled());
        assert_eq!(LISTENING.load(Ordering::Acquire), 0);
        assert!(STREAM.lock().unwrap().1.is_none());
    }
    #[test]
    fn invalid_saved_account_is_rejected_without_network() {
        assert_eq!(request(4, "", "{}").unwrap_err(), "session");
        assert_eq!(request(0, "", "").unwrap()["status"], "out");
        assert_eq!(request(5, "", "").unwrap_err(), "session");
    }
}
