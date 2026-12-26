//! Play the camera's G.711 audio through the default output device (no ffmpeg).
//! Decodes µ-law/A-law to PCM, linearly resamples mono to the device rate, and feeds cpal.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tapo_core::AudioCodec;

struct Inner {
    buf: VecDeque<f32>,
    failed: bool,
    prev: f32,
    t: f32, // fractional position between prev and the next input sample (input-sample units)
}

pub struct Speaker {
    _stream: cpal::Stream,
    inner: Arc<Mutex<Inner>>,
    out_rate: u32,
}

impl Speaker {
    pub fn open() -> Option<Self> {
        let device = cpal::default_host().default_output_device()?;
        let config = device.default_output_config().ok()?;
        let out_rate = config.sample_rate().0;
        if config.channels() == 0 || !(8_000..=384_000).contains(&out_rate) {
            return None;
        }
        let inner = Arc::new(Mutex::new(Inner {
            buf: VecDeque::new(),
            failed: false,
            prev: 0.0,
            t: 0.0,
        }));
        let cb = inner.clone();
        let cfg = config.config();
        let stream = match config.sample_format() {
            SampleFormat::F32 => output::<f32>(&device, &cfg, cb),
            SampleFormat::I16 => output::<i16>(&device, &cfg, cb),
            SampleFormat::I32 => output::<i32>(&device, &cfg, cb),
            SampleFormat::I64 => output::<i64>(&device, &cfg, cb),
            SampleFormat::U8 => output::<u8>(&device, &cfg, cb),
            _ => return None,
        }
        .ok()?;
        stream.play().ok()?;
        Some(Speaker {
            _stream: stream,
            inner,
            out_rate,
        })
    }

    pub fn failed(&self) -> bool {
        self.inner.lock().unwrap().failed
    }

    /// Decode + resample one chunk of G.711 and queue it for playback.
    pub fn push_g711(&self, codec: AudioCodec, bytes: &[u8], src_rate: u32) {
        let step = src_rate as f32 / self.out_rate as f32; // input advance per output sample
        let mut g = self.inner.lock().unwrap();
        let n = bytes.len().saturating_sub(src_rate as usize / 3);
        for &b in &bytes[n..] {
            let cur = decode(codec, b) as f32 / 32768.0;
            while g.t < 1.0 {
                let t = g.t;
                let v = g.prev * (1.0 - t) + cur * t;
                g.buf.push_back(v);
                g.t += step;
            }
            g.t -= 1.0;
            g.prev = cur;
        }
        // Cap latency if the UI thread stalls (keep ~0.33 s).
        let cap = self.out_rate as usize / 3;
        while g.buf.len() > cap {
            g.buf.pop_front();
        }
    }
}

fn fill_frames<T: SizedSample + FromSample<f32>>(
    buf: &mut VecDeque<f32>,
    data: &mut [T],
    channels: usize,
) {
    for frame in data.chunks_mut(channels) {
        frame.fill(T::from_sample(buf.pop_front().unwrap_or(0.)));
    }
}

fn output<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    inner: Arc<Mutex<Inner>>,
) -> Result<cpal::Stream, cpal::BuildStreamError> {
    let channels = config.channels as usize;
    let errors = inner.clone();
    device.build_output_stream(
        config,
        move |data: &mut [T], _: &_| {
            fill_frames(&mut inner.lock().unwrap().buf, data, channels);
        },
        move |_| errors.lock().unwrap().failed = true,
        None,
    )
}

fn decode(codec: AudioCodec, v: u8) -> i16 {
    match codec {
        AudioCodec::Mulaw => ulaw_to_linear(v),
        AudioCodec::Alaw => alaw_to_linear(v),
    }
}

// Canonical G.711 decoders (CCITT/Sun reference).
fn ulaw_to_linear(u: u8) -> i16 {
    let u = !u;
    let t = (((u & 0x0f) as i32) << 3) + 0x84;
    let t = t << ((u & 0x70) >> 4);
    if u & 0x80 != 0 {
        (0x84 - t) as i16
    } else {
        (t - 0x84) as i16
    }
}

pub(crate) fn alaw_to_linear(a: u8) -> i16 {
    let a = a ^ 0x55;
    let seg = (a & 0x70) >> 4;
    let mut t = ((a & 0x0f) as i32) << 4;
    t = match seg {
        0 => t + 8,
        1 => t + 0x108,
        _ => (t + 0x108) << (seg - 1),
    };
    if a & 0x80 != 0 {
        t as i16
    } else {
        -t as i16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicates_mono_and_fills_underruns_with_device_silence() {
        let mut stereo = [1_i16; 6];
        let mut buf = VecDeque::from([0.25, -0.5]);
        fill_frames(&mut buf, &mut stereo, 2);
        assert_eq!(stereo, [8192, 8192, -16384, -16384, 0, 0]);
        let mut mono = [0_u8; 2];
        fill_frames(&mut buf, &mut mono, 1);
        assert_eq!(mono, [128, 128]);
    }
    #[test]
    fn g711_silence_decodes_near_zero() {
        assert_eq!(ulaw_to_linear(0xFF), 0); // µ-law silence
        assert_eq!(alaw_to_linear(0xD5), 8); // A-law silence (±8)
                                             // sign symmetry
        assert!(ulaw_to_linear(0x00) < 0 && ulaw_to_linear(0x80) > 0); // sign symmetry
    }
}
