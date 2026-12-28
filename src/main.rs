#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod audio_in;
mod audio_out;
mod capture;
mod catalog;
mod cloud;
mod decode;
mod i18n;
mod mark;
mod prefs;
mod stream;
mod style;
mod talk;
mod testkit;
mod vault;
mod video_gl;
mod visibility;
mod zoom;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let flag = args.next().unwrap_or_default();
    let demo = if flag == "--demo" {
        Some(
            args.next()
                .and_then(|n| n.to_str()?.parse::<usize>().ok())
                .unwrap_or(12)
                .clamp(1, 10000),
        )
    } else {
        None
    };
    let kit = if flag == "--uji" || flag == "--cek" || flag == "--uji-ui" {
        Some(testkit::Kit::new(
            args.next().ok_or("Folder hasil diperlukan")?.into(),
            flag == "--cek",
            flag == "--uji-ui",
        )?)
    } else {
        None
    };
    let test = kit.is_some();
    let rest: Vec<_> = args.collect();
    let small = test && rest.iter().any(|v| v == "--kecil");
    let lang = if test {
        if flag == "--uji-ui" || rest.iter().any(|v| v == "--id-id") {
            i18n::Lang::Id
        } else {
            i18n::Lang::EnGb
        }
    } else {
        i18n::Lang::load(i18n::Lang::preference().as_deref())
    };
    let icon = egui::IconData {
        rgba: mark::mark(64),
        width: 64,
        height: 64,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(lang.window(test))
            .with_inner_size(if small { [920., 580.] } else { [1170., 630.] })
            .with_min_inner_size([920., 580.])
            // Automated input uses the requested viewport throughout a run.
            // A window snap between a screenshot and a click moves its target.
            .with_resizable(!test)
            .with_icon(std::sync::Arc::new(icon))
            .with_active(!test),
        centered: true,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "WinTapo",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, demo, kit, lang)))),
    )?;
    Ok(())
}
