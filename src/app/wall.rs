use super::*;
use st::*;
impl App {
    pub(super) fn sidebar(&mut self, ui: &mut Ui, r: Rect) {
        let l = self.lang;
        let x = r.left();
        let w = r.width();
        let b = r.bottom();
        let y = r.top();
        fill(ui, r, 0., SIDE);
        line(ui, r.right_top(), r.right_bottom(), LINE);
        brand(ui, x + 13., y + 21.);
        pill(
            ui,
            rect(r.right() - 63., y + 26., 52., 24.),
            if self.demo { "DEMO" } else { "CLOUD" },
            if self.demo { GOLD } else { GREEN },
            if self.demo { rgb(60, 48, 32) } else { TINT },
        );
        let active = self.catalog.selected.is_none();
        let all = rect(x + 13., y + 82., w - 26., 42.);
        let a = hit(ui, all, "all-cameras");
        if a.hovered() || active {
            fill(ui, all, 8., if active { TINT } else { LIFT });
        }
        let col = if active { GREEN } else { TXT };
        glyph(ui, all.left() + 22., all.center().y, "\u{e8a9}", 16., col);
        title(
            ui,
            all.left() + 43.,
            all.center().y,
            l.t("Semua kamera", "All cameras"),
            14.,
            col,
        );
        right(
            ui,
            all.right() - 15.,
            all.center().y,
            self.catalog.cameras.len(),
            14.,
            col,
        );
        if a.clicked() {
            self.catalog.query.clear();
            self.catalog.apply_filter(self.size);
            self.focus(None);
        }
        let feed = rect(x + 13., y + 129., w - 26., 40.);
        let a = hit(ui, feed, "notifications");
        if a.hovered() {
            fill(ui, feed, 8., LIFT);
        }
        glyph(
            ui,
            feed.left() + 22.,
            feed.center().y,
            "\u{e7f4}",
            16.,
            MUTE,
        );
        title(
            ui,
            feed.left() + 43.,
            feed.center().y,
            l.t("Aktivitas", "Activity"),
            14.,
            MUTE,
        );
        if a.clicked() {
            self.layer = Layer::Events;
            self.reload_events(ui.ctx());
        }
        line(
            ui,
            pos2(x + 19., y + 181.),
            pos2(r.right() - 19., y + 181.),
            LINE,
        );
        title(
            ui,
            x + 20.,
            y + 205.,
            l.t("DAFTAR KAMERA", "CAMERAS"),
            11.5,
            DIM,
        );
        if button(
            ui,
            rect(r.right() - 45., y + 190., 29., 29.),
            "add-camera",
            "\u{e710}",
            "",
            Ghost,
        )
        .on_hover_text(l.t("Tambah kamera", "Add camera"))
        .clicked()
        {
            self.layer = Layer::Add;
        }
        let search = rect(x + 16., y + 224., w - 32., 36.);
        if entry(
            ui,
            search,
            "search",
            &mut self.catalog.query,
            l.t("Cari nama atau model", "Search name or model"),
            false,
            "\u{e721}",
        )
        .changed()
        {
            self.catalog.page = 0;
            self.catalog.apply_filter(self.size);
        }
        let list = rect(x + 10., y + 273., w - 20., b - y - 403.);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list));
        child.set_clip_rect(list);
        child.spacing_mut().item_spacing.y = 0.;
        let mut pick = None;
        let indices = &self.catalog.filtered;
        if indices.is_empty() {
            text(
                ui,
                list.left() + 12.,
                list.top() + 20.,
                l.t("Tidak ada hasil", "No results"),
                13.,
                MUTE,
            );
        }
        egui::ScrollArea::vertical()
            .id_salt("cameras")
            .auto_shrink([false, false])
            .max_height(list.height())
            .show_rows(&mut child, 50., indices.len(), |ui, rows| {
                for idx in rows {
                    let c = &self.catalog.cameras[indices[idx]];
                    let (_, r) = ui.allocate_space(vec2(list.width() - 3., 50.));
                    let area = r.shrink2(vec2(2., 2.));
                    let focus = self.catalog.selected.as_ref() == Some(&c.id);
                    let a = hit(ui, area, ("camera", idx));
                    let playing = self.pool.get(&c.id).is_some_and(|job| job.read().fresh());
                    let highlight = if focus { GREEN } else { TXT };
                    if focus || a.hovered() {
                        fill(ui, area, 8., if focus { TINT } else { LIFT });
                    }
                    let ix = area.left() + 22.;
                    let cy = area.center().y;
                    glyph(
                        ui,
                        ix,
                        cy,
                        "\u{e714}",
                        16.,
                        if focus { GREEN } else { MUTE },
                    );
                    let label = rect(ix + 19., cy - 19., area.width() - 74., 21.);
                    clipped(ui, label, &self.catalog.name(c, l), 13.5, highlight);
                    text(ui, ix + 19., cy + 10., &c.model, 11.5, DIM);
                    let color = if playing {
                        GREEN
                    } else if c.online == Some(true) {
                        rgb(91, 123, 123)
                    } else {
                        DIM
                    };
                    if playing || c.online == Some(true) {
                        dot(ui, area.right() - 15., cy, color);
                    } else {
                        ui.painter().circle_stroke(
                            pos2(area.right() - 15., cy),
                            3.,
                            egui::Stroke::new(1.0f32, color),
                        );
                    }
                    if a.on_hover_text(self.catalog.name(c, l).as_ref()).clicked() {
                        pick = Some(c.id.clone());
                    }
                }
            });
        if let Some(id) = pick {
            self.focus(Some(id));
        }
        if button(
            ui,
            rect(x + 16., b - 122., w - 32., 36.),
            "new-cam",
            "\u{e710}",
            l.t("Tambah kamera", "Add camera"),
            Neutral,
        )
        .clicked()
        {
            self.layer = Layer::Add;
        }
        line(
            ui,
            pos2(x + 18., b - 70.),
            pos2(r.right() - 18., b - 70.),
            LINE,
        );
        let config = rect(x + 14., b - 56., w - 73., 40.);
        let a = hit(ui, config, "config");
        if a.hovered() {
            fill(ui, config, 7., LIFT);
        }
        glyph(ui, x + 34., b - 36., "\u{e713}", 17., MUTE);
        title(
            ui,
            x + 55.,
            b - 36.,
            l.t("Pengaturan", "Settings"),
            14.,
            MUTE,
        );
        if a.on_hover_text(l.t(
            "Bahasa dan pengaturan  ·  Ctrl+L",
            "Language and settings  ·  Ctrl+L",
        ))
        .clicked()
        {
            self.layer = Layer::Options;
        }
        if button(
            ui,
            rect(r.right() - 54., b - 55., 38., 38.),
            "sign-out",
            "\u{e8ac}",
            "",
            Ghost,
        )
        .on_hover_text(if self.demo {
            l.t("Keluar demo", "Exit demo")
        } else {
            l.t("Keluar dari akun", "Sign out")
        })
        .clicked()
        {
            if self.demo {
                self.logout(ui.ctx());
            } else {
                self.layer = Layer::SignOut;
            }
        }
    }

    pub(super) fn wall(&mut self, ui: &mut Ui, r: Rect) {
        let l = self.lang;
        let margin = if r.width() < 815. { 18. } else { 27. };
        let x = r.left() + margin;
        let end = r.right() - margin;
        let w = end - x;
        let t = r.top() + 21.;
        let b = r.bottom();
        let compact = w < 725.;
        let playing = self.pool.live.iter().filter(|j| j.read().fresh()).count();
        title(ui, x, t + 13., l.t("Pantauan", "Overview"), 26., TXT);
        let small = if self.demo {
            l.t("Demo offline", "Offline demo")
        } else {
            "Tapo Cloud"
        };
        if !compact {
            pill(
                ui,
                rect(x + 140., t + 3., 108., 24.),
                small,
                if self.demo { GOLD } else { GREEN },
                if self.demo { rgb(63, 49, 31) } else { TINT },
            );
        }
        let dots = if self.pause { GOLD } else { GREEN };
        dot(ui, x + 4., t + 44., dots);
        let info = if self.pause {
            l.t("Video dijeda", "Video paused").to_string()
        } else if self.work.is_some() {
            l.msg(self.busy_note).into()
        } else if self.demo {
            match l {
                Lang::Id => format!("{playing} video contoh  ·  Demo offline"),
                Lang::EnGb if playing == 1 => "1 sample video  ·  Offline demo".into(),
                Lang::EnGb => format!("{playing} sample videos  ·  Offline demo"),
            }
        } else {
            match l {
                Lang::Id => format!(
                    "{playing} aktif  ·  {} kamera di akun",
                    self.catalog.cameras.len()
                ),
                Lang::EnGb => format!(
                    "{playing} active  ·  {} on this account",
                    l.cameras(self.catalog.cameras.len())
                ),
            }
        };
        text(ui, x + 16., t + 43., info, 13., MUTE);
        if !compact {
            right(ui, end - 197., t + 13., hms(self.now), 17., TXT);
            right(ui, end - 197., t + 38., l.date(self.now.date()), 12., DIM);
        }
        let k = if self.work.is_some() {
            Disabled
        } else {
            Neutral
        };
        if button(
            ui,
            rect(end - 176., t + 8., 89., 36.),
            "refresh",
            "\u{e72c}",
            l.t("Sinkron", "Sync"),
            k,
        )
        .on_hover_text(l.t(
            "Ambil daftar terbaru dari Tapo",
            "Refresh the camera list from Tapo",
        ))
        .clicked()
        {
            self.refresh(ui.ctx());
        }
        if button(
            ui,
            rect(end - 79., t + 8., 36., 36.),
            "pin",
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
            rect(end - 36., t + 8., 36., 36.),
            "fullwall",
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

        let toolbar = t + 74.;
        let group = rect(x, toolbar, 212., 36.);
        fill(ui, group, 9., PANEL);
        for (n, (size, label)) in [(1, "1×1"), (4, "2×2"), (6, "3×2"), (9, "3×3")]
            .into_iter()
            .enumerate()
        {
            let k = if size == self.size { Soft } else { Ghost };
            if button(
                ui,
                rect(x + 3. + n as f32 * 52., toolbar + 3., 50., 30.),
                label,
                "",
                label,
                k,
            )
            .on_hover_text(match l {
                Lang::Id => format!("Maksimal {size} video aktif"),
                Lang::EnGb if size == 1 => "One active video".into(),
                Lang::EnGb => format!("Up to {size} active videos"),
            })
            .clicked()
            {
                self.set_size(size);
            }
        }
        if w > 580. {
            text(
                ui,
                x + 229.,
                toolbar + 18.,
                match self.kit.as_ref().map_or(0, |k| k.hd_samples()) {
                    1 => "1 HD  +  4 SD",
                    5 => "5 HD",
                    _ => l.t("SD  ·  Hemat RAM", "SD  ·  Low memory"),
                },
                13.,
                MUTE,
            );
        }
        if button(
            ui,
            rect(end - 112., toolbar, 112., 36.),
            "pause-grid",
            if self.pause { "\u{e768}" } else { "\u{e769}" },
            if self.pause {
                l.t("Lanjutkan", "Resume")
            } else {
                l.t("Jeda video", "Pause video")
            },
            Neutral,
        )
        .clicked()
        {
            self.pause_toggle();
        }
        let region = rect(x, toolbar + 52., w, b - toolbar - 115.);
        let visible = self.catalog.visible(self.size);
        if visible.is_empty() {
            middle(
                ui,
                region.center(),
                if self.catalog.cameras.is_empty() {
                    l.t(
                        "Belum ada kamera di akun ini.",
                        "This account has no cameras yet.",
                    )
                } else {
                    l.t("Tidak ada kamera yang cocok.", "No matching cameras.")
                },
                20.,
                MUTE,
            );
            if button(
                ui,
                Rect::from_center_size(region.center() + vec2(0., 55.), vec2(176., 39.)),
                "empty",
                "",
                l.t("Tampilkan semua", "Show all"),
                Soft,
            )
            .clicked()
            {
                self.catalog.query.clear();
                self.catalog.apply_filter(self.size);
                if self.catalog.cameras.is_empty() {
                    self.layer = Layer::Add;
                }
            }
        } else {
            let count = visible.len();
            let (cols, rows) = match count {
                1 => (1, 1),
                2 => (2, 1),
                3 | 4 => (2, 2),
                5 | 6 => (3, 2),
                _ => (3, 3),
            };
            let gap = if count > 6 { 10. } else { 15. };
            let foot = if count > 6 || region.height() < 400. {
                36.
            } else {
                48.
            };
            let hmax = (region.height() - (rows - 1) as f32 * gap) / rows as f32;
            let wmax = (region.width() - (cols - 1) as f32 * gap) / cols as f32;
            let tw = wmax.min((hmax - foot) * 16. / 9. * 1.20).max(100.);
            let th = (tw * 9. / 16. + foot).min(hmax);
            let left = region.center().x - (tw * cols as f32 + (cols - 1) as f32 * gap) * 0.5;
            let top = region.top()
                + (region.height() - th * rows as f32 - gap * (rows - 1) as f32).max(0.) * 0.28;
            let mut choose = None;
            for (n, &i) in visible.iter().enumerate() {
                let c = &self.catalog.cameras[i];
                let tile = rect(
                    left + (n % cols) as f32 * (tw + gap),
                    top + (n / cols) as f32 * (th + gap),
                    tw,
                    th,
                );
                let video = rect(tile.left(), tile.top(), tw, th - foot);
                let a = hit(ui, tile, ("tile", &c.id));
                fill(ui, tile, 10., PANEL);
                fill(ui, video, 9., rgb(6, 10, 13));
                self.picture(ui, video, c, false);
                let mid = tile.bottom() - foot * 0.5;
                let active = self.pool.get(&c.id).is_some_and(|j| j.read().fresh());
                dot(ui, tile.left() + 15., mid, if active { GREEN } else { DIM });
                clipped(
                    ui,
                    rect(
                        tile.left() + 27.,
                        mid - 12.,
                        tw - if tw > 230. { 118. } else { 60. },
                        24.,
                    ),
                    &self.catalog.name(c, l),
                    14.,
                    TXT,
                );
                if tw > 230. {
                    right(ui, tile.right() - 34., mid, &c.model, 12., MUTE);
                }
                glyph(ui, tile.right() - 16., mid, "\u{e76c}", 11., DIM);
                border(ui, tile, 10., if a.hovered() { GREEN } else { LINE });
                if a.clicked() {
                    choose = Some(c.id.clone());
                }
            }
            if let Some(id) = choose {
                self.focus(Some(id));
            }
        }
        let page = self.catalog.page;
        let pages = self.catalog.pages(self.size);
        let mid = b - 33.;
        if button(
            ui,
            rect(x, mid - 16., 32., 32.),
            "previous",
            "\u{e76b}",
            "",
            if page > 0 { Neutral } else { Disabled },
        )
        .clicked()
        {
            self.change_page(false);
        }
        middle(
            ui,
            pos2(x + 96., mid),
            format!("{}  /  {}", page + 1, pages),
            14.,
            TXT,
        );
        if button(
            ui,
            rect(x + 160., mid - 16., 32., 32.),
            "next",
            "\u{e76c}",
            "",
            if page + 1 < pages { Neutral } else { Disabled },
        )
        .clicked()
        {
            self.change_page(true);
        }
        if w > 630. {
            text(
                ui,
                x + 209.,
                mid,
                l.t("Klik kamera untuk fokus", "Select a camera to focus"),
                12.5,
                DIM,
            );
        }
        let memory = format!("RAM  {} MiB", self.memory.resident());
        right(ui, end, mid, memory, 13., MUTE);
    }

    pub(super) fn picture(&self, ui: &Ui, r: Rect, c: &Camera, focus: bool) {
        let l = self.lang;
        let job = self.pool.get(&c.id);
        let m = job.map(|j| j.read()).unwrap_or_default();
        if !self.pause
            && !self.minimized
            && m.fresh()
            && job.is_some_and(|j| j.source.playback == self.playing)
        {
            let ratio = m.dims.0 as f32 / m.dims.1.max(1) as f32;
            let pic = fit(r, ratio);
            if let Some(job) = job {
                job.paint(ui, pic);
            }
            let badge = if self.demo {
                "DEMO"
            } else if self.playing.is_some() {
                l.t("REKAMAN", "RECORDING")
            } else {
                "LIVE"
            };
            let w = if self.playing.is_some() { 99. } else { 63. };
            let br = rect(pic.left() + 10., pic.top() + 10., w, 23.);
            fill(ui, br, 6., Color32::from_black_alpha(182));
            dot(
                ui,
                br.left() + 11.,
                br.center().y,
                if self.demo { GOLD } else { GREEN },
            );
            title(ui, br.left() + 21., br.center().y, badge, 11., TXT);
            if pic.width() > 245. || focus {
                let mut q = format!("{}p", m.dims.1);
                let mut width = 54.;
                if let Some(rate) = m
                    .fps()
                    .filter(|_| !self.demo && self.playing.is_none() && pic.width() >= 230.)
                {
                    let number = format!("{rate:.1}");
                    let number = if l == Lang::Id {
                        number.replace('.', ",")
                    } else {
                        number
                    };
                    q.push_str(&format!("  ·  {number} fps"));
                    width = 116.;
                }
                let boxr = rect(pic.right() - width - 10., pic.top() + 10., width, 23.);
                fill(ui, boxr, 6., Color32::from_black_alpha(172));
                middle(ui, boxr.center(), q, 11., TXT);
            }
        } else {
            let (msg, icon, col) = if self.pause {
                (l.t("Dijeda", "Paused").to_owned(), "\u{e769}", MUTE)
            } else if job.is_none() && !focus && c.online == Some(false) {
                (
                    l.t("Offline · Klik untuk coba", "Offline · Click to try")
                        .to_owned(),
                    "\u{e7ba}",
                    GOLD,
                )
            } else {
                match m.phase {
                    Phase::Retry(n) => (
                        match l {
                            Lang::Id => format!("Coba lagi dalam {n} dtk"),
                            Lang::EnGb => format!("Retrying in {n}s"),
                        },
                        "\u{e72c}",
                        GOLD,
                    ),
                    Phase::Error(e) => (l.msg(e).into(), "\u{e783}", GOLD),
                    Phase::Ended => (
                        l.t("Rekaman selesai", "Recording ended").into(),
                        "\u{e73e}",
                        GREEN,
                    ),
                    Phase::Playing => (
                        l.t("Tayangan terhenti", "Video stalled").into(),
                        "\u{e7ba}",
                        GOLD,
                    ),
                    _ => (l.t("Menghubungkan…", "Connecting…").into(), "\u{e774}", DIM),
                }
            };
            if r.height() > 88. {
                glyph(ui, r.center().x, r.center().y - 15., icon, 22., col);
            }
            middle(
                ui,
                r.center() + vec2(0., if r.height() > 88. { 15. } else { 0. }),
                msg,
                if r.width() < 230. { 11. } else { 13. },
                col,
            );
        }
    }
}
