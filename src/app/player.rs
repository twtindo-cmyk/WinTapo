use super::*;
use st::*;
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
        let pad = if r.width() > 900. { 25. } else { 16. };
        let x = r.left() + pad;
        let end = r.right() - pad;
        let w = end - x;
        let y = r.top() + 21.;
        let b = r.bottom() - pad;
        if button(ui, rect(x, y, 39., 39.), "back", "\u{e72b}", "", Neutral)
            .on_hover_text(l.t("Semua kamera", "All cameras"))
            .clicked()
        {
            self.focus(None);
            return;
        }
        clipped(
            ui,
            rect(x + 54., y - 6., w - 310., 30.),
            &self.catalog.name(c, l),
            22.,
            TXT,
        );
        let shared = if c.shared {
            l.t("   ·   Dibagikan", "   ·   Shared")
        } else {
            ""
        };
        text(
            ui,
            x + 54.,
            y + 34.,
            format!(
                "{}{shared}   ·   {}",
                c.model,
                if self.demo {
                    l.t("Demo offline", "Offline demo")
                } else if self.playing.is_some() {
                    l.t("Rekaman microSD", "microSD recording")
                } else {
                    "Tapo Cloud"
                }
            ),
            12.,
            MUTE,
        );
        if self.playing.is_none() {
            fill(ui, rect(end - 231., y, 99., 39.), 9., PANEL);
            for (i, label) in ["SD", "HD"].into_iter().enumerate() {
                let enabled = self.hd == (i == 1);
                if button(
                    ui,
                    rect(end - 228. + i as f32 * 47., y + 3., 46., 33.),
                    label,
                    "",
                    label,
                    if enabled { Soft } else { Ghost },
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
            rect(end - 231., y, 99., 39.),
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
        if button(
            ui,
            rect(end - 123., y, 37., 39.),
            "retry",
            "\u{e72c}",
            "",
            Neutral,
        )
        .on_hover_text(l.t("Hubungkan ulang", "Reconnect"))
        .clicked()
        {
            self.stop_audio();
            self.pause = false;
            self.pool.reset(self.gl.as_deref());
        }
        if button(
            ui,
            rect(end - 80., y, 37., 39.),
            "pin-focus",
            "\u{e718}",
            "",
            if self.pinned { Soft } else { Neutral },
        )
        .on_hover_text(l.t("Selalu di atas", "Always on top"))
        .clicked()
        {
            self.toggle_pin(ui.ctx());
        }
        if button(
            ui,
            rect(end - 37., y, 37., 39.),
            "full-focus",
            if self.fullscreen {
                "\u{e73f}"
            } else {
                "\u{e740}"
            },
            "",
            Neutral,
        )
        .on_hover_text(l.t("Layar penuh · F11", "Full screen · F11"))
        .clicked()
        {
            self.toggle_fullscreen(ui.ctx());
        }
        let stacked = w < 824.;
        let top = y + 66.;
        let panel_w = if self.fullscreen || stacked { 0. } else { 238. };
        let player_w = w - if panel_w > 0. { panel_w + 16. } else { 0. };
        let strip = if stacked && !self.fullscreen {
            120.
        } else {
            0.
        };
        let screen = rect(x, top, player_w, b - top - 75. - strip);
        fill(ui, screen, 12., rgb(5, 9, 11));
        border(ui, screen, 12., LINE);
        self.picture(ui, screen, c, true);
        let m = self.pool.get(&c.id).map(|j| j.read()).unwrap_or_default();
        let ready = m.fresh() && !self.pause && !self.demo;
        let can_talk = ready && self.playing.is_none();
        let cy = screen.bottom() + 15.;
        if button(
            ui,
            rect(x, cy, 42., 43.),
            "play-toggle",
            if self.pause { "\u{e768}" } else { "\u{e769}" },
            "",
            Neutral,
        )
        .on_hover_text(l.t("Jeda atau lanjutkan · Spasi", "Pause or resume · Space"))
        .clicked()
        {
            self.pause_toggle();
        }
        if button(
            ui,
            rect(x + 50., cy, 123., 43.),
            "speaker",
            if self.listen { "\u{e767}" } else { "\u{e74f}" },
            if self.listen {
                l.t("Senyapkan", "Mute")
            } else {
                l.t("Dengarkan", "Listen")
            },
            if !ready {
                Disabled
            } else if self.listen {
                Soft
            } else {
                Neutral
            },
        )
        .on_hover_text(l.t("Dengarkan audio kamera", "Listen to camera audio"))
        .clicked()
        {
            self.listen = !self.listen;
        }
        let talking = self.talk.as_ref().is_some_and(|t| t.active());
        let talk_label = if talking {
            l.t("Sedang bicara", "Talking")
        } else if self.talk.is_some() {
            l.t("Menyambung…", "Connecting…")
        } else {
            l.t("Tahan untuk bicara", "Hold to talk")
        };
        let talk_rect = rect(x + 182., cy, 187., 43.);
        let talk = button(
            ui,
            talk_rect,
            "mic",
            "\u{e720}",
            talk_label,
            if !can_talk {
                Disabled
            } else if talking {
                Danger
            } else {
                Primary
            },
        )
        .on_hover_text(l.t(
            "Tahan, tunggu indikator bicara, lalu ucapkan pesan. Lepas untuk berhenti.",
            "Hold until the button says Talking, then speak. Release to stop.",
        ));
        let pressed = can_talk
            && talk.is_pointer_button_down_on()
            && talk.hovered()
            && ui.input(|i| i.focused && i.pointer.primary_down())
            && !self.hold_blocked
            && self.layer == Layer::None;
        if !pressed {
            if self.talk.is_some() {
                self.hold_blocked = true;
            }
            self.talk = None;
        } else if self.talk.is_none() {
            if let Some(cloud) = self.account.clone() {
                self.talk = Some(Talk::begin(cloud, c.id.clone(), ui.ctx().clone()));
            }
        }
        if player_w >= 500. {
            let info = if self.demo {
                l.t("Demo tanpa audio", "Silent demo").to_string()
            } else if m.audio_error {
                l.t("Cek speaker", "Check speakers").to_string()
            } else if let Some((start, _)) = self.playing {
                format!("{} {}", l.t("Mulai", "From"), stamp(start))
            } else {
                format!("RAM  {} MiB", self.memory.resident())
            };
            right(ui, screen.right(), cy + 22., info, 12.5, MUTE);
        }
        if self.fullscreen {
            return;
        }
        let panel = if stacked {
            rect(x, b - 116., w, 116.)
        } else {
            rect(end - panel_w, top, panel_w, b - top)
        };
        fill(ui, panel, 12., PANEL);
        border(ui, panel, 12., LINE);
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
                rect(tx, ty + i as f32 * 42., pw, 37.)
            } else {
                rect(tx + i as f32 * (pw + 4.), ty, pw, 36.)
            };
            if button(
                ui,
                item,
                if i == 0 { "controls-tab" } else { "clips-tab" },
                "",
                name,
                if self.panel == mode { Soft } else { Ghost },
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
            rect(tx + 116., ty, panel.width() - 144., panel.height() - 24.)
        } else {
            rect(tx + 4., ty + 54., panel.width() - 32., panel.height() - 82.)
        };
        match self.panel {
            Panel::Controls => self.controls(ui, inner, c, stacked),
            Panel::Clips => self.recordings(ui, inner, c, stacked),
        }
    }
    fn controls(&mut self, ui: &mut Ui, r: Rect, c: &Camera, compact: bool) {
        let l = self.lang;
        let x = r.left();
        let y = r.top();
        let disabled = self.demo || self.work.is_some() || self.playing.is_some();
        let action = if disabled { Disabled } else { Neutral };
        let d = if compact {
            88.
        } else {
            (r.height() - 212.).clamp(95., 155.)
        };
        let center = if compact {
            pos2(x + 52., r.center().y)
        } else {
            pos2(r.center().x, y + 35. + d * 0.5)
        };
        if !compact {
            title(ui, x, y + 8., l.t("Arah kamera", "Pan and tilt"), 14., TXT);
        }
        if c.ptz {
            ui.painter().circle_filled(center, d * 0.51, BG);
            ui.painter()
                .circle_stroke(center, d * 0.51, egui::Stroke::new(1.0f32, LINE));
            let dim = (d * 0.275).clamp(26., 40.);
            for (icon, dx, dy) in [
                ("\u{e70e}", 0, 1),
                ("\u{e70d}", 0, -1),
                ("\u{e76b}", -1, 0),
                ("\u{e76c}", 1, 0),
            ] {
                let loc = center + vec2(dx as f32, -dy as f32) * (d * 0.32);
                if button(
                    ui,
                    Rect::from_center_size(loc, vec2(dim, dim)),
                    icon,
                    icon,
                    "",
                    if disabled { Disabled } else { Ghost },
                )
                .clicked()
                {
                    self.command(ui.ctx(), &c.id, Command::Move(dx * 10, dy * 10));
                }
            }
            ui.painter()
                .circle_filled(center, d * 0.085, if disabled { DIM } else { GREEN });
        } else {
            if compact {
                middle(ui, center, l.t("Lensa tetap", "Fixed lens"), 12., MUTE);
            } else {
                glyph(ui, center.x, center.y - 12., "\u{e714}", 25., MUTE);
                middle(
                    ui,
                    center + vec2(0., 21.),
                    l.t("Lensa tetap", "Fixed lens"),
                    13.,
                    MUTE,
                );
            }
        }
        let dy = if compact { y } else { center.y + d * 0.5 + 29. };
        let left = if compact { x + 117. } else { x };
        let width = r.right() - left;
        for (i, label) in [
            l.t("Privasi", "Privacy mode"),
            l.t("Lampu LED", "Status LED"),
        ]
        .into_iter()
        .enumerate()
        {
            let top = dy + i as f32 * if compact { 47. } else { 72. };
            let buttons = if compact { left + 103. } else { left };
            let by = if compact { top + 3. } else { top + 22. };
            let bw = (width - (buttons - left) - 6.) * 0.5;
            title(
                ui,
                left,
                top + if compact { 18. } else { 7. },
                label,
                13.5,
                TXT,
            );
            for (j, name) in [l.t("Aktifkan", "Turn on"), l.t("Matikan", "Turn off")]
                .into_iter()
                .enumerate()
            {
                let a = button(
                    ui,
                    rect(buttons + j as f32 * (bw + 6.), by, bw, 32.),
                    &format!("switch-{i}-{j}"),
                    "",
                    name,
                    action,
                );
                if a.clicked() {
                    if i == 0 {
                        self.layer = Layer::Privacy(j == 0);
                    } else {
                        self.command(ui.ctx(), &c.id, Command::Led(j == 0));
                    }
                }
            }
        }
        if !compact && r.bottom() - dy > 180. {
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
                    "Perintah dikirim lewat Tapo Cloud.",
                    "Commands are sent via Tapo Cloud.",
                )
            };
            wrap(ui, rect(left, dy + 149., width, 54.), status, 12., MUTE);
        }
    }

    fn recordings(&mut self, ui: &mut Ui, r: Rect, c: &Camera, compact: bool) {
        let l = self.lang;
        if self.demo {
            wrap(ui,r,l.t("Rekaman dari kartu microSD tersedia setelah login jika kamera mendukung dan memiliki rekaman.","Sign in to view microSD recordings on supported cameras with footage available."),13.,MUTE);
            return;
        }
        let top = r.top();
        let x = r.left();
        let width = if compact { 200. } else { r.width() };
        for (next, icon) in [(false, "\u{e76b}"), (true, "\u{e76c}")] {
            let bx = if next { x + width - 32. } else { x };
            let k = if self.work.is_some() || (next && self.date >= self.now.date()) {
                Disabled
            } else {
                Neutral
            };
            if button(ui, rect(bx, top, 32., 31.), icon, icon, "", k).clicked() {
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
            pos2(x + width * 0.5, top + 15.),
            l.date(self.date),
            13.,
            TXT,
        );
        if button(
            ui,
            rect(x, top + 40., width, 32.),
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
            rect(x, top + 91., r.width(), r.height() - 91.)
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
                    13.,
                    MUTE,
                );
                return;
            }
            let mut choice = None;
            let mut sub = ui.new_child(egui::UiBuilder::new().max_rect(list));
            sub.set_clip_rect(list);
            egui::ScrollArea::vertical()
                .max_height(list.height())
                .show_rows(&mut sub, 35., clips.len(), |ui, rows| {
                    for i in rows {
                        let cl = &clips[i];
                        let (_, row) = ui.allocate_space(vec2(list.width() - 9., 34.));
                        let active = self.playing == Some((cl.start, cl.end));
                        let resp = button(
                            ui,
                            row,
                            &format!("clip-{i}"),
                            "\u{e768}",
                            &format!("{} – {}", stamp(cl.start), stamp(cl.end)),
                            if active { Soft } else { Ghost },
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
                13.,
                MUTE,
            );
        }
    }
}
