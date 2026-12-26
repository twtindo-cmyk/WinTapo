use super::*;
use st::*;
use tapo_core::Verification;
impl App {
    fn signin_image(&mut self, ui: &Ui, r: Rect) {
        let l = self.lang;
        if self.hero.is_none() {
            if let Some(f) = crate::stream::poster(1) {
                let im = egui::ColorImage::from_rgb([f.w, f.h], &crate::decode::yuv_to_rgb(&f));
                self.hero = Some(ui.ctx().load_texture(
                    "Cuplikan contoh",
                    im,
                    egui::TextureOptions::LINEAR,
                ));
            }
        }
        let bounds = fit(r, 16. / 9.);
        let halo = bounds.expand(10.);
        fill(ui, halo, 17., rgb(30, 64, 58));
        border(ui, halo, 17., rgb(46, 92, 81));
        if let Some(texture) = &self.hero {
            egui::Image::new(texture).rounding(10.).paint_at(ui, bounds);
        }
        let pill_area = rect(bounds.left() + 14., bounds.top() + 14., 98., 25.);
        pill(
            ui,
            pill_area,
            l.t("Gambar demo", "Demo image"),
            TXT,
            Color32::from_black_alpha(178),
        );
        let b = rect(bounds.left() + 14., bounds.bottom() - 41., 141., 28.);
        fill(ui, b, 7., Color32::from_black_alpha(180));
        glyph(ui, b.left() + 17., b.center().y, "\u{e714}", 14., GREEN);
        title(
            ui,
            b.left() + 32.,
            b.center().y,
            l.t("Ruang tamu", "Living room"),
            13.,
            TXT,
        );
        let c = rect(bounds.right() - 65., bounds.bottom() - 41., 49., 28.);
        fill(ui, c, 7., Color32::from_black_alpha(173));
        middle(ui, c.center(), "C200", 12., TXT);
    }
    pub(super) fn login(&mut self, ui: &mut Ui, r: Rect) {
        let h = r.height();
        let w = r.width();
        let split = (w * 0.52).min(w - 419.);
        let pad = (split * 0.108).clamp(36., 95.);
        let hero_w = (split - pad * 2.).min(610.);
        let x = (split - hero_w) * 0.5;
        fill(ui, rect(0., 0., split, h), 0., rgb(15, 33, 33));
        for iy in 0..(h / 26.) as i32 + 1 {
            for ix in 0..(split / 26.) as i32 {
                ui.painter().circle_filled(
                    pos2(ix as f32 * 26. + 13., iy as f32 * 26. + 13.),
                    0.9,
                    rgb(31, 56, 52),
                );
            }
        }
        line(ui, pos2(split, 0.), pos2(split, h), LINE);
        let top = (h * 0.065).clamp(24., 60.);
        brand(ui, x, top);
        let sw = (split - x * 2. - 126.).clamp(247., 272.);
        self.language_switch(ui, rect(split - x - sw, top - 3., sw, 40.));
        let l = self.lang;
        let ph = (hero_w * 9. / 16.).min(h * 0.36);
        let y = top + 64. + (h - top - 112. - ph - 153.).max(0.) * 0.4;
        let fs = if split > 560. { 34. } else { 28. };
        title(
            ui,
            x,
            y + 12.,
            l.t("Rumah dalam pantauan,", "Keep an eye on home,"),
            fs,
            TXT,
        );
        title(
            ui,
            x,
            y + 12. + fs * 1.22,
            l.t("dari mana saja.", "wherever you are."),
            fs,
            GREEN,
        );
        let a = rect(x + 10., y + fs * 2.2 + 40., hero_w - 20., ph);
        self.signin_image(ui, a);
        glyph(ui, x + 8., h - top - 2., "\u{e753}", 16., GREEN);
        text(
            ui,
            x + 25.,
            h - top - 2.,
            l.t(
                "Akses cloud  ·  Video sesuai kebutuhan",
                "Cloud access  ·  Video on demand",
            ),
            13.5,
            MUTE,
        );
        let cw = (w - split - 88.).clamp(300., 390.);
        let x = split + (w - split - cw) * 0.5;
        let y = (h - 492.) * 0.5;
        let mfa = self.pending.is_some();
        let push = self.pending.as_ref().is_some_and(Cloud::mfa_via_app);
        let busy = self.work.is_some();
        let can_sign_in =
            !busy && !mfa && !self.email.trim().is_empty() && !self.password.is_empty();
        let can_verify = !busy && mfa && self.code.trim().len() >= 4;
        title(
            ui,
            x,
            y + 21.,
            if mfa {
                l.t("Verifikasi akun", "Verify your account")
            } else {
                l.t("Masuk ke Tapo", "Sign in to Tapo")
            },
            30.,
            TXT,
        );
        text(
            ui,
            x,
            y + 61.,
            if push {
                l.t(
                    "Masukkan kode dari aplikasi Tapo.",
                    "Enter the code from the Tapo app.",
                )
            } else if mfa {
                l.t(
                    "Masukkan kode yang dikirim ke email akunmu.",
                    "Enter the code sent to your email address.",
                )
            } else {
                l.t(
                    "Gunakan TP-Link ID yang terhubung ke kamera.",
                    "Use the TP-Link ID linked to your cameras.",
                )
            },
            14.,
            MUTE,
        );
        let mut content = ui.new_child(egui::UiBuilder::new().max_rect(rect(x, y + 77., cw, 350.)));
        if busy || self.kit.is_some() {
            content.disable();
        }
        let inner = &mut content;
        let mut submitted = false;
        if !mfa {
            title(
                ui,
                x,
                y + 92.,
                l.t("Email TP-Link ID", "TP-Link ID email address"),
                13.,
                TXT,
            );
            let email = entry(
                inner,
                rect(x, y + 107., cw, 42.),
                "mail",
                &mut self.email,
                l.t("nama@email.com", "name@example.com"),
                false,
                "\u{e715}",
            );
            title(ui, x, y + 170., l.t("Kata sandi", "Password"), 13., TXT);
            let pw = entry(
                inner,
                rect(x, y + 185., cw, 42.),
                "pass",
                &mut self.password,
                l.t("Kata sandi akun", "Account password"),
                true,
                "\u{e72e}",
            );
            if email.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                pw.request_focus();
            }
            if pw.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                submitted = true;
            }
            text(ui, x, y + 254., l.t("Kode 2FA", "2FA code"), 13.5, TXT);
            let group = rect(x + cw - 216., y + 237., 216., 34.);
            fill(ui, group, 9., BG);
            border(ui, group, 9., LINE);
            for (method, id, label, left, width) in [
                (
                    Verification::App,
                    "via-app",
                    l.t("Aplikasi Tapo", "Tapo app"),
                    3.,
                    123.,
                ),
                (Verification::Email, "via-email", "Email", 128., 85.),
            ] {
                let selected = self.verification == method;
                if button(
                    ui,
                    rect(group.left() + left, group.top() + 3., width, 28.),
                    id,
                    "",
                    label,
                    if selected {
                        Soft
                    } else if busy {
                        Disabled
                    } else {
                        Ghost
                    },
                )
                .clicked()
                    && !busy
                    && !selected
                {
                    self.verification = method;
                    self.login_error = EMPTY;
                }
            }
            check(
                inner,
                rect(x, y + 276., cw, 24.),
                "remember",
                l.t(
                    "Ingat sesi di laptop ini",
                    "Keep me signed in on this laptop",
                ),
                &mut self.remember,
            );
        } else {
            title(
                ui,
                x,
                y + 111.,
                l.t("Kode verifikasi", "Verification code"),
                14.,
                TXT,
            );
            let code = entry(
                inner,
                rect(x, y + 133., cw, 46.),
                "code",
                &mut self.code,
                if push {
                    l.t("Kode dari aplikasi", "Code from the app")
                } else {
                    l.t("Kode dari email", "Code from the email")
                },
                true,
                "\u{e83d}",
            );
            if code.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                submitted = true;
            }
            if button(
                inner,
                rect(x, y + 199., 150., 34.),
                "cancelcode",
                "\u{e72b}",
                l.t("Kembali", "Back"),
                Ghost,
            )
            .clicked()
            {
                self.pending = None;
                self.code = Zeroizing::default();
                self.login_error = EMPTY;
            }
            let hint = if push {
                l.t("Belum ada notifikasi? Tunggu 10 menit, lalu pilih Kembali dan coba lewat Email.", "No notification? Wait 10 minutes, then select Back and try Email.")
            } else {
                l.t("Periksa folder spam dan gunakan kode terbaru. Tunggu 10 menit sebelum meminta kode baru.", "Check your junk folder and use the latest code. Wait 10 minutes before requesting another.")
            };
            wrap(ui, rect(x, y + 244., cw, 51.), hint, 13., MUTE);
        }
        if self.login_error != EMPTY {
            wrap(
                ui,
                rect(x, y + 301., cw, 36.),
                l.msg(self.login_error),
                13.,
                RED,
            );
        }
        let btn = button(
            inner,
            rect(x, y + 338., cw, 45.),
            "sign",
            "",
            if busy {
                l.msg(self.busy_note)
            } else if mfa {
                l.t("Verifikasi", "Verify")
            } else {
                l.t("Masuk", "Sign in")
            },
            if busy { Neutral } else { Primary },
        );
        if (btn.clicked() || submitted) && !busy && self.kit.is_none() {
            if can_sign_in {
                let a = Action::Login(
                    self.email.trim().to_owned(),
                    std::mem::take(&mut self.password),
                    self.verification,
                );
                self.send(
                    ui.ctx(),
                    a,
                    Msg("Menghubungkan ke Tapo…", "Connecting to Tapo…"),
                );
            } else if can_verify {
                if let Some(c) = self.pending.clone() {
                    let code = std::mem::take(&mut self.code);
                    self.send(
                        ui.ctx(),
                        Action::Code(c, code),
                        Msg("Memverifikasi…", "Verifying…"),
                    );
                }
            } else {
                self.login_error = if mfa {
                    Msg("Masukkan kode verifikasi.", "Enter the verification code.")
                } else {
                    Msg(
                        "Lengkapi email dan kata sandi.",
                        "Enter your email address and password.",
                    )
                };
            }
        }
        if busy {
            if button(
                ui,
                rect(x, y + 396., cw, 42.),
                "cancel",
                "",
                l.t("Batalkan", "Cancel"),
                Ghost,
            )
            .clicked()
            {
                self.work = None;
                self.pending = None;
                self.clear_inputs();
            }
        } else if self.remembered && !mfa {
            if button(
                ui,
                rect(x, y + 396., cw * 0.48, 40.),
                "resume",
                "",
                l.t("Coba sesi lagi", "Retry session"),
                Soft,
            )
            .clicked()
            {
                self.resume(ui.ctx());
            }
            if button(
                ui,
                rect(x + cw * 0.51, y + 396., cw * 0.49, 40.),
                "del",
                "",
                l.t("Hapus sesi", "Delete session"),
                Neutral,
            )
            .clicked()
            {
                self.remembered = !vault::forget();
                self.remember = false;
                self.login_error = if self.remembered {
                    Msg(
                        "Gagal menghapus sesi Windows.",
                        "Could not delete the saved session.",
                    )
                } else {
                    EMPTY
                };
            }
        } else if !mfa
            && button(
                ui,
                rect(x, y + 396., cw, 42.),
                "demo",
                "\u{e8a9}",
                l.t("Coba demo offline", "Try the offline demo"),
                Neutral,
            )
            .clicked()
        {
            self.enter_demo(12);
        }
        glyph(ui, x + 7., y + 462., "\u{e72e}", 13., DIM);
        wrap(ui,rect(x+22.,y+452.,cw-22.,48.),l.t("Klien independen. Kata sandi tidak disimpan. Sesi opsional dilindungi Windows Credential Manager.","Independent client. Your password is never saved. Optional sessions are stored in Windows Credential Manager."),12.,MUTE);
    }
}
