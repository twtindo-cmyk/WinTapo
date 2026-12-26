//! Encode six short closed GOPs from the generated test chart. Run only when
//! refreshing assets, never on a laptop just to open the app or use demo mode.
use openh264::{
    encoder::{BitRate, Encoder, EncoderConfig, FrameRate},
    formats::{RgbSliceU8, YUVBuffer, YUVSource},
    OpenH264API,
};
use std::{
    fs::File,
    io::{BufReader, BufWriter, Write},
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut reader =
        png::Decoder::new(BufReader::new(File::open("assets/demo.png")?)).read_info()?;
    let mut raw = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut raw)?;
    let stride = info.color_type.samples();
    assert!(stride >= 3);
    let cw = info.width as usize / 3;
    let ch = info.height as usize / 2;
    for (tag, w, h, bps) in [
        ("sd", 640usize, 360usize, 1_400_000),
        ("hd", 1920, 1080, 4_500_000),
    ] {
        let mut output = BufWriter::new(File::create(format!("assets/{tag}.h264pack"))?);
        for scene in 0..6 {
            let mut rgb = Vec::with_capacity(w * h * 3);
            let crop = cw - 8;
            for y in 0..h {
                for x in 0..w {
                    let u = scene % 3 * cw + 4 + x * crop / w;
                    let v = scene / 3 * ch + (ch - crop * h / w) / 2 + y * crop / w;
                    let index = (v * info.width as usize + u) * stride;
                    rgb.extend_from_slice(&raw[index..index + 3]);
                }
            }
            let base = YUVBuffer::from_rgb8_source(RgbSliceU8::new(&rgb, (w, h)));
            let mut data = Vec::with_capacity(w * h * 3 / 2);
            data.extend_from_slice(base.y());
            data.extend_from_slice(base.u());
            data.extend_from_slice(base.v());
            let cfg = EncoderConfig::new()
                .bitrate(BitRate::from_bps(bps))
                .max_frame_rate(FrameRate::from_hz(15.))
                .skip_frames(false);
            let mut enc = Encoder::with_api_config(OpenH264API::from_source(), cfg)?;
            for i in 0..30 {
                // This test strip changes every frame to exercise inter prediction.
                let mut sample = data.clone();
                let unit = w / 160;
                for k in 0..30 {
                    let c = if k == i { 225 } else { 42 };
                    for j in 0..unit {
                        let p = (h - 4 * unit + j) * w + w - (35 - k) * unit;
                        sample[p..p + unit].fill(c);
                    }
                }
                let access = enc.encode(&YUVBuffer::from_vec(sample, w, h))?.to_vec();
                assert!(!access.is_empty());
                output.write_all(&(access.len() as u32).to_le_bytes())?;
                output.write_all(&access)?;
            }
        }
        output.flush()?;
    }
    Ok(())
}
