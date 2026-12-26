//! Short-lived network operations stay off the UI thread. One operation at a
//! time per window. Results belong to that session and are dropped at logout.
use crate::i18n::Msg;
use std::sync::mpsc::{sync_channel, Receiver};
use tapo_core::{Alert, Camera, Clip, Cloud, Error, Session};
use zeroize::Zeroizing;

pub enum Action {
    Login(String, Zeroizing<String>, tapo_core::Verification),
    Code(Cloud, Zeroizing<String>),
    Resume(Session),
    Refresh(Cloud),
    Control(Cloud, String, Command),
    ProbePtz(Cloud, String),
    QueryState(Cloud, String),
    History(Cloud),
    Clips(Cloud, String, String),
}
#[derive(Clone, Copy)]
pub enum Command {
    Move(i32, i32),
    Privacy(bool),
    Led(bool),
}
pub enum Reply {
    SignedIn(Cloud, Vec<Camera>),
    NeedCode(Cloud, Msg),
    Cameras(Vec<Camera>),
    Control(String, Command),
    Ptz(String, Option<bool>),
    State(String, Option<bool>, Option<bool>),
    Alerts(Vec<Alert>),
    Clips(String, String, Vec<Clip>),
    Failed(Msg),
}

pub fn launch(ctx: egui::Context, action: Action) -> Receiver<Reply> {
    let (tx, rx) = sync_channel(1);
    std::thread::spawn(move || {
        let result = action.run().unwrap_or_else(|e| Reply::Failed(message(&e)));
        let _ = tx.send(result);
        ctx.request_repaint();
    });
    rx
}
fn signed(c: Cloud) -> Result<Reply, Error> {
    let cams = c.cameras()?;
    Ok(Reply::SignedIn(c, cams))
}
impl Action {
    fn run(self) -> Result<Reply, Error> {
        Ok(match self {
            Action::Login(email, password, verification) => {
                let mut cloud = Cloud::new(Session::default())?;
                let result = cloud.login_with_verification(email.trim(), &password, verification);
                drop(password);
                match result {
                    Ok(()) => signed(cloud)?,
                    Err(Error::MfaRequired { .. }) => Reply::NeedCode(cloud, crate::i18n::EMPTY),
                    Err(e) => return Err(e),
                }
            }
            Action::Code(mut cloud, mut code) => {
                code.retain(|c| !c.is_whitespace() && c != '-');
                let r = cloud.complete_mfa(&code);
                drop(code);
                match r {
                    Ok(()) => signed(cloud)?,
                    Err(e) if cloud.awaiting_code() => Reply::NeedCode(cloud, message(&e)),
                    Err(e) => return Err(e),
                }
            }
            Action::Resume(s) => signed(Cloud::new(s)?)?,
            Action::Refresh(c) => Reply::Cameras(c.cameras()?),
            Action::Control(c, id, cmd) => {
                let res = match cmd {
                    Command::Move(x, y) => c.move_motor(&id, x, y),
                    Command::Privacy(on) => c.set_privacy(&id, on),
                    Command::Led(on) => c.set_led(&id, on),
                };
                res.map_err(device_http_as_camera)?;
                Reply::Control(id, cmd)
            }
            Action::ProbePtz(c, id) => {
                let res = c.probe_ptz(&id);
                Reply::Ptz(id, res)
            }
            Action::QueryState(c, id) => {
                let (privacy, led) = c.device_state(&id);
                Reply::State(id, privacy, led)
            }
            Action::History(c) => {
                let start = (time::OffsetDateTime::now_utc().unix_timestamp() - 86400) * 1000;
                let mut history = Vec::new();
                for page in 0..10 {
                    let batch = c.alerts(start, page)?;
                    let done = batch.len() < 50;
                    let before = history.len();
                    for a in batch {
                        if !history
                            .iter()
                            .any(|b: &Alert| !a.id.is_empty() && b.id == a.id)
                        {
                            history.push(a);
                        }
                    }
                    if done || before == history.len() {
                        break;
                    }
                }
                history.sort_by_key(|r| std::cmp::Reverse(r.time_ms));
                Reply::Alerts(history)
            }
            Action::Clips(c, id, date) => {
                let mut clips = c.clips(&id, &date).map_err(device_http_as_camera)?;
                clips.retain(|cl| cl.start > 0 && cl.end > cl.start);
                clips.sort_by_key(|cl| std::cmp::Reverse(cl.start));
                Reply::Clips(id, date, clips)
            }
        })
    }
}
/// Shared-device gateways can reject unsupported/unpermitted passthrough calls
/// with HTTP 400 or 403 even while the account session itself is healthy.
fn device_http_as_camera(e: Error) -> Error {
    match &e {
        Error::Http(h) if h.status().is_some_and(|s| matches!(s.as_u16(), 400 | 403)) => {
            Error::Camera {
                method: "services-sync".into(),
                code: -403,
            }
        }
        _ => e,
    }
}
/// Never send server messages or URLs (which may contain session data) to the UI.
fn message(e: &Error) -> Msg {
    match e {
        Error::Http(h) if h.status().is_some_and(|v| matches!(v.as_u16(), 401 | 403)) => Msg(
            "Sesi ditolak. Silakan masuk lagi.",
            "Session rejected. Please sign in again.",
        ),
        Error::Http(h) if h.is_timeout() => Msg(
            "Server terlalu lama merespons. Periksa internet lalu ulangi.",
            "The server took too long. Check your connection and try again.",
        ),
        Error::Http(_) | Error::Io(_) => Msg(
            "Belum bisa menjangkau Tapo. Periksa koneksi internet.",
            "Could not reach Tapo. Check your internet connection.",
        ),
        Error::Auth(reason) if reason == "incomplete service discovery" => Msg(
            "Server kamera tidak ditemukan. Coba lagi nanti.",
            "Could not locate the camera service. Try again later.",
        ),
        Error::Auth(reason) if reason == "verification rejected" => Msg(
            "Tapo menolak verifikasi. Cek kode terbaru atau masuk lagi.",
            "Tapo rejected verification. Check the latest code or sign in again.",
        ),
        Error::Auth(reason) if reason == "MFA request denied" => Msg(
            "Kode verifikasi belum bisa dikirim. Coba lagi nanti.",
            "The verification code could not be sent. Try again later.",
        ),
        Error::Auth(reason) if reason == "email MFA unavailable" => Msg(
            "Email tidak tersedia. Pilih aplikasi Tapo.",
            "Email is unavailable. Select the Tapo app.",
        ),
        Error::Auth(reason) if reason == "unsupported MFA type" => Msg(
            "Metode verifikasi akun ini belum didukung.",
            "This verification method is not supported yet.",
        ),
        Error::Auth(_) => Msg(
            "Login gagal. Periksa TP-Link ID, kata sandi, atau status akun.",
            "Sign-in failed. Check your TP-Link ID, password and account status.",
        ),
        Error::Camera { .. } => Msg(
            "Kamera menolak perintah. Periksa izin akun atau dukungan model.",
            "Camera rejected the request. Check permissions and model support.",
        ),
        Error::Json(_) => Msg(
            "Format respons Tapo belum didukung.",
            "This Tapo response format is not supported yet.",
        ),
        _ => Msg(
            "Permintaan gagal. Periksa akun atau sesi Tapo lalu coba lagi.",
            "Request failed. Check your Tapo account or session and try again.",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_fields_never_become_messages() {
        for e in [
            Error::Auth("token-PRIVATE".into()),
            Error::Cloud("secret-PRIVATE".into()),
            Error::MfaRequired {
                process_id: "PRIVATE".into(),
                email: "PRIVATE".into(),
            },
        ] {
            let Msg(id, en) = message(&e);
            assert!(!id.contains("PRIVATE") && !en.contains("PRIVATE"));
        }
    }
}
