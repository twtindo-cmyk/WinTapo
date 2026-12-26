//! Local camera visibility preferences contain only SHA-256 digests of device IDs.
use ring::digest::{digest, SHA256};
use std::{
    collections::BTreeSet,
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::SystemTime,
};

pub fn key(id: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &byte in digest(&SHA256, id.as_bytes()).as_ref() {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 15) as usize] as char);
    }
    out
}

pub(crate) fn appdata_file(name: &str) -> io::Result<PathBuf> {
    env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .map(|p| p.join("WinTapo").join(name))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "LOCALAPPDATA unavailable"))
}

fn path() -> io::Result<PathBuf> {
    appdata_file("hidden-v1.txt")
}

pub fn load() -> io::Result<BTreeSet<String>> {
    read_set(&path()?)
}

pub fn save(hidden: &BTreeSet<String>) -> io::Result<()> {
    write_set(&path()?, hidden)
}

pub(crate) fn valid(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub(crate) fn read_set(path: &Path) -> io::Result<BTreeSet<String>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        Err(e) => return Err(e),
    };
    if !text.lines().all(valid) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(text.lines().map(str::to_owned).collect())
}

pub(crate) fn temporary_path(path: &Path) -> PathBuf {
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    path.with_extension(format!("{}.{now}.tmp", std::process::id()))
}

pub(crate) fn write_set(path: &Path, hidden: &BTreeSet<String>) -> io::Result<()> {
    if !hidden.iter().all(|hash| valid(hash)) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    // Preserve unreadable or malformed preferences even if the UI fell back to an empty set.
    read_set(path)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut text = String::with_capacity(hidden.len() * 65);
    for hash in hidden {
        text.push_str(hash);
        text.push('\n');
    }
    let tmp = temporary_path(path);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_protect_invalid_preferences() -> io::Result<()> {
        let dir = temporary_path(&env::temp_dir().join("wintapo-visibility"));
        let path = dir.join("hidden-v1.txt");
        assert!(read_set(&path)?.is_empty());
        let hash = key("abc");
        assert_eq!(
            hash,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let mut hidden = BTreeSet::from([hash.clone(), key("other")]);
        write_set(&path, &hidden)?;
        assert_eq!(read_set(&path)?, hidden);
        hidden.remove(&key("other"));
        write_set(&path, &hidden)?;
        assert!(write_set(&path, &BTreeSet::from(["abc".into()])).is_err());
        assert_eq!(fs::read_to_string(&path)?, format!("{hash}\n"));
        write_set(&path, &BTreeSet::new())?;
        assert!(read_set(&path)?.is_empty());
        fs::write(&path, b"!")?;
        assert_eq!(
            read_set(&path).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert!(write_set(&path, &hidden).is_err());
        assert_eq!(fs::read(&path)?, b"!");
        fs::remove_file(path)?;
        fs::remove_dir(dir)
    }
}
