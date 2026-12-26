//! Microphone capture for talk-back: default input → 8 kHz mono → G.711 A-law (PCMA).
//! The cpal stream is held on the UI thread (it is `!Send`); audio bytes cross to the worker.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::mpsc::SyncSender;
use std::sync::{Arc, Mutex};

/// Keeps the capture stream alive; dropping it stops the mic.
pub struct Mic {
    _stream: cpal::Stream,
}

struct Resampler {
    step: f32, // input samples per output sample
    pos: f32,
    out: Vec<u8>,
    tx: SyncSender<Vec<u8>>,
}

impl Resampler {
    fn push_mono(&mut self, sample: f32) {
        self.pos += 1.0;
        while self.pos >= self.step {
            self.pos -= self.step;
            let s = (sample.clamp(-1.0, 1.0) * 32767.0) as i16;
            self.out.push(linear_to_alaw(s));
            if self.out.len() >= 512 {
                let _ = self
                    .tx
                    .try_send(std::mem::replace(&mut self.out, Vec::with_capacity(512)));
            }
        }
    }
}

pub fn start(tx: SyncSender<Vec<u8>>) -> Option<Mic> {
    let device = cpal::default_host().default_input_device()?;
    let config = device.default_input_config().ok()?;
    let channels = config.channels() as usize;
    if channels == 0 || !(8000..=384000).contains(&config.sample_rate().0) {
        return None;
    }
    let state = Arc::new(Mutex::new(Resampler {
        step: config.sample_rate().0 as f32 / 8_000.0,
        pos: 0.0,
        out: Vec::with_capacity(1024),
        tx,
    }));
    let err = |_| {};
    let s = state.clone();
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => device.build_input_stream(
            &config.into(),
            move |data: &[f32], _: &_| {
                let mut r = s.lock().unwrap();
                for frame in data.chunks(channels) {
                    r.push_mono(frame[0]);
                }
            },
            err,
            None,
        ),
        cpal::SampleFormat::I16 => device.build_input_stream(
            &config.into(),
            move |data: &[i16], _: &_| {
                let mut r = s.lock().unwrap();
                for frame in data.chunks(channels) {
                    r.push_mono(frame[0] as f32 / 32768.0);
                }
            },
            err,
            None,
        ),
        _ => return None, // uncommon formats: skip rather than mis-decode
    }
    .ok()?;
    stream.play().ok()?;
    Some(Mic { _stream: stream })
}

/// Standard ITU-T G.711 A-law encoder (matches `alaw_to_linear` in `audio_out.rs`).
pub(crate) fn linear_to_alaw(sample: i16) -> u8 {
    let (sign, pcm) = if sample >= 0 {
        (0x80u8, sample as i32)
    } else {
        (0x00u8, (-(sample as i32 + 1)).min(32767))
    };
    let mut seg = 7u8;
    let mut mask = 0x4000i32;
    while seg > 0 && (pcm & mask) == 0 {
        seg -= 1;
        mask >>= 1;
    }
    let mantissa = if seg == 0 {
        ((pcm >> 4) & 0x0F) as u8
    } else {
        ((pcm >> (seg + 3)) & 0x0F) as u8
    };
    (sign | (seg << 4) | mantissa) ^ 0x55
}

#[cfg(test)]
mod tests {
    use super::linear_to_alaw;

    #[test]
    fn input_rate_and_bounded_backlog() {
        for rate in [8000, 16000, 48000] {
            let (tx, rx) = std::sync::mpsc::sync_channel(3);
            let mut r = super::Resampler {
                step: rate as f32 / 8000.,
                pos: 0.,
                out: Vec::new(),
                tx,
            };
            for _ in 0..rate * 64 / 1000 {
                r.push_mono(0.);
            }
            assert_eq!(rx.try_recv().unwrap(), vec![0xD5; 512]);
            for _ in 0..rate {
                r.push_mono(0.25);
            }
            assert_eq!(rx.try_iter().count(), 3);
        }
    }
    #[test]
    fn alaw_anchors() {
        assert_eq!(linear_to_alaw(0), 0xD5); // A-law silence
        assert_ne!(linear_to_alaw(500) & 0x80, 0); // positive: sign bit set
        assert_eq!(linear_to_alaw(-500) & 0x80, 0); // negative: sign bit clear
        for s in [200i16, -200, 500, -500, 4000, -4000, 20000, -20000] {
            let decoded = crate::audio_out::alaw_to_linear(linear_to_alaw(s));
            assert!(
                (decoded as i32 - s as i32).abs() <= (s.unsigned_abs() as i32 / 12).max(16),
                "sample={s} decoded={decoded}"
            );
        }
    }
}
