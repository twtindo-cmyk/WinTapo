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
        fill(ui, screen, 0., Color32::from_black_alpha(165));
        let layer = self.layer;
        let (title_text, h) = match layer {
            Layer::None => return,
            Layer::Options => (l.t("Pengaturan", "Settings"), 524.),
            Layer::Add => (
                l.t("Tambah kamera", "Add camera"),
                if self.demo { 273. } else { 365. },
            ),
            Layer::Events => (l.t("Aktivitas kamera", "Camera activity"), 460.),
            Layer::SignOut => (l.t("Keluar dari WinTapo?", "Sign out of WinTapo?"), 236.),
            Layer::Privacy(on) => (
                if on {
                    l.t("Aktifkan privasi?", "Turn on privacy mode?")
                } else {
                    l.t("Matikan privasi?", "Turn off privacy mode?")
                },
                242.,
            ),
        };
        let card = Rect::from_center_size(screen.center(), vec2(486., h));
        let x = card.left() + 28.;
        let y = card.top() + 28.;
        let w = card.width() - 56.;
        let b = card.bottom() - 28.;
        fill(ui, card, 14., SIDE);
        border(ui, card, 14., LINE);
        title(ui, x, y + 10., title_text, 22., TXT);
        if button(
            ui,
            rect(card.right() - 55., card.top() + 17., 36., 36.),
            "close",
            "\u{e711}",
            "",
            Ghost,
        )
        .clicked()
        {
            self.layer = Layer::None;
            return;
        }
        match layer {
            Layer::Add if self.demo => {
                wrap(ui,rect(x,y+58.,w,70.),l.t("Tambahkan kamera contoh untuk mencoba halaman baru. Demo tidak menghubungi Tapo atau mengubah perangkat.","Add a sample camera to try another page. The demo does not contact Tapo or change any devices."),14.,MUTE);
                text(
                    ui,
                    x,
                    y + 151.,
                    format!(
                        "{} {}",
                        l.cameras(self.catalog.cameras.len()),
                        l.t("dalam demo", "in the demo")
                    ),
                    14.,
                    TXT,
                );
                if button(
                    ui,
                    rect(x, b - 39., w, 40.),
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
                    let yy=y+64.+i as f32*65.;
                    pill(ui,rect(x,yy,27.,27.),&(i+1).to_string(),GREEN,TINT);
                    wrap(ui,rect(x+43.,yy,w-44.,55.),t,14.,TXT);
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
                    self.catalog.query.clear();
                    self.catalog.apply_filter(self.size);
                    self.focus(None);
                    self.refresh(ui.ctx());
                }
            }
            Layer::Options => {
                title(ui, x, y + 61., l.t("Bahasa", "Language"), 14., TXT);
                text(ui, x, y + 81., "Ctrl+L", 12., DIM);
                self.language_switch(ui, rect(x + w - 278., y + 50., 278., 42.));
                line(ui, pos2(x, y + 111.), pos2(x + w, y + 111.), LINE);
                title(ui, x, y + 136., l.t("Tayangan", "Video"), 14., TXT);
                check(
                    ui,
                    rect(x, y + 153., w, 32.),
                    "hd-check",
                    l.t(
                        "Minta HD saat membuka satu kamera",
                        "Request HD when opening a single camera",
                    ),
                    &mut self.hd,
                );
                check(
                    ui,
                    rect(x, y + 189., w, 32.),
                    "auto",
                    l.t(
                        "Sinkronkan daftar kamera otomatis",
                        "Sync the camera list automatically",
                    ),
                    &mut self.auto_refresh,
                );
                wrap(ui,rect(x,y+232.,w,63.),l.t("Grid meminta SD. Hanya kamera yang tampil memakai pemutar. Kualitas aktual ditentukan kamera. Kurangi jumlah kotak jika laptop terasa berat.","Grid view requests SD for visible cameras only. The camera sets the actual quality. Show fewer cameras to reduce memory use."),13.,MUTE);
                line(ui, pos2(x, y + 301.), pos2(x + w, y + 301.), LINE);
                title(
                    ui,
                    x,
                    y + 323.,
                    l.t("Koneksi dan privasi", "Connection and privacy"),
                    14.,
                    TXT,
                );
                let msg = if self.demo {
                    l.t("Demo offline memakai gambar sintetis dan video H.264 lokal. Mikrofon, speaker, serta kontrol perangkat dinonaktifkan.","The offline demo uses synthetic images and local H.264 video. The microphone, speakers and device controls are disabled.")
                } else {
                    l.t("Video menggunakan relay Tapo di rumah maupun di luar rumah. Jangan buka port modem. Login via TP-Link ID. Bicara bergantian memerlukan izin mikrofon Windows.","Video uses the Tapo relay at home and away. Keep router ports closed. Sign in with your TP-Link ID. Hold to talk requires microphone permission in Windows.")
                };
                wrap(ui, rect(x, y + 345., w, 79.), msg, 13., MUTE);
                text(
                    ui,
                    x,
                    b - 22.,
                    format!(
                        "WinTapo {}   ·   {}",
                        env!("CARGO_PKG_VERSION"),
                        l.t("Klien independen", "Independent client")
                    ),
                    12.,
                    DIM,
                );
                if button(
                    ui,
                    rect(x + w - 104., b - 40., 104., 40.),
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
                    y + 51.,
                    l.t(
                        "24 jam terakhir  ·  hingga 500 notifikasi",
                        "Last 24 hours  ·  up to 500 notifications",
                    ),
                    13.,
                    MUTE,
                );
                let area = rect(x, y + 85., w, 256.);
                if self.demo {
                    wrap(ui,area,l.t("Riwayat aktivitas hanya tersedia saat terhubung ke akun Tapo. Demo tidak membuat notifikasi palsu.","Sign in to view your camera activity. The demo does not generate notifications."),14.,MUTE);
                } else if let Some(history) = &self.alerts {
                    if history.is_empty() {
                        wrap(
                            ui,
                            area,
                            l.t(
                                "Belum ada aktivitas yang diterima.",
                                "No activity received yet.",
                            ),
                            14.,
                            MUTE,
                        );
                    }
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
                    child.set_clip_rect(area);
                    egui::ScrollArea::vertical()
                        .max_height(area.height())
                        .show_rows(&mut child, 63., history.len(), |ui, range| {
                            for n in range {
                                let e = &history[n];
                                let (_, r) = ui.allocate_space(vec2(w - 9., 62.));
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
                                    rect(x, r.top() + 1., w - 93., 23.),
                                    &format!("{} · {kind}", e.device),
                                    14.,
                                    TXT,
                                );
                                right(
                                    ui,
                                    r.right(),
                                    r.top() + 12.,
                                    stamp(e.time_ms / 1000),
                                    12.,
                                    MUTE,
                                );
                                clipped(
                                    ui,
                                    rect(x, r.top() + 26., w - 25., 23.),
                                    &e.text,
                                    12.,
                                    MUTE,
                                );
                                line(ui, r.left_bottom(), r.right_bottom(), LINE);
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
                        14.,
                        MUTE,
                    );
                }
                if !self.demo
                    && button(
                        ui,
                        rect(x, b - 41., w, 41.),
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
                wrap(ui, rect(x, y + 55., w, 74.), body, 14., MUTE);
                if button(
                    ui,
                    rect(x, b - 40., 165., 40.),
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
                    rect(x + 176., b - 40., w - 176., 40.),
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
