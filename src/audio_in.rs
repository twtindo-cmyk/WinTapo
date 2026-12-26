//! Microphone capture for talk-back: default input → 8 kHz mono → G.711 A-law (PCMA).
//! The cpal stream is held on the UI thread (it is `!Send`); audio bytes cross to the worker.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::SyncSender,
    Arc,
};

/// Keeps the capture stream alive; dropping it stops the mic.
pub struct Mic {
    _stream: cpal::Stream,
    failed: Arc<AtomicBool>,
}
impl Mic {
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Acquire)
    }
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
    let state = Resampler {
        step: config.sample_rate().0 as f32 / 8_000.0,
        pos: 0.0,
        out: Vec::with_capacity(1024),
        tx,
    };
    let cfg = config.config();
    let failed = Arc::new(AtomicBool::new(false));
    let err = failed.clone();
    let stream = match config.sample_format() {
        SampleFormat::F32 => capture::<f32>(&device, &cfg, state, err),
        SampleFormat::I16 => capture::<i16>(&device, &cfg, state, err),
        SampleFormat::I32 => capture::<i32>(&device, &cfg, state, err),
        SampleFormat::I64 => capture::<i64>(&device, &cfg, state, err),
        SampleFormat::U8 => capture::<u8>(&device, &cfg, state, err),
        _ => return None,
    }
    .ok()?;
    stream.play().ok()?;
    Some(Mic {
        _stream: stream,
        failed,
    })
}

fn mono<T: SizedSample>(frame: &[T]) -> f32
where
    f32: FromSample<T>,
{
    frame.iter().map(|s| s.to_sample::<f32>()).sum::<f32>() / frame.len() as f32
}

fn capture<T: SizedSample>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    mut state: Resampler,
    failed: Arc<AtomicBool>,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    f32: FromSample<T>,
{
    let channels = config.channels as usize;
    device.build_input_stream(
        config,
        move |data: &[T], _: &_| {
            for frame in data.chunks_exact(channels) {
                state.push_mono(mono(frame));
            }
        },
        move |_| failed.store(true, Ordering::Release),
        None,
    )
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
    fn mixes_all_channels_and_converts_pcm() {
        assert_eq!(super::mono(&[0_i32, 1 << 30]), 0.25);
        assert_eq!(super::mono(&[128_u8]), 0.);
        assert_eq!(super::mono(&[-16384_i16]), -0.5);
        assert_eq!(super::mono(&[0.5_f32, -0.25]), 0.125);
    }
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
