//! A visible camera owns at most one decoder and a single latest-frame slot.
//! Retiring workers continue to count against the budget until they exit.
use crate::capture::{self, Mp4Recorder};
use crate::i18n::{Msg, NO_DECODER, SIGN_BACK_IN};
use crate::{
    audio_out::Speaker,
    decode::{new_decoder, YuvFrame},
    video_gl::GpuVideo,
};
use eframe::glow;
use std::{
    io,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use tapo_core::{Clip, Cloud, RelayCancel, TsDemux, VideoCodec};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Source {
    pub id: String,
    pub model: String,
    pub hd: bool,
    pub playback: Option<(i64, i64)>,
    pub demo: Option<usize>,
    /// One explicit attempt from the player despite an offline listing.
    pub offline_probe: bool,
}
/// Only confirmed offline idle tiles skip preview. A stale catalogue
/// response must not evict a healthy feed.
pub fn wants_preview(online: Option<bool>, focused: bool, fresh: bool) -> bool {
    online != Some(false) || focused || fresh
}
#[derive(Clone, Copy, PartialEq)]
pub enum Phase {
    Connecting,
    Playing,
    Retry(u64),
    Ended,
    Error(Msg),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioIssue {
    Output,
    NoTrack,
}
fn audio_issue(output_present: bool, gap: Duration) -> Option<AudioIssue> {
    if !output_present {
        Some(AudioIssue::Output)
    } else if gap >= Duration::from_secs(3) {
        Some(AudioIssue::NoTrack)
    } else {
        None
    }
}

#[derive(Clone, Copy)]
pub struct Metrics {
    pub phase: Phase,
    pub dims: (usize, usize),
    pub frames: u64,
    pub last: Option<Instant>,
    sample: Option<(Instant, u64)>,
    decoded_fps: Option<f32>,
    pub audio_error: Option<AudioIssue>,
}
impl Default for Metrics {
    fn default() -> Self {
        Self {
            phase: Phase::Connecting,
            dims: (0, 0),
            frames: 0,
            last: None,
            sample: None,
            decoded_fps: None,
            audio_error: None,
        }
    }
}
impl Metrics {
    fn picture(&mut self, dims: (usize, usize), now: Instant) {
        self.frames += 1;
        let interrupted = self.phase != Phase::Playing
            || self.dims != dims
            || self
                .last
                .is_some_and(|t| now.duration_since(t) >= Duration::from_secs(3));
        if interrupted {
            self.sample = None;
            self.decoded_fps = None;
        }
        let (start, previous) = *self.sample.get_or_insert((now, self.frames));
        let elapsed = now.duration_since(start);
        if elapsed >= Duration::from_secs(2) {
            self.decoded_fps = Some((self.frames - previous) as f32 / elapsed.as_secs_f32());
            self.sample = Some((now, self.frames));
        }
        self.dims = dims;
        self.last = Some(now);
        self.phase = Phase::Playing;
    }
    pub fn fps(&self) -> Option<f32> {
        self.decoded_fps.filter(|_| {
            self.phase == Phase::Playing
                && self
                    .last
                    .is_some_and(|last| last.elapsed() < Duration::from_secs(3))
        })
    }
    pub fn fresh(&self) -> bool {
        self.phase == Phase::Playing && self.last.is_some_and(|t| t.elapsed().as_secs() < 7)
    }
}
#[derive(Default)]
struct Stop {
    relay: RelayCancel,
}
impl Stop {
    fn is_set(&self) -> bool {
        self.relay.cancelled()
    }
    fn cancel(&self) {
        self.relay.cancel();
    }
    fn wait(&self, duration: Duration) {
        let end = Instant::now() + duration;
        loop {
            let remaining = end.saturating_duration_since(Instant::now());
            if self.is_set() || remaining.is_zero() {
                return;
            }
            thread::park_timeout(remaining.min(Duration::from_millis(100)));
        }
    }
}

struct Inner {
    stop: Stop,
    video: GpuVideo,
    latest: Mutex<Option<Arc<YuvFrame>>>,
    last_sps_pps: Mutex<(Vec<u8>, Vec<u8>)>,
    recorder: Mutex<Option<Mp4Recorder>>,
    audio: AtomicBool,
    ctx: Option<egui::Context>,
    metrics: Mutex<Metrics>,
}
impl Inner {
    fn wake(&self) {
        if let Some(ctx) = &self.ctx {
            ctx.request_repaint();
        }
    }
    fn phase(&self, p: Phase) {
        self.metrics.lock().unwrap().phase = p;
        self.wake();
    }
    fn publish(&self, picture: YuvFrame) {
        if self.stop.is_set() {
            return;
        }
        let dims = (picture.w, picture.h);
        let shared = Arc::new(picture);
        *self.latest.lock().unwrap() = Some(shared.clone());
        self.video.set_frame(shared);
        self.metrics.lock().unwrap().picture(dims, Instant::now());
        self.wake();
    }
    fn record_unit(&self, unit: &[u8], pts: Option<u64>, dims: (usize, usize)) {
        {
            let mut params = self.last_sps_pps.lock().unwrap();
            let (sps, pps) = &mut *params;
            capture::extract_sps_pps(unit, sps, pps);
        }
        let mut guard = self.recorder.lock().unwrap();
        if let Some(rec) = guard.as_mut() {
            let _ = rec.write_access_unit(unit, pts, dims);
        }
    }
    fn finish_recording(&self) -> Option<PathBuf> {
        let mut rec = self.recorder.lock().unwrap().take()?;
        let path = rec.path.clone();
        match rec.finish() {
            Ok(n) if n > 0 => Some(path),
            _ => None,
        }
    }
}
pub struct Job {
    pub source: Source,
    feed: Arc<Inner>,
    handle: JoinHandle<()>,
}
impl Job {
    pub fn read(&self) -> Metrics {
        let mut m = *self.feed.metrics.lock().unwrap();
        if self.handle.is_finished() && !matches!(m.phase, Phase::Ended | Phase::Error(_)) {
            m.phase = Phase::Error(Msg("Pemutar berhenti", "Player stopped"));
        }
        m
    }
    pub fn latest_frame(&self) -> Option<Arc<YuvFrame>> {
        self.feed.latest.lock().unwrap().clone()
    }
    pub fn start_recording(&self, path: PathBuf) -> io::Result<()> {
        let (sps, pps) = self.feed.last_sps_pps.lock().unwrap().clone();
        let rec = Mp4Recorder::create(path, sps, pps)?;
        *self.feed.recorder.lock().unwrap() = Some(rec);
        Ok(())
    }
    pub fn stop_recording(&self) -> Option<PathBuf> {
        self.feed.finish_recording()
    }
    pub fn recording_elapsed(&self) -> Option<Duration> {
        self.feed
            .recorder
            .lock()
            .unwrap()
            .as_ref()
            .map(Mp4Recorder::elapsed)
    }
    pub fn paint(&self, ui: &egui::Ui, rect: egui::Rect, zoom: crate::zoom::Zoom, top_radius: f32) {
        self.feed.video.paint(ui, rect, zoom.texture(), top_radius)
    }
    pub fn listen(&self, audible: bool) {
        self.feed.audio.store(audible, Ordering::Release)
    }
    fn start(
        source: Source,
        cloud: Option<Cloud>,
        ctx: Option<egui::Context>,
        start_delay: Duration,
    ) -> Self {
        let feed = Arc::new(Inner {
            stop: Stop::default(),
            video: GpuVideo::new(),
            latest: Mutex::new(None),
            last_sps_pps: Mutex::new((Vec::new(), Vec::new())),
            recorder: Mutex::new(None),
            audio: AtomicBool::new(false),
            ctx,
            metrics: Mutex::new(Metrics::default()),
        });
        let f = feed.clone();
        let s = source.clone();
        let handle = thread::spawn(move || {
            if let Some(scene) = s.demo {
                run_sample(scene, s.hd, &f);
            } else if let Some(c) = cloud {
                run_camera(&c, &s, &f, start_delay);
            } else {
                f.phase(Phase::Error(SIGN_BACK_IN));
            }
        });
        Self {
            source,
            feed,
            handle,
        }
    }
    fn stop(self, gl: Option<&glow::Context>) -> JoinHandle<()> {
        self.feed.stop.cancel();
        let _ = self.feed.finish_recording();
        self.handle.thread().unpark();
        if let Some(gl) = gl {
            self.feed.video.release(gl);
        }
        self.handle
    }
}

#[derive(Default)]
pub struct Pool {
    pub live: Vec<Job>,
    retiring: Vec<(String, JoinHandle<()>)>,
}
fn stagger_delay(multi: bool, is_demo: bool, index: usize) -> Duration {
    if multi && !is_demo {
        Duration::from_millis((index as u64).min(8) * 150)
    } else {
        Duration::ZERO
    }
}
fn transient_refusal(msg: &str) -> bool {
    msg.starts_with("relay refused stream")
        && (msg.contains("406") || msg.contains("429") || msg.contains("503"))
}
impl Pool {
    pub fn get(&self, id: &str) -> Option<&Job> {
        self.live.iter().find(|j| j.source.id == id)
    }
    pub fn worker_count(&self) -> usize {
        self.live.len() + self.retiring.len()
    }
    pub fn reap(&mut self) {
        self.retiring.retain(|(_, h)| !h.is_finished());
    }
    pub fn sync(
        &mut self,
        want: &[Source],
        budget: usize,
        cloud: Option<&Cloud>,
        gl: Option<&glow::Context>,
        ctx: Option<&egui::Context>,
    ) {
        self.reap();
        // On the affected Windows laptop the Intel OpenGL driver has crashed
        // during view changes. Drain outstanding draws once before retiring a
        // batch of video textures. Steady-state playback never waits here.
        let mut drain = gl;
        for i in (0..self.live.len()).rev() {
            if !want.contains(&self.live[i].source) {
                if let Some(context) = drain.take() {
                    use glow::HasContext;
                    // All GPU work and resource retirement run on the UI thread.
                    unsafe { context.finish() };
                }
                let job = self.live.swap_remove(i);
                self.retiring.push((job.source.id.clone(), job.stop(gl)));
            }
        }
        let multi = want.len() > 1;
        let mut new_idx = 0usize;
        for key in want {
            if self.worker_count() >= budget {
                break;
            }
            // Do not compete for the same camera's playback slot while a
            // previous quality, clip or live view is still shutting down.
            if self.retiring.iter().any(|(id, _)| id == &key.id) {
                continue;
            }
            if self.get(&key.id).is_none() {
                let delay = stagger_delay(multi, key.demo.is_some(), new_idx);
                new_idx += 1;
                self.live
                    .push(Job::start(key.clone(), cloud.cloned(), ctx.cloned(), delay));
            }
        }
    }
    pub fn reset(&mut self, gl: Option<&glow::Context>) {
        self.sync(&[], 0, None, gl, None);
    }
}
impl Drop for Pool {
    fn drop(&mut self) {
        self.reset(None);
    }
}

fn run_camera(cloud: &Cloud, s: &Source, f: &Inner, start_delay: Duration) {
    if !start_delay.is_zero() {
        f.stop.wait(start_delay);
        if f.stop.is_set() {
            return;
        }
    }
    let mut delay = 2;
    let mut attempt = 0u64;
    while !f.stop.is_set() {
        f.phase(Phase::Connecting);
        let received = f.metrics.lock().unwrap().frames;
        let result = stream_once(cloud, s, f);

        if f.stop.is_set() {
            return;
        }
        let mut fast_retry = false;
        if let Err(e) = result {
            if matches!(&e, tapo_core::Error::Auth(_))
                || matches!(&e,tapo_core::Error::Http(h) if h.status().is_some_and(|s|matches!(s.as_u16(),401|403)))
            {
                f.phase(Phase::Error(SIGN_BACK_IN));
                return;
            }
            if let tapo_core::Error::Cloud(info) = e {
                if attempt == 0 && received == 0 && transient_refusal(&info) {
                    fast_retry = true;
                }
                let note = match info.as_str() {
                    "encrypted media unsupported" => Some(Msg(
                        "Video terenkripsi belum didukung",
                        "Encrypted video unsupported",
                    )),
                    "unsupported codec" => Some(Msg(
                        "Gunakan H.264 pada kamera",
                        "Select H.264 on the camera",
                    )),
                    "camera rejected preview" => Some(Msg(
                        "Kamera menolak kualitas ini",
                        "Quality rejected by camera",
                    )),
                    "no decoder" => Some(NO_DECODER),
                    _ => None,
                };
                if let Some(note) = note {
                    f.phase(Phase::Error(note));
                    return;
                }
            }
        } else if s.playback.is_some() {
            f.phase(Phase::Ended);
            return;
        }
        if s.playback.is_some() {
            f.phase(Phase::Error(Msg(
                "Rekaman tidak tersedia",
                "Recording unavailable",
            )));
            return;
        }
        if s.offline_probe && f.metrics.lock().unwrap().frames == 0 {
            f.phase(Phase::Error(Msg(
                "Kamera offline · Cek daya dan Wi-Fi",
                "Camera offline · Check power and Wi-Fi",
            )));
            return;
        }
        if f.metrics.lock().unwrap().frames > received {
            delay = 2;
        }
        let wait_secs = if fast_retry { 1 } else { delay };
        for n in (1..=wait_secs).rev() {
            if f.stop.is_set() {
                return;
            }
            f.phase(Phase::Retry(n));
            f.stop.wait(Duration::from_secs(1));
        }
        attempt += 1;
        delay = (delay * 2).min(60);
    }
}

/// Relay packets often arrive in bursts. Give each access unit its own
/// presentation time instead of immediately overwriting the previous image.
/// Anchor to the camera clock, not the cost of the previous decode. Keep one
/// pending image and discard the schedule on a stall or a timestamp jump.
#[derive(Default)]
struct LiveClock {
    last: Option<u64>,
    target: Option<Instant>,
}
impl LiveClock {
    fn advance(&mut self, pts: Option<u64>, now: Instant) -> Duration {
        let step = match (self.last, pts) {
            (Some(a), Some(b)) => b.wrapping_sub(a) & ((1u64 << 33) - 1),
            _ => 0,
        };
        self.last = pts;
        let target = if (1..=18_000).contains(&step) {
            self.target.unwrap_or(now) + Duration::from_micros(step * 1000 / 90)
        } else {
            now
        };
        let next = if now.saturating_duration_since(target) > Duration::from_millis(35) {
            now
        } else {
            target.min(now + Duration::from_millis(125))
        };
        self.target = Some(next);
        next.saturating_duration_since(now)
    }
}

/// Recorded video can arrive faster than real time. Bound delays across PTS
/// discontinuities while keeping the 33-bit wrap and ordinary frame intervals.
#[derive(Default)]
struct PlaybackClock {
    last: Option<u64>,
    target: Option<Instant>,
    elapsed: Duration,
}
impl PlaybackClock {
    fn advance(&mut self, pts: Option<u64>, now: Instant) -> Duration {
        let delta = match (self.last, pts) {
            (Some(a), Some(b)) => b.wrapping_sub(a) & ((1u64 << 33) - 1),
            _ => 0,
        };
        self.last = pts;
        let interval = if delta > 90000 {
            Duration::ZERO
        } else {
            Duration::from_micros(delta * 1000 / 90)
        };
        self.elapsed += interval;
        let mut next = self.target.unwrap_or(now) + interval;
        if now.saturating_duration_since(next) > Duration::from_millis(500) {
            next = now;
        }
        self.target = Some(next);
        next.saturating_duration_since(now)
    }
}
fn stream_once(cloud: &Cloud, s: &Source, f: &Inner) -> tapo_core::Result<()> {
    let mut relay = if let Some((start, end)) = s.playback {
        cloud.open_playback(&s.id, &Clip { start, end }, &f.stop.relay)?
    } else {
        cloud.open_live(
            &s.id,
            &s.model,
            serde_json::json!({"audio_config":{"encode_type":"G711ulaw","sample_rate":"16"}}),
            s.hd,
            &f.stop.relay,
        )?
    };

    if f.stop.is_set() {
        return Ok(());
    }
    let mut dec = new_decoder().ok_or_else(|| tapo_core::Error::Cloud("no decoder".into()))?;
    let mut demux = TsDemux::new();
    let mut speaker = None;
    let mut listening = false;
    let mut last_frame = Instant::now();
    let mut last_audio = last_frame;
    let mut clock = PlaybackClock::default();
    let mut live = LiveClock::default();
    let mut any_video = false;
    let duration = s
        .playback
        .map(|(start, end)| Duration::from_secs(end.saturating_sub(start).max(0) as u64));
    while !f.stop.is_set() {
        let Some(bytes) = relay.next_payload()? else {
            break;
        };
        let out = demux.feed(&bytes);
        if demux.video_codec == Some(VideoCodec::Hevc) {
            return Err(tapo_core::Error::Cloud("unsupported codec".into()));
        }
        for (unit, pts) in out.frames.into_iter().zip(out.pts) {
            if let Some(max) = duration {
                let wait = clock.advance(pts, Instant::now());
                if any_video && clock.elapsed >= max {
                    return Ok(());
                }
                f.stop.wait(wait);
            } else {
                f.stop.wait(live.advance(pts, Instant::now()));
            }
            if f.stop.is_set() {
                return Ok(());
            }
            if let Some(frame) = dec.decode(&unit) {
                last_frame = Instant::now();
                any_video = true;
                let dims = (frame.w, frame.h);
                f.record_unit(&unit, pts, dims);
                f.publish(frame);
            } else {
                let dims = f.metrics.lock().unwrap().dims;
                f.record_unit(&unit, pts, dims);
            }
        }
        if last_frame.elapsed().as_secs() > 18 {
            return Err(tapo_core::Error::Cloud("video stalled".into()));
        }
        let hear = f.audio.load(Ordering::Acquire);
        if hear != listening {
            listening = hear;
            speaker = if hear { Speaker::open() } else { None };
            last_audio = Instant::now();
            f.metrics.lock().unwrap().audio_error = None;
        }
        if speaker.as_ref().is_some_and(Speaker::failed) {
            speaker = None;
        }
        if let (Some(sp), Some(codec)) = (&speaker, demux.audio_codec) {
            if !out.audio.is_empty() {
                last_audio = Instant::now();
                let rate = match codec {
                    tapo_core::AudioCodec::Alaw => 8_000,
                    tapo_core::AudioCodec::Mulaw => 16_000,
                };
                sp.push_g711(codec, &out.audio, rate);
            }
        }
        if hear {
            f.metrics.lock().unwrap().audio_error =
                audio_issue(speaker.is_some(), last_audio.elapsed());
        }
    }
    if duration.is_some() && !f.stop.is_set() {
        if let Some(frame) = demux.finish().and_then(|unit| dec.decode(&unit)) {
            f.publish(frame);
            any_video = true;
            f.stop.wait(Duration::from_millis(90));
        }
        dec.finish(&mut |frame| {
            if !f.stop.is_set() {
                f.publish(frame);
                any_video = true;
                f.stop.wait(Duration::from_millis(65));
            }
        });
        if !any_video {
            return Err(tapo_core::Error::Cloud("no recording video".into()));
        }
    }
    Ok(())
}

/// All demo media is compiled in. This path is never selected as a fallback
/// for a failed login or a real stream. No network, speaker or mic in demo.
fn sample_frames(index: usize, hd: bool) -> Vec<&'static [u8]> {
    let mut bytes: &[u8] = if hd {
        include_bytes!("../assets/hd.h264pack")
    } else {
        include_bytes!("../assets/sd.h264pack")
    };
    let mut frames = Vec::with_capacity(30);
    let start = (index % 6) * 30;
    for n in 0..start + 30 {
        let count = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        if n >= start {
            frames.push(&bytes[4..4 + count]);
        }
        bytes = &bytes[4 + count..];
    }
    frames
}
pub fn poster(index: usize) -> Option<YuvFrame> {
    let mut decoder = new_decoder()?;
    let mut frame = decoder.decode(sample_frames(index, false)[0]);
    if frame.is_none() {
        decoder.finish(&mut |last| frame = Some(last));
    }
    frame
}
fn run_sample(index: usize, hd: bool, f: &Inner) {
    let Some(mut dec) = new_decoder() else {
        f.phase(Phase::Error(NO_DECODER));
        return;
    };
    let clips = sample_frames(index, hd);
    let mut next = Instant::now();
    for unit in clips.iter().cycle() {
        if f.stop.is_set() {
            break;
        }
        if let Some(frame) = dec.decode(unit) {
            let dims = (frame.w, frame.h);
            f.record_unit(unit, None, dims);
            f.publish(frame);
        } else {
            let dims = f.metrics.lock().unwrap().dims;
            f.record_unit(unit, None, dims);
        }
        next += Duration::from_micros(66_667);
        let now = Instant::now();
        if now > next {
            next = now;
        }
        f.stop.wait(next.saturating_duration_since(now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rate_counts_only_decoded_frames_and_resets_on_reconnect() {
        let mut metrics = Metrics::default();
        let start = Instant::now();
        let send = |m: &mut Metrics, ms| m.picture((640, 360), start + Duration::from_millis(ms));
        for ms in [0, 667, 1333, 2000] {
            send(&mut metrics, ms);
        }
        assert_eq!(metrics.fps(), Some(1.5));
        metrics.phase = Phase::Connecting;
        assert_eq!(metrics.fps(), None);
        for i in 0..=30 {
            send(&mut metrics, 3000 + i * 2000 / 30);
        }
        assert_eq!(metrics.fps(), Some(15.));
        send(&mut metrics, 9000);
        assert_eq!(metrics.fps(), None);
        assert_eq!(metrics.frames, 36);
    }
    fn want(i: usize) -> Source {
        Source {
            id: i.to_string(),
            model: "C200".into(),
            hd: false,
            playback: None,
            demo: Some(i),
            offline_probe: false,
        }
    }
    #[test]
    fn only_confirmed_offline_idle_tiles_skip_preview() {
        assert!(!wants_preview(Some(false), false, false));
        assert!(wants_preview(None, false, false));
        assert!(wants_preview(Some(true), false, false));
        assert!(wants_preview(Some(false), true, false));
        assert!(wants_preview(Some(false), false, true));
    }
    #[test]
    fn live_burst_keeps_timing_without_adding_decode_time() {
        let mut clock = LiveClock::default();
        let now = Instant::now();
        assert_eq!(clock.advance(Some(0), now), Duration::ZERO);
        for i in 1..=5 {
            let ready = now + Duration::from_millis((i - 1) * 40 + 6);
            assert_eq!(
                clock.advance(Some(i * 3600), ready),
                Duration::from_millis(34)
            );
        }
        // A late packet catches up without queuing extra delay.
        let late = now + Duration::from_millis(255);
        assert_eq!(clock.advance(Some(6 * 3600), late), Duration::ZERO);
        assert_eq!(
            clock.advance(Some(7 * 3600), late),
            Duration::from_millis(25)
        );
    }
    #[test]
    fn live_burst_late_reanchors_without_dropping_second_frame() {
        let mut clock = LiveClock::default();
        let now = Instant::now();
        assert_eq!(clock.advance(Some(0), now), Duration::ZERO);
        let late = now + Duration::from_millis(100);
        assert_eq!(clock.advance(Some(3600), late), Duration::ZERO);
        assert_eq!(clock.advance(Some(7200), late), Duration::from_millis(40));
    }
    #[test]
    fn stagger_and_transient_retry_helpers() {
        assert_eq!(stagger_delay(false, false, 3), Duration::ZERO);
        assert_eq!(stagger_delay(true, true, 3), Duration::ZERO);
        assert_eq!(stagger_delay(true, false, 0), Duration::ZERO);
        assert_eq!(stagger_delay(true, false, 2), Duration::from_millis(300));
        assert_eq!(stagger_delay(true, false, 20), Duration::from_millis(1200));
        assert!(transient_refusal(
            "relay refused stream (r0=406,r1=500,r2=406)"
        ));
        assert!(transient_refusal("relay refused stream 429"));
        assert!(transient_refusal("relay refused stream (r0=503)"));
        assert!(!transient_refusal("relay refused stream 404"));
        assert!(!transient_refusal("relay unavailable"));
    }
    #[test]
    fn live_clock_reanchors_on_stalls_missing_pts_and_discontinuities() {
        let mut clock = LiveClock::default();
        let now = Instant::now();
        assert_eq!(clock.advance(Some((1 << 33) - 1800), now), Duration::ZERO);
        assert_eq!(clock.advance(Some(1800), now), Duration::from_millis(40));
        assert_eq!(clock.advance(Some(1), now), Duration::ZERO);
        assert_eq!(clock.advance(Some(1_000_000), now), Duration::ZERO);
        assert_eq!(clock.advance(None, now), Duration::ZERO);
        assert_eq!(clock.advance(Some(300), now), Duration::ZERO);
        let later = now + Duration::from_secs(1);
        assert_eq!(clock.advance(Some(3900), later), Duration::ZERO);
        assert_eq!(clock.advance(Some(9300), later), Duration::from_millis(60));
        assert!(clock.advance(Some(24_300), later) <= Duration::from_millis(125));
    }
    #[test]
    fn playback_pacing_survives_clock_wrap_and_gaps() {
        let mut clock = PlaybackClock::default();
        let now = Instant::now();
        assert_eq!(clock.advance(Some((1 << 33) - 3000), now), Duration::ZERO);
        assert_eq!(clock.advance(Some(6000), now), Duration::from_millis(100));
        assert_eq!(
            clock.advance(Some(5_000_000), now + Duration::from_millis(100)),
            Duration::ZERO
        );
        assert_eq!(clock.elapsed, Duration::from_millis(100));
    }
    #[test]
    fn real_h264_gops() {
        for (hd, dims) in [(false, (640, 360)), (true, (1920, 1080))] {
            for i in 0..6 {
                let mut dec = new_decoder().unwrap();
                let frames = sample_frames(i, hd);
                for unit in frames.iter().take(3) {
                    let f = dec.decode(unit).unwrap();
                    assert_eq!((f.w, f.h), dims);
                }
            }
        }
    }
    #[test]
    fn rapid_switch_never_spawns_more_than_the_budget() {
        let mut pool = Pool::default();
        let budget = 4;
        for n in 0..50 {
            let items: Vec<_> = (0..4).map(|i| want(i + n * 4)).collect();
            pool.sync(&items, budget, None, None, None);
            assert!(pool.worker_count() <= budget);
        }
        pool.reset(None);
        let until = Instant::now() + Duration::from_secs(5);
        while pool.worker_count() > 0 && Instant::now() < until {
            thread::sleep(Duration::from_millis(5));
            pool.reset(None);
        }
        assert_eq!(pool.worker_count(), 0);
    }
}

#[cfg(test)]
mod media_path {
    use super::*;
    use std::io::BufReader;
    use tapo_core::relay::Mp2tParts;
    #[test]
    fn missing_audio_and_device_loss_have_different_feedback() {
        let gap = Duration::from_secs(3);
        assert_eq!(audio_issue(false, gap), Some(AudioIssue::Output));
        assert_eq!(audio_issue(true, gap), Some(AudioIssue::NoTrack));
        assert_eq!(audio_issue(true, Duration::ZERO), None);
    }
    // Exercise the actual chain between relay multipart parsing and the
    // OpenH264 decoder, including split packets and a final playback frame.
    fn packet(pid: u16, first: bool, cc: u8, payload: &[u8]) -> [u8; 188] {
        let mut p = [0xff; 188];
        p[0] = 0x47;
        p[1] = (if first { 0x40 } else { 0 }) | ((pid >> 8) as u8);
        p[2] = pid as u8;
        p[3] = 0x10 | (cc & 15);
        if payload.len() < 184 {
            p[3] |= 0x20;
            p[4] = (183 - payload.len()) as u8;
            if p[4] > 0 {
                p[5] = 0;
            }
        }
        p[188 - payload.len()..].copy_from_slice(payload);
        p
    }
    fn fixture(hd: bool) -> Vec<u8> {
        let mut ts = Vec::new();
        let pat = [
            0, 0, 0xb0, 13, 0, 1, 0xc1, 0, 0, 0, 1, 0xe0, 0x42, 0, 0, 0, 0,
        ];
        let pmt = [
            0, 2, 0xb0, 18, 0, 1, 0xc1, 0, 0, 0xe0, 0x44, 0xf0, 0, 0x1b, 0xe0, 0x44, 0xf0, 0, 0, 0,
            0, 0,
        ];
        ts.extend_from_slice(&packet(0, true, 0, &pat));
        ts.extend_from_slice(&packet(0x42, true, 0, &pmt));
        let mut cc = 0u8;
        for frame in sample_frames(1, hd).into_iter().take(5) {
            let pes = [&[0, 0, 1, 0xe0, 0, 0, 0x80, 0, 0][..], frame].concat();
            for (i, bytes) in pes.chunks(184).enumerate() {
                ts.extend_from_slice(&packet(0x44, i == 0, cc, bytes));
                cc = cc.wrapping_add(1);
            }
        }
        let mut wire = Vec::new();
        let mut append = |mime: &str, contents: &[u8]| {
            wire.extend_from_slice(format!("----device-stream-boundary--\r\nContent-Type: {mime}\r\nContent-Length: {}\r\n\r\n",contents.len()).as_bytes());
            wire.extend_from_slice(contents);
            wire.extend_from_slice(b"\r\n");
        };
        append(
            "application/json",
            br#"{"params":{"session_id":19,"error_code":"0"}}"#,
        );
        for part in ts.chunks(3041) {
            append("video/mp2t", part);
        }
        append(
            "application/json",
            br#"{"params":{"event_type":"playback_done"}}"#,
        );
        wire
    }
    #[test]
    fn multipart_through_ts_to_sd_and_hd_pictures() {
        for (hd, dims) in [(false, (640, 360)), (true, (1920, 1080))] {
            let bytes = fixture(hd);
            let mut parts = Mp2tParts::with_controls(
                BufReader::with_capacity(29, bytes.as_slice()),
                |_, _, _| Ok(()),
            );
            let mut demux = TsDemux::new();
            let mut decoder = new_decoder().unwrap();
            let mut count = 0;
            let mut check = |frame: &[u8]| {
                let f = decoder.decode(frame).expect("real H.264 image");
                assert_eq!((f.w, f.h), dims);
                count += 1;
            };
            while let Some(part) = parts.next_payload().unwrap() {
                for frame in demux.feed(&part).frames {
                    check(&frame);
                }
            }
            check(&demux.finish().unwrap());
            assert_eq!(count, 5);
        }
    }
}
