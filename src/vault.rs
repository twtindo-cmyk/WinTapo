//! Only an explicitly remembered cloud session is stored. Passwords and MFA
//! codes are never accepted by this module. No file fallback.
use tapo_core::Session;
use windows_sys::Win32::Security::Credentials::*;
use zeroize::Zeroizing;

const TARGET: &str = "WinTapo/Tapo/v1";
const LEGACY_TARGET: &str = "Sorot/Tapo/v1";
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn load() -> Option<Session> {
    load_with_migration(TARGET, LEGACY_TARGET)
}
pub fn save(s: &Session) -> bool {
    let ok = write(TARGET, s);
    if ok {
        let _ = erase(LEGACY_TARGET);
    }
    ok
}
pub fn forget() -> bool {
    let a = erase(TARGET);
    let b = erase(LEGACY_TARGET);
    a && b
}

fn load_with_migration(primary: &str, legacy: &str) -> Option<Session> {
    if let Some(s) = read(primary) {
        return Some(s);
    }
    let s = read(legacy)?;
    if write(primary, &s) {
        let _ = erase(legacy);
    }
    Some(s)
}

fn write(key: &str, s: &Session) -> bool {
    if !s.valid() {
        return false;
    }
    let Ok(blob) = serde_json::to_vec(s) else {
        return false;
    };
    let mut blob = Zeroizing::new(blob);
    if blob.len() > CRED_MAX_CREDENTIAL_BLOB_SIZE as usize {
        return false;
    }
    let mut key = wide(key);
    let mut user = wide("WinTapo");
    let cred = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: key.as_mut_ptr(),
        UserName: user.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        CredentialBlobSize: blob.len() as u32,
        CredentialBlob: blob.as_mut_ptr(),
        ..Default::default()
    };
    // CredWrite copies the provided buffers before returning.
    unsafe { CredWriteW(&cred, 0) != 0 }
}
fn read(key: &str) -> Option<Session> {
    let mut ptr = std::ptr::null_mut();
    unsafe {
        if CredReadW(wide(key).as_ptr(), CRED_TYPE_GENERIC, 0, &mut ptr) == 0 || ptr.is_null() {
            return None;
        }
        let c = &*ptr;
        let result = if !c.CredentialBlob.is_null()
            && c.CredentialBlobSize <= CRED_MAX_CREDENTIAL_BLOB_SIZE
        {
            serde_json::from_slice::<Session>(std::slice::from_raw_parts(
                c.CredentialBlob,
                c.CredentialBlobSize as usize,
            ))
            .ok()
        } else {
            None
        };
        CredFree(ptr.cast());
        result.filter(Session::valid)
    }
}
fn erase(key: &str) -> bool {
    unsafe {
        CredDeleteW(wide(key).as_ptr(), CRED_TYPE_GENERIC, 0) != 0
            || windows_sys::Win32::Foundation::GetLastError()
                == windows_sys::Win32::Foundation::ERROR_NOT_FOUND
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_session_is_rejected() {
        assert!(!write("WinTapo/Dummy", &Session::default()));
    }
    #[test]
    fn isolated_dummy_roundtrip() {
        let s = Session {
            token: Some("dummy-local".into()),
            cipc: Some("https://dummy.tplinkcloud.com".into()),
            wap_v2: Some("https://fake.tplinkcloud.com".into()),
            app_server: Some("https://dummy.tplinknbu.com".into()),
            ..Default::default()
        };
        let legacy = format!("WinTapo/TestLegacy/{}", s.term_id);
        let key = format!("WinTapo/Test/{}", s.term_id);
        assert!(write(&legacy, &s));
        let migrated = load_with_migration(&key, &legacy);
        assert!(migrated.is_some_and(|v| v.term_id == s.term_id && v.token == s.token));
        assert!(read(&legacy).is_none());
        let got = read(&key);
        assert!(erase(&key));
        assert!(read(&key).is_none());
        assert!(got.is_some_and(|v| v.term_id == s.term_id && v.token == s.token));
    }
}
