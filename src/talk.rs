//! Hold-to-talk. Input only opens after the relay accepts a session. The UI
//! grants a short renewable lease so a frozen window cannot keep sending.
use crate::audio_in::{self, Mic};
use crate::i18n::Msg;
use std::{
    sync::{
        mpsc::{sync_channel, Receiver, TryRecvError},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};
use tapo_core::{Cloud, RelayCancel};

enum Status {
    Ready(std::sync::mpsc::SyncSender<Vec<u8>>),
    Failed(Msg),
}

pub struct Talk {
    pub id: String,
    start: Instant,
    cancel: RelayCancel,
    lease: Arc<Mutex<Option<Instant>>>,
    progress: Receiver<Status>,
    mic: Option<Mic>,
}
impl Talk {
    pub fn begin(cloud: Cloud, id: String, ctx: egui::Context) -> Self {
        let lease = Arc::new(Mutex::new(Some(Instant::now())));
        let live = lease.clone();
        let (report, progress) = sync_channel(2);
        let target = id.clone();
        let cancel = RelayCancel::default();
        let socket = cancel.clone();
        std::thread::spawn(move || {
            let leased = || {
                live.lock()
                    .unwrap()
                    .is_some_and(|t| t.elapsed() < Duration::from_millis(700))
            };
            let fail = |s| {
                let _ = report.try_send(Status::Failed(s));
                ctx.request_repaint();
            };
            let Ok(mut line) = cloud.start_talk(&target, &socket) else {
                fail(Msg(
                    "Bicara belum tersambung. Saluran mungkin sibuk atau model belum didukung.",
                    "Could not connect. The talk channel may be busy or unsupported.",
                ));
                return;
            };
            let (tx, rx) = sync_channel(3);
            if !leased() || report.send(Status::Ready(tx)).is_err() {
                return;
            }
            ctx.request_repaint();
            let mut last = Instant::now();
            while leased() {
                match rx.recv_timeout(Duration::from_millis(70)) {
                    Ok(data) => {
                        if !leased() {
                            return;
                        }
                        last = Instant::now();
                        if line.send(&data).is_err() {
                            fail(Msg("Sambungan bicara terputus.", "Talk connection lost."));
                            return;
                        }
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                    Err(_) if last.elapsed() > Duration::from_secs(3) => {
                        fail(Msg(
                            "Tidak ada audio dari mikrofon.",
                            "No sound received from the microphone.",
                        ));
                        return;
                    }
                    Err(_) => (),
                }
            }
        });
        Self {
            id,
            start: Instant::now(),
            cancel,
            lease,
            progress,
            mic: None,
        }
    }
    pub fn active(&self) -> bool {
        self.mic.is_some()
    }
    pub fn tick(&mut self) -> Result<(), Msg> {
        if self.start.elapsed() > Duration::from_secs(60) {
            return Err(Msg(
                "Batas 60 detik tercapai. Lepas lalu tahan lagi.",
                "60-second limit reached. Release the button and hold it again.",
            ));
        }
        *self.lease.lock().unwrap() = Some(Instant::now());
        match self.progress.try_recv() {
            Ok(Status::Ready(tx)) => {
                self.mic = Some(audio_in::start(tx).ok_or(Msg(
                    "Mikrofon tidak tersedia. Cek izin mikrofon di Windows.",
                    "Microphone unavailable. Check microphone permissions in Windows.",
                ))?);
            }
            Ok(Status::Failed(s)) => return Err(s),
            Err(TryRecvError::Disconnected) => {
                return Err(Msg("Saluran bicara ditutup.", "Talk channel closed."))
            }
            Err(TryRecvError::Empty) => (),
        }
        Ok(())
    }
}
impl Drop for Talk {
    fn drop(&mut self) {
        *self.lease.lock().unwrap() = None;
        self.cancel.cancel();
        self.mic.take();
    }
}
