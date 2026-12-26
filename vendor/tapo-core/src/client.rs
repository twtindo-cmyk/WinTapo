//! Authenticated TP-Link cloud client: login (+MFA), session, signed WAP requests.

use crate::error::{Error, Result};
use crate::sign::sign;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

/// JSON error codes arrive as either a string ("0", "-20677") or a number (0); normalise to a bare string.
pub(crate) fn code_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

pub const APP_NAME: &str = "TP-Link_Tapo_Android";
pub const APP_VER: &str = "3.22.503";
const WAP: &str = "https://n-wap.i.tplinkcloud.com";
const ALT_WAP: &str = "https://n-wap-gw.tplinkcloud.com";

/// Only first-party HTTPS origins may receive credentials. An advertised http
/// endpoint is upgraded before use and is never contacted in clear text.
fn origin(input: &str, account: bool) -> Option<String> {
    let mut u = reqwest::Url::parse(input).ok()?;
    if !u.username().is_empty()
        || u.password().is_some()
        || u.query().is_some()
        || u.fragment().is_some()
        || !matches!(u.scheme(), "https" | "http")
        || u.port().is_some()
        || u.path() != "/"
    {
        return None;
    }
    u.set_scheme("https").ok()?;
    let domain = u.domain()?;
    let valid = domain.ends_with(".tplinkcloud.com")
        || domain.ends_with(".tplinkcloud.com.cn")
        || (!account
            && (domain.ends_with(".tplinknbu.com")
                || domain.ends_with(".tapo.com")
                || domain.ends_with(".tplinkra.com")));
    valid.then(|| u.origin().ascii_serialization())
}
fn result_code(r: &Value) -> Option<i64> {
    r.get("error_code")
        .or_else(|| r.get("errorCode"))
        .map(|v| code_str(v).parse().unwrap_or(-1))
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Verification {
    #[default]
    App,
    Email,
}

impl Verification {
    fn method(self, r: &Value) -> Result<u8> {
        let Some(types) = r["supportedMFATypes"].as_array().filter(|a| !a.is_empty()) else {
            // Older regions omit the list when only email is available.
            return Ok(2);
        };
        let supports = |n| types.iter().any(|s| code_str(s) == n);
        if self == Self::App && supports("1") {
            Ok(1)
        } else if supports("2") {
            Ok(2)
        } else if self == Self::Email && supports("1") {
            Err(Error::Auth("email MFA unavailable".into()))
        } else {
            Err(Error::Auth("unsupported MFA type".into()))
        }
    }
}

/// Persistable session. Serialize to keep the user signed in between runs (contains the cloud token).
#[derive(Clone, Serialize, Deserialize)]
pub struct Session {
    pub term_id: String,
    #[serde(default)]
    pub token: Option<String>,
    #[serde(default)]
    pub wap_v2: Option<String>,
    #[serde(default)]
    pub cipc: Option<String>,
    #[serde(default)]
    pub app_server: Option<String>,
}

impl Default for Session {
    fn default() -> Self {
        // MFA trusts this terminal id, so a persisted session keeps it stable.
        Session {
            term_id: Uuid::new_v4().simple().to_string().to_uppercase(),
            token: None,
            wap_v2: None,
            cipc: None,
            app_server: None,
        }
    }
}

impl Session {
    pub fn logged_in(&self) -> bool {
        self.token
            .as_deref()
            .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_graphic()))
            && self.app_server.is_some()
    }
    pub fn valid(&self) -> bool {
        let safe = |v: &Option<String>, login| {
            v.as_deref()
                .is_some_and(|s| origin(s, login).as_deref() == Some(s))
        };
        self.logged_in()
            && !self.term_id.is_empty()
            && self
                .term_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            && safe(&self.app_server, false)
            && safe(&self.cipc, false)
            && safe(&self.wap_v2, true)
    }
}

#[derive(Clone)]
struct PendingMfa {
    base: String,
    method: u8,
    email: String,
    process_id: String,
}

#[cfg(test)]
type WapFixture = std::sync::Arc<dyn Fn(&str, &str, &Value, bool) -> Result<Value> + Send + Sync>;

#[derive(Clone)]
pub struct Cloud {
    #[cfg(test)]
    fixture: Option<WapFixture>,
    http: Client,
    pub session: Session,
    pending: Option<PendingMfa>,
    pub(crate) use_v1: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Cloud {
    /// Build a client that trusts both public CAs and TP-Link's private CA (bundled).
    pub fn new(session: Session) -> Result<Self> {
        if session.token.is_some() && !session.valid() {
            return Err(Error::Auth("invalid saved session".into()));
        }
        let mut http = Client::builder()
            .user_agent("okhttp/4.11.0")
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(std::time::Duration::from_secs(7))
            .timeout(std::time::Duration::from_secs(18))
            .pool_max_idle_per_host(3);
        for cert in rustls_pemfile::certs(&mut &include_bytes!("../tplink_ca.pem")[..]).flatten() {
            if let Ok(c) = reqwest::Certificate::from_der(&cert) {
                http = http.add_root_certificate(c);
            }
        }
        Ok(Cloud {
            http: http.build()?,
            #[cfg(test)]
            fixture: None,
            session,
            pending: None,
            use_v1: Default::default(),
        })
    }

    pub(crate) fn http(&self) -> &Client {
        &self.http
    }
    pub(crate) fn token(&self) -> Result<&str> {
        self.session
            .token
            .as_deref()
            .ok_or_else(|| Error::Auth("not logged in".into()))
    }
    pub(crate) fn app_server(&self) -> Result<&str> {
        self.session
            .app_server
            .as_deref()
            .ok_or_else(|| Error::Auth("not logged in".into()))
    }
    pub(crate) fn cipc(&self) -> Result<&str> {
        self.session
            .cipc
            .as_deref()
            .ok_or_else(|| Error::Auth("not logged in".into()))
    }

    /// Headers the app-server (`/v1/things/...`, `/v2/things`) expects.
    pub(crate) fn app_headers(&self) -> Vec<(&'static str, String)> {
        vec![
            (
                "app-cid",
                format!("app:{APP_NAME}:{}", self.session.term_id),
            ),
            ("x-app-name", APP_NAME.into()),
            ("x-app-version", APP_VER.into()),
            ("x-term-id", self.session.term_id.clone()),
            ("x-ospf", "Android 14".into()),
            ("x-net-type", "wifi".into()),
            ("x-strict", "0".into()),
            ("x-locale", "en_US".into()),
            ("User-Agent", format!("{APP_NAME}/{APP_VER}")),
        ]
    }

    /// Signed WAP POST. `base` is WAP or the post-login wap_v2; returns the `result` object.
    fn wap(&self, base: &str, path: &str, payload: Value, with_token: bool) -> Result<Value> {
        if origin(base, true).as_deref() != Some(base) {
            return Err(Error::Auth("invalid account service".into()));
        }
        #[cfg(test)]
        if let Some(f) = &self.fixture {
            return f(base, path, &payload, with_token);
        }
        let mut query = vec![
            ("appName", APP_NAME.to_string()),
            ("appVer", APP_VER.to_string()),
            ("netType", "wifi".into()),
            ("termID", self.session.term_id.clone()),
            ("ospf", "Android 14".into()),
            ("brand", "TPLINK".into()),
            ("locale", "en_US".into()),
            ("model", "pc".into()),
            ("termName", "Tapo PC Client".into()),
            ("termMeta", "1".into()),
        ];
        if with_token {
            query.push(("token", self.token()?.to_string()));
        }
        let body = serde_json::to_vec(&payload)?;
        let (md5, auth) = sign(&body, path, &Uuid::new_v4().to_string());
        let r: Value = self
            .http
            .post(format!("{base}{path}"))
            .query(&query)
            .header("Content-Type", "application/json; charset=UTF-8")
            .header("Content-MD5", md5)
            .header("X-Authorization", auth)
            .body(body)
            .send()?
            .error_for_status()?
            .json()?;
        if result_code(&r) != Some(0) {
            return Err(Error::Cloud("cloud request rejected".into()));
        }
        Ok(r.get("result").cloned().unwrap_or(Value::Null))
    }

    pub(crate) fn wap_v2(&self, path: &str, payload: Value) -> Result<Value> {
        let base = self
            .session
            .wap_v2
            .clone()
            .ok_or_else(|| Error::Auth("not logged in".into()))?;
        self.wap(&base, path, payload, true)
    }

    /// Start login. On success the session is populated; if MFA is on, returns `Error::MfaRequired`
    /// (the app or email code has already been requested) — then call [`Self::complete_mfa`].
    pub fn login(&mut self, email: &str, password: &str) -> Result<()> {
        self.login_with_verification(email, password, Verification::App)
    }

    /// Request at most one code. An explicit email choice must never trigger a push.
    pub fn login_with_verification(
        &mut self,
        email: &str,
        password: &str,
        verification: Verification,
    ) -> Result<()> {
        self.pending = None;
        let creds = json!({
            "appType": APP_NAME, "cloudUserName": email, "cloudPassword": password,
            "terminalUUID": self.session.term_id,
        });
        let login_body = json!({
            "appType": APP_NAME, "cloudUserName": email, "cloudPassword": password,
            "terminalUUID": self.session.term_id, "appVersion": APP_VER, "platform": "Android 14",
            "refreshTokenNeeded": false, "supportBindAccount": false, "terminalMeta": "1",
            "terminalName": "WinTapo Windows",
        });
        let call = |base: &str| self.wap(base, "/api/v2/account/login", login_body.clone(), false);
        let mut base = WAP.to_owned();
        let mut r = match call(&base) {
            Err(Error::Http(err)) if err.is_connect() => {
                base = ALT_WAP.to_owned();
                call(&base)?
            }
            other => other?,
        };
        if result_code(&r) == Some(-20212) {
            base = r["appServerUrl"]
                .as_str()
                .and_then(|s| origin(s, true))
                .ok_or_else(|| Error::Auth("unrecognized regional login service".into()))?;
            r = call(&base)?;
        }
        self.session.wap_v2 = Some(base.clone());
        if result_code(&r) == Some(-20677)
            || r["MFAProcessId"].as_str().is_some_and(|id| !id.is_empty())
        {
            let method = verification.method(&r)?;
            let path = if method == 1 {
                "/api/v2/account/getPushVC4TerminalMFA"
            } else {
                "/api/v2/account/getEmailVC4TerminalMFA"
            };
            let reply = self.wap(&base, path, creds, false)?;
            if result_code(&reply).is_some_and(|code| code != 0) {
                return Err(Error::Auth("MFA request denied".into()));
            }
            let process_id = r["MFAProcessId"]
                .as_str()
                .filter(|id| !id.is_empty())
                .or_else(|| reply["MFAProcessId"].as_str().filter(|id| !id.is_empty()))
                .ok_or_else(|| Error::Auth("missing MFA process".into()))?
                .to_owned();
            let mail = r
                .get("email")
                .and_then(Value::as_str)
                .unwrap_or(email)
                .to_string();
            self.pending = Some(PendingMfa {
                base,
                method,
                email: email.to_string(),
                process_id: process_id.clone(),
            });
            return Err(Error::MfaRequired {
                process_id,
                email: mail,
            });
        }
        self.finish_login(r)
    }

    pub fn mfa_via_app(&self) -> bool {
        self.pending.as_ref().is_some_and(|p| p.method == 1)
    }

    pub fn awaiting_code(&self) -> bool {
        self.pending.is_some()
    }

    /// Supply the verification code to finish an MFA login.
    pub fn complete_mfa(&mut self, code: &str) -> Result<()> {
        let p = self
            .pending
            .clone()
            .ok_or_else(|| Error::Auth("no MFA in progress".into()))?;
        let r = self.wap(
            &p.base,
            "/api/v2/account/checkMFACodeAndLogin",
            json!({
                "appType": APP_NAME, "cloudUserName": p.email, "code": code,
                "MFAProcessId": p.process_id, "MFAType": p.method,
                "supportBindAccount": false, "terminalBindEnabled": false,
            }),
            false,
        )?;
        if result_code(&r).is_some_and(|n| n != 0) {
            return Err(Error::Auth("verification rejected".into()));
        }
        self.finish_login(r)
    }

    fn finish_login(&mut self, r: Value) -> Result<()> {
        if result_code(&r).is_some_and(|code| code != 0) {
            return Err(Error::Auth("login rejected".into()));
        }
        let token = r
            .get("token")
            .and_then(Value::as_str)
            .filter(|t| !t.is_empty() && t.bytes().all(|b| b.is_ascii_graphic()))
            .ok_or_else(|| Error::Auth("no token".into()))?;
        // A code is consumed as soon as we have a token. A subsequent failure
        // to find the camera service must not prompt for the same code again.
        self.pending = None;
        self.session.token = Some(token.to_string());
        if let Some(regional) = r["appServerUrlV2"].as_str().and_then(|v| origin(v, true)) {
            self.session.wap_v2 = Some(regional);
        }
        let service = |id: &str| {
            self.wap_v2(
                "/api/v2/common/getAppServiceUrl",
                json!({"serviceIds":[id]}),
            )
        };
        let urls = match self.wap_v2(
            "/api/v2/common/getAppServiceUrl",
            json!({"serviceIds":["cipc.api.cloud","nbu.iot-app-server.app-v2"]}),
        ) {
            Ok(urls) => urls,
            Err(Error::Cloud(_)) => Value::Null,
            Err(e) => return Err(e),
        };
        let value = |data: &Value, id: &str| {
            data["serviceUrls"][id]
                .as_str()
                .and_then(|s| origin(s, false))
        };
        let cipc = value(&urls, "cipc.api.cloud").or_else(|| {
            let id = "cipc.api.cloud";
            service(id).ok().and_then(|data| value(&data, id))
        });
        let app = value(&urls, "nbu.iot-app-server.app-v2").or_else(|| {
            let id = "nbu.iot-app-server.app";
            service(id).ok().and_then(|data| value(&data, id))
        });
        self.session.cipc = cipc;
        self.session.app_server = app;
        if !self.session.valid() {
            return Err(Error::Auth("incomplete service discovery".into()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod auth_tests {
    use super::*;
    #[test]
    fn credentials_follow_only_safe_account_origins() {
        assert_eq!(
            origin("http://eu-wap.tplinkcloud.com/", true).unwrap(),
            "https://eu-wap.tplinkcloud.com"
        );
        for bad in [
            "https://invalid.example",
            "https://domain.tplinkcloud.com.example",
            "https://x.tplinkcloud.com:9090",
            "https://invalid@x.tplinkcloud.com",
            "file:///abc",
            "https://x.tplinkcloud.com/login",
            "https://x.tplinknbu.com",
        ] {
            assert!(origin(bad, true).is_none());
        }
        assert!(origin("https://iot.app.tplinknbu.com", false).is_some());
    }
    #[test]
    fn saved_session_only_allows_valid_origins() {
        let mut s = Session {
            token: Some("dummy".into()),
            wap_v2: Some(WAP.into()),
            app_server: Some("https://api.tplinknbu.com".into()),
            cipc: Some("https://cipc.tplinkcloud.com".into()),
            ..Default::default()
        };
        assert!(s.valid());
        s.wap_v2 = Some("http://api.tplinkcloud.com".into());
        assert!(!s.valid());
        s.wap_v2 = Some(WAP.into());
        s.app_server = Some("https://never.example".into());
        assert!(Cloud::new(s).is_err());
    }
    #[test]
    fn both_error_code_forms() {
        assert_eq!(result_code(&json!({"errorCode":"-20212"})), Some(-20212));
        assert_eq!(result_code(&json!({"error_code":-20677})), Some(-20677));
        assert_eq!(result_code(&json!({})), None);
    }
    #[test]
    fn prefer_app_when_supported_and_keep_email_fallback() {
        let method = |r: Value| Verification::App.method(&r).unwrap();
        assert_eq!(method(json!({"supportedMFATypes":[1,"2"]})), 1);
        assert_eq!(method(json!({"supportedMFATypes":[2,"1"]})), 1);
        assert_eq!(method(json!({"supportedMFATypes":["1"]})), 1);
        assert_eq!(method(json!({"supportedMFATypes":["2"]})), 2);
        assert_eq!(method(json!({})), 2);
    }
    #[test]
    fn manual_email_never_sends_an_unexpected_push() {
        for types in [json!([1, 2]), json!(["2", "1"]), json!([]), Value::Null] {
            assert_eq!(
                Verification::Email
                    .method(&json!({"supportedMFATypes":types}))
                    .unwrap(),
                2
            );
        }
        assert!(Verification::Email
            .method(&json!({"supportedMFATypes":[1]}))
            .is_err());
        assert!(Verification::App
            .method(&json!({"supportedMFATypes":[3]}))
            .is_err());
    }
    #[test]
    fn regional_mfa_and_service_discovery_with_offline_replies() {
        for method in [1, 2] {
            let mut client = Cloud::new(Session::default()).unwrap();
            client.fixture = Some(std::sync::Arc::new(
                move |base, path, params, with_token| {
                    let region = "https://regional.tplinkcloud.com";
                    if base == WAP {
                        assert!(path.ends_with("/login"));
                        assert!(!with_token);
                        return Ok(json!({"errorCode":"-20212","appServerUrl":region}));
                    }
                    assert_eq!(base, region);
                    match path.rsplit('/').next().unwrap() {
                        "login" => Ok(
                            json!({"errorCode":-20677,"supportedMFATypes":[2,1],"MFAProcessId":"sample"}),
                        ),
                        "getPushVC4TerminalMFA" if method == 1 => Ok(json!({"error_code":"0"})),
                        "getEmailVC4TerminalMFA" if method == 2 => Ok(json!({"errorCode":0})),
                        "checkMFACodeAndLogin" => {
                            assert!(!with_token);
                            assert_eq!(params["MFAType"], method);
                            assert_eq!(params["terminalBindEnabled"], false);
                            assert_eq!(params["MFAProcessId"], "sample");
                            if params["code"] == "fixture" {
                                Ok(json!({"errorCode":"0","token":"demo-session"}))
                            } else {
                                Ok(json!({"errorCode":-10}))
                            }
                        }
                        "getAppServiceUrl" => {
                            assert!(with_token);
                            if params["serviceIds"].as_array().unwrap().len() == 2 {
                                Ok(
                                    json!({"serviceUrls":{"cipc.api.cloud":"http://media.tplinkcloud.com/"}}),
                                )
                            } else {
                                assert_eq!(params["serviceIds"][0], "nbu.iot-app-server.app");
                                Ok(
                                    json!({"serviceUrls":{"nbu.iot-app-server.app":"https://device.tplinknbu.com"}}),
                                )
                            }
                        }
                        _ => panic!("unexpected fixture call"),
                    }
                },
            ));
            let choice = if method == 1 {
                Verification::App
            } else {
                Verification::Email
            };
            assert!(matches!(
                client.login_with_verification("user@example.invalid", "fixture", choice),
                Err(Error::MfaRequired { .. })
            ));
            assert_eq!(client.mfa_via_app(), method == 1);
            assert!(
                matches!(client.complete_mfa("invalid"), Err(Error::Auth(m)) if m == "verification rejected")
            );
            assert!(client.awaiting_code());
            assert!(!client.session.logged_in());
            client.complete_mfa("fixture").unwrap();
            assert!(client.session.valid());
            assert!(client.pending.is_none());
            assert_eq!(client.cipc().unwrap(), "https://media.tplinkcloud.com");
        }
    }
    #[test]
    fn accepted_code_is_consumed_even_if_discovery_is_offline() {
        let mut c = Cloud::new(Session::default()).unwrap();
        c.fixture = Some(std::sync::Arc::new(|_, path, _, _| {
            match path.rsplit('/').next().unwrap() {
                "login" => Ok(json!({"errorCode":-20677,"MFAProcessId":"example"})),
                "getEmailVC4TerminalMFA" => Ok(Value::Null),
                "checkMFACodeAndLogin" => Ok(json!({"token":"sample"})),
                "getAppServiceUrl" => Err(Error::Io(std::io::ErrorKind::TimedOut.into())),
                _ => unreachable!(),
            }
        }));
        assert!(matches!(
            c.login("user@example.invalid", "fixture"),
            Err(Error::MfaRequired { .. })
        ));
        assert!(matches!(c.complete_mfa("fixture"), Err(Error::Io(_))));
        assert!(!c.awaiting_code());
        assert!(!c.session.valid());
    }
    #[test]
    fn invalid_regional_origin_cannot_trigger_a_second_login() {
        let mut client = Cloud::new(Session::default()).unwrap();
        client.fixture = Some(std::sync::Arc::new(|base, _, _, _| {
            assert_eq!(base, WAP);
            Ok(json!({"errorCode":-20212,"appServerUrl":"https://example.invalid"}))
        }));
        assert!(matches!(
            client.login("user@example.invalid", "fixture"),
            Err(Error::Auth(_))
        ));
        assert!(client.session.token.is_none());
    }
    #[test]
    #[ignore = "opt-in HTTPS connectivity only, no account or credentials"]
    fn public_login_transport() {
        let c = Cloud::new(Session::default()).unwrap();
        let mut reachable = false;
        for base in [WAP, ALT_WAP] {
            match c.http.head(base).send() {
                Ok(response) => {
                    println!(
                        "{base} TLS verified, root HTTP status {}",
                        response.status()
                    );
                    reachable = true;
                }
                Err(e) => println!(
                    "{base} connect_error={} timeout={}",
                    e.is_connect(),
                    e.is_timeout()
                ),
            }
        }
        assert!(reachable);
    }
}
