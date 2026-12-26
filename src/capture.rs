//! Screenshot (PNG) and zero-dependency ISO-BMFF H.264 MP4 stream recording.
use crate::decode::{self, YuvFrame};
use std::{
    fs::{self, File},
    io::{self, BufWriter, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const TIMESCALE: u32 = 90_000;
const DEFAULT_DELTA: u32 = 6_000; // 15 fps fallback when PTS is absent

pub fn sanitize_filename(name: &str) -> String {
    let mut out = String::new();
    let mut prev_sep = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch);
            prev_sep = false;
        } else if ch.is_whitespace() && !out.is_empty() && !prev_sep {
            out.push('-');
            prev_sep = true;
        }
        if out.len() >= 40 {
            break;
        }
    }
    let clean = out.trim_matches(|c| c == '-' || c == '_' || c == ' ');
    if clean.is_empty() {
        "Camera".to_owned()
    } else {
        clean.to_owned()
    }
}

pub fn unique_capture_path(dir: &Path, cam_name: &str, ext: &str) -> PathBuf {
    let now = crate::style::clock();
    let stamp = format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        now.year(),
        now.month() as u8,
        now.day(),
        now.hour(),
        now.minute(),
        now.second()
    );
    let base = format!("WinTapo-{}-{stamp}", sanitize_filename(cam_name));
    let mut candidate = dir.join(format!("{base}.{ext}"));
    for n in 2..=999 {
        if !candidate.exists() {
            break;
        }
        candidate = dir.join(format!("{base}-{n}.{ext}"));
    }
    candidate
}

pub fn save_png(dir: &Path, cam_name: &str, frame: &YuvFrame) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let path = unique_capture_path(dir, cam_name, "png");
    let rgb = decode::yuv_to_rgb(frame);
    let file = BufWriter::new(File::create_new(&path)?);
    let mut encoder = png::Encoder::new(file, frame.w as u32, frame.h as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let result = encoder
        .write_header()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))
        .and_then(|mut writer| {
            writer
                .write_image_data(&rgb)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))
        });
    if let Err(e) = result {
        let _ = fs::remove_file(&path);
        return Err(e);
    }
    Ok(path)
}

/// Split an H.264 Annex-B access unit into raw NAL slices (start codes removed).
pub fn split_annex_b(data: &[u8]) -> Vec<&[u8]> {
    let mut starts = Vec::new();
    let mut i = 0;
    while i + 3 <= data.len() {
        if data[i] == 0 && data[i + 1] == 0 {
            if data[i + 2] == 1 {
                starts.push((i, 3));
                i += 3;
                continue;
            }
            if i + 4 <= data.len() && data[i + 2] == 0 && data[i + 3] == 1 {
                starts.push((i, 4));
                i += 4;
                continue;
            }
        }
        i += 1;
    }
    let mut out = Vec::with_capacity(starts.len());
    for (idx, &(pos, len)) in starts.iter().enumerate() {
        let from = pos + len;
        let to = starts.get(idx + 1).map_or(data.len(), |&(p, _)| p);
        if from < to {
            out.push(&data[from..to]);
        }
    }
    out
}

pub fn extract_sps_pps(data: &[u8], sps: &mut Vec<u8>, pps: &mut Vec<u8>) {
    for nal in split_annex_b(data) {
        if nal.is_empty() {
            continue;
        }
        match nal[0] & 0x1f {
            7 if nal.len() >= 4 && nal.len() <= 4096 => {
                sps.clear();
                sps.extend_from_slice(nal);
            }
            8 if !nal.is_empty() && nal.len() <= 4096 => {
                pps.clear();
                pps.extend_from_slice(nal);
            }
            _ => {}
        }
    }
}

struct Sample {
    offset: u64,
    size: u32,
    pts_90k: Option<u64>,
    sync: bool,
}

pub struct Mp4Recorder {
    pub path: PathBuf,
    writer: Option<BufWriter<File>>,
    mdat_start: u64,
    cursor: u64,
    sps: Vec<u8>,
    pps: Vec<u8>,
    width: u16,
    height: u16,
    samples: Vec<Sample>,
    started_recording: bool,
    pub started_at: Instant,
    finished: bool,
}

impl Mp4Recorder {
    pub fn create(path: PathBuf, initial_sps: Vec<u8>, initial_pps: Vec<u8>) -> io::Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut writer = BufWriter::new(File::create_new(&path)?);
        let ftyp = make_box(
            *b"ftyp",
            &[
                b"isom".as_slice(),
                &0x0000_0200u32.to_be_bytes(),
                b"isom".as_slice(),
                b"iso2".as_slice(),
                b"avc1".as_slice(),
                b"mp41".as_slice(),
            ]
            .concat(),
        );
        writer.write_all(&ftyp)?;
        let mdat_start = ftyp.len() as u64;
        // Extended-size mdat header: size=1, type='mdat', 64-bit largesize placeholder.
        writer.write_all(&1u32.to_be_bytes())?;
        writer.write_all(b"mdat")?;
        writer.write_all(&0u64.to_be_bytes())?;
        let cursor = mdat_start + 16;
        Ok(Self {
            path,
            writer: Some(writer),
            mdat_start,
            cursor,
            sps: initial_sps,
            pps: initial_pps,
            width: 0,
            height: 0,
            samples: Vec::new(),
            started_recording: false,
            started_at: Instant::now(),
            finished: false,
        })
    }

    pub fn elapsed(&self) -> Duration {
        self.started_at.elapsed()
    }

    pub fn set_dimensions(&mut self, dims: (usize, usize)) {
        if self.width == 0 && self.height == 0 && dims.0 > 0 && dims.1 > 0 {
            self.width = dims.0.min(u16::MAX as usize) as u16;
            self.height = dims.1.min(u16::MAX as usize) as u16;
        }
    }

    pub fn write_access_unit(
        &mut self,
        annex_b: &[u8],
        pts_90k: Option<u64>,
        dims: (usize, usize),
    ) -> io::Result<()> {
        if self.finished {
            return Ok(());
        }
        self.set_dimensions(dims);
        let nals = split_annex_b(annex_b);
        if nals.is_empty() {
            return Ok(());
        }
        let mut has_idr = false;
        let mut has_vcl = false;
        for nal in &nals {
            match nal[0] & 0x1f {
                7 if nal.len() >= 4 && nal.len() <= 4096 => {
                    if !self.started_recording {
                        self.sps = nal.to_vec();
                    }
                }
                8 if !nal.is_empty() && nal.len() <= 4096 => {
                    if !self.started_recording {
                        self.pps = nal.to_vec();
                    }
                }
                5 => {
                    has_idr = true;
                    has_vcl = true;
                }
                1..=4 => {
                    has_vcl = true;
                }
                _ => {}
            }
        }
        if !has_vcl {
            return Ok(());
        }
        if !self.started_recording {
            if !has_idr || self.sps.len() < 4 || self.pps.is_empty() {
                return Ok(());
            }
            self.started_recording = true;
        }
        let Some(writer) = self.writer.as_mut() else {
            return Ok(());
        };
        let offset = self.cursor;
        let mut size = 0u32;
        for nal in nals {
            let ty = nal[0] & 0x1f;
            if matches!(ty, 7 | 8 | 9) {
                continue;
            }
            let nlen = nal.len() as u32;
            writer.write_all(&nlen.to_be_bytes())?;
            writer.write_all(nal)?;
            size = size.saturating_add(4 + nlen);
        }
        if size > 0 {
            self.cursor += size as u64;
            self.samples.push(Sample {
                offset,
                size,
                pts_90k,
                sync: has_idr,
            });
        }
        Ok(())
    }

    /// Finalise `mdat` size and append the `moov` index. Returns recorded sample count.
    pub fn finish(&mut self) -> io::Result<u64> {
        if self.finished {
            return Ok(self.samples.len() as u64);
        }
        self.finished = true;
        let Some(mut writer) = self.writer.take() else {
            return Ok(0);
        };
        if self.samples.is_empty() || self.sps.len() < 4 || self.pps.is_empty() {
            drop(writer);
            let _ = fs::remove_file(&self.path);
            return Ok(0);
        }
        if self.width == 0 || self.height == 0 {
            self.width = 640;
            self.height = 360;
        }
        writer.flush()?;
        let mdat_end = self.cursor;
        let mdat_size = mdat_end - self.mdat_start;
        writer.seek(SeekFrom::Start(self.mdat_start + 8))?;
        writer.write_all(&mdat_size.to_be_bytes())?;
        writer.seek(SeekFrom::Start(mdat_end))?;

        let moov = build_moov(&self.samples, &self.sps, &self.pps, self.width, self.height);
        writer.write_all(&moov)?;
        writer.flush()?;
        Ok(self.samples.len() as u64)
    }
}

impl Drop for Mp4Recorder {
    fn drop(&mut self) {
        if !self.finished {
            let _ = self.finish();
        }
    }
}

fn make_box(tag: [u8; 4], payload: &[u8]) -> Vec<u8> {
    let total = (8 + payload.len()) as u32;
    let mut out = Vec::with_capacity(total as usize);
    out.extend_from_slice(&total.to_be_bytes());
    out.extend_from_slice(&tag);
    out.extend_from_slice(payload);
    out
}

fn make_full_box(tag: [u8; 4], version: u8, flags: u32, payload: &[u8]) -> Vec<u8> {
    let mut inner = Vec::with_capacity(4 + payload.len());
    inner.push(version);
    inner.extend_from_slice(&flags.to_be_bytes()[1..4]);
    inner.extend_from_slice(payload);
    make_box(tag, &inner)
}

fn build_moov(samples: &[Sample], sps: &[u8], pps: &[u8], width: u16, height: u16) -> Vec<u8> {
    let mut deltas = Vec::with_capacity(samples.len());
    let mut total_duration = 0u64;
    for i in 0..samples.len() {
        let delta = if i + 1 < samples.len() {
            match (samples[i].pts_90k, samples[i + 1].pts_90k) {
                (Some(a), Some(b)) => {
                    let step = b.wrapping_sub(a) & ((1u64 << 33) - 1);
                    if (1_500..=90_000).contains(&step) {
                        step as u32
                    } else {
                        DEFAULT_DELTA
                    }
                }
                _ => DEFAULT_DELTA,
            }
        } else {
            deltas.last().copied().unwrap_or(DEFAULT_DELTA)
        };
        deltas.push(delta);
        total_duration += delta as u64;
    }
    let dur32 = total_duration.min(u32::MAX as u64) as u32;

    // mvhd (v0)
    let mut mvhd_body = Vec::with_capacity(100);
    mvhd_body.extend_from_slice(&0u32.to_be_bytes()); // creation_time
    mvhd_body.extend_from_slice(&0u32.to_be_bytes()); // modification_time
    mvhd_body.extend_from_slice(&TIMESCALE.to_be_bytes());
    mvhd_body.extend_from_slice(&dur32.to_be_bytes());
    mvhd_body.extend_from_slice(&0x0001_0000u32.to_be_bytes()); // rate 1.0
    mvhd_body.extend_from_slice(&0x0100u16.to_be_bytes()); // volume 1.0
    mvhd_body.extend_from_slice(&[0u8; 10]); // reserved
    for v in [0x0001_0000u32, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000] {
        mvhd_body.extend_from_slice(&v.to_be_bytes());
    }
    mvhd_body.extend_from_slice(&[0u8; 24]); // pre_defined
    mvhd_body.extend_from_slice(&2u32.to_be_bytes()); // next_track_ID
    let mvhd = make_full_box(*b"mvhd", 0, 0, &mvhd_body);

    // tkhd (v0)
    let mut tkhd_body = Vec::with_capacity(84);
    tkhd_body.extend_from_slice(&0u32.to_be_bytes());
    tkhd_body.extend_from_slice(&0u32.to_be_bytes());
    tkhd_body.extend_from_slice(&1u32.to_be_bytes()); // track_ID
    tkhd_body.extend_from_slice(&0u32.to_be_bytes()); // reserved
    tkhd_body.extend_from_slice(&dur32.to_be_bytes());
    tkhd_body.extend_from_slice(&[0u8; 8]); // reserved
    tkhd_body.extend_from_slice(&0u16.to_be_bytes()); // layer
    tkhd_body.extend_from_slice(&0u16.to_be_bytes()); // alternate_group
    tkhd_body.extend_from_slice(&0u16.to_be_bytes()); // volume
    tkhd_body.extend_from_slice(&0u16.to_be_bytes()); // reserved
    for v in [0x0001_0000u32, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000] {
        tkhd_body.extend_from_slice(&v.to_be_bytes());
    }
    tkhd_body.extend_from_slice(&((width as u32) << 16).to_be_bytes());
    tkhd_body.extend_from_slice(&((height as u32) << 16).to_be_bytes());
    let tkhd = make_full_box(*b"tkhd", 0, 3, &tkhd_body);

    // mdhd (v0)
    let mut mdhd_body = Vec::with_capacity(20);
    mdhd_body.extend_from_slice(&0u32.to_be_bytes());
    mdhd_body.extend_from_slice(&0u32.to_be_bytes());
    mdhd_body.extend_from_slice(&TIMESCALE.to_be_bytes());
    mdhd_body.extend_from_slice(&dur32.to_be_bytes());
    mdhd_body.extend_from_slice(&0x55c4u16.to_be_bytes()); // 'und'
    mdhd_body.extend_from_slice(&0u16.to_be_bytes());
    let mdhd = make_full_box(*b"mdhd", 0, 0, &mdhd_body);

    // hdlr
    let mut hdlr_body = Vec::with_capacity(33);
    hdlr_body.extend_from_slice(&0u32.to_be_bytes());
    hdlr_body.extend_from_slice(b"vide");
    hdlr_body.extend_from_slice(&[0u8; 12]);
    hdlr_body.extend_from_slice(b"VideoHandler\0");
    let hdlr = make_full_box(*b"hdlr", 0, 0, &hdlr_body);

    // vmhd & dinf/dref
    let vmhd = make_full_box(*b"vmhd", 0, 1, &[0u8; 8]);
    let url = make_full_box(*b"url ", 0, 1, &[]);
    let mut dref_body = 1u32.to_be_bytes().to_vec();
    dref_body.extend_from_slice(&url);
    let dref = make_full_box(*b"dref", 0, 0, &dref_body);
    let dinf = make_box(*b"dinf", &dref);

    // avcC + avc1 + stsd
    let mut avcc_body = Vec::with_capacity(11 + sps.len() + pps.len());
    avcc_body.push(1);
    avcc_body.push(sps[1]);
    avcc_body.push(sps[2]);
    avcc_body.push(sps[3]);
    avcc_body.push(0xff); // 4-byte length prefix
    avcc_body.push(0xe1); // 1 SPS
    avcc_body.extend_from_slice(&(sps.len() as u16).to_be_bytes());
    avcc_body.extend_from_slice(sps);
    avcc_body.push(1); // 1 PPS
    avcc_body.extend_from_slice(&(pps.len() as u16).to_be_bytes());
    avcc_body.extend_from_slice(pps);
    let avcc = make_box(*b"avcC", &avcc_body);

    let mut avc1_body = Vec::with_capacity(78 + avcc.len());
    avc1_body.extend_from_slice(&[0u8; 6]);
    avc1_body.extend_from_slice(&1u16.to_be_bytes()); // data_reference_index
    avc1_body.extend_from_slice(&[0u8; 16]);
    avc1_body.extend_from_slice(&width.to_be_bytes());
    avc1_body.extend_from_slice(&height.to_be_bytes());
    avc1_body.extend_from_slice(&0x0048_0000u32.to_be_bytes()); // horiz res 72 dpi
    avc1_body.extend_from_slice(&0x0048_0000u32.to_be_bytes()); // vert res 72 dpi
    avc1_body.extend_from_slice(&0u32.to_be_bytes()); // reserved
    avc1_body.extend_from_slice(&1u16.to_be_bytes()); // frame_count
    avc1_body.extend_from_slice(&[0u8; 32]); // compressorname
    avc1_body.extend_from_slice(&0x0018u16.to_be_bytes()); // depth
    avc1_body.extend_from_slice(&0xffffu16.to_be_bytes()); // pre_defined -1
    avc1_body.extend_from_slice(&avcc);
    let avc1 = make_box(*b"avc1", &avc1_body);

    let mut stsd_body = Vec::with_capacity(8 + avc1.len());
    stsd_body.extend_from_slice(&1u32.to_be_bytes());
    stsd_body.extend_from_slice(&avc1);
    let stsd = make_full_box(*b"stsd", 0, 0, &stsd_body);

    // stts (run-length encoded)
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for d in deltas {
        if let Some(last) = runs.last_mut().filter(|(_, val)| *val == d) {
            last.0 += 1;
        } else {
            runs.push((1, d));
        }
    }
    let mut stts_body = Vec::with_capacity(4 + runs.len() * 8);
    stts_body.extend_from_slice(&(runs.len() as u32).to_be_bytes());
    for (count, delta) in runs {
        stts_body.extend_from_slice(&count.to_be_bytes());
        stts_body.extend_from_slice(&delta.to_be_bytes());
    }
    let stts = make_full_box(*b"stts", 0, 0, &stts_body);

    // stss (1-based sync sample indices)
    let syncs: Vec<u32> = samples
        .iter()
        .enumerate()
        .filter(|(_, s)| s.sync)
        .map(|(idx, _)| (idx + 1) as u32)
        .collect();
    let mut stss_body = Vec::with_capacity(4 + syncs.len() * 4);
    stss_body.extend_from_slice(&(syncs.len() as u32).to_be_bytes());
    for idx in syncs {
        stss_body.extend_from_slice(&idx.to_be_bytes());
    }
    let stss = make_full_box(*b"stss", 0, 0, &stss_body);

    // stsc (1 sample per chunk for direct sample->offset mapping via co64)
    let mut stsc_body = Vec::with_capacity(16);
    stsc_body.extend_from_slice(&1u32.to_be_bytes());
    stsc_body.extend_from_slice(&1u32.to_be_bytes());
    stsc_body.extend_from_slice(&1u32.to_be_bytes());
    stsc_body.extend_from_slice(&1u32.to_be_bytes());
    let stsc = make_full_box(*b"stsc", 0, 0, &stsc_body);

    // stsz
    let mut stsz_body = Vec::with_capacity(8 + samples.len() * 4);
    stsz_body.extend_from_slice(&0u32.to_be_bytes());
    stsz_body.extend_from_slice(&(samples.len() as u32).to_be_bytes());
    for s in samples {
        stsz_body.extend_from_slice(&s.size.to_be_bytes());
    }
    let stsz = make_full_box(*b"stsz", 0, 0, &stsz_body);

    // co64
    let mut co64_body = Vec::with_capacity(4 + samples.len() * 8);
    co64_body.extend_from_slice(&(samples.len() as u32).to_be_bytes());
    for s in samples {
        co64_body.extend_from_slice(&s.offset.to_be_bytes());
    }
    let co64 = make_full_box(*b"co64", 0, 0, &co64_body);

    let stbl = make_box(*b"stbl", &[stsd, stts, stss, stsc, stsz, co64].concat());
    let minf = make_box(*b"minf", &[vmhd, dinf, stbl].concat());
    let mdia = make_box(*b"mdia", &[mdhd, hdlr, minf].concat());
    let trak = make_box(*b"trak", &[tkhd, mdia].concat());
    make_box(*b"moov", &[mvhd, trak].concat())
}

#[cfg(test)]
mod tests {
    use super::*;
    use openh264::{encoder::Encoder, formats::YUVBuffer};

    #[test]
    fn sanitize_and_png_round_trip() -> io::Result<()> {
        assert_eq!(sanitize_filename("Tapo / Kamar: Miso!"), "Tapo-Kamar-Miso");
        assert_eq!(sanitize_filename("***"), "Camera");

        let dir = crate::visibility::temporary_path(&std::env::temp_dir().join("wintapo-cap"));
        let frame = YuvFrame {
            w: 16,
            h: 8,
            y: vec![180; 16 * 8],
            u: vec![128; 8 * 4],
            v: vec![128; 8 * 4],
        };
        let path = save_png(&dir, "Living Room", &frame)?;
        let bytes = fs::read(&path)?;
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
        let h = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
        assert_eq!((w, h), (16, 8));
        fs::remove_file(path)?;
        fs::remove_dir(dir)
    }

    #[test]
    fn mp4_recorder_writes_valid_isobmff_boxes() -> io::Result<()> {
        let dir = crate::visibility::temporary_path(&std::env::temp_dir().join("wintapo-mp4"));
        let mp4_path = dir.join("clip.mp4");
        let mut enc = Encoder::new().unwrap();
        let mut rec = Mp4Recorder::create(mp4_path.clone(), Vec::new(), Vec::new())?;
        for i in 0..30u64 {
            let mut yuv_data = vec![128u8; 64 * 48 * 3 / 2];
            yuv_data[..64 * 48].fill((i as u8 * 5).wrapping_add(40));
            let bits = enc
                .encode(&YUVBuffer::from_vec(yuv_data, 64, 48))
                .unwrap()
                .to_vec();
            rec.write_access_unit(&bits, Some(i * 6000), (64, 48))?;
        }
        let count = rec.finish()?;
        assert_eq!(count, 30);
        let data = fs::read(&mp4_path)?;
        assert_eq!(&data[4..8], b"ftyp");
        assert_eq!(&data[36..40], b"mdat");
        let mdat_len = u64::from_be_bytes(data[40..48].try_into().unwrap());
        let moov_pos = (32 + mdat_len) as usize;
        assert_eq!(&data[moov_pos + 4..moov_pos + 8], b"moov");
        let moov = &data[moov_pos..];
        for tag in [
            b"mvhd", b"trak", b"avc1", b"avcC", b"stts", b"stss", b"stsz", b"co64",
        ] {
            assert!(
                moov.windows(4).any(|w| w == tag),
                "missing box {:?}",
                std::str::from_utf8(tag)
            );
        }
        fs::remove_file(mp4_path)?;
        fs::remove_dir(dir)
    }
}
