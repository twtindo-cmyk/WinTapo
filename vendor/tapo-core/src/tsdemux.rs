//! Split the camera's MPEG-TS into H.264 video access units and G.711 audio.
//!
//! Video and audio PIDs are discovered from the PMT (stream_type 0x1b = H.264, 0x24 = HEVC;
//! 0x90 = G.711 A-law, 0x91 = µ-law). The H.264 elementary stream in TS is already Annex-B, so
//! video frames are the PES payloads concatenated per access unit. G.711 we hand back as raw bytes.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AudioCodec {
    Alaw,
    Mulaw,
}

impl AudioCodec {
    /// ffmpeg `-f` demuxer name (used by any ffmpeg-based consumer).
    pub fn ffmpeg(self) -> &'static str {
        match self {
            AudioCodec::Alaw => "alaw",
            AudioCodec::Mulaw => "mulaw",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum VideoCodec {
    H264,
    Hevc,
}

/// Output of one `feed` call: completed video access units, plus raw G.711 bytes.
#[derive(Default)]
pub struct Demuxed {
    pub frames: Vec<Vec<u8>>,
    pub audio: Vec<u8>,
    /// Presentation clock of each completed frame in 90 kHz ticks.
    pub pts: Vec<Option<u64>>,
}

#[derive(Default)]
pub struct TsDemux {
    pmt_pid: Option<u16>,
    video_pid: Option<u16>,
    audio_pid: Option<u16>,
    pub video_codec: Option<VideoCodec>,
    pub audio_codec: Option<AudioCodec>,
    frame: Vec<u8>, // current video access unit being accumulated
    frame_pts: Option<u64>,
    tail: Vec<u8>, // fewer than 188 bytes when relay parts split a TS packet
    discard_frame: bool,
}

impl TsDemux {
    pub fn new() -> Self {
        Self::default()
    }

    /// Read full packets straight from the input. Only a partial packet is copied.
    pub fn feed(&mut self, mut ts: &[u8]) -> Demuxed {
        let mut out = Demuxed::default();
        if !self.tail.is_empty() {
            let take = (188 - self.tail.len()).min(ts.len());
            self.tail.extend_from_slice(&ts[..take]);
            ts = &ts[take..];
            if self.tail.len() < 188 {
                return out;
            }
            let mut full = std::mem::take(&mut self.tail);
            self.packet(&full, &mut out);
            full.clear();
            self.tail = full;
        }
        while ts.len() >= 188 {
            if ts[0] != 0x47 {
                ts = &ts[1..];
                continue;
            }
            self.packet(&ts[..188], &mut out);
            ts = &ts[188..];
        }
        if let Some(pos) = ts.iter().position(|b| *b == 0x47) {
            self.tail.extend_from_slice(&ts[pos..]);
        }
        out
    }

    /// A clip can end without the next PES start that normally releases its final frame.
    pub fn finish(&mut self) -> Option<Vec<u8>> {
        if self.discard_frame || self.frame.is_empty() {
            None
        } else {
            Some(std::mem::take(&mut self.frame))
        }
    }

    fn packet(&mut self, p: &[u8], out: &mut Demuxed) {
        if p[0] != 0x47 || p[1] & 0x80 != 0 {
            return;
        }
        let pid = (((p[1] & 0x1f) as u16) << 8) | p[2] as u16;
        let pusi = p[1] & 0x40 != 0;
        let afc = (p[3] >> 4) & 3;
        if afc == 0 || afc == 2 {
            return; // adaptation only
        }
        let off = 4 + if afc == 3 { p[4] as usize + 1 } else { 0 };
        if off >= 188 {
            return;
        }
        let pl = &p[off..];

        if pid == 0 && pusi && self.pmt_pid.is_none() {
            if let Some(sec) = pl
                .get(1 + pl[0] as usize..)
                .filter(|s| s.len() >= 12 && s[0] == 0)
            {
                self.pmt_pid = Some((((sec[10] & 0x1f) as u16) << 8) | sec[11] as u16);
            }
        } else if Some(pid) == self.pmt_pid
            && pusi
            && self.audio_pid.is_none()
            && self.video_pid.is_none()
        {
            self.parse_pmt(pl);
        } else if Some(pid) == self.video_pid {
            let es = strip_pes(pl, pusi);
            if pusi {
                if !self.frame.is_empty() && !self.discard_frame {
                    out.frames.push(std::mem::take(&mut self.frame));
                    out.pts.push(self.frame_pts.take());
                }
                self.frame_pts = pes_pts(pl);
                self.discard_frame = false;
            }
            if self.frame.len() + es.len() > 4 * 1024 * 1024 {
                self.frame.clear();
                self.discard_frame = true;
            }
            if !self.discard_frame {
                self.frame.extend_from_slice(es);
            }
        } else if Some(pid) == self.audio_pid {
            out.audio.extend_from_slice(strip_pes(pl, pusi));
        }
    }

    fn parse_pmt(&mut self, pl: &[u8]) {
        let Some(sec) = pl.get(1 + pl[0] as usize..) else {
            return;
        };
        if sec.len() <= 12 {
            return;
        }
        let section_len = (((sec[1] & 0xf) as usize) << 8) | sec[2] as usize;
        let prog_info_len = (((sec[10] & 0xf) as usize) << 8) | sec[11] as usize;
        let mut j = 12 + prog_info_len;
        let end = (3 + section_len.saturating_sub(4)).min(sec.len());
        while j + 5 <= end {
            let stype = sec[j];
            let epid = (((sec[j + 1] & 0x1f) as u16) << 8) | sec[j + 2] as u16;
            let es_len = (((sec[j + 3] & 0xf) as usize) << 8) | sec[j + 4] as usize;
            match stype {
                0x1b => {
                    self.video_pid = Some(epid);
                    self.video_codec = Some(VideoCodec::H264);
                }
                0x24 => {
                    self.video_pid = Some(epid);
                    self.video_codec = Some(VideoCodec::Hevc);
                }
                0x90 => {
                    self.audio_pid = Some(epid);
                    self.audio_codec = Some(AudioCodec::Alaw);
                }
                0x91 => {
                    self.audio_pid = Some(epid);
                    self.audio_codec = Some(AudioCodec::Mulaw);
                }
                _ => {}
            }
            j += 5 + es_len;
        }
    }
}

fn pes_pts(bytes: &[u8]) -> Option<u64> {
    if bytes.len() < 14 || !bytes.starts_with(&[0, 0, 1]) || bytes[7] & 0x80 == 0 || bytes[8] < 5 {
        return None;
    }
    let b = &bytes[9..14];
    if b[0] & b[2] & b[4] & 1 == 0 {
        return None;
    }
    Some(
        ((b[0] as u64 & 14) << 29)
            | ((b[1] as u64) << 22)
            | ((b[2] as u64 & 254) << 14)
            | ((b[3] as u64) << 7)
            | ((b[4] as u64) >> 1),
    )
}

/// Return the elementary-stream bytes of a TS payload, skipping the PES header on a unit start.
fn strip_pes(pl: &[u8], pusi: bool) -> &[u8] {
    if pusi && pl.len() > 9 && pl[0] == 0 && pl[1] == 0 && pl[2] == 1 {
        let header_len = 9 + pl[8] as usize;
        if header_len <= pl.len() {
            return &pl[header_len..];
        }
    }
    pl
}

#[cfg(test)]
mod tests {
    use super::*;

    // 188-byte packet; short payloads are padded with adaptation-field stuffing, as real TS does.
    fn pkt(pid: u16, payload: &[u8]) -> Vec<u8> {
        let mut p = vec![0x47, 0x40 | (pid >> 8) as u8, (pid & 0xff) as u8];
        if payload.len() == 184 {
            p.push(0x10);
        } else {
            p.push(0x30);
            let afl = 184 - payload.len() - 1;
            p.push(afl as u8);
            if afl > 0 {
                p.push(0x00);
                p.extend(std::iter::repeat(0xff).take(afl - 1));
            }
        }
        p.extend_from_slice(payload);
        assert_eq!(p.len(), 188);
        p
    }

    // PMT carrying both an H.264 video ES and a µ-law audio ES.
    fn pmt_av() -> Vec<u8> {
        let mut sec = vec![0x02u8, 0xb0, 0x00]; // table id + section_len placeholder
        sec.resize(10, 0);
        sec.push(0x00); // prog_info_len hi
        sec.push(0x00); // prog_info_len lo
        sec.extend_from_slice(&[0x1b, 0x00, 0x44, 0x00, 0x00]); // H.264 on pid 0x44
        sec.extend_from_slice(&[0x91, 0x00, 0x45, 0x00, 0x00]); // µ-law on pid 0x45
        sec.extend_from_slice(&[0, 0, 0, 0]); // CRC
        let body = sec.len() - 3; // section_length counts bytes after the length field
        sec[2] = body as u8;
        let mut pl = vec![0u8]; // pointer field
        pl.extend_from_slice(&sec);
        pl
    }

    fn pes(stream_id: u8, data: &[u8]) -> Vec<u8> {
        let mut v = vec![0, 0, 1, stream_id, 0, 0, 0x80, 0x00, 0x00]; // 9-byte PES header, no PTS
        v.extend_from_slice(data);
        v
    }

    #[test]
    fn fragmented_packets_pts_and_last_frame() {
        let mut pat = vec![0; 14];
        pat[0] = 1;
        pat[13] = 0x42;
        let mut video = vec![0, 0, 1, 0xe0, 0, 0, 0x80, 0x80, 5, 0x21, 0, 5, 0xbf, 0x21]; // 90,000
        video.extend_from_slice(&[1, 2, 3]);
        let ts = [
            pkt(0, &pat),
            pkt(0x42, &pmt_av()),
            pkt(0x44, &video),
            pkt(0x44, &pes(0xe0, &[4, 5, 6])),
        ]
        .concat();
        for chunk in [1, 7, 13, 187, 188, 189, 251, 500, 800] {
            let mut d = TsDemux::new();
            let mut count = 0;
            for bytes in ts.chunks(chunk) {
                let result = d.feed(bytes);
                if !result.frames.is_empty() {
                    assert_eq!(result.frames, vec![vec![1, 2, 3]]);
                    assert_eq!(result.pts, vec![Some(90000)]);
                    count += 1;
                }
            }
            assert_eq!(count, 1);
            assert_eq!(d.finish().unwrap(), [4, 5, 6]);
            assert!(d.finish().is_none());
        }
    }
    #[test]
    fn splits_video_and_audio() {
        let mut pat = vec![0u8; 13];
        pat[11] = 0x00;
        pat[12] = 0x42; // PMT pid 0x42
        let mut d = TsDemux::new();
        d.feed(&pkt(0, &pat));
        d.feed(&pkt(0x42, &pmt_av()));
        assert_eq!(d.video_codec, Some(VideoCodec::H264));
        assert_eq!(d.audio_codec, Some(AudioCodec::Mulaw));

        // two video access units (each PES is one frame) + one audio chunk
        let out1 = d.feed(&pkt(0x44, &pes(0xe0, &[0, 0, 0, 1, 0x65, 0xaa]))); // IDR-ish NAL
        assert!(out1.frames.is_empty()); // first frame still accumulating
        let out2 = d.feed(&pkt(0x44, &pes(0xe0, &[0, 0, 0, 1, 0x41, 0xbb])));
        assert_eq!(out2.frames.len(), 1); // previous frame emitted on next unit start
        assert_eq!(out2.frames[0], vec![0, 0, 0, 1, 0x65, 0xaa]);

        let a = d.feed(&pkt(0x45, &pes(0xc0, &[0x10, 0x20, 0x30])));
        assert_eq!(a.audio, vec![0x10, 0x20, 0x30]);
    }
}
