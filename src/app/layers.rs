use super::*;
use st::*;
impl App {
    pub(super) fn reload_events(&mut self, ctx: &Context) {
        if let Some(c) = self.account.clone() {
            self.send(
                ctx,
                Action::History(c),
                Msg("Mengambil aktivitas", "Loading activity"),
            );
        }
    }
    pub(super) fn overlay(&mut self, ui: &mut Ui, screen: Rect) {
        let l = self.lang;
        let pal = p(ui);
        fill(ui, screen, 0., Color32::from_black_alpha(160));
        let layer = self.layer;
        let (title_text, h) = match layer {
            Layer::None => return,
            Layer::Manage => (l.t("Kelola kamera", "Manage cameras"), 500.),
            Layer::Options => (l.t("Pengaturan", "Settings"), 534.),
            Layer::Add => (
                l.t("Tambah kamera", "Add camera"),
                if self.demo { 270. } else { 360. },
            ),
            Layer::Events => (l.t("Aktivitas kamera", "Camera activity"), 468.),
            Layer::SignOut => (l.t("Keluar dari WinTapo?", "Sign out of WinTapo?"), 230.),
            Layer::Privacy(on) => (
                if on {
                    l.t("Aktifkan privasi?", "Turn on privacy mode?")
                } else {
                    l.t("Matikan privasi?", "Turn off privacy mode?")
                },
                238.,
            ),
        };
        let card = Rect::from_center_size(
            screen.center(),
            vec2(
                if matches!(layer, Layer::Manage | Layer::Options) {
                    526.
                } else {
                    488.
                },
                h,
            ),
        );
        let x = card.left() + 26.;
        let y = card.top() + 26.;
        let w = card.width() - 52.;
        let b = card.bottom() - 24.;
        fill(ui, card, 26., pal.surf_low);
        border(ui, card, 26., pal.outline_var);
        title(ui, x, y + 10., title_text, 21., pal.on_surface);
        if icon_button(
            ui,
            rect(card.right() - 54., card.top() + 18., 34., 34.),
            "close",
            "\u{e711}",
            false,
            Neutral,
        )
        .clicked()
        {
            self.layer = Layer::None;
            return;
        }
        match layer {
            Layer::Manage => {
                let message = if self.demo {
                    l.t(
                        "Perubahan hanya berlaku selama demo ini.",
                        "Changes last only for this demo.",
                    )
                } else {
                    l.t(
                        "Hanya mengubah tampilan WinTapo di profil Windows ini. Kamera tetap terdaftar di Tapo dan terus merekam.",
                        "Only changes the view in this Windows profile. Cameras stay on your Tapo account and continue recording.",
                    )
                };
                wrap(ui, rect(x, y + 38., w, 44.), message, 12.5, pal.on_surf_var);
                let list = rect(x, y + 88., w, 304.);
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list));
                child.set_clip_rect(list);
                child.spacing_mut().item_spacing.y = 6.;
                let mut change = None;
                egui::ScrollArea::vertical()
                    .id_salt("manage-visibility")
                    .auto_shrink([false, false])
                    .max_height(list.height())
                    .show_rows(&mut child, 56., self.catalog.cameras.len(), |ui, rows| {
                        for i in rows {
                            let c = &self.catalog.cameras[i];
                            let hidden = self.catalog.is_hidden(&c.id);
                            let (_, row) = ui.allocate_space(vec2(w - 6., 50.));
                            fill(ui, row, 14., pal.surf_med);
                            let mid = row.center().y;
                            let av =
                                Rect::from_center_size(pos2(row.left() + 24., mid), vec2(32., 32.));
                            fill(
                                ui,
                                av,
                                10.,
                                if hidden {
                                    pal.surf_highest
                                } else {
                                    pal.primary_cont
                                },
                            );
                            glyph(
                                ui,
                                av.center().x,
                                av.center().y,
                                if hidden { "\u{ed1a}" } else { "\u{e714}" },
                                15.,
                                if hidden {
                                    pal.on_surf_var
                                } else {
                                    pal.on_primary_cont
                                },
                            );
                            clipped(
                                ui,
                                rect(row.left() + 48., mid - 18., w - 122., 20.),
                                self.catalog.name(c, l).as_ref(),
                                13.5,
                                if hidden {
                                    pal.on_surf_var
                                } else {
                                    pal.on_surface
                                },
                            );
                            let status = if hidden {
                                l.t("Tersembunyi di laptop ini", "Hidden on this laptop")
                            } else if c.shared {
                                l.t("Dibagikan · Ditampilkan", "Shared · Shown")
                            } else if c.online == Some(false) {
                                "Offline"
                            } else {
                                l.t("Ditampilkan", "Shown")
                            };
                            camera_details(
                                ui,
                                rect(row.left() + 48., mid + 2., row.width() - 114., 16.),
                                l,
                                c,
                                status,
                                11.,
                                pal.on_surf_var,
                            );
                            let sw_r = rect(row.right() - 56., mid - 12., 42., 24.);
                            if m3_switch(ui, sw_r, ("visibility", &c.id), !hidden, true).clicked() {
                                change = Some((c.id.clone(), !hidden));
                            }
                        }
                    });
                if let Some((id, hide)) = change {
                    self.set_hidden(&id, hide);
                }
                let shown = self.catalog.shown;
                let hidden = self.catalog.cameras.len() - shown;
                let summary = match l {
                    Lang::Id => format!("{shown} ditampilkan  ·  {hidden} tersembunyi"),
                    Lang::EnGb => format!("{shown} shown  ·  {hidden} hidden"),
                };
                text(ui, x, b - 18., summary, 12.5, pal.on_surf_var);
                if button(
                    ui,
                    rect(x + w - 98., b - 36., 98., 36.),
                    "manage-done",
                    "",
                    l.t("Selesai", "Done"),
                    Soft,
                )
                .clicked()
                {
                    self.layer = Layer::None;
                }
            }
            Layer::Add if self.demo => {
                wrap(ui,rect(x,y+56.,w,68.),l.t("Tambahkan kamera contoh untuk mencoba halaman baru. Demo tidak menghubungi Tapo atau mengubah perangkat.","Add a sample camera to try another page. The demo does not contact Tapo or change any devices."),13.5,pal.on_surf_var);
                text(
                    ui,
                    x,
                    y + 146.,
                    format!(
                        "{} {}",
                        l.cameras(self.catalog.cameras.len()),
                        l.t("dalam demo", "in the demo")
                    ),
                    13.5,
                    pal.on_surface,
                );
                if button(
                    ui,
                    rect(x, b - 40., w, 40.),
                    "add-demo",
                    "\u{e710}",
                    l.t("Tambah satu kamera demo", "Add a demo camera"),
                    Primary,
                )
                .clicked()
                {
                    let n = self.catalog.cameras.len() + 1;
                    self.catalog.query.clear();
                    self.apply_list(demo_cameras(n));
                    self.focus(Some(format!("demo-{}", n - 1)));
                    self.layer = Layer::None;
                    self.note(Msg("Kamera contoh ditambahkan.", "Demo camera added."));
                }
            }
            Layer::Add => {
                for (i,t) in [
                    l.t("Pasang kamera baru dan hubungkan ke Wi-Fi rumah lewat aplikasi Tapo resmi.","Set up your new camera and connect it to your home Wi-Fi using the official Tapo app."),
                    l.t("Daftarkan kamera ke TP-Link ID yang sama dengan yang dipakai di WinTapo.","Register the camera with the TP-Link ID you use in WinTapo."),
                    l.t("Pilih Sinkron sekarang. Setelah terdaftar, kamera bisa dipantau dari laptop tanpa ponsel aktif.","Select Sync now. Once registered, cameras can be viewed on your laptop with your phone switched off."),
                ].into_iter().enumerate(){
                    let yy=y+60.+i as f32*64.;
                    pill(ui,rect(x,yy,27.,27.),&(i+1).to_string(),pal.on_primary_cont,pal.primary_cont);
                    wrap(ui,rect(x+42.,yy,w-44.,52.),t,13.5,pal.on_surface);
                }
                if button(
                    ui,
                    rect(x, b - 40., w, 40.),
                    "sync-new",
                    "\u{e72c}",
                    l.t("Sinkron sekarang", "Sync now"),
                    if self.work.is_some() {
                        Disabled
                    } else {
                        Primary
                    },
                )
                .clicked()
                {
                    self.show_all();
                    self.focus(None);
                    self.refresh(ui.ctx());
                }
            }
            Layer::Options => {
                let mut ry = y + 48.;
                // Language row
                let r_lang = rect(x, ry, w, 58.);
                fill(ui, r_lang, 14., pal.surf_med);
                title(
                    ui,
                    r_lang.left() + 14.,
                    r_lang.center().y - 8.,
                    l.t("Bahasa", "Language"),
                    13.5,
                    pal.on_surface,
                );
                text(
                    ui,
                    r_lang.left() + 14.,
                    r_lang.center().y + 10.,
                    "Ctrl+L",
                    11.,
                    pal.on_surf_var,
                );
                self.language_switch(
                    ui,
                    rect(r_lang.right() - 266., r_lang.center().y - 17., 254., 34.),
                );
                ry += 66.;

                // Theme row: System / Dark / Light
                let r_theme = rect(x, ry, w, 58.);
                fill(ui, r_theme, 14., pal.surf_med);
                title(
                    ui,
                    r_theme.left() + 14.,
                    r_theme.center().y - 8.,
                    l.t("Tema", "Theme"),
                    13.5,
                    pal.on_surface,
                );
                text(
                    ui,
                    r_theme.left() + 14.,
                    r_theme.center().y + 10.,
                    l.t(
                        "Sistem mengikuti tema Windows",
                        "System follows Windows theme",
                    ),
                    11.,
                    pal.on_surf_var,
                );
                let mut next_theme = None;
                for (i, (mode, name)) in [
                    (ThemeMode::System, l.t("Sistem", "System")),
                    (ThemeMode::Dark, l.t("Gelap", "Dark")),
                    (ThemeMode::Light, l.t("Terang", "Light")),
                ]
                .into_iter()
                .enumerate()
                {
                    if connected_button(
                        ui,
                        rect(
                            r_theme.right() - 216. + i as f32 * 69.,
                            r_theme.center().y - 17.,
                            67.,
                            34.,
                        ),
                        name,
                        name,
                        i,
                        3,
                        self.theme_mode == mode,
                    )
                    .clicked()
                    {
                        next_theme = Some(mode);
                    }
                }
                if let Some(mode) = next_theme {
                    self.set_theme_mode(ui.ctx(), mode);
                }
                ry += 66.;

                // Remember paused cameras row
                let r_rem = rect(x, ry, w, 56.);
                fill(ui, r_rem, 14., pal.surf_med);
                title(
                    ui,
                    r_rem.left() + 14.,
                    r_rem.center().y - 8.,
                    l.t("Ingat kamera dijeda", "Remember paused cameras"),
                    13.5,
                    pal.on_surface,
                );
                text(
                    ui,
                    r_rem.left() + 14.,
                    r_rem.center().y + 10.,
                    l.t(
                        "Simpan status jeda saat dibuka ulang",
                        "Keep pause state on next restart",
                    ),
                    11.,
                    pal.on_surf_var,
                );
                if m3_switch(
                    ui,
                    rect(r_rem.right() - 56., r_rem.center().y - 12., 42., 24.),
                    "rem-paused",
                    self.remember_paused,
                    true,
                )
                .clicked()
                {
                    self.set_remember_paused(!self.remember_paused);
                }
                ry += 64.;

                // HD focus switch
                let r_hd = rect(x, ry, w, 54.);
                fill(ui, r_hd, 14., pal.surf_med);
                title(
                    ui,
                    r_hd.left() + 14.,
                    r_hd.center().y - 8.,
                    l.t(
                        "Minta HD saat fokus satu kamera",
                        "Request HD on single camera",
                    ),
                    13.,
                    pal.on_surface,
                );
                text(
                    ui,
                    r_hd.left() + 14.,
                    r_hd.center().y + 10.,
                    l.t(
                        "Grid meminta SD. Resolusi bergantung pada kamera.",
                        "Grid requests SD. Resolution varies by camera.",
                    ),
                    11.,
                    pal.on_surf_var,
                );
                if m3_switch(
                    ui,
                    rect(r_hd.right() - 56., r_hd.center().y - 12., 42., 24.),
                    "hd-check",
                    self.hd,
                    true,
                )
                .clicked()
                {
                    self.hd = !self.hd;
                }
                ry += 62.;

                let r_sync = rect(x, ry, w, 54.);
                fill(ui, r_sync, 14., pal.surf_med);
                title(
                    ui,
                    r_sync.left() + 14.,
                    r_sync.center().y - 8.,
                    l.t("Daftar kamera", "Camera list"),
                    13.5,
                    pal.on_surface,
                );
                text(
                    ui,
                    r_sync.left() + 14.,
                    r_sync.center().y + 10.,
                    l.t(
                        "Perbarui setelah menambah kamera",
                        "Refresh after adding a camera",
                    ),
                    11.,
                    pal.on_surf_var,
                );
                let busy = self.work.is_some();
                if button(
                    ui,
                    rect(r_sync.right() - 144., r_sync.center().y - 17., 132., 34.),
                    "refresh-cameras",
                    "\u{e72c}",
                    if busy {
                        l.t("Tunggu…", "Please wait…")
                    } else {
                        l.t("Perbarui", "Refresh")
                    },
                    if busy { Disabled } else { Soft },
                )
                .clicked()
                    && !busy
                {
                    self.refresh(ui.ctx());
                }
                ry += 64.;

                let msg = if self.demo {
                    l.t(
                        "Demo offline memakai video sintetis lokal. Screenshot/rekaman disimpan ke Desktop.",
                        "Offline demo uses synthetic footage. Captures save to Desktop.",
                    )
                } else {
                    l.t(
                        "Sesi disimpan di Windows Credential Manager. Urutan, sembunyi & jeda hanya menyimpan hash SHA-256.",
                        "Session stored in Windows Credential Manager. Order, hidden & pause lists store SHA-256 digests only.",
                    )
                };
                if let Some((status, _)) = self.current_notice() {
                    let banner = rect(x, ry, w, 56.);
                    fill(ui, banner, 14., pal.primary_cont);
                    let layout =
                        ui.painter()
                            .layout(status, normal(12.5), pal.on_primary_cont, w - 28.);
                    let start = pos2(x + 14., banner.center().y - layout.size().y * 0.5);
                    ui.painter()
                        .with_clip_rect(banner)
                        .galley(start, layout, pal.on_primary_cont);
                } else {
                    wrap(
                        ui,
                        rect(x + 2., ry, w - 4., 40.),
                        msg,
                        11.5,
                        pal.on_surf_var,
                    );
                }

                text(
                    ui,
                    x,
                    b - 18.,
                    concat!("WinTapo ", env!("CARGO_PKG_VERSION"), "  \u{b7}  ganTech"),
                    11.5,
                    pal.on_surf_var,
                );
                if button(
                    ui,
                    rect(x + w - 98., b - 36., 98., 36.),
                    "done",
                    "",
                    l.t("Selesai", "Done"),
                    Soft,
                )
                .clicked()
                {
                    self.layer = Layer::None;
                }
            }
            Layer::Events => {
                text(
                    ui,
                    x,
                    y + 46.,
                    l.t(
                        "24 jam terakhir  ·  hingga 500 notifikasi (kamera tersembunyi dilewati)",
                        "Last 24 hours  ·  up to 500 notifications (hidden cameras excluded)",
                    ),
                    12.,
                    pal.on_surf_var,
                );
                let area = rect(x, y + 72., w, 280.);
                if self.demo {
                    wrap(ui,area,l.t("Riwayat aktivitas hanya tersedia saat terhubung ke akun Tapo. Demo tidak membuat notifikasi palsu.","Sign in to view your camera activity. The demo does not generate notifications."),13.5,pal.on_surf_var);
                } else if let Some(history) = &self.alerts {
                    let history: Vec<_> =
                        history
                            .iter()
                            .filter(|event| {
                                if !event.device_id.is_empty() {
                                    return !self.catalog.is_hidden(&event.device_id);
                                }
                                !self.catalog.cameras.iter().any(|c| {
                                    c.name == event.device && self.catalog.is_hidden(&c.id)
                                })
                            })
                            .collect();
                    if history.is_empty() {
                        wrap(
                            ui,
                            area,
                            l.t(
                                "Belum ada aktivitas yang diterima.",
                                "No activity received yet.",
                            ),
                            13.5,
                            pal.on_surf_var,
                        );
                    }
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
                    child.set_clip_rect(area);
                    egui::ScrollArea::vertical()
                        .max_height(area.height())
                        .show_rows(&mut child, 62., history.len(), |ui, range| {
                            for n in range {
                                let e = &history[n];
                                let (_, row) = ui.allocate_space(vec2(w - 6., 56.));
                                fill(ui, row, 14., pal.surf_med);
                                let (icon, tint, fg) = match e.kind.as_str() {
                                    "PersonDetected" | "PersonEnhanced" => {
                                        ("\u{e77b}", pal.primary_cont, pal.on_primary_cont)
                                    }
                                    "Motion" => ("\u{e945}", pal.tert_cont, pal.on_tert_cont),
                                    "Audio" | "BabyCry" => {
                                        ("\u{e767}", pal.surf_highest, pal.on_surf_var)
                                    }
                                    _ => ("\u{e7f4}", pal.surf_highest, pal.on_surf_var),
                                };
                                let av = Rect::from_center_size(
                                    pos2(row.left() + 24., row.center().y),
                                    vec2(32., 32.),
                                );
                                fill(ui, av, 10., tint);
                                glyph(ui, av.center().x, av.center().y, icon, 14.5, fg);
                                let kind = match e.kind.as_str() {
                                    "PersonDetected" | "PersonEnhanced" => {
                                        l.t("Orang terdeteksi", "Person detected")
                                    }
                                    "Motion" => l.t("Gerakan terdeteksi", "Motion detected"),
                                    "Audio" => l.t("Suara terdeteksi", "Sound detected"),
                                    "BabyCry" => l.t("Tangisan bayi", "Baby crying"),
                                    "tapoCameraAreaIntrusionDetection" => {
                                        l.t("Area dimasuki", "Area intrusion")
                                    }
                                    "tapoCameraLinecrossingDetection" => {
                                        l.t("Garis terlewati", "Line crossed")
                                    }
                                    "tapoCameraCameraTampering" => {
                                        l.t("Gangguan kamera", "Camera tampering")
                                    }
                                    "tapoCameraSDNeedInitialization" => {
                                        l.t("Siapkan kartu microSD", "Set up microSD card")
                                    }
                                    "tapoCameraSDInsufficientStorage" => {
                                        l.t("Kartu microSD penuh", "microSD card full")
                                    }
                                    "tapoNewFirmware" => {
                                        l.t("Pembaruan firmware", "Firmware update")
                                    }
                                    _ => e.kind.as_str(),
                                };
                                clipped(
                                    ui,
                                    rect(row.left() + 48., row.top() + 8., w - 134., 20.),
                                    &format!("{} · {kind}", e.device),
                                    13.,
                                    pal.on_surface,
                                );
                                right(
                                    ui,
                                    row.right() - 12.,
                                    row.top() + 18.,
                                    stamp(e.time_ms / 1000),
                                    11.5,
                                    pal.on_surf_var,
                                );
                                clipped(
                                    ui,
                                    rect(row.left() + 48., row.top() + 29., w - 64., 20.),
                                    &e.text,
                                    11.5,
                                    pal.on_surf_var,
                                );
                            }
                        });
                } else {
                    wrap(
                        ui,
                        area,
                        if self.work.is_some() {
                            l.t("Memuat aktivitas…", "Loading activity…")
                        } else {
                            l.t(
                                "Klik Muat ulang untuk mencoba lagi.",
                                "Select Reload to try again.",
                            )
                        },
                        13.5,
                        pal.on_surf_var,
                    );
                }
                if !self.demo
                    && button(
                        ui,
                        rect(x + w - 130., b - 38., 130., 38.),
                        "reload-activity",
                        "\u{e72c}",
                        l.t("Muat ulang", "Reload"),
                        if self.work.is_some() { Disabled } else { Soft },
                    )
                    .clicked()
                {
                    self.reload_events(ui.ctx());
                }
            }
            Layer::SignOut | Layer::Privacy(_) => {
                let (body,label)=match layer{
                    Layer::SignOut=>(l.t("Semua video akan ditutup dan sesi WinTapo yang tersimpan di Windows akan dihapus. Akun di perangkat lain tetap aktif.","All videos will close and your saved WinTapo session will be removed from Windows. Other devices will stay signed in."),l.t("Keluar","Sign out")),
                    Layer::Privacy(true)=>(l.t("Kamera akan berhenti menampilkan video dan bisa berhenti merekam untuk semua pengguna. Lanjutkan?","Video will stop and recording may stop for everyone using this camera. Continue?"),l.t("Aktifkan privasi","Turn on privacy mode")),
                    _=>(l.t("Kamera bisa kembali menampilkan dan merekam video sesuai pengaturannya. Lanjutkan?","This camera can show and record video again according to its settings. Continue?"),l.t("Matikan privasi","Turn off privacy mode")),
                };
                wrap(ui, rect(x, y + 52., w, 72.), body, 13.5, pal.on_surf_var);
                if button(
                    ui,
                    rect(x, b - 38., 160., 38.),
                    "back-overlay",
                    "",
                    l.t("Batal", "Cancel"),
                    Neutral,
                )
                .clicked()
                {
                    self.layer = Layer::None;
                }
                if button(
                    ui,
                    rect(x + 172., b - 38., w - 172., 38.),
                    "yes",
                    "",
                    label,
                    Danger,
                )
                .clicked()
                {
                    self.layer = Layer::None;
                    if let Layer::Privacy(on) = layer {
                        if let (Some(c), Some(id)) =
                            (self.account.clone(), self.catalog.selected.clone())
                        {
                            self.send(
                                ui.ctx(),
                                Action::Control(c, id, Command::Privacy(on)),
                                Msg("Mengubah privasi", "Updating privacy mode"),
                            );
                        }
                    } else {
                        self.logout(ui.ctx());
                    }
                }
            }
            Layer::None => (),
        }
    }
}
