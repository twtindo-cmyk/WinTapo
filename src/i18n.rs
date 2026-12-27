//! Language changes only affect presentation. The UI resolves messages on
//! each repaint, including errors produced earlier on another thread.
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    Id,
    #[default]
    EnGb,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Msg(pub &'static str, pub &'static str);
pub const EMPTY: Msg = Msg("", "");
pub const READING_STATE: Msg = Msg("Membaca status kamera", "Checking camera status");
pub const NO_DECODER: Msg = Msg("Decoder tidak tersedia", "Decoder unavailable");
pub const SIGN_BACK_IN: Msg = Msg("Masuk kembali", "Sign in again");

/// Dynamic notices retain the underlying count, never a translated string.
#[derive(Clone, Copy)]
pub enum Notice {
    Text(Msg),
    New(usize),
    Synced(usize),
}
impl From<Msg> for Notice {
    fn from(msg: Msg) -> Self {
        Self::Text(msg)
    }
}
impl Notice {
    pub fn render(self, l: Lang) -> String {
        match self {
            Self::Text(m) => l.msg(m).to_string(),
            Self::New(n) => match l {
                Lang::Id => format!("{n} kamera baru ditambahkan."),
                Lang::EnGb if n == 1 => "1 new camera added.".into(),
                Lang::EnGb => format!("{n} new cameras added."),
            },
            Self::Synced(n) => match l {
                Lang::Id => format!("Sinkron selesai. Ada {n} kamera."),
                Lang::EnGb => format!("Sync complete. {}.", l.cameras(n)),
            },
        }
    }
}

impl Lang {
    pub fn camera_label(self, camera: &tapo_core::Camera, compact: bool) -> String {
        let model = camera.model_name();
        match &camera.hardware_version {
            Some(hw) if compact => format!(
                "{model} · {} {hw}",
                self.t("Versi hardware", "Hardware version")
            ),
            Some(hw) => format!(
                "Model {model} - {} {hw}",
                self.t("Versi perangkat keras", "Hardware version")
            ),
            None => format!("Model {model}"),
        }
    }
    pub const fn t<'a>(self, id: &'a str, en: &'a str) -> &'a str {
        match self {
            Self::Id => id,
            Self::EnGb => en,
        }
    }
    pub const fn msg(self, m: Msg) -> &'static str {
        self.t(m.0, m.1)
    }
    pub const fn other(self) -> Self {
        match self {
            Self::Id => Self::EnGb,
            Self::EnGb => Self::Id,
        }
    }
    pub fn code(self) -> &'static str {
        self.t("id-ID", "en-GB")
    }
    pub fn label(self) -> &'static str {
        self.t("Bahasa Indonesia", "English")
    }
    pub fn cameras(self, n: usize) -> String {
        match self {
            Self::Id => format!("{n} kamera"),
            Self::EnGb if n == 1 => "1 camera".to_owned(),
            Self::EnGb => format!("{n} cameras"),
        }
    }
    pub fn date(self, d: time::Date) -> String {
        let names = match self {
            Self::Id => [
                "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
            ],
            Self::EnGb => [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec",
            ],
        };
        format!("{} {} {}", d.day(), names[d.month() as usize - 1], d.year())
    }
    pub fn window(self, test: bool) -> &'static str {
        if test {
            self.t("WinTapo • Uji offline", "WinTapo • Offline test")
        } else {
            self.t("WinTapo • Kamera Tapo", "WinTapo • Tapo cameras")
        }
    }
    pub fn preference() -> Option<PathBuf> {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .map(|p| p.join("WinTapo").join("language.txt"))
    }
    pub fn load(path: Option<&Path>) -> Self {
        let value = path.and_then(|p| fs::File::open(p).ok()).and_then(|f| {
            let mut raw = String::new();
            f.take(16).read_to_string(&mut raw).ok()?;
            Some(raw)
        });
        if value.as_deref().map(str::trim) == Some("id-ID") {
            Self::Id
        } else {
            Self::EnGb
        }
    }
    /// Do not share a settings file with credentials. Only a locale is written.
    pub fn save(self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut f = fs::File::create_new(&tmp)?;
        let written = f.write_all(self.code().as_bytes());
        drop(f);
        let result = written.and_then(|_| fs::rename(&tmp, path));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hardware_is_labelled_or_omitted_in_both_languages() {
        let mut c = crate::catalog::demo_cameras(1).remove(0);
        assert_eq!(
            Lang::EnGb.camera_label(&c, false),
            "Model C500 - Hardware version 1.0"
        );
        assert_eq!(
            Lang::Id.camera_label(&c, false),
            "Model C500 - Versi perangkat keras 1.0"
        );
        assert_eq!(Lang::Id.camera_label(&c, true), "C500 · Versi hardware 1.0");
        c.hardware_version = None;
        assert_eq!(Lang::EnGb.camera_label(&c, false), "Model C500");
    }
    #[test]
    fn both_languages_round_trip_without_account_data() {
        let path = std::env::temp_dir()
            .join(format!(
                "wintapo-lang-{}",
                tapo_core::Session::default().term_id
            ))
            .join("language.txt");
        assert_eq!(Lang::load(Some(&path)), Lang::EnGb);
        for l in [Lang::Id, Lang::EnGb] {
            l.save(&path).unwrap();
            assert_eq!(fs::read_to_string(&path).unwrap(), l.code());
            assert_eq!(Lang::load(Some(&path)), l);
        }
        fs::write(&path, b"invalid").unwrap();
        assert_eq!(Lang::load(Some(&path)), Lang::EnGb);
        fs::remove_file(&path).unwrap();
        fs::remove_dir(path.parent().unwrap()).unwrap();
    }
    #[test]
    fn uk_calendar_and_plural_forms() {
        let d = time::Date::from_calendar_date(2026, time::Month::December, 26).unwrap();
        assert_eq!(Lang::EnGb.date(d), "26 Dec 2026");
        assert_eq!(Lang::Id.date(d), "26 Des 2026");
        assert_eq!(Notice::New(1).render(Lang::EnGb), "1 new camera added.");
        assert_eq!(Notice::New(7).render(Lang::EnGb), "7 new cameras added.");
        assert_eq!(
            Notice::Synced(0).render(Lang::EnGb),
            "Sync complete. 0 cameras."
        );
        assert_eq!(Lang::Id.other().other(), Lang::Id);
    }
}
