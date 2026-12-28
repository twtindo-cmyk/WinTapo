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
    Click(Pos2, Modifiers),
    Double(Pos2),
    Drag(Pos2, Pos2, u8),
    Hover(Pos2),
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
const LABELS: [&str; 70] = [
    "login-id",
    "login-gb",
    "demo-gb",
    "settings-gb",
    "settings-id",
    "demo-id",
    "player-id",
    "player-gb",
    "player-shot-gb",
    "recordings-gb",
    "wall-gb",
    "grid-open-gb",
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
    "pick-one-id",
    "pick-two-id",
    "unpick-one-id",
    "unpick-last-id",
    "focus-one-id",
    "pick-from-player-id",
    "clear-picks-id",
    "manage-id",
    "hide-id",
    "show-id",
    "close-manage-id",
    "hover-list-id",
    "hover-grid-id",
    "pin-on-id",
    "pin-off-id",
    "open-refresh-id",
    "refresh-id",
    "close-refresh-id",
    "choose-grid-id",
    "four-grid-id",
    "tile-double-id",
    "tile-pan-id",
    "tile-unzoom-id",
    "tile-controls-id",
    "tile-plus-id",
    "tile-plus-again-id",
    "tile-minus-id",
    "tile-reset-id",
    "single-click-id",
    "player-double-id",
    "player-plus-id",
    "player-minus-id",
    "zoom-record-id",
    "player-pan-id",
    "zoom-shot-id",
    "zoom-record-plus-id",
    "zoom-stop-id",
    "player-unzoom-id",
    "back-to-grid-id",
    "first-zoom-id",
    "two-zooms-id",
    "zoom-swap-id",
    "zoom-swap-back-id",
    "first-reset-id",
    "both-reset-id",
    "exit-again-id",
];
fn has_capture(out: &Path, prefix: &str, extension: &str) -> bool {
    std::fs::read_dir(out).is_ok_and(|entries| {
        entries.flatten().any(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.starts_with(prefix)
                && n.ends_with(extension)
                && e.metadata().is_ok_and(|m| m.len() > 1024)
        })
    })
}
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
        // Only this scripted offline run owns its test pointer. A real mouse
        // passing over the window must not change the target mid-sequence.
        raw.events.retain(|event| {
            !matches!(
                event,
                Event::PointerMoved(_) | Event::PointerButton { .. } | Event::PointerGone
            )
        });
        if self.closed {
            return;
        }
        let Some(input) = self.pending.take() else {
            return;
        };
        match input {
            Input::Idle => (),
            Input::Double(pos) => {
                self.pending = Some(Input::Click(pos, Modifiers::NONE));
                self.input(raw);
                self.pending = Some(Input::Click(pos, Modifiers::NONE));
            }
            Input::Drag(from, to, phase) => {
                let pos = if phase == 0 { from } else { to };
                raw.events.push(Event::PointerMoved(pos));
                if phase != 1 {
                    raw.events.push(Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed: phase == 0,
                        modifiers: Modifiers::NONE,
                    });
                }
                if phase < 2 {
                    self.pending = Some(Input::Drag(from, to, phase + 1));
                } else {
                    raw.events.push(Event::PointerGone);
                }
            }
            Input::Hover(pos) => raw.events.push(Event::PointerMoved(pos)),
            Input::Click(pos, modifiers) => {
                // egui reads frame modifiers when the button is released.
                raw.modifiers = modifiers;
                raw.events.push(Event::PointerMoved(pos));
                for pressed in [true, false] {
                    raw.events.push(Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers,
                    });
                }
                // Click plus twice without leaving the toolbar. Move away
                // before minus so it must work on the first hover frame.
                if self.step == 49 {
                    self.pending = Some(Input::Hover(pos2(pos.x, pos.y + 96.)));
                } else if !matches!(self.step, 48 | 50 | 51) {
                    raw.events.push(Event::PointerGone);
                }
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
        } else if a.layer == Layer::Manage {
            "manage"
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
        let picked = |ids: &[&str]| {
            let visible = a.catalog.visible(a.size);
            screen == "wall"
                && a.catalog.picked.len() == ids.len()
                && visible.len() == ids.len()
                && a.pool.worker_count() == ids.len()
                && fresh == ids.len()
                && ids.iter().all(|&id| {
                    a.catalog.picked.contains(id)
                        && visible.iter().any(|&i| a.catalog.cameras[i].id == id)
                        && a.pool.get(id).is_some()
                })
        };
        let success = ok
            && wanted == a.lang
            && match self.step {
                0 | 1 | 16 | 17 | 18 | 69 => {
                    let channel = if self.step == 17 {
                        tapo_core::Verification::Email
                    } else {
                        tapo_core::Verification::App
                    };
                    screen == "login" && a.pool.worker_count() == 0 && a.verification == channel
                }
                2 | 5 | 10 | 19 => screen == "wall" && fresh == 6 && a.catalog.page == 0,
                11 => screen == "wall" && fresh == 6 && a.grid_menu_open,
                20 => screen == "wall" && fresh == 6 && frames > self.frames,
                21 => screen == "wall" && a.pause && a.pool.worker_count() == 0,
                22 => {
                    screen == "wall"
                        && fresh == 5
                        && a.pool.worker_count() == 5
                        && a.pool.get("demo-3").is_none()
                }
                23 => {
                    screen == "wall"
                        && fresh == 6
                        && a.pool.get("demo-3").is_some_and(|j| j.read().fresh())
                }
                24 => picked(&["demo-7"]),
                25 | 29 => picked(&["demo-7", "demo-2"]),
                26 => picked(&["demo-2"]),
                27 | 30 | 34 => {
                    screen == "wall"
                        && a.layer == Layer::None
                        && a.catalog.picked.is_empty()
                        && a.catalog.filtered.len() == 12
                        && a.catalog.page == 0
                        && a.pool.worker_count() == 6
                        && fresh == 6
                }
                28 => {
                    screen == "player"
                        && selected == "demo-2"
                        && a.catalog.picked.is_empty()
                        && a.pool.worker_count() == 1
                        && fresh == 1
                }
                31..=33 => {
                    let shown = self.step != 32;
                    screen == "manage"
                        && a.catalog.cameras.len() == 12
                        && a.catalog.cameras[0].id == "demo-7"
                        && a.catalog.filtered.len() == if shown { 12 } else { 11 }
                        && a.catalog.filtered.contains(&0) == shown
                        && a.catalog.visible(a.size).contains(&0) == shown
                        && a.pool.get("demo-7").is_some() == shown
                        && fresh == 6
                }
                3 | 4 => screen == "settings" && fresh == 6 && frames > self.frames,
                6 => screen == "player" && selected == "demo-2" && fresh == 1,
                7 => {
                    screen == "player" && selected == "demo-2" && fresh == 1 && frames > self.frames
                }
                8 => {
                    screen == "player"
                        && selected == "demo-2"
                        && fresh == 1
                        && has_capture(out, "WinTapo-Garage-", ".png")
                }
                9 => {
                    screen == "recordings"
                        && selected == "demo-2"
                        && fresh == 1
                        && frames > self.frames
                }
                12 | 13 => {
                    screen == "wall"
                        && a.catalog.page == 1
                        && fresh == 6
                        && (self.step != 13 || frames > self.frames)
                }
                14 => screen == "add" && fresh == 6,
                35..=38 | 41 => {
                    screen == "wall"
                        && a.pinned == (self.step == 37)
                        && fresh == 6
                        && a.pool.live.iter().all(|j| !j.source.hd)
                        && frames > self.frames
                }
                39 => screen == "settings" && fresh == 6,
                42 => screen == "wall" && fresh == 6 && a.grid_menu_open,
                43..=51 | 62 => {
                    let z = a.tile_zoom.get("demo-7").copied().unwrap_or_default();
                    let expected = match self.step {
                        44 | 45 => 200,
                        48 | 50 => 110,
                        49 => 120,
                        _ => 100,
                    };
                    screen == "wall"
                        && a.size == 4
                        && fresh == 4
                        && z.percent() == expected
                        && a.tile_zoom.len() == usize::from(expected != 100)
                        && (self.step != 45 || z.texture().center().x < 0.48)
                        && a.catalog.cameras[0].id == "demo-7"
                }
                52..=61 => {
                    let expected = match self.step {
                        53 | 55..=58 => 200,
                        54 | 59 | 60 => 210,
                        _ => 100,
                    };
                    let recording = a
                        .pool
                        .get(selected)
                        .and_then(|job| job.recording_elapsed())
                        .is_some();
                    screen == "player"
                        && selected == "demo-7"
                        && fresh == 1
                        && a.player_zoom.percent() == expected
                        && recording == (56..=59).contains(&self.step)
                        && (self.step != 57 || a.player_zoom.texture().center().x < 0.48)
                        && (self.step != 58 || has_capture(out, "WinTapo-Balkon-", ".png"))
                        && (self.step != 60 || has_capture(out, "WinTapo-Balkon-", ".mp4"))
                }
                63..=68 => {
                    // Zoom belongs to the camera, even while its caption
                    // is being used to swap it with a second zoomed feed.
                    let first = if self.step == 65 { "demo-3" } else { "demo-7" };
                    let magnified =
                        |id: &str| a.tile_zoom.get(id).is_some_and(|z| z.percent() == 200);
                    screen == "wall"
                        && fresh == 4
                        && a.catalog.cameras[0].id == first
                        && magnified("demo-7") == (self.step <= 66)
                        && magnified("demo-3") == (64..=67).contains(&self.step)
                        && (self.step != 68 || a.tile_zoom.is_empty())
                }
                40 => {
                    screen == "settings"
                        && fresh == 6
                        && a.popup.is_some_and(|(notice, _)| {
                            notice.render(a.lang) == "Daftar demo sudah terbaru."
                        })
                }
                15 => {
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
        let pad_player = if w - side > 900. { 24. } else { 16. };
        let stacked = (w - side - 2. * pad_player) < 824.;
        let wall_margin = if w - side < 815. { 18. } else { 26. };
        let click = |x, y| Input::Click(pos2(x, y), Modifiers::NONE);
        let ctrl_click = |x, y| Input::Click(pos2(x, y), Modifiers::CTRL);
        // Exercise both window sizes through actual egui input, including
        // the single-click delay, independent tile pan and action hit boxes.
        let (gap, foot) = if h - 200. < 400. {
            (10., 32.)
        } else {
            (14., 36.)
        };
        let vh = (h - 200. - gap) * 0.5 - foot;
        let centre_x = (w + side) * 0.5 - (vh * 16. / 9. + gap) * 0.5;
        let tile = pos2(centre_x, 138. + vh * 0.5);
        let second = pos2(w + side - centre_x, tile.y);
        let caption = pos2(tile.x, 138. + vh + foot * 0.5);
        let other_caption = pos2(second.x, caption.y);
        let adjust = pos2(centre_x - 6.5, 138. + vh - 20.);
        let player_end = w - pad_player - if stacked { 0. } else { 260. };
        let strip = if stacked { 122. } else { 0. };
        let player_click = pos2(
            (side + pad_player + player_end) * 0.5,
            (80. + h - pad_player - 70. - strip) * 0.5,
        );
        let player_controls = h - pad_player - 34. - strip;
        self.pending = Some(match self.step {
            1 => {
                let lpad = (split * 0.108).clamp(36., 95.);
                let hero_w = (split - lpad * 2.).min(610.);
                let lx = (split - hero_w) * 0.5;
                let sw = (split - lx * 2. - 126.).clamp(240., 268.);
                click(split - lx - sw * 0.8, (h * 0.065).clamp(24., 60.) + 17.)
            }
            2 | 19 => click((w + split) * 0.5, cy + 170.),
            3 | 39 => click(76., h - 30.),
            4 => click(cx + 142., cy - 164.),
            5 => click(cx + 188., cy + 225.),
            6 | 28 => click(100., 376.),
            7 | 13 => Input::Key(Key::L),
            8 => {
                let strip = if stacked { 122. } else { 0. };
                click(side + pad_player + 331., h - pad_player - 34. - strip)
            }
            9 => {
                if stacked {
                    click(side + pad_player + 62., h - pad_player - 44.)
                } else {
                    click(w - pad_player - 66., 109.)
                }
            }
            10 => click(side + pad_player + 18., 38.),
            11 => click(side + wall_margin + 47., 107.),
            12 => Input::Key(Key::ArrowRight),
            14 => click(side - 28., 230.),
            15 => click(cx, cy + 91.),
            16 | 69 => click(side - 30., h - 31.),
            42 => click(side + wall_margin + 47., 107.),
            43 => click(side + wall_margin + 179., 107.),
            44 | 46 | 63 | 67 => Input::Double(tile),
            45 => Input::Drag(tile, pos2(tile.x + 42., tile.y + 14.), 0),
            47 => Input::Hover(tile),
            48 | 49 => click(adjust.x + 39., adjust.y),
            50 => click(adjust.x - 39., adjust.y),
            51 => click(adjust.x, adjust.y),
            52 => click(tile.x, tile.y),
            53 | 61 => Input::Double(player_click),
            54 | 59 => click(player_end - 25., player_controls),
            55 => click(player_end - 115., player_controls),
            56 | 60 => click(side + pad_player + 371., player_controls),
            57 => Input::Drag(player_click, player_click + egui::vec2(60., 20.), 0),
            58 => click(side + pad_player + 331., player_controls),
            62 => click(side + pad_player + 18., 38.),
            64 | 68 => Input::Double(second),
            65 => Input::Drag(caption, other_caption, 0),
            66 => Input::Drag(other_caption, caption, 0),
            20 | 23 => {
                if let Some(c) = a.catalog.cameras.iter_mut().find(|c| c.id == "demo-3") {
                    c.online = Some(self.step == 23);
                }
                Input::Idle
            }
            21 | 22 => Input::Key(Key::Space),
            24 | 26 | 29 => ctrl_click(100., 280.),
            25 | 27 => ctrl_click(100., 376.),
            30 => click(100., 94.),
            31 => click(side - 90., 230.),
            32 | 33 => click(cx + 196., cy - 111.),
            34 | 41 => Input::Key(Key::Escape),
            35 => Input::Hover(pos2(100., 280.)),
            36 => Input::Hover(pos2(side + wall_margin + 104., 210.)),
            37 | 38 => click(w - wall_margin - 59., 45.),
            40 => click(cx + 159., cy + 92.),
            17 | 18 => {
                let cw = (w - split - 88.).clamp(300., 390.);
                let right = (w + split + cw) * 0.5;
                click(right - if self.step == 17 { 42. } else { 150. }, cy + 8.)
            }
            _ => unreachable!(),
        });
        self.entered = Instant::now();
        self.requested = false;
        ctx.request_repaint();
    }
}
