use super::*;
use crate::stream::AudioIssue;
use st::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum TalkButton {
    Unavailable,
    Ready,
    Connecting,
    Active,
}
#[derive(Debug, PartialEq, Eq)]
enum TalkAction {
    Connect,
    Disconnect,
}

impl TalkButton {
    fn show(self, ui: &Ui, bounds: Rect, l: Lang) -> Option<TalkAction> {
        let (label, hint, kind) = match self {
            Self::Active => (
                l.t("Mik aktif  \u{b7}  Stop", "Mic on  \u{b7}  Stop"),
                l.t(
                    "Klik untuk memutus mikrofon",
                    "Click to disconnect the microphone",
                ),
                Danger,
            ),
            Self::Connecting => (
                l.t("Menyambung\u{2026}", "Connecting\u{2026}"),
                l.t("Klik untuk membatalkan", "Click to cancel the connection"),
                Soft,
            ),
            Self::Ready => (
                l.t("Bicara", "Talk"),
                l.t(
                    "Klik untuk menyambung. Klik lagi untuk berhenti.",
                    "Click to connect. Click again to stop.",
                ),
                Primary,
            ),
            Self::Unavailable => (
                l.t("Bicara", "Talk"),
                l.t(
                    "Bicara tersedia saat menonton kamera langsung.",
                    "Talk is available during live viewing.",
                ),
                Disabled,
            ),
        };
        let t = ui
            .ctx()
            .animate_bool_responsive(ui.id().with("mic-active"), self == Self::Active);
        let click = button_rad(
            ui,
            bounds,
            "mic",
            if self == Self::Connecting {
                "\u{e711}"
            } else {
                "\u{e720}"
            },
            label,
            kind,
            17. - 6. * t,
        )
        .on_hover_text(hint)
        .clicked();
        match (self, click) {
            (Self::Ready, true) => Some(TalkAction::Connect),
            (Self::Connecting | Self::Active, true) => Some(TalkAction::Disconnect),
            _ => None,
        }
    }
}

impl App {
    fn command(&mut self, ctx: &Context, id: &str, cmd: Command) {
        if self.demo {
            self.note(Msg(
                "Kontrol perangkat hanya tersedia setelah login.",
                "Sign in to control a camera.",
            ));
            return;
        }
        if let Some(c) = self.account.clone() {
            self.send(
                ctx,
                Action::Control(c, id.to_owned(), cmd),
                Msg("Mengirim perintah", "Sending command"),
            );
        }
    }
    fn load_clips(&mut self, ctx: &Context, id: &str) {
        self.clips = None;
        if let Some(c) = self.account.clone() {
            self.send(
                ctx,
                Action::Clips(c, id.to_owned(), datestamp(self.date)),
                Msg("Membaca kartu microSD", "Reading microSD card"),
            );
        }
    }
    pub(super) fn player(&mut self, ui: &mut Ui, r: Rect, c: &Camera) {
        let l = self.lang;
        let pal = p(ui);
        let pad = if r.width() > 900. { 24. } else { 16. };
        let x = r.left() + pad;
        let end = r.right() - pad;
        let w = end - x;
        let y = r.top() + 20.;
        let b = r.bottom() - pad;
        if icon_button(ui, rect(x, y, 36., 36.), "back", "\u{e72b}", false, Neutral)
            .on_hover_text(if self.catalog.picked.is_empty() {
                l.t("Semua kamera", "All cameras")
            } else {
                l.t("Kembali ke pilihan", "Back to selection")
            })
            .clicked()
        {
            self.focus(None);
            return;
        }
        clipped(
            ui,
            rect(x + 48., y - 5., w - 292., 28.),
            &self.catalog.name(c, l),
            21.,
            pal.on_surface,
        );
        let shared = if c.shared {
            l.t("  ·  Dibagikan", "  ·  Shared")
        } else {
            ""
        };
        let stream_label = if self.demo {
            l.t("Demo offline", "Offline demo")
        } else if self.playing.is_some() {
            l.t("Rekaman microSD", "microSD recording")
        } else if self.hd {
            "Live HD"
        } else {
            "Live SD"
        };
        camera_details(
            ui,
            rect(x + 48., y + 22., w - 282., 18.),
            l,
            c,
            &format!("{stream_label}{shared}"),
            12.,
            pal.on_surf_var,
        );
        if self.playing.is_none() {
            for (i, label) in ["SD", "HD"].into_iter().enumerate() {
                let enabled = self.hd == (i == 1);
                if connected_button(
                    ui,
                    rect(end - 222. + i as f32 * 49., y, 47., 36.),
                    label,
                    label,
                    i,
                    2,
                    enabled,
                )
                .clicked()
                    && !enabled
                {
                    self.hd = !self.hd;
                    self.stop_audio();
                    self.pause = false;
                }
            }
        } else if button(
            ui,
            rect(end - 222., y, 96., 36.),
            "to-live",
            "",
            l.t("Ke live", "Go live"),
            Soft,
        )
        .clicked()
        {
            self.playing = None;
            self.stop_audio();
            self.pause = false;
        }
        if icon_button(
            ui,
            rect(end - 118., y, 36., 36.),
            "retry",
            "\u{e72c}",
            false,
            Neutral,
        )
        .on_hover_text(l.t("Hubungkan ulang", "Reconnect"))
        .clicked()
        {
            self.stop_audio();
            self.pause = false;
            self.pool.reset(self.gl.as_deref());
        }
        self.window_pin(ui, rect(end - 77., y, 36., 36.), "pin-focus");
        if icon_button(
            ui,
            rect(end - 36., y, 36., 36.),
            "full-focus",
            if self.fullscreen {
                "\u{e73f}"
            } else {
                "\u{e740}"
            },
            self.fullscreen,
            Neutral,
        )
        .on_hover_text(l.t("Layar penuh · F11", "Full screen · F11"))
        .clicked()
        {
            self.toggle_fullscreen(ui.ctx());
        }
        let stacked = w < 824.;
        let top = y + 60.;
        let panel_w = if self.fullscreen || stacked { 0. } else { 244. };
        let player_w = w - if panel_w > 0. { panel_w + 16. } else { 0. };
        let strip = if stacked && !self.fullscreen {
            122.
        } else {
            0.
        };
        let screen = rect(x, top, player_w, b - top - 70. - strip);
        let m = self.pool.get(&c.id).map(|j| j.read()).unwrap_or_default();
        let viewable = !self.pause && m.fresh() && m.dims.0 > 0 && m.dims.1 > 0;
        if viewable {
            // Leave any space outside the actual frame in the window's
            // theme. The entire picture remains available at 100%.
            let frame = fit(screen, m.dims.0 as f32 / m.dims.1 as f32);
            let area = ui.interact(
                frame,
                ui.id().with(("player-video", &c.id)),
                Sense::click_and_drag(),
            );
            if area.double_clicked() {
                self.player_zoom
                    .toggle(frame, area.interact_pointer_pos().unwrap_or(frame.center()));
            }
            if self.player_zoom.active() {
                let dragging = area.dragged();
                if dragging {
                    self.player_zoom.pan(frame, area.drag_delta());
                }
                area.on_hover_cursor(if dragging {
                    CursorIcon::Grabbing
                } else {
                    CursorIcon::Grab
                });
            } else {
                area.on_hover_cursor(CursorIcon::ZoomIn);
            }
        } else {
            fill(ui, screen, 20., pal.surf_lowest);
            border(ui, screen, 20., pal.outline_var);
        }
        self.picture(ui, screen, c, true, m, self.player_zoom);
        let rec_elapsed = self.pool.get(&c.id).and_then(|j| j.recording_elapsed());
        let ready = m.fresh() && !self.pause && !self.demo;
        let can_talk = ready && self.playing.is_none();
        let line_open = self.talk.is_some();
        let listening = self.listen && !line_open;
        let can_listen = listening || (ready && !line_open);
        let audio_issue = if listening { m.audio_error } else { None };

        // Floating pill transport bar below video stage.
        let bar = rect(x, screen.bottom() + 12., player_w, 48.);
        fill(ui, bar, 24., pal.surf_med);
        let cy = bar.center().y - 17.;
        if icon_button(
            ui,
            rect(bar.left() + 8., cy, 34., 34.),
            "play-toggle",
            if self.pause { "\u{e768}" } else { "\u{e769}" },
            self.pause,
            Neutral,
        )
        .on_hover_text(l.t("Jeda atau lanjutkan · Spasi", "Pause or resume · Space"))
        .clicked()
        {
            self.pause_toggle();
        }
        if button(
            ui,
            rect(bar.left() + 48., cy, 104., 34.),
            "speaker",
            if listening { "\u{e767}" } else { "\u{e74f}" },
            if listening {
                l.t("Senyap", "Mute")
            } else {
                l.t("Dengar", "Listen")
            },
            if !can_listen {
                Disabled
            } else if audio_issue.is_some() {
                Danger
            } else if listening {
                Soft
            } else {
                Neutral
            },
        )
        .on_hover_text(if line_open {
            l.t(
                "Audio kamera dijeda saat bicara",
                "Camera audio pauses while you talk",
            )
        } else if let Some(issue) = audio_issue {
            match issue {
                AudioIssue::Output => l.t(
                    "Cek perangkat audio Windows, lalu klik Senyap dan Dengar lagi.",
                    "Check the Windows output device, then click Mute and Listen again.",
                ),
                AudioIssue::NoTrack => l.t(
                    "Belum ada audio yang bisa diputar dari kamera.",
                    "No playable audio received from this camera.",
                ),
            }
        } else if listening {
            l.t("Senyapkan audio kamera", "Mute camera audio")
        } else {
            l.t("Dengarkan audio kamera", "Listen to camera audio")
        })
        .clicked()
            && can_listen
        {
            self.listen = !self.listen;
        }
        let mic_button = match self.talk.as_ref() {
            Some(line) if line.active() => TalkButton::Active,
            Some(_) => TalkButton::Connecting,
            None if can_talk && !self.pause => TalkButton::Ready,
            None => TalkButton::Unavailable,
        };
        let mic_rect = rect(bar.left() + 158., cy, 148., 34.);
        if let Some(action) = mic_button.show(ui, mic_rect, l) {
            match action {
                TalkAction::Disconnect => self.talk = None,
                TalkAction::Connect if self.layer == Layer::None => {
                    if let Some(cloud) = self.account.clone() {
                        if let Some(job) = self.pool.get(&c.id) {
                            job.listen(false);
                        }
                        self.talk = Some(Talk::begin(cloud, c.id.clone(), ui.ctx().clone()));
                    }
                }
                _ => {}
            }
            ui.ctx().request_repaint();
        }

        // Screenshot & Record buttons (also work in Demo for easy verification).
        let can_cap = m.fresh() && !self.pause;
        let shot_x = bar.left() + 314.;
        if icon_button(
            ui,
            rect(shot_x, cy, 34., 34.),
            "player-shot",
            "\u{e722}",
            false,
            if can_cap { Neutral } else { Disabled },
        )
        .on_hover_text(l.t("Screenshot ke Desktop (PNG)", "Screenshot to Desktop (PNG)"))
        .clicked()
            && can_cap
        {
            self.take_screenshot(c);
        }
        let rec_w = if rec_elapsed.is_some() { 94. } else { 34. };
        let rec_r = rect(shot_x + 40., cy, rec_w, 34.);
        let rec_resp = if can_cap || rec_elapsed.is_some() {
            hit(ui, rec_r, "player-rec")
        } else {
            ui.interact(rec_r, ui.id().with("player-rec"), Sense::hover())
        }
        .on_hover_text(if rec_elapsed.is_some() {
            l.t(
                "Hentikan rekaman & simpan ke Desktop",
                "Stop recording & save to Desktop",
            )
        } else {
            l.t("Rekam MP4 ke Desktop", "Record MP4 to Desktop")
        });
        let rec_bg = if rec_elapsed.is_some() {
            pal.err_cont
        } else if !can_cap {
            pal.surf_med
        } else if rec_resp.hovered() {
            pal.surf_highest
        } else {
            pal.sec_cont
        };
        fill(
            ui,
            rec_r,
            if rec_elapsed.is_some() { 11. } else { 17. },
            rec_bg,
        );
        if let Some(dur) = rec_elapsed {
            let secs = dur.as_secs();
            fill(
                ui,
                Rect::from_center_size(pos2(rec_r.left() + 18., rec_r.center().y), vec2(9., 9.)),
                2.,
                pal.err,
            );
            title(
                ui,
                rec_r.left() + 30.,
                rec_r.center().y,
                format!("{:02}:{:02}", secs / 60, secs % 60),
                12.5,
                pal.on_err_cont,
            );
        } else {
            ui.painter().circle_filled(
                rec_r.center(),
                5.5,
                if can_cap { pal.err } else { pal.outline },
            );
        }
        if (can_cap || rec_elapsed.is_some()) && rec_resp.clicked() {
            self.toggle_record(c);
        }

        let mut info_end = bar.right() - 16.;
        if viewable {
            // Reserve the expanded Record timer even before recording starts.
            // Keep the +/- targets stationary at the side-panel breakpoint.
            let right = bar.right() - 8.;
            let width = (right - rec_r.left() - 94. - 6.).min(124.);
            let z = rect(right - width, cy, width, 34.);
            zoom_buttons(ui, z, "player-zoom", l, &mut self.player_zoom, None);
            info_end = z.left() - 10.;
        }
        if info_end - rec_r.right() >= 112. {
            let info = if self.demo {
                l.t("Demo tanpa audio", "Silent demo").to_string()
            } else if let Some(issue) = audio_issue {
                match issue {
                    AudioIssue::Output => l.t("Cek speaker", "Check speakers"),
                    AudioIssue::NoTrack => l.t("Tanpa audio", "No audio"),
                }
                .to_string()
            } else if let Some((start, _)) = self.playing {
                format!("{} {}", l.t("Mulai", "From"), stamp(start))
            } else {
                format!("RAM  {} MiB", self.memory.resident())
            };
            if ui
                .painter()
                .layout_no_wrap(info.clone(), normal(12.), pal.on_surf_var)
                .size()
                .x
                <= info_end - rec_r.right() - 6.
            {
                right(ui, info_end, bar.center().y, info, 12., pal.on_surf_var);
            }
        }

        if self.fullscreen {
            return;
        }
        let panel = if stacked {
            rect(x, b - 116., w, 116.)
        } else {
            rect(end - panel_w, top, panel_w, b - top)
        };
        fill(ui, panel, 20., pal.surf_med);
        let tx = panel.left() + 12.;
        let ty = panel.top() + 12.;
        let pw = if stacked {
            100.
        } else {
            (panel.width() - 28.) * 0.5
        };
        for (i, (mode, name)) in [
            (Panel::Controls, l.t("Kontrol", "Controls")),
            (Panel::Clips, l.t("Rekaman", "Recordings")),
        ]
        .into_iter()
        .enumerate()
        {
            let item = if stacked {
                rect(tx, ty + i as f32 * 42., pw, 36.)
            } else {
                rect(tx + i as f32 * (pw + 4.), ty, pw, 34.)
            };
            if connected_button(
                ui,
                item,
                if i == 0 { "controls-tab" } else { "clips-tab" },
                name,
                i,
                2,
                self.panel == mode,
            )
            .clicked()
            {
                self.panel = mode;
                if mode == Panel::Clips && self.clips.is_none() {
                    self.load_clips(ui.ctx(), &c.id);
                }
            }
        }
        let inner = if stacked {
            rect(tx + 116., ty, panel.width() - 134., panel.height() - 24.)
        } else {
            rect(tx + 2., ty + 48., panel.width() - 28., panel.height() - 72.)
        };
        match self.panel {
            Panel::Controls => self.controls(ui, inner, c, stacked),
            Panel::Clips => self.recordings(ui, inner, c, stacked),
        }
    }

    fn controls(&mut self, ui: &mut Ui, r: Rect, c: &Camera, compact: bool) {
        let l = self.lang;
        let pal = p(ui);
        let x = r.left();
        let y = r.top();
        let disabled = self.demo || self.work.is_some() || self.playing.is_some();
        let d = if compact {
            88.
        } else {
            (r.height() - 208.).clamp(96., 148.)
        };
        let center = if compact {
            pos2(x + 48., r.center().y)
        } else {
            pos2(r.center().x, y + 32. + d * 0.5)
        };
        if !compact {
            title(
                ui,
                x + 2.,
                y + 8.,
                l.t("Arah kamera", "Pan and tilt"),
                13.,
                pal.on_surf_var,
            );
        }
        if c.ptz {
            ui.painter().circle_filled(center, d * 0.5, pal.surf_high);
            let dim = (d * 0.275).clamp(26., 38.);
            for (icon, dx, dy) in [
                ("\u{e70e}", 0, 1),
                ("\u{e70d}", 0, -1),
                ("\u{e76b}", -1, 0),
                ("\u{e76c}", 1, 0),
            ] {
                let loc = center + vec2(dx as f32, -dy as f32) * (d * 0.32);
                if icon_button(
                    ui,
                    Rect::from_center_size(loc, vec2(dim, dim)),
                    icon,
                    icon,
                    false,
                    if disabled { Disabled } else { Ghost },
                )
                .clicked()
                {
                    self.command(ui.ctx(), &c.id, Command::Move(dx * 10, dy * 10));
                }
            }
            ui.painter()
                .circle_filled(center, d * 0.11, pal.primary_cont);
            ui.painter().circle_stroke(
                center,
                d * 0.11,
                egui::Stroke::new(2.0_f32, if disabled { pal.outline } else { pal.primary }),
            );
        } else if compact {
            middle(
                ui,
                center,
                l.t("Lensa tetap", "Fixed lens"),
                12.,
                pal.on_surf_var,
            );
        } else {
            glyph(
                ui,
                center.x,
                center.y - 12.,
                "\u{e714}",
                24.,
                pal.on_surf_var,
            );
            middle(
                ui,
                center + vec2(0., 20.),
                l.t("Lensa tetap", "Fixed lens"),
                12.5,
                pal.on_surf_var,
            );
        }

        let dy = if compact { y } else { center.y + d * 0.5 + 22. };
        let left = if compact { x + 108. } else { x };
        let width = r.right() - left;

        let privacy_on = self.cam_privacy.get(&c.id).copied().unwrap_or(false);
        let led_on = self.cam_led.get(&c.id).copied().unwrap_or(true);
        let privacy_sub = if self.cam_privacy.contains_key(&c.id) {
            if privacy_on {
                l.t("Lensa tertutup", "Lens closed")
            } else {
                l.t("Lensa terbuka", "Lens open")
            }
        } else {
            l.t("Konfirmasi aktif", "Asks before on")
        };
        let led_sub = if self.cam_led.contains_key(&c.id) {
            if led_on {
                l.t("Indikator nyala", "Indicator on")
            } else {
                l.t("Indikator mati", "Indicator off")
            }
        } else {
            l.t("Status lampu", "Indicator light")
        };

        for (i, (label, sub, is_on)) in [
            (l.t("Privasi", "Privacy mode"), privacy_sub, privacy_on),
            (l.t("Lampu LED", "Status LED"), led_sub, led_on),
        ]
        .into_iter()
        .enumerate()
        {
            let row_h = if compact { 44. } else { 54. };
            let row_y = dy + i as f32 * (row_h + 8.);
            let card = rect(left, row_y, width, row_h);
            fill(ui, card, 14., pal.surf_high);
            title(
                ui,
                card.left() + 12.,
                card.center().y - if compact { 0. } else { 8. },
                label,
                12.5,
                pal.on_surface,
            );
            if !compact {
                text(
                    ui,
                    card.left() + 12.,
                    card.center().y + 10.,
                    sub,
                    10.5,
                    pal.on_surf_var,
                );
            }
            let sw_r = rect(card.right() - 54., card.center().y - 12., 42., 24.);
            let resp = m3_switch(ui, sw_r, ("ctrl-sw", i), is_on, !disabled);
            if resp.clicked() && !disabled {
                if i == 0 {
                    // Always confirm turning Privacy mode ON.
                    if !privacy_on {
                        self.layer = Layer::Privacy(true);
                    } else {
                        self.command(ui.ctx(), &c.id, Command::Privacy(false));
                    }
                } else {
                    self.command(ui.ctx(), &c.id, Command::Led(!led_on));
                }
            }
        }
        if !compact && r.bottom() - dy > 165. {
            let status = if self.demo {
                l.t(
                    "Kontrol perangkat tersedia setelah login.",
                    "Sign in to control your camera.",
                )
            } else if self.work.is_some() {
                l.msg(self.busy_note)
            } else if self.playing.is_some() {
                l.t(
                    "Kembali ke live untuk mengontrol kamera.",
                    "Return to live view to control the camera.",
                )
            } else {
                l.t(
                    "Status Privasi & LED dibaca saat kamera dibuka.",
                    "Reads Privacy & LED state when opened.",
                )
            };
            wrap(
                ui,
                rect(left + 2., dy + 132., width - 4., 44.),
                status,
                11.,
                pal.on_surf_var,
            );
        }
    }

    fn recordings(&mut self, ui: &mut Ui, r: Rect, c: &Camera, compact: bool) {
        let l = self.lang;
        let pal = p(ui);
        if self.demo {
            wrap(ui,r,l.t("Rekaman dari kartu microSD tersedia setelah login jika kamera mendukung dan memiliki rekaman.","Sign in to view microSD recordings on supported cameras with footage available."),12.5,pal.on_surf_var);
            return;
        }
        let top = r.top();
        let x = r.left();
        let width = if compact { 200. } else { r.width() };
        let date_bar = rect(x, top, width, 34.);
        fill(ui, date_bar, 17., pal.surf_high);
        for (next, icon) in [(false, "\u{e76b}"), (true, "\u{e76c}")] {
            let bx = if next { x + width - 32. } else { x + 2. };
            let k = if self.work.is_some() || (next && self.date >= self.now.date()) {
                Disabled
            } else {
                Ghost
            };
            if icon_button(ui, rect(bx, top + 2., 30., 30.), icon, icon, false, k).clicked() {
                if let Some(date) = if next {
                    self.date.next_day()
                } else {
                    self.date.previous_day()
                } {
                    self.date = date;
                    self.load_clips(ui.ctx(), &c.id);
                }
            }
        }
        middle(
            ui,
            date_bar.center(),
            l.date(self.date),
            12.5,
            pal.on_surface,
        );
        if button(
            ui,
            rect(x, top + 42., width, 32.),
            "load-clips",
            "\u{e72c}",
            l.t("Muat rekaman", "Load recordings"),
            if self.work.is_some() {
                Disabled
            } else {
                Neutral
            },
        )
        .clicked()
        {
            self.load_clips(ui.ctx(), &c.id);
        }
        let list = if compact {
            rect(x + 215., top, r.width() - 215., r.height())
        } else {
            rect(x, top + 86., r.width(), r.height() - 86.)
        };
        if let Some(clips) = &self.clips {
            if clips.is_empty() {
                wrap(
                    ui,
                    list,
                    l.t(
                        "Belum ada rekaman di tanggal ini.",
                        "No recordings on this date.",
                    ),
                    12.5,
                    pal.on_surf_var,
                );
                return;
            }
            let mut choice = None;
            let mut sub = ui.new_child(egui::UiBuilder::new().max_rect(list));
            sub.set_clip_rect(list);
            egui::ScrollArea::vertical()
                .max_height(list.height())
                .show_rows(&mut sub, 38., clips.len(), |ui, rows| {
                    for i in rows {
                        let cl = &clips[i];
                        let (_, row) = ui.allocate_space(vec2(list.width() - 6., 34.));
                        let active = self.playing == Some((cl.start, cl.end));
                        let resp = button_rad(
                            ui,
                            row,
                            &format!("clip-{i}"),
                            "\u{e768}",
                            &format!("{} – {}", stamp(cl.start), stamp(cl.end)),
                            if active { Soft } else { Neutral },
                            if active { 17. } else { 11. },
                        );
                        if resp.clicked() {
                            choice = Some((cl.start, cl.end));
                        }
                    }
                });
            if let Some(tuple) = choice {
                self.stop_audio();
                self.pause = false;
                self.playing = Some(tuple);
                self.pool.reset(self.gl.as_deref());
            }
        } else {
            wrap(
                ui,
                list,
                if self.work.is_some() {
                    l.t("Membaca kartu microSD…", "Reading microSD card…")
                } else {
                    l.t(
                        "Pilih tanggal dan muat rekaman.",
                        "Select a date and load recordings.",
                    )
                },
                12.5,
                pal.on_surf_var,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, RawInput};

    // Exercise real egui clicks, with no camera session or microphone.
    #[test]
    fn click_to_talk_survives_mouse_release_and_cursor_exit() {
        let ctx = Context::default();
        st::setup(&ctx, true);
        let pos = pos2(50., 30.);
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let frame = |state: TalkButton, events| {
            let mut action = None;
            let _ = ctx.run(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        action = state.show(ui, rect(16., 16., 148., 34.), Lang::EnGb);
                    });
                },
            );
            action
        };
        use TalkButton::*;
        frame(Ready, vec![]);
        assert_eq!(
            frame(Ready, vec![Event::PointerMoved(pos), button(true)]),
            None
        );
        assert_eq!(frame(Ready, vec![button(false)]), Some(TalkAction::Connect));
        for state in [Connecting, Active] {
            assert_eq!(frame(state, vec![Event::PointerGone]), None);
            assert_eq!(frame(state, vec![]), None);
            assert_eq!(
                frame(
                    state,
                    vec![Event::PointerMoved(pos), button(true), button(false)]
                ),
                Some(TalkAction::Disconnect)
            );
        }
        frame(Unavailable, vec![]);
        assert_eq!(frame(Unavailable, vec![button(true), button(false)]), None);
    }
}
