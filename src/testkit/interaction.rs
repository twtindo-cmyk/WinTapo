//! Opt-in GUI check driven entirely through this process' egui input queue.
//! There are no system-wide clicks, credential reads or network requests.
use super::*;
use crate::{
    app::{Layer, Panel},
    i18n::Lang,
};
use egui::{pos2, Event, Key, Modifiers, PointerButton, Pos2};
use std::{path::Path, time::Duration};

enum Input {
    Click(Pos2),
    Key(Key),
    Idle,
}
pub struct Run {
    step: usize,
    pending: Option<Input>,
    entered: Instant,
    requested: bool,
    frames: u64,
    failed: bool,
    closed: bool,
}
const LABELS: [&str; 23] = [
    "login-id",
    "login-gb",
    "demo-gb",
    "settings-gb",
    "settings-id",
    "demo-id",
    "player-id",
    "player-gb",
    "recordings-gb",
    "wall-gb",
    "page-2-gb",
    "page-2-id",
    "add-id",
    "added-id",
    "exit-id",
    "email-id",
    "app-id",
    "reopen-id",
    "stale-status-id",
    "paused-id",
    "offline-id",
    "recovered-id",
    "exit-again-id",
];
impl Run {
    pub(super) fn new() -> Self {
        Self {
            step: 0,
            pending: None,
            entered: Instant::now(),
            requested: false,
            frames: 0,
            failed: false,
            closed: false,
        }
    }
    pub(super) fn input(&mut self, raw: &mut egui::RawInput) {
        if self.closed {
            return;
        }
        let Some(input) = self.pending.take() else {
            return;
        };
        match input {
            Input::Idle => (),
            Input::Click(pos) => {
                raw.events.push(Event::PointerMoved(pos));
                for pressed in [true, false] {
                    raw.events.push(Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    });
                }
                raw.events.push(Event::PointerGone);
            }
            Input::Key(key) => {
                let modifiers = if key == Key::L {
                    Modifiers::CTRL
                } else {
                    Modifiers::NONE
                };
                for pressed in [true, false] {
                    raw.events.push(Event::Key {
                        key,
                        physical_key: None,
                        pressed,
                        modifiers,
                        repeat: false,
                    });
                }
            }
        }
    }
    pub(super) fn drive(&mut self, ctx: &Context, a: &mut App, csv: &mut File, out: &Path) {
        if self.closed {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        let age = self.entered.elapsed();
        let label = LABELS[self.step];
        let capture = ctx.input(|i| {
            i.events.iter().find_map(|e| {
                if let Event::Screenshot { image, .. } = e {
                    Some(image.clone())
                } else {
                    None
                }
            })
        });
        if !self.requested && age > Duration::from_millis(770) {
            self.requested = true;
            ctx.send_viewport_cmd(ViewportCommand::Screenshot);
        }
        if capture.is_none() && age < Duration::from_secs(5) {
            return;
        }
        let ok =
            capture.is_some_and(|img| write_png(&out.join(format!("{label}.png")), &img).is_ok());
        let fresh = a.pool.live.iter().filter(|j| j.read().fresh()).count();
        let frames: u64 = a.pool.live.iter().map(|j| j.read().frames).sum();
        let selected = a.catalog.selected.as_deref().unwrap_or("");
        let screen = if !a.demo {
            "login"
        } else if a.layer == Layer::Options {
            "settings"
        } else if a.layer == Layer::Add {
            "add"
        } else if selected.is_empty() {
            "wall"
        } else if a.panel == Panel::Clips {
            "recordings"
        } else {
            "player"
        };
        let wanted = if label.ends_with("gb") {
            Lang::EnGb
        } else {
            Lang::Id
        };
        let success = ok
            && wanted == a.lang
            && match self.step {
                0 | 1 | 14 | 15 | 16 | 22 => {
                    let channel = if self.step == 15 {
                        tapo_core::Verification::Email
                    } else {
                        tapo_core::Verification::App
                    };
                    screen == "login" && a.pool.worker_count() == 0 && a.verification == channel
                }
                2 | 5 | 9 | 17 => screen == "wall" && fresh == 6 && a.catalog.page == 0,
                18 => screen == "wall" && fresh == 6 && frames > self.frames,
                19 => screen == "wall" && a.pause && a.pool.worker_count() == 0,
                20 => {
                    screen == "wall"
                        && fresh == 5
                        && a.pool.worker_count() == 5
                        && a.pool.get("demo-3").is_none()
                }
                21 => {
                    screen == "wall"
                        && fresh == 6
                        && a.pool.get("demo-3").is_some_and(|j| j.read().fresh())
                }
                3 | 4 => screen == "settings" && fresh == 6 && frames > self.frames,
                6 => screen == "player" && selected == "demo-2" && fresh == 1,
                7 => {
                    screen == "player" && selected == "demo-2" && fresh == 1 && frames > self.frames
                }
                8 => {
                    screen == "recordings"
                        && selected == "demo-2"
                        && fresh == 1
                        && frames > self.frames
                }
                10 | 11 => {
                    screen == "wall"
                        && a.catalog.page == 1
                        && fresh == 6
                        && (self.step != 11 || frames > self.frames)
                }
                12 => screen == "add" && fresh == 6,
                13 => {
                    screen == "player"
                        && selected == "demo-12"
                        && fresh == 1
                        && a.catalog.cameras.len() == 13
                }
                _ => false,
            };
        self.frames = frames;
        self.failed |= !success;
        let _ = writeln!(
            csv,
            "{label},{},{screen},{},{selected},{},{},{fresh},{frames},{success}",
            a.lang.code(),
            a.catalog.cameras.len(),
            a.catalog.page + 1,
            a.pool.worker_count()
        );
        self.step += 1;
        if self.step == LABELS.len() {
            self.closed = true;
            if !self.failed {
                let _ = File::create_new(out.join("passed.txt"))
                    .and_then(|mut f| writeln!(f, "{0}/{0}", LABELS.len()));
            }
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        let r = ctx.screen_rect();
        let (w, h) = (r.width(), r.height());
        let split = (w * 0.52).min(w - 419.);
        let side = (w * 0.2).clamp(220., 270.);
        let (cx, cy) = (r.center().x, r.center().y);
        let click = |x, y| Input::Click(pos2(x, y));
        self.pending = Some(match self.step {
            1 => click(
                split - (split * 0.108).clamp(36., 95.) - 53.,
                (h * 0.065).clamp(24., 60.) + 16.,
            ),
            2 | 17 => click((w + split) * 0.5, cy + 170.),
            3 => click(76., h - 36.),
            4 => click(cx + 5., cy - 164.),
            5 => click(cx + 160., cy + 214.),
            6 => click(100., 398.),
            7 | 11 => Input::Key(Key::L),
            8 => {
                if w - side - 50. < 824. {
                    click(side + 80., h - 59.)
                } else {
                    click(w - 94., 117.)
                }
            }
            9 => click(side + 39., 40.),
            10 => Input::Key(Key::ArrowRight),
            12 => click(100., h - 104.),
            13 => click(cx, cy + 90.),
            14 | 22 => click(side - 35., h - 36.),
            18 | 21 => {
                if let Some(c) = a.catalog.cameras.iter_mut().find(|c| c.id == "demo-3") {
                    c.online = Some(self.step == 21);
                }
                Input::Idle
            }
            19 | 20 => Input::Key(Key::Space),
            15 | 16 => {
                let cw = (w - split - 88.).clamp(300., 390.);
                let right = (w + split + cw) * 0.5;
                click(right - if self.step == 15 { 45. } else { 150. }, cy + 8.)
            }
            _ => unreachable!(),
        });
        self.entered = Instant::now();
        self.requested = false;
        ctx.request_repaint();
    }
}
