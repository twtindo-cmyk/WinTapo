#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[path = "../i18n.rs"]
#[allow(dead_code)]
mod i18n;
#[path = "../mark.rs"]
mod mark;
#[path = "../style.rs"]
#[allow(dead_code)]
mod style;

use egui::{pos2, Context, ViewportCommand};
use i18n::Lang;
use std::{
    env, fs,
    io::{BufWriter, Write},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};
use style::{self as st, Kind::*};

const CREATE_NO_WINDOW: u32 = 0x08000000;
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const UNINSTALL_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\WinTapo";

const PAYLOAD_EXE: &[u8] = include_bytes!("../../dist/WinTapo-Windows-x64-Portable/WinTapo.exe");
const PAYLOAD_GUIDE: &[u8] =
    include_bytes!("../../dist/WinTapo-Windows-x64-Portable/UserGuide.html");
const LICENSE: &[u8] = include_bytes!("../../LICENSE");
const LIC_LLVM: &[u8] = include_bytes!("../../dist/WinTapo-Windows-x64-Portable/licenses/LLVM.txt");
const LIC_OPENH264: &[u8] =
    include_bytes!("../../dist/WinTapo-Windows-x64-Portable/licenses/OpenH264-BSD.txt");
const LIC_OPENH264_RS: &[u8] =
    include_bytes!("../../dist/WinTapo-Windows-x64-Portable/licenses/OpenH264-Rust-BSD.txt");
const LIC_RUST_DEPS: &[u8] =
    include_bytes!("../../dist/WinTapo-Windows-x64-Portable/licenses/Rust-dependencies.txt");
const LIC_TAPO_DESKTOP: &[u8] =
    include_bytes!("../../dist/WinTapo-Windows-x64-Portable/licenses/Tapo-Desktop-MIT.txt");
const LIC_TOPO: &[u8] =
    include_bytes!("../../dist/WinTapo-Windows-x64-Portable/licenses/Topo-MIT.txt");

fn default_install_dir() -> PathBuf {
    env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Public"))
        .join("Programs")
        .join("WinTapo")
}

fn start_menu_shortcut() -> Option<PathBuf> {
    env::var_os("APPDATA")
        .map(PathBuf::from)
        .map(|p| p.join(r"Microsoft\Windows\Start Menu\Programs\WinTapo.lnk"))
}

fn desktop_shortcut() -> Option<PathBuf> {
    env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .map(|p| p.join(r"Desktop\WinTapo.lnk"))
}

fn create_shortcut(lnk: &Path, target: &Path, work_dir: &Path) -> Result<(), String> {
    if let Some(parent) = lnk.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let esc = |p: &Path| p.to_string_lossy().replace('\'', "''");
    let script = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');\
         $s.TargetPath='{}';\
         $s.WorkingDirectory='{}';\
         $s.IconLocation='{},0';\
         $s.Description='WinTapo - Tapo Cameras for Windows';\
         $s.Save()",
        esc(lnk),
        esc(target),
        esc(work_dir),
        esc(target)
    );
    let status = Command::new("powershell.exe")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("Failed to create Windows shortcut.".into())
    }
}

fn write_uninstall_registry(install_dir: &Path, uninstaller: &Path) -> Result<(), String> {
    let exe = install_dir.join("WinTapo.exe");
    let uninstall_cmd = format!("\"{}\" --uninstall", uninstaller.display());
    let size_kb = ((PAYLOAD_EXE.len() + PAYLOAD_GUIDE.len() + LIC_RUST_DEPS.len()) / 1024) as u64
        + fs::metadata(uninstaller).map_err(|e| e.to_string())?.len() / 1024;
    let entries: [(&str, &str, String); 8] = [
        ("DisplayName", "REG_SZ", "WinTapo".into()),
        ("DisplayVersion", "REG_SZ", APP_VERSION.into()),
        ("Publisher", "REG_SZ", "WinTapo Open Source".into()),
        ("DisplayIcon", "REG_SZ", format!("{},0", exe.display())),
        (
            "InstallLocation",
            "REG_SZ",
            install_dir.display().to_string(),
        ),
        ("UninstallString", "REG_SZ", uninstall_cmd),
        ("NoModify", "REG_DWORD", "1".into()),
        ("NoRepair", "REG_DWORD", "1".into()),
    ];
    for (name, kind, data) in entries {
        let ok = Command::new("reg.exe")
            .creation_flags(CREATE_NO_WINDOW)
            .args([
                "add",
                UNINSTALL_KEY,
                "/v",
                name,
                "/t",
                kind,
                "/d",
                &data,
                "/f",
            ])
            .status()
            .map_err(|e| e.to_string())?
            .success();
        if !ok {
            return Err("Failed to register WinTapo in Windows Installed Apps.".into());
        }
    }
    let _ = Command::new("reg.exe")
        .creation_flags(CREATE_NO_WINDOW)
        .args([
            "add",
            UNINSTALL_KEY,
            "/v",
            "EstimatedSize",
            "/t",
            "REG_DWORD",
            "/d",
            &size_kb.to_string(),
            "/f",
        ])
        .status();
    Ok(())
}

fn perform_install(
    install_dir: &Path,
    make_start_menu: bool,
    make_desktop: bool,
    register_app: bool,
) -> Result<PathBuf, String> {
    fs::create_dir_all(install_dir.join("licenses")).map_err(|e| e.to_string())?;
    let exe_path = install_dir.join("WinTapo.exe");
    fs::write(&exe_path, PAYLOAD_EXE).map_err(|e| {
        format!("Could not write WinTapo.exe (close WinTapo if it is running): {e}")
    })?;
    fs::write(install_dir.join("UserGuide.html"), PAYLOAD_GUIDE).map_err(|e| e.to_string())?;
    fs::write(install_dir.join("LICENSE"), LICENSE).map_err(|e| e.to_string())?;
    for (name, bytes) in [
        ("LLVM.txt", LIC_LLVM),
        ("OpenH264-BSD.txt", LIC_OPENH264),
        ("OpenH264-Rust-BSD.txt", LIC_OPENH264_RS),
        ("Rust-dependencies.txt", LIC_RUST_DEPS),
        ("Tapo-Desktop-MIT.txt", LIC_TAPO_DESKTOP),
        ("Topo-MIT.txt", LIC_TOPO),
    ] {
        fs::write(install_dir.join("licenses").join(name), bytes).map_err(|e| e.to_string())?;
    }
    let uninstaller = install_dir.join("Uninstall-WinTapo.exe");
    let self_exe = env::current_exe().map_err(|e| e.to_string())?;
    if self_exe != uninstaller {
        fs::copy(&self_exe, &uninstaller).map_err(|e| e.to_string())?;
    }
    if make_start_menu {
        if let Some(lnk) = start_menu_shortcut() {
            create_shortcut(&lnk, &exe_path, install_dir)?;
        }
    }
    if make_desktop {
        if let Some(lnk) = desktop_shortcut() {
            create_shortcut(&lnk, &exe_path, install_dir)?;
        }
    }
    if register_app {
        write_uninstall_registry(install_dir, &uninstaller)?;
    }
    Ok(exe_path)
}

fn perform_uninstall(
    install_dir: &Path,
    remove_shortcuts: bool,
    remove_registry: bool,
) -> Result<(), String> {
    if remove_shortcuts {
        if let Some(lnk) = start_menu_shortcut() {
            let _ = fs::remove_file(lnk);
        }
        if let Some(lnk) = desktop_shortcut() {
            let _ = fs::remove_file(lnk);
        }
    }
    if remove_registry {
        let _ = Command::new("reg.exe")
            .creation_flags(CREATE_NO_WINDOW)
            .args(["delete", UNINSTALL_KEY, "/f"])
            .status();
    }
    for rel in [
        "WinTapo.exe",
        "UserGuide.html",
        "LICENSE",
        "licenses/LLVM.txt",
        "licenses/OpenH264-BSD.txt",
        "licenses/OpenH264-Rust-BSD.txt",
        "licenses/Rust-dependencies.txt",
        "licenses/Tapo-Desktop-MIT.txt",
        "licenses/Topo-MIT.txt",
    ] {
        let p = install_dir.join(rel);
        if p.exists() {
            fs::remove_file(&p).map_err(|e| {
                format!(
                    "Could not remove {} (close WinTapo if open): {e}",
                    p.display()
                )
            })?;
        }
    }
    let _ = fs::remove_dir(install_dir.join("licenses"));
    let self_exe = env::current_exe().ok();
    let uninstaller = install_dir.join("Uninstall-WinTapo.exe");
    if uninstaller.exists() {
        if self_exe.as_deref() == Some(uninstaller.as_path()) {
            // Keep the path out of shell syntax. Wait for the actual process
            // handle and only remove the directory when it is empty.
            Command::new("powershell.exe")
                .creation_flags(CREATE_NO_WINDOW)
                .current_dir(env::temp_dir())
                .env("WINTAPO_PARENT_PID", std::process::id().to_string())
                .env("WINTAPO_UNINSTALLER", uninstaller.as_os_str())
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    r#"
                    $p = $env:WINTAPO_UNINSTALLER
                    Wait-Process -Id $env:WINTAPO_PARENT_PID -ErrorAction SilentlyContinue
                    [IO.File]::Delete($p)
                    try { [IO.Directory]::Delete([IO.Path]::GetDirectoryName($p), $false) } catch {}
                "#,
                ])
                .spawn()
                .map_err(|e| e.to_string())?;
        } else {
            let _ = fs::remove_file(&uninstaller);
            let _ = fs::remove_dir(install_dir);
        }
    } else {
        let _ = fs::remove_dir(install_dir);
    }
    Ok(())
}

#[derive(PartialEq, Eq)]
enum State {
    Ready,
    Installed(PathBuf),
    Uninstalled,
    Failed(String),
}

struct SetupApp {
    lang: Lang,
    uninstall_mode: bool,
    install_dir: PathBuf,
    start_menu: bool,
    desktop: bool,
    launch_after: bool,
    state: State,
    screenshot_out: Option<PathBuf>,
    started: Instant,
    shot_requested: bool,
}

impl eframe::App for SetupApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        if let Some(ref out_path) = self.screenshot_out {
            if !self.shot_requested && self.started.elapsed() > Duration::from_millis(650) {
                self.shot_requested = true;
                ctx.send_viewport_cmd(ViewportCommand::Screenshot);
            }
            if let Some(img) = ctx.input(|i| {
                i.events.iter().find_map(|e| {
                    if let egui::Event::Screenshot { image, .. } = e {
                        Some(image.clone())
                    } else {
                        None
                    }
                })
            }) {
                let _ = write_png(out_path, &img);
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return;
            }
            ctx.request_repaint_after(Duration::from_millis(50));
        }

        let l = self.lang;
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(st::BG))
            .show(ctx, |ui| {
                let area = ui.max_rect();
                let x = 32.;
                let w = area.width() - 64.;
                st::brand(ui, x, 24.);

                // Language switcher at top-right
                let sw = st::rect(area.right() - 238., 22., 206., 36.);
                st::fill(ui, sw, 9., st::PANEL);
                st::border(ui, sw, 9., st::LINE);
                for (i, (choice, label)) in
                    [(Lang::EnGb, "English"), (Lang::Id, "Indonesia")].into_iter().enumerate()
                {
                    let r = st::rect(sw.left() + 3. + i as f32 * 101., sw.top() + 3., 99., 30.);
                    if st::button(
                        ui,
                        r,
                        label,
                        "",
                        label,
                        if self.lang == choice { Soft } else { Ghost },
                    )
                    .clicked()
                    {
                        self.lang = choice;
                    }
                }

                st::line(ui, pos2(x, 74.), pos2(x + w, 74.), st::LINE);

                match &self.state {
                    State::Ready if self.uninstall_mode => {
                        st::title(
                            ui,
                            x,
                            104.,
                            l.t("Hapus instalasi WinTapo?", "Uninstall WinTapo?"),
                            23.,
                            st::TXT,
                        );
                        st::wrap(
                            ui,
                            st::rect(x, 130., w, 64.),
                            l.t(
                                "Pintasan Start Menu & Desktop serta file program WinTapo akan dihapus dari laptop ini. Sesi akun di Windows Credential Manager tidak diubah.",
                                "Start Menu & Desktop shortcuts and WinTapo program files will be removed from this laptop. Saved Windows Credential Manager sessions are left untouched.",
                            ),
                            14.,
                            st::MUTE,
                        );
                        let box_r = st::rect(x, 206., w, 58.);
                        st::fill(ui, box_r, 10., st::PANEL);
                        st::border(ui, box_r, 10., st::LINE);
                        st::text(
                            ui,
                            x + 16.,
                            224.,
                            l.t("Lokasi instalasi", "Installed location"),
                            12.,
                            st::DIM,
                        );
                        st::clipped(
                            ui,
                            st::rect(x + 16., 234., w - 32., 22.),
                            &self.install_dir.display().to_string(),
                            13.,
                            st::TXT,
                        );

                        if st::button(
                            ui,
                            st::rect(x, area.bottom() - 68., 150., 42.),
                            "cancel-uninst",
                            "",
                            l.t("Batal", "Cancel"),
                            Neutral,
                        )
                        .clicked()
                        {
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }
                        if st::button(
                            ui,
                            st::rect(x + 164., area.bottom() - 68., w - 164., 42.),
                            "do-uninst",
                            "\u{e74d}",
                            l.t("Hapus WinTapo", "Uninstall WinTapo"),
                            Danger,
                        )
                        .clicked()
                        {
                            self.state = match perform_uninstall(&self.install_dir, true, true) {
                                Ok(()) => State::Uninstalled,
                                Err(e) => State::Failed(e),
                            };
                        }
                    }
                    State::Ready => {
                        let exists = self.install_dir.join("WinTapo.exe").exists();
                        st::title(
                            ui,
                            x,
                            102.,
                            if exists {
                                l.t("Perbarui atau pasang ulang WinTapo", "Update or reinstall WinTapo")
                            } else {
                                l.t("Pasang WinTapo di Windows", "Install WinTapo for Windows")
                            },
                            22.,
                            st::TXT,
                        );
                        st::text(
                            ui,
                            x,
                            128.,
                            format!(
                                "v{APP_VERSION}  ·  {}",
                                l.t(
                                    "Native Rust · Hemat RAM · Tanpa butuh hak Administrator",
                                    "Native Rust · Low memory · No Administrator prompt required"
                                )
                            ),
                            13.,
                            st::GREEN,
                        );

                        let box_r = st::rect(x, 152., w, 58.);
                        st::fill(ui, box_r, 10., st::PANEL);
                        st::border(ui, box_r, 10., st::LINE);
                        st::text(
                            ui,
                            x + 16.,
                            169.,
                            l.t("Folder tujuan instalasi", "Destination folder"),
                            12.,
                            st::DIM,
                        );
                        st::clipped(
                            ui,
                            st::rect(x + 16., 181., w - 32., 22.),
                            &self.install_dir.display().to_string(),
                            13.,
                            st::TXT,
                        );

                        st::check(
                            ui,
                            st::rect(x, 226., w, 30.),
                            "chk-start",
                            l.t(
                                "Buat pintasan di Start Menu & daftarkan di Installed Apps",
                                "Create Start Menu shortcut & register in Windows Installed Apps",
                            ),
                            &mut self.start_menu,
                        );
                        st::check(
                            ui,
                            st::rect(x, 260., w, 30.),
                            "chk-desk",
                            l.t("Buat pintasan di Desktop", "Create Desktop shortcut"),
                            &mut self.desktop,
                        );
                        st::check(
                            ui,
                            st::rect(x, 294., w, 30.),
                            "chk-run",
                            l.t(
                                "Langsung buka WinTapo setelah selesai",
                                "Launch WinTapo when installation finishes",
                            ),
                            &mut self.launch_after,
                        );

                        let btn_y = area.bottom() - 68.;
                        if exists {
                            if st::button(
                                ui,
                                st::rect(x, btn_y, 155., 42.),
                                "switch-uninst",
                                "\u{e74d}",
                                l.t("Hapus instalasi", "Uninstall"),
                                Danger,
                            )
                            .clicked()
                            {
                                self.uninstall_mode = true;
                            }
                        } else if st::button(
                            ui,
                            st::rect(x, btn_y, 130., 42.),
                            "cancel-inst",
                            "",
                            l.t("Batal", "Cancel"),
                            Neutral,
                        )
                        .clicked()
                        {
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }
                        let left_off = if exists { 168. } else { 144. };
                        if st::button(
                            ui,
                            st::rect(x + left_off, btn_y, w - left_off, 42.),
                            "do-install",
                            "\u{e896}",
                            if exists {
                                l.t("Pasang Ulang WinTapo", "Update / Reinstall WinTapo")
                            } else {
                                l.t("Pasang WinTapo Sekarang", "Install WinTapo Now")
                            },
                            Primary,
                        )
                        .clicked()
                        {
                            match perform_install(
                                &self.install_dir,
                                self.start_menu,
                                self.desktop,
                                self.start_menu,
                            ) {
                                Ok(exe) => {
                                    if self.launch_after {
                                        let _ = Command::new(&exe)
                                            .current_dir(&self.install_dir)
                                            .spawn();
                                        ctx.send_viewport_cmd(ViewportCommand::Close);
                                    } else {
                                        self.state = State::Installed(exe);
                                    }
                                }
                                Err(e) => self.state = State::Failed(e),
                            }
                        }
                    }
                    State::Installed(exe) => {
                        let exe = exe.clone();
                        st::glyph(ui, area.center().x, 150., "\u{e73e}", 38., st::GREEN);
                        st::middle(
                            ui,
                            pos2(area.center().x, 198.),
                            l.t("WinTapo berhasil dipasang!", "WinTapo is installed!"),
                            22.,
                            st::TXT,
                        );
                        st::middle(
                            ui,
                            pos2(area.center().x, 230.),
                            self.install_dir.display().to_string(),
                            13.,
                            st::MUTE,
                        );
                        let btn_y = area.bottom() - 68.;
                        if st::button(
                            ui,
                            st::rect(x, btn_y, 150., 42.),
                            "close-done",
                            "",
                            l.t("Tutup", "Close"),
                            Neutral,
                        )
                        .clicked()
                        {
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }
                        if st::button(
                            ui,
                            st::rect(x + 164., btn_y, w - 164., 42.),
                            "open-now",
                            "\u{e768}",
                            l.t("Buka WinTapo", "Open WinTapo"),
                            Primary,
                        )
                        .clicked()
                        {
                            let _ = Command::new(&exe).current_dir(&self.install_dir).spawn();
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }
                    }
                    State::Uninstalled => {
                        st::glyph(ui, area.center().x, 160., "\u{e73e}", 36., st::GREEN);
                        st::middle(
                            ui,
                            pos2(area.center().x, 210.),
                            l.t("WinTapo telah dihapus.", "WinTapo has been uninstalled."),
                            21.,
                            st::TXT,
                        );
                        if st::button(
                            ui,
                            st::rect(area.center().x - 95., area.bottom() - 68., 190., 42.),
                            "close-uninst",
                            "",
                            l.t("Selesai", "Done"),
                            Soft,
                        )
                        .clicked()
                        {
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }
                    }
                    State::Failed(err) => {
                        let err_msg = err.clone();
                        st::title(
                            ui,
                            x,
                            110.,
                            l.t("Operasi belum berhasil", "Action could not complete"),
                            21.,
                            st::RED,
                        );
                        st::wrap(ui, st::rect(x, 142., w, 120.), &err_msg, 14., st::TXT);
                        if st::button(
                            ui,
                            st::rect(x, area.bottom() - 68., w, 42.),
                            "retry-setup",
                            "",
                            l.t("Kembali", "Back"),
                            Neutral,
                        )
                        .clicked()
                        {
                            self.state = State::Ready;
                        }
                    }
                }
            });
    }
}

fn write_png(path: &Path, img: &egui::ColorImage) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = BufWriter::new(fs::File::create(path)?);
    let mut encoder = png::Encoder::new(file, img.width() as u32, img.height() as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut data = Vec::with_capacity(img.pixels.len() * 4);
    for c in &img.pixels {
        data.extend_from_slice(&c.to_array());
    }
    encoder.write_header()?.write_image_data(&data)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let exe_is_uninstaller = env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .is_some_and(|n| n.to_ascii_lowercase().starts_with("uninstall"));
    let uninstall = exe_is_uninstaller || args.iter().any(|a| a == "--uninstall");
    let silent = args.iter().any(|a| a == "--silent");
    let no_shortcuts = args.iter().any(|a| a == "--no-shortcuts");
    let no_registry = args.iter().any(|a| a == "--no-registry");
    let custom_dir = args
        .windows(2)
        .find(|w| w[0] == "--dir")
        .map(|w| PathBuf::from(&w[1]));
    let screenshot_out = args
        .windows(2)
        .find(|w| w[0] == "--screenshot")
        .map(|w| PathBuf::from(&w[1]));

    let install_dir = custom_dir.unwrap_or_else(|| {
        if exe_is_uninstaller {
            env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(Path::to_path_buf))
                .unwrap_or_else(default_install_dir)
        } else {
            default_install_dir()
        }
    });

    if silent {
        let res = if uninstall {
            perform_uninstall(&install_dir, !no_shortcuts, !no_registry)
        } else {
            perform_install(&install_dir, !no_shortcuts, !no_shortcuts, !no_registry).map(|_| ())
        };
        if let Err(e) = res {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return Ok(());
    }

    let icon = egui::IconData {
        rgba: mark::mark(64),
        width: 64,
        height: 64,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(if uninstall {
                "WinTapo Uninstall"
            } else {
                "WinTapo Setup"
            })
            .with_inner_size([590., 430.])
            .with_min_inner_size([590., 430.])
            .with_resizable(false)
            .with_icon(std::sync::Arc::new(icon))
            .with_active(screenshot_out.is_none()),
        centered: true,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    let app = SetupApp {
        lang: Lang::EnGb,
        uninstall_mode: uninstall,
        install_dir,
        start_menu: true,
        desktop: true,
        launch_after: true,
        state: State::Ready,
        screenshot_out,
        started: Instant::now(),
        shot_requested: false,
    };
    eframe::run_native(
        "WinTapo Setup",
        options,
        Box::new(move |cc| {
            st::setup(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )?;
    Ok(())
}
