//! A local-only, opt-in benchmark. It never loads the vault, signs in, or reads
//! any desktop pixels. Screenshots come only from this app's synthetic viewport.
use crate::app::App;
use egui::{Context, ViewportCommand};
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::PathBuf,
    time::Instant,
};
use windows_sys::Win32::System::{ProcessStatus::*, Threading::*};

#[derive(Default, Clone, Copy)]
pub struct Usage {
    pub ws: u64,
    pub private_ws: u64,
    pub commit: u64,
    pub cpu_100ns: u64,
}
impl Usage {
    pub fn resident(&self) -> u64 {
        (if self.private_ws > 0 {
            self.private_ws
        } else {
            self.ws
        }) / 1_048_576
    }
}
pub fn usage() -> Usage {
    unsafe {
        let handle = GetCurrentProcess();
        let mut info = PROCESS_MEMORY_COUNTERS_EX2::default();
        let mut len = std::mem::size_of_val(&info) as u32;
        info.cb = len;
        if K32GetProcessMemoryInfo(
            handle,
            (&mut info as *mut PROCESS_MEMORY_COUNTERS_EX2).cast(),
            len,
        ) == 0
        {
            len = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
            info.cb = len;
            K32GetProcessMemoryInfo(
                handle,
                (&mut info as *mut PROCESS_MEMORY_COUNTERS_EX2).cast(),
                len,
            );
        }
        let mut times = [windows_sys::Win32::Foundation::FILETIME::default(); 4];
        GetProcessTimes(
            handle,
            &mut times[0],
            &mut times[1],
            &mut times[2],
            &mut times[3],
        );
        let ticks =
            |n: usize| ((times[n].dwHighDateTime as u64) << 32) + times[n].dwLowDateTime as u64;
        Usage {
            ws: info.WorkingSetSize as u64,
            private_ws: info.PrivateWorkingSetSize as u64,
            commit: info.PrivateUsage as u64,
            cpu_100ns: ticks(2) + ticks(3),
        }
    }
}

mod interaction;
pub struct Kit {
    interactions: Option<interaction::Run>,
    out: PathBuf,
    csv: File,
    start: Instant,
    entered: Instant,
    step: usize,
    last: f32,
    sent: bool,
    quick: bool,
}
const STAGES: [(&str, u32); 14] = [
    ("masuk", 4),
    ("lima-sd", 16),
    ("enam-sd", 15),
    ("fokus-hd", 14),
    ("sembilan-sd", 16),
    ("seribu-kamera", 14),
    ("pindah-halaman", 18),
    ("setelah-pindah", 14),
    ("jeda", 10),
    ("kembali-lima", 15),
    ("satu-hd-empat-sd", 18),
    ("lima-hd", 18),
    ("turun-sd", 18),
    ("jeda-akhir", 9),
];
impl Kit {
    /// Stress only the embedded samples. This never changes quality on a real camera.
    pub fn output_dir(&self) -> PathBuf {
        self.out.clone()
    }
    pub fn hd_samples(&self) -> usize {
        if self.interactions.is_some() {
            return 0;
        }
        match self.step {
            10 => 1,
            11 => 5,
            _ => 0,
        }
    }
    pub fn input(&mut self, raw: &mut egui::RawInput) {
        if let Some(run) = &mut self.interactions {
            run.input(raw);
        }
    }
    pub fn new(out: PathBuf, quick: bool, interact: bool) -> std::io::Result<Self> {
        std::fs::create_dir_all(&out)?;
        let mut csv = File::create_new(out.join("hasil.csv"))?;
        if interact {
            writeln!(
                csv,
                "step,language,screen,catalog,selected,page,workers,fresh,frames,passed"
            )?;
        } else {
            writeln!(csv,"seconds,scenario,stage_s,catalog,workers,fresh,frames,ws_bytes,private_ws_bytes,commit_bytes,cpu_100ns,cpus,hd")?;
        }
        Ok(Self {
            interactions: interact.then(interaction::Run::new),
            out,
            csv,
            start: Instant::now(),
            entered: Instant::now(),
            step: 0,
            last: -1.,
            sent: false,
            quick,
        })
    }
    pub fn drive(&mut self, ctx: &Context, a: &mut App) {
        if let Some(run) = self.interactions.as_mut() {
            run.drive(ctx, a, &mut self.csv, &self.out);
            return;
        }
        let elapsed = self.start.elapsed().as_secs_f32();
        let t = self.entered.elapsed().as_secs_f32();
        let (name, duration) = STAGES[self.step];
        if let Some(img) = ctx.input(|i| {
            i.events.iter().find_map(|e| {
                if let egui::Event::Screenshot { image, .. } = e {
                    Some(image.clone())
                } else {
                    None
                }
            })
        }) {
            let _ = write_png(&self.out.join(format!("{name}.png")), &img);
        }
        let duration = if self.quick {
            if self.step == 6 {
                4.
            } else {
                2.2
            }
        } else {
            duration as f32
        };
        if !self.sent && t > duration * 0.52 {
            self.sent = true;
            ctx.send_viewport_cmd(ViewportCommand::Screenshot);
        }
        if self.step == 6 {
            a.catalog.page = (t * 5.) as usize % a.catalog.pages(a.size);
        }
        if elapsed - self.last >= 0.5 {
            let m = usage();
            let frames: u64 = a.pool.live.iter().map(|j| j.read().frames).sum();
            let fresh = a.pool.live.iter().filter(|j| j.read().fresh()).count();
            let _ = writeln!(
                self.csv,
                "{elapsed:.3},{name},{t:.3},{},{},{},{frames},{},{},{},{},{},{}",
                a.catalog.cameras.len(),
                a.pool.worker_count(),
                fresh,
                m.ws,
                m.private_ws,
                m.commit,
                m.cpu_100ns,
                std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(1),
                a.pool
                    .live
                    .iter()
                    .filter(|j| j.read().dims.1 >= 1080)
                    .count()
            );
            self.last = elapsed;
        }
        if t < duration {
            return;
        }
        self.entered = Instant::now();
        self.step += 1;
        self.sent = false;
        match self.step {
            1 => a.enter_demo(5),
            2 => a.enter_demo(12),
            3 => {
                a.focus(Some("demo-1".into()));
                a.hd = true;
            }
            4 => {
                a.focus(None);
                a.size = 9;
                a.catalog.page = 0;
            }
            5 => {
                a.size = 6;
                a.enter_demo(1007);
            }
            6 => {}
            7 => {
                a.catalog.page = 1;
            }
            8 => {
                a.pause = true;
            }
            9 => {
                a.pause = false;
                a.enter_demo(5);
            }
            10..=12 => {}
            13 => a.pause = true,
            _ => {
                self.step = STAGES.len() - 1;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }
}
fn write_png(
    path: &std::path::Path,
    img: &egui::ColorImage,
) -> Result<(), Box<dyn std::error::Error>> {
    let file = BufWriter::new(File::create_new(path)?);
    let mut encoder = png::Encoder::new(file, img.width() as u32, img.height() as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut data = Vec::with_capacity(img.pixels.len() * 4);
    for c in &img.pixels {
        data.extend_from_slice(&c.to_array());
    }
    encoder.write_header()?.write_image_data(&data)?;
    Ok(())
}
