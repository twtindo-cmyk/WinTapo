//! Account and focus operations are serial. Phone previews have independent
//! workers and cancellable tickets. Never hold the ticket lock during playback.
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
const MAX_PREVIEWS: usize = 6;
type Slot = Option<(i64, RelayCancel)>;
struct Streams {
    generation: i64,
    focus: Slot,
    previews: [Slot; MAX_PREVIEWS],
}
static STREAMS: Mutex<Streams> = Mutex::new(Streams::new());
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
    for (index, camera) in cameras.iter().enumerate() {
        result["cameras"][index]["model_name"] = json!(camera.model_name());
    }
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

impl Streams {
    const fn new() -> Self {
        Self {
            generation: 0,
            focus: None,
            previews: [const { None }; MAX_PREVIEWS],
        }
    }
    fn next(&mut self) -> i64 {
        self.generation = self.generation.checked_add(1).unwrap_or(1);
        self.generation
    }
    fn stop(slot: &mut Slot) {
        if let Some((_, stop)) = slot.take() {
            stop.cancel();
        }
    }
    fn select_focus(&mut self, active: bool) -> i64 {
        Self::stop(&mut self.focus);
        for slot in &mut self.previews {
            Self::stop(slot);
        }
        let ticket = self.next();
        if active {
            self.focus = Some((ticket, RelayCancel::default()));
        }
        ticket
    }
    fn preview(&mut self, index: usize) -> i64 {
        if index >= MAX_PREVIEWS || self.focus.is_some() {
            return 0;
        }
        Self::stop(&mut self.previews[index]);
        let ticket = self.next();
        self.previews[index] = Some((ticket, RelayCancel::default()));
        ticket
    }
    fn end_preview(&mut self, ticket: i64) {
        // Old surface callbacks must not cancel the replacement in this slot.
        for slot in &mut self.previews {
            if slot.as_ref().is_some_and(|(id, _)| *id == ticket) {
                Self::stop(slot);
                break;
            }
        }
    }
    fn lookup(&self, ticket: i64) -> Option<(RelayCancel, bool)> {
        if let Some((_, stop)) = self.focus.as_ref().filter(|(id, _)| *id == ticket) {
            return Some((stop.clone(), true));
        }
        self.previews
            .iter()
            .flatten()
            .find(|(id, _)| *id == ticket)
            .map(|(_, stop)| (stop.clone(), false))
    }
}

fn switch(active: bool) -> i64 {
    let mut streams = STREAMS.lock().unwrap();
    LISTENING.store(0, Ordering::Release);
    streams.select_focus(active)
}

#[no_mangle]
pub extern "system" fn Java_io_wintapo_tv_MainActivity_selectPreview(
    _: JNIEnv,
    _: JClass,
    index: jint,
) -> jlong {
    STREAMS.lock().unwrap().preview(index as usize)
}

#[no_mangle]
pub extern "system" fn Java_io_wintapo_tv_MainActivity_stopPreview(
    _: JNIEnv,
    _: JClass,
    ticket: jlong,
) {
    STREAMS.lock().unwrap().end_preview(ticket);
}

#[no_mangle]
pub extern "system" fn Java_io_wintapo_tv_MainActivity_listen(_: JNIEnv, _: JClass, ticket: jlong) {
    listen(ticket);
}

fn listen(ticket: i64) {
    let streams = STREAMS.lock().unwrap();
    if ticket == 0 || streams.focus.as_ref().is_some_and(|(id, _)| *id == ticket) {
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
    let Some((stop, focus)) = STREAMS.lock().unwrap().lookup(ticket) else {
        return 0;
    };
    let id: String = env.get_string(&id).map(Into::into).unwrap_or_default();
    let model: String = env.get_string(&model).map(Into::into).unwrap_or_default();
    match play(
        &mut env,
        sink,
        &id,
        &model,
        ticket,
        focus && hd != 0,
        stop.clone(),
    ) {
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
        let preview = STREAMS.lock().unwrap().preview(0);
        listen(preview);
        assert_eq!(LISTENING.load(Ordering::Acquire), 0);
        let first = switch(true);
        let old = STREAMS.lock().unwrap().lookup(first).unwrap().0;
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
        let second = STREAMS.lock().unwrap().lookup(next).unwrap().0;
        switch(false);
        assert!(second.cancelled());
        assert_eq!(LISTENING.load(Ordering::Acquire), 0);
        assert!(STREAMS.lock().unwrap().focus.is_none());
    }
    #[test]
    fn independent_slots_cannot_interrupt_another_camera_or_newer_page() {
        let mut streams = Streams::new();
        let tickets = (0..6)
            .map(|index| streams.preview(index))
            .collect::<Vec<_>>();
        let workers = tickets
            .iter()
            .map(|&id| streams.lookup(id).unwrap().0)
            .collect::<Vec<_>>();
        assert_eq!(streams.preview(6), 0);
        assert_eq!(streams.preview(usize::MAX), 0);
        assert!(workers.iter().all(|s| !s.cancelled()));
        let newer = streams.preview(2);
        streams.end_preview(tickets[2]);
        assert!(streams.lookup(tickets[2]).is_none());
        let replacement = streams.lookup(newer).unwrap().0;
        assert!(!replacement.cancelled());
        streams.end_preview(tickets[4]);
        for (n, worker) in workers.iter().enumerate() {
            assert_eq!(worker.cancelled(), n == 2 || n == 4);
        }
        let focus = streams.select_focus(true);
        assert_eq!(streams.preview(0), 0);
        streams.end_preview(focus);
        assert!(streams.lookup(focus).unwrap().1);
        assert!(workers.iter().all(RelayCancel::cancelled) && replacement.cancelled());
        streams.select_focus(false);
        assert!(streams.lookup(focus).is_none());
        assert_ne!(streams.preview(0), 0);
    }
    #[test]
    fn simultaneous_previews_are_released_on_home() {
        let mut streams = Streams::new();
        let ready = std::sync::Arc::new(std::sync::Barrier::new(7));
        let mut handles = Vec::new();
        for slot in 0..6 {
            let ticket = streams.preview(slot);
            let (stop, focus) = streams.lookup(ticket).unwrap();
            let ready = ready.clone();
            handles.push(std::thread::spawn(move || {
                let live = !focus && !stop.cancelled();
                ready.wait();
                ready.wait();
                (live, stop.cancelled())
            }));
        }
        ready.wait();
        streams.select_focus(false);
        ready.wait();
        for handle in handles {
            assert_eq!(handle.join().unwrap(), (true, true));
        }
    }
    #[test]
    fn invalid_saved_account_is_rejected_without_network() {
        assert_eq!(request(4, "", "{}").unwrap_err(), "session");
        assert_eq!(request(0, "", "").unwrap()["status"], "out");
        assert_eq!(request(5, "", "").unwrap_err(), "session");
    }
}
