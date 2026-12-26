//! Click to connect or disconnect. Input only opens after the relay accepts a session. The UI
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

const MIC_FAILED: Msg = Msg(
    "Mikrofon tidak tersedia. Cek izin mikrofon di Windows.",
    "Microphone unavailable. Check microphone permissions in Windows.",
);
const CLOSED: Msg = Msg("Saluran bicara ditutup.", "Talk channel closed.");
const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
const UI_TIMEOUT: Duration = Duration::from_millis(700);

enum Status {
    Ready(std::sync::mpsc::SyncSender<Vec<u8>>),
    Failed(Msg),
}

struct Lease {
    last_tick: Option<Instant>,
    accepted: bool,
}
impl Lease {
    fn live(&self) -> bool {
        self.last_tick.is_some_and(|t| t.elapsed() < UI_TIMEOUT)
    }
}

pub struct Talk {
    pub id: String,
    start: Instant,
    cancel: RelayCancel,
    lease: Arc<Mutex<Lease>>,
    progress: Receiver<Status>,
    mic: Option<Mic>,
}
impl Talk {
    fn pending(id: String) -> (Self, std::sync::mpsc::SyncSender<Status>) {
        let start = Instant::now();
        let (report, progress) = sync_channel(2);
        (
            Self {
                id,
                start,
                cancel: RelayCancel::default(),
                lease: Arc::new(Mutex::new(Lease {
                    last_tick: Some(start),
                    accepted: false,
                })),
                progress,
                mic: None,
            },
            report,
        )
    }
    pub fn begin(cloud: Cloud, id: String, ctx: egui::Context) -> Self {
        let (talk, report) = Self::pending(id);
        let live = talk.lease.clone();
        let socket = talk.cancel.clone();
        let target = talk.id.clone();
        std::thread::spawn(move || {
            let leased = || live.lock().unwrap().live();
            let fail = |s| {
                let _ = report.try_send(Status::Failed(s));
                ctx.request_repaint();
            };
            let mut line = match cloud.start_talk(&target, &socket) {
                Ok(line) => line,
                Err(e) => {
                    fail(match e {
                        tapo_core::Error::Camera { .. } => Msg(
                            "Kamera menolak sambungan bicara. Saluran mungkin sibuk.",
                            "Camera declined the talk request. The channel may be busy.",
                        ),
                        _ => Msg(
                            "Bicara gagal tersambung. Cek koneksi dan coba lagi.",
                            "Could not connect to Talk. Check your connection and retry.",
                        ),
                    });
                    return;
                }
            };
            // A second click can happen before the UI consumes Ready.
            // From this point let TalkSession drop send the stop request.
            live.lock().unwrap().accepted = true;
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
        talk
    }
    pub fn active(&self) -> bool {
        self.mic.is_some()
    }
    pub fn tick(&mut self) -> Result<(), Msg> {
        // Never open a microphone from a stale Ready after a UI stall or sleep.
        {
            let mut lease = self.lease.lock().unwrap();
            if !lease.live() {
                return Err(CLOSED);
            }
            lease.last_tick = Some(Instant::now());
        }
        if !self.active() && self.start.elapsed() >= CONNECT_TIMEOUT {
            return Err(Msg(
                "Waktu sambungan bicara habis. Coba lagi.",
                "Talk connection timed out. Please try again.",
            ));
        }
        if self.mic.as_ref().is_some_and(Mic::failed) {
            return Err(MIC_FAILED);
        }
        match self.progress.try_recv() {
            Ok(Status::Ready(tx)) => {
                self.mic = Some(audio_in::start(tx).ok_or(MIC_FAILED)?);
            }
            Ok(Status::Failed(s)) => return Err(s),
            Err(TryRecvError::Disconnected) => return Err(CLOSED),
            Err(TryRecvError::Empty) => (),
        }
        Ok(())
    }
}
impl Drop for Talk {
    fn drop(&mut self) {
        let accepted = {
            let mut lease = self.lease.lock().unwrap();
            lease.last_tick = None;
            lease.accepted
        };
        // Stop capture first. Once accepted, disconnecting the sender lets the
        // worker send the camera's stop request before closing the socket.
        self.mic.take();
        if !accepted {
            self.cancel.cancel();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_survives_frames_until_cancelled() {
        let (mut talk, _report) = Talk::pending("test".into());
        let token = talk.cancel.clone();
        for _ in 0..10 {
            talk.tick().unwrap();
            assert!(!talk.active());
            assert!(!token.cancelled());
        }
        drop(talk);
        assert!(token.cancelled());
    }

    #[test]
    fn cancel_after_acceptance_leaves_socket_for_stop_without_opening_mic() {
        let (talk, report) = Talk::pending("test".into());
        let token = talk.cancel.clone();
        let lease = talk.lease.clone();
        lease.lock().unwrap().accepted = true;
        let (tx, rx) = sync_channel(1);
        report.try_send(Status::Ready(tx)).unwrap();
        drop(talk);
        assert!(!lease.lock().unwrap().live());
        assert!(!token.cancelled());
        assert_eq!(rx.try_recv(), Err(TryRecvError::Disconnected));
    }

    #[test]
    fn expired_lease_cannot_be_revived_and_pending_connection_is_bounded() {
        let (mut talk, _report) = Talk::pending("test".into());
        talk.lease.lock().unwrap().last_tick = Some(Instant::now() - UI_TIMEOUT);
        assert_eq!(talk.tick(), Err(CLOSED));
        assert!(!talk.lease.lock().unwrap().live());

        let (mut talk, _report) = Talk::pending("test".into());
        talk.start -= CONNECT_TIMEOUT;
        assert!(talk.tick().is_err());
        assert!(!talk.active());
    }

    #[test]
    fn preserves_the_reported_connection_error() {
        let (mut talk, report) = Talk::pending("test".into());
        let message = Msg("Uji", "Test");
        report.try_send(Status::Failed(message)).unwrap();
        drop(report);
        assert_eq!(talk.tick(), Err(message));
        assert!(!talk.active());
    }
}
