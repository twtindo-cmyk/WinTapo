//! Local UI preferences stored separately from credentials under %LOCALAPPDATA%\WinTapo.
//! Camera order and pause state store only SHA-256 digests of device IDs.
use crate::visibility;
use std::{
    collections::{BTreeSet, HashSet},
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    #[default]
    System,
    Dark,
    Light,
}

impl ThemeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "dark" => Self::Dark,
            "light" => Self::Light,
            _ => Self::System,
        }
    }
    pub fn is_dark(self, system_light: bool) -> bool {
        match self {
            Self::Dark => true,
            Self::Light => false,
            Self::System => !system_light,
        }
    }
}

fn write_atomic(path: &Path, text: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = visibility::temporary_path(path);
    let mut file = fs::File::create_new(&tmp)?;
    let written = file
        .write_all(text.as_bytes())
        .and_then(|_| file.sync_all());
    drop(file);
    let result = written.and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

pub fn load_theme() -> ThemeMode {
    visibility::appdata_file("theme.txt")
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|s| ThemeMode::parse(&s))
        .unwrap_or_default()
}

pub fn save_theme(mode: ThemeMode) -> io::Result<()> {
    write_atomic(&visibility::appdata_file("theme.txt")?, mode.as_str())
}

pub fn load_remember_paused() -> bool {
    visibility::appdata_file("remember-paused.txt")
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .is_some_and(|s| matches!(s.trim(), "1" | "true" | "on"))
}

pub fn save_remember_paused(remember: bool) -> io::Result<()> {
    write_atomic(
        &visibility::appdata_file("remember-paused.txt")?,
        if remember { "1" } else { "0" },
    )
}

pub fn load_paused() -> io::Result<BTreeSet<String>> {
    visibility::read_set(&visibility::appdata_file("paused-v1.txt")?)
}

pub fn save_paused(paused: &BTreeSet<String>) -> io::Result<()> {
    visibility::write_set(&visibility::appdata_file("paused-v1.txt")?, paused)
}

fn read_order(path: &Path) -> io::Result<Vec<String>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for line in text.lines() {
        if !visibility::valid(line) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if seen.insert(line) {
            out.push(line.to_owned());
        }
    }
    Ok(out)
}

fn write_order(path: &Path, order: &[String]) -> io::Result<()> {
    if !order.iter().all(|h| visibility::valid(h)) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    read_order(path)?;
    let mut seen = HashSet::new();
    let mut text = String::with_capacity(order.len() * 65);
    for hash in order {
        if seen.insert(hash.as_str()) {
            text.push_str(hash);
            text.push('\n');
        }
    }
    write_atomic(path, &text)
}

pub fn load_order() -> io::Result<Vec<String>> {
    read_order(&visibility::appdata_file("order-v1.txt")?)
}

pub fn save_order(order: &[String]) -> io::Result<()> {
    write_order(&visibility::appdata_file("order-v1.txt")?, order)
}

/// Detect whether Windows apps are configured to use Light mode.
pub fn windows_prefers_light() -> bool {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Registry::{
            RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD,
        };
        let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let value: Vec<u16> = "AppsUseLightTheme"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut data: u32 = 0;
        let mut len: u32 = std::mem::size_of::<u32>() as u32;
        let status = RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast(),
            &mut len,
        );
        status == 0 && data == 1
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Resolve the real Windows Desktop folder (including redirected paths such as D:\Users\...\Desktop).
pub fn desktop_dir() -> PathBuf {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::{
            System::Com::CoTaskMemFree,
            UI::Shell::{FOLDERID_Desktop, SHGetKnownFolderPath},
        };
        let mut ptr = std::ptr::null_mut();
        if SHGetKnownFolderPath(&FOLDERID_Desktop, 0, std::ptr::null_mut(), &mut ptr) == 0
            && !ptr.is_null()
        {
            let mut len = 0usize;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let path = PathBuf::from(String::from_utf16_lossy(slice));
            CoTaskMemFree(ptr.cast());
            if path.is_absolute() {
                return path;
            }
        }
    }
    if let Some(profile) = env::var_os("USERPROFILE") {
        let fallback = PathBuf::from(profile).join("Desktop");
        if fallback.is_absolute() {
            return fallback;
        }
    }
    env::temp_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_and_order_round_trip() -> io::Result<()> {
        assert_eq!(ThemeMode::parse("dark"), ThemeMode::Dark);
        assert_eq!(ThemeMode::parse("LIGHT"), ThemeMode::Light);
        assert_eq!(ThemeMode::parse("unknown"), ThemeMode::System);
        assert!(!ThemeMode::System.is_dark(true));
        assert!(ThemeMode::System.is_dark(false));
        assert!(ThemeMode::Dark.is_dark(true));
        assert!(!ThemeMode::Light.is_dark(false));

        let dir = visibility::temporary_path(&env::temp_dir().join("wintapo-prefs"));
        let order_path = dir.join("order-v1.txt");
        let a = visibility::key("cam-a");
        let b = visibility::key("cam-b");
        assert!(read_order(&order_path)?.is_empty());
        write_order(&order_path, &[a.clone(), b.clone(), a.clone()])?;
        assert_eq!(read_order(&order_path)?, vec![a, b]);
        assert!(write_order(&order_path, &["bad".into()]).is_err());
        fs::write(&order_path, b"invalid")?;
        assert!(read_order(&order_path).is_err());
        assert!(write_order(&order_path, &[]).is_err());
        fs::remove_file(order_path)?;
        fs::remove_dir(dir)?;

        let theme_file = visibility::temporary_path(&env::temp_dir().join("wintapo-theme.txt"));
        write_atomic(&theme_file, ThemeMode::Light.as_str())?;
        assert_eq!(
            ThemeMode::parse(&fs::read_to_string(&theme_file)?),
            ThemeMode::Light
        );
        fs::remove_file(theme_file)?;
        assert!(desktop_dir().is_absolute());
        Ok(())
    }
}
