use crate::i18n::{Lang, Msg, Notice, AUTO_SYNC, EMPTY};
use crate::{
    capture,
    catalog::{demo_cameras, Catalog},
    cloud::{self, Action, Command, Reply},
    prefs::{self, ThemeMode},
    stream::{Phase, Pool, Source},
    style::{self as st, Kind::*},
    talk::Talk,
    vault, visibility,
};
use egui::{pos2, vec2, Color32, Context, CursorIcon, Pos2, Rect, Sense, Ui, ViewportCommand};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    path::PathBuf,
    sync::{
        mpsc::{Receiver, TryRecvError},
        Arc,
    },
    time::{Duration, Instant},
};
use tapo_core::{Alert, Camera, Clip, Cloud};
use zeroize::Zeroizing;
mod layers;
mod login;
mod player;
mod wall;

fn sync_due(
    elapsed: Duration,
    regained_focus: bool,
    offline_visible: impl FnOnce() -> bool,
) -> bool {
    elapsed >= Duration::from_secs(300)
        || (regained_focus && elapsed >= Duration::from_secs(30))
        || (elapsed >= Duration::from_secs(60) && offline_visible())
}

#[test]
fn catalogue_sync_intervals() {
    let at = |seconds, focus, offline| sync_due(Duration::from_secs(seconds), focus, || offline);
    assert!(!at(29, true, true));
    assert!(at(30, true, false));
    assert!(!at(59, false, true));
    assert!(at(60, false, true));
    assert!(!at(299, false, false));
    assert!(at(300, false, false));
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layer {
    None,
    Add,
    Manage,
    Options,
    Events,
    SignOut,
    Privacy(bool),
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Panel {
    Controls,
    Clips,
}

pub struct App {
    gl: Option<Arc<eframe::glow::Context>>,
    pub(crate) kit: Option<crate::testkit::Kit>,
    account: Option<Cloud>,
    pending: Option<Cloud>,
    work: Option<Receiver<Reply>>,
    busy_note: Msg,
    pub(crate) lang: Lang,
    pub(crate) theme_mode: ThemeMode,
    theme_dark: bool,
    last_theme_check: Instant,
    settings_warning: bool,
    email: String,
    password: Zeroizing<String>,
    code: Zeroizing<String>,
    pub(crate) verification: tapo_core::Verification,
    remember: bool,
    remembered: bool,
    login_error: Msg,
    hero: Option<egui::TextureHandle>,
    pub(crate) demo: bool,
    pub(crate) catalog: Catalog,
    pub(crate) pool: Pool,
    pub(crate) size: usize,
    pub(crate) grid_menu_open: bool,
    pub(crate) hd: bool,
    pub(crate) pause: bool,
    pub(crate) remember_paused: bool,
    pub(crate) paused_cams: BTreeSet<String>,
    minimized: bool,
    listen: bool,
    talk: Option<Talk>,
    hold_blocked: bool,
    pub(crate) fullscreen: bool,
    pub(crate) panel: Panel,
    pub(crate) layer: Layer,
    popup: Option<(Notice, Instant)>,
    popup_text: Option<(String, Instant)>,
    date: time::Date,
    clips: Option<Vec<Clip>>,
    playing: Option<(i64, i64)>,
    alerts: Option<Vec<Alert>>,
    memory: crate::testkit::Usage,
    measured: Instant,
    now: time::OffsetDateTime,
    last_poll: Instant,
    auto_refresh: bool,
    pinned: bool,
    was_focused: bool,
    known_ptz: HashMap<String, bool>,
    probed_ptz: HashSet<String>,
    cam_privacy: HashMap<String, bool>,
    cam_led: HashMap<String, bool>,
    state_queried: HashSet<String>,
    drag_src: Option<String>,
    drag_over: Option<String>,
    drag_from_sidebar: bool,
    tile_last_pos: HashMap<String, Pos2>,
    tile_anim: HashMap<String, (Pos2, Pos2, Instant)>,
    pub(crate) capture_dir: PathBuf,
}
impl App {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        demo: Option<usize>,
        kit: Option<crate::testkit::Kit>,
        lang: Lang,
    ) -> Self {
        let isolated = demo.is_some() || kit.is_some();
        let theme_mode = if isolated {
            ThemeMode::Dark
        } else {
            prefs::load_theme()
        };
        let theme_dark = theme_mode.is_dark(prefs::windows_prefers_light());
        st::setup(&cc.egui_ctx, theme_dark);
        let remember_paused = if isolated {
            false
        } else {
            prefs::load_remember_paused()
        };
        let capture_dir = kit
            .as_ref()
            .map(|k| k.output_dir())
            .unwrap_or_else(prefs::desktop_dir);
        let remembered = !isolated && vault::load().is_some();
        let now = st::clock();
        let mut a = Self {
            gl: cc.gl.clone(),
            kit,
            account: None,
            pending: None,
            work: None,
            busy_note: EMPTY,
            lang,
            theme_mode,
            theme_dark,
            last_theme_check: Instant::now(),
            settings_warning: false,
            email: String::new(),
            password: Zeroizing::default(),
            code: Zeroizing::default(),
            verification: Default::default(),
            remember: false,
            remembered,
            login_error: EMPTY,
            hero: None,
            demo: false,
            catalog: Catalog::default(),
            pool: Pool::default(),
            size: 6,
            grid_menu_open: false,
            hd: true,
            pause: false,
            remember_paused,
            paused_cams: BTreeSet::new(),
            minimized: false,
            listen: false,
            talk: None,
            hold_blocked: false,
            fullscreen: false,
            panel: Panel::Controls,
            layer: Layer::None,
            popup: None,
            popup_text: None,
            date: now.date(),
            clips: None,
            playing: None,
            alerts: None,
            memory: Default::default(),
            measured: Instant::now() - Duration::from_secs(2),
            now,
            last_poll: Instant::now(),
            auto_refresh: true,
            pinned: false,
            was_focused: true,
            known_ptz: Default::default(),
            probed_ptz: Default::default(),
            cam_privacy: Default::default(),
            cam_led: Default::default(),
            state_queried: Default::default(),
            drag_src: None,
            drag_over: None,
            drag_from_sidebar: false,
            tile_last_pos: Default::default(),
            tile_anim: Default::default(),
            capture_dir,
        };
        if let Some(n) = demo {
            a.enter_demo(n);
        } else if remembered {
            a.resume(&cc.egui_ctx);
        }
        a
    }
    fn resume(&mut self, ctx: &Context) {
        if let Some(session) = vault::load() {
            self.remember = true;
            self.send(
                ctx,
                Action::Resume(session),
                Msg("Memeriksa sesi", "Checking session"),
            );
        } else {
            self.remembered = false;
            self.login_error = Msg(
                "Sesi tidak tersedia. Silakan masuk lagi.",
                "No saved session. Please sign in again.",
            );
        }
    }
    fn send(&mut self, ctx: &Context, action: Action, note: Msg) {
        if self.work.is_none() && !self.demo && self.kit.is_none() {
            self.work = Some(cloud::launch(ctx.clone(), action));
            self.busy_note = note;
            self.login_error = EMPTY;
        }
    }
    fn refresh(&mut self, ctx: &Context) {
        if self.demo {
            self.note(Msg(
                "Daftar demo sudah terbaru.",
                "The demo camera list is up to date.",
            ));
        } else if let Some(c) = self.account.clone() {
            self.send(
                ctx,
                Action::Refresh(c),
                Msg("Menyinkronkan", "Syncing cameras"),
            );
        }
        self.last_poll = Instant::now();
    }
    fn apply_list(&mut self, mut cameras: Vec<Camera>) {
        for cam in &mut cameras {
            if let Some(&ptz) = self.known_ptz.get(&cam.id) {
                cam.ptz = ptz;
            }
        }
        let before = self.catalog.selected.clone();
        self.catalog.demo = self.demo;
        self.catalog.replace(cameras, self.size);
        if before != self.catalog.selected {
            self.reset_player();
        }
        self.last_poll = Instant::now();
    }
    pub(crate) fn enter_demo(&mut self, n: usize) {
        self.work = None;
        self.pending = None;
        self.clear_inputs();
        self.hero = None;
        self.demo = true;
        self.account = None;
        self.login_error = EMPTY;
        self.catalog = Catalog::default();
        self.apply_list(demo_cameras(n));
    }
    fn clear_inputs(&mut self) {
        self.email.clear();
        self.password = Zeroizing::default();
        self.code = Zeroizing::default();
    }
    fn note(&mut self, n: impl Into<Notice>) {
        self.popup_text = None;
        self.popup = Some((n.into(), Instant::now()));
    }
    pub(crate) fn note_text(&mut self, msg: String) {
        self.popup = None;
        self.popup_text = Some((msg, Instant::now()));
    }
    pub(crate) fn set_theme_mode(&mut self, ctx: &Context, mode: ThemeMode) {
        self.theme_mode = mode;
        let dark = mode.is_dark(prefs::windows_prefers_light());
        if dark != self.theme_dark {
            self.theme_dark = dark;
            st::apply_theme(ctx, dark);
        }
        if !self.demo && self.kit.is_none() {
            let _ = prefs::save_theme(mode);
        }
        ctx.request_repaint();
    }
    pub(crate) fn is_cam_paused(&self, id: &str) -> bool {
        !self.paused_cams.is_empty() && self.paused_cams.contains(&visibility::key(id))
    }
    pub(crate) fn toggle_cam_pause(&mut self, id: &str) {
        let k = visibility::key(id);
        if !self.paused_cams.remove(&k) {
            self.paused_cams.insert(k);
        }
        if self.remember_paused && !self.demo && self.kit.is_none() {
            let _ = prefs::save_paused(&self.paused_cams);
        }
    }
    pub(crate) fn set_remember_paused(&mut self, remember: bool) {
        self.remember_paused = remember;
        if !self.demo && self.kit.is_none() {
            let _ = prefs::save_remember_paused(remember);
            if remember {
                let _ = prefs::save_paused(&self.paused_cams);
            } else {
                let _ = prefs::save_paused(&BTreeSet::new());
            }
        }
    }
    pub(crate) fn swap_cameras(&mut self, src_id: &str, dst_id: &str) {
        if self.catalog.swap_order(src_id, dst_id, self.size) {
            if !self.demo && self.kit.is_none() {
                let _ = prefs::save_order(&self.catalog.order);
            }
            self.tile_anim.clear();
        }
    }
    pub(crate) fn reset_camera_order(&mut self) {
        self.catalog.reset_order(self.size);
        if !self.demo && self.kit.is_none() {
            let _ = prefs::save_order(&[]);
        }
        self.tile_anim.clear();
        self.note(Msg("Urutan kamera dikembalikan.", "Camera order reset."));
    }
    pub(crate) fn take_screenshot(&mut self, c: &Camera) {
        let Some(frame) = self.pool.get(&c.id).and_then(|j| j.latest_frame()) else {
            self.note(Msg(
                "Tunggu gambar tampil untuk mengambil screenshot.",
                "Wait for video before taking a screenshot.",
            ));
            return;
        };
        let name = self.catalog.name(c, self.lang).to_string();
        match capture::save_png(&self.capture_dir, &name, &frame) {
            Ok(path) => {
                let file = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("screenshot.png");
                let msg = match self.lang {
                    Lang::Id => format!("Screenshot disimpan ke Desktop: {file}"),
                    Lang::EnGb => format!("Screenshot saved to Desktop: {file}"),
                };
                self.note_text(msg);
            }
            Err(_) => self.note(Msg(
                "Gagal menyimpan screenshot.",
                "Could not save screenshot.",
            )),
        }
    }
    pub(crate) fn toggle_record(&mut self, c: &Camera) {
        let Some(job) = self.pool.get(&c.id) else {
            self.note(Msg(
                "Video belum aktif untuk direkam.",
                "Video is not playing yet.",
            ));
            return;
        };
        if job.recording_elapsed().is_some() {
            if let Some(path) = job.stop_recording() {
                let file = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("recording.mp4");
                let msg = match self.lang {
                    Lang::Id => format!("Rekaman MP4 disimpan ke Desktop: {file}"),
                    Lang::EnGb => format!("Recording saved to Desktop: {file}"),
                };
                self.note_text(msg);
            } else {
                self.note(Msg(
                    "Menunggu keyframe berikutnya; tidak ada video yang direkam.",
                    "No video frames recorded yet.",
                ));
            }
            return;
        }
        let name = self.catalog.name(c, self.lang).to_string();
        let path = capture::unique_capture_path(&self.capture_dir, &name, "mp4");
        match job.start_recording(path) {
            Ok(()) => self.note(Msg(
                "Merekam ke Desktop (MP4)…",
                "Recording to Desktop (MP4)…",
            )),
            Err(_) => self.note(Msg(
                "Gagal memulai perekaman.",
                "Could not start recording.",
            )),
        }
    }
    pub(crate) fn set_language(&mut self, ctx: &Context, lang: Lang) {
        if lang == self.lang {
            return;
        }
        self.lang = lang;
        // Benchmarks and self-tests never touch the real preference or the vault.
        self.settings_warning =
            self.kit.is_none() && !Lang::preference().is_some_and(|path| lang.save(&path).is_ok());
        ctx.send_viewport_cmd(ViewportCommand::Title(
            lang.window(self.kit.is_some()).into(),
        ));
        ctx.request_repaint();
    }
    /// Both native names remain visible even when the current language is unfamiliar.
    fn language_switch(&mut self, ui: &Ui, r: Rect) {
        let w = r.width();
        let split = (w - 3.) * 0.54;
        for (i, lang) in [Lang::Id, Lang::EnGb].into_iter().enumerate() {
            let (left, width) = if i == 0 {
                (0., split)
            } else {
                (split + 3., w - split - 3.)
            };
            let rect = st::rect(r.left() + left, r.top(), width, r.height());
            if st::connected_button(ui, rect, lang.code(), lang.label(), i, 2, self.lang == lang)
                .on_hover_text(format!("{}  ·  Ctrl+L", lang.label()))
                .clicked()
            {
                self.set_language(ui.ctx(), lang);
            }
        }
    }
    fn process(&mut self) {
        let Some(rx) = self.work.as_ref() else {
            return;
        };
        let reply = match rx.try_recv() {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Reply::Failed(Msg(
                "Proses terhenti. Silakan ulangi.",
                "Operation interrupted. Please try again.",
            )),
        };
        self.work = None;
        match reply {
            Reply::NeedCode(c, note) => {
                self.pending = Some(c);
                self.login_error = note;
            }
            Reply::SignedIn(c, cams) => {
                if self.remember {
                    self.remembered = vault::save(&c.session);
                    if !self.remembered {
                        self.note(Msg("Sesi tidak bisa disimpan. Kali ini login hanya berlaku selama aplikasi terbuka.","Could not save the session. You will need to sign in again next time."));
                    }
                } else if self.remembered {
                    self.remembered = !vault::forget();
                    if self.remembered {
                        self.note(Msg(
                            "Sesi lama belum terhapus dari Windows.",
                            "The previous session is still saved in Windows.",
                        ));
                    }
                }
                self.pending = None;
                self.clear_inputs();
                self.hero = None;
                self.account = Some(c);
                match visibility::load() {
                    Ok(hidden) => self.catalog.hidden = hidden,
                    Err(_) => self.note(Msg(
                        "Daftar kamera tersembunyi gagal dibaca.",
                        "Could not load hidden cameras.",
                    )),
                }
                if let Ok(order) = prefs::load_order() {
                    self.catalog.order = order;
                }
                if self.remember_paused {
                    if let Ok(paused) = prefs::load_paused() {
                        self.paused_cams = paused;
                    }
                }
                self.apply_list(cams);
            }
            Reply::Cameras(cams) => {
                let added = self.catalog.additions(&cams);
                let n = cams.len();
                self.apply_list(cams);
                if added > 0 {
                    self.note(Notice::New(added));
                } else if self.busy_note != AUTO_SYNC {
                    self.note(Notice::Synced(n));
                }
            }
            Reply::Control(id, cmd) => {
                if self.catalog.selected.as_ref() == Some(&id) {
                    match cmd {
                        Command::Privacy(on) => {
                            self.cam_privacy.insert(id.clone(), on);
                            self.pause = on;
                            self.stop_audio();
                            self.pool.reset(self.gl.as_deref());
                            self.note(if on {
                                Msg(
                                    "Privasi aktif. Tayangan dijeda.",
                                    "Privacy mode is on. Video paused.",
                                )
                            } else {
                                Msg("Privasi dinonaktifkan.", "Privacy mode is off.")
                            });
                        }
                        Command::Led(on) => {
                            self.cam_led.insert(id.clone(), on);
                            self.note(if on {
                                Msg("Lampu indikator aktif.", "Status LED is on.")
                            } else {
                                Msg("Lampu indikator mati.", "Status LED is off.")
                            })
                        }
                        Command::Move(_, _) => (),
                    }
                }
            }
            Reply::Clips(id, date, items) => {
                if self.catalog.selected.as_ref() == Some(&id) && date == st::datestamp(self.date) {
                    self.clips = Some(items);
                }
            }
            Reply::Ptz(id, Some(ptz)) => {
                self.known_ptz.insert(id.clone(), ptz);
                if let Some(cam) = self.catalog.cameras.iter_mut().find(|c| c.id == id) {
                    cam.ptz = ptz;
                }
            }
            Reply::Ptz(_, None) => (),
            Reply::State(id, privacy, led) => {
                if let Some(p) = privacy {
                    self.cam_privacy.insert(id.clone(), p);
                }
                if let Some(led) = led {
                    self.cam_led.insert(id, led);
                }
            }
            Reply::Alerts(history) => self.alerts = Some(history),
            Reply::Failed(e) => {
                if self.account.is_none() {
                    self.pending = None;
                    self.login_error = e;
                } else {
                    self.note(e);
                }
            }
        }
    }
    fn stop_audio(&mut self) {
        self.listen = false;
        if self.talk.is_some() {
            self.hold_blocked = true;
        }
        self.talk = None;
    }
    fn reset_player(&mut self) {
        self.stop_audio();
        self.panel = Panel::Controls;
        self.playing = None;
        self.clips = None;
        self.date = self.now.date();
        self.pause = false;
        self.layer = Layer::None;
    }
    pub(crate) fn focus(&mut self, id: Option<String>) {
        self.reset_player();
        self.catalog.focus(id, self.size);
    }
    fn toggle_pick(&mut self, id: &str) {
        if self.catalog.selected.is_some() {
            self.reset_player();
        }
        self.catalog.toggle_pick(id, self.size);
    }

    fn show_all(&mut self) {
        if self.catalog.selected.is_some() {
            self.reset_player();
        }
        self.catalog.query.clear();
        self.catalog.clear_selection(self.size);
    }

    fn set_hidden(&mut self, id: &str, hide: bool) {
        use crate::visibility;
        let local = !self.demo && self.kit.is_none();
        let update = || -> std::io::Result<_> {
            let mut hidden = if local {
                visibility::load()?
            } else {
                self.catalog.hidden.clone()
            };
            let key = visibility::key(id);
            if hide {
                hidden.insert(key);
            } else {
                hidden.remove(&key);
            }
            if local {
                visibility::save(&hidden)?;
            }
            Ok(hidden)
        };
        let Ok(hidden) = update() else {
            self.note(Msg(
                "Gagal menyimpan pengaturan kamera.",
                "Could not save camera visibility.",
            ));
            return;
        };
        self.catalog.hidden = hidden;
        let focused = self.catalog.selected.is_some();
        self.catalog.apply_filter(self.size);
        if focused && self.catalog.selected.is_none() {
            let layer = self.layer;
            self.reset_player();
            self.layer = layer;
        }
    }
    fn logout(&mut self, ctx: &Context) {
        self.pool.reset(self.gl.as_deref());
        if !self.demo && self.remembered {
            self.remembered = !vault::forget();
        }
        self.login_error = if !self.demo && self.remembered {
            Msg(
                "Sesi belum terhapus dari Windows. Coba hapus lagi.",
                "Windows could not remove the session. Try again.",
            )
        } else {
            EMPTY
        };
        self.demo = false;
        self.account = None;
        self.work = None;
        self.alerts = None;
        self.pending = None;
        self.catalog = Catalog::default();
        self.known_ptz.clear();
        self.probed_ptz.clear();
        self.cam_privacy.clear();
        self.cam_led.clear();
        self.state_queried.clear();
        self.paused_cams.clear();
        self.drag_src = None;
        self.drag_over = None;
        self.grid_menu_open = false;
        self.reset_player();
        self.popup = None;
        self.popup_text = None;
        self.clear_inputs();
        self.remember = false;
        if self.fullscreen {
            self.toggle_fullscreen(ctx);
        }
        if self.pinned {
            self.toggle_pin(ctx);
        }
    }
    fn toggle_pin(&mut self, ctx: &Context) {
        self.pinned = !self.pinned;
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if self.pinned {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        }));
    }
    fn toggle_fullscreen(&mut self, ctx: &Context) {
        self.fullscreen = !self.fullscreen;
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.fullscreen));
    }
    fn sync_players(&mut self, ctx: &Context) {
        let visible = if self.pause || self.minimized {
            Vec::new()
        } else {
            self.catalog.visible(self.size)
        };
        let focused = self.catalog.selected.is_some();
        let test_hd = if self.demo {
            self.kit.as_ref().map_or(0, |k| k.hd_samples())
        } else {
            0
        };
        let requested: Vec<_> = visible
            .iter()
            .enumerate()
            .filter_map(|(index, &n)| {
                let c = &self.catalog.cameras[n];
                if !focused && self.is_cam_paused(&c.id) {
                    return None;
                }
                let hd = (focused && self.hd) || index < test_hd;
                let offline = c.online == Some(false);
                let active = self.pool.get(&c.id).filter(|j| {
                    j.source.hd == hd && j.source.playback == self.playing && j.read().fresh()
                });
                if !crate::stream::wants_preview(c.online, focused, active.is_some()) {
                    return None;
                }
                Some(Source {
                    id: c.id.clone(),
                    model: c.model.clone(),
                    hd,
                    playback: self.playing,
                    offline_probe: active
                        .map_or(offline && focused && self.playing.is_none(), |j| {
                            j.source.offline_probe
                        }),
                    demo: if self.demo {
                        Some(c.id.trim_start_matches("demo-").parse().unwrap_or(0))
                    } else {
                        None
                    },
                })
            })
            .collect();
        self.pool.sync(
            &requested,
            self.catalog.capacity(self.size),
            self.account.as_ref(),
            self.gl.as_deref(),
            Some(ctx),
        );
        for job in &self.pool.live {
            job.listen(
                self.listen
                    && self.talk.is_none()
                    && self.catalog.selected.as_deref() == Some(&job.source.id),
            );
        }
    }
    fn escape(&mut self, ctx: &Context) {
        if self.layer != Layer::None {
            self.layer = Layer::None;
        } else if self.grid_menu_open {
            self.grid_menu_open = false;
        } else if self.fullscreen {
            self.toggle_fullscreen(ctx);
        } else if self.playing.is_some() {
            self.playing = None;
            self.stop_audio();
            self.pause = false;
        } else if self.catalog.selected.is_some() {
            self.focus(None);
        } else if !self.catalog.query.is_empty() {
            self.catalog.query.clear();
            self.catalog.apply_filter(self.size);
        } else if !self.catalog.picked.is_empty() {
            self.show_all();
        }
    }
    fn pause_toggle(&mut self) {
        self.pause = !self.pause;
        self.stop_audio();
    }
    fn set_size(&mut self, size: usize) {
        let first = self.catalog.page * self.size;
        self.size = size;
        self.catalog.page = first / size;
        self.catalog.apply_filter(size);
    }
    fn change_page(&mut self, next: bool) {
        self.catalog.page = if next {
            (self.catalog.page + 1).min(self.catalog.pages(self.size) - 1)
        } else {
            self.catalog.page.saturating_sub(1)
        };
    }
    fn navigate(&mut self, ctx: &Context) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.escape(ctx);
        }
        if self.layer != Layer::None || ctx.wants_keyboard_input() {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F11)) {
            self.toggle_fullscreen(ctx);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Space)) {
            self.pause_toggle();
        }
        if self.catalog.selected.is_none() {
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft)) {
                self.change_page(false);
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowRight)) {
                self.change_page(true);
            }
        }
    }
}
impl eframe::App for App {
    fn raw_input_hook(&mut self, _ctx: &Context, raw: &mut egui::RawInput) {
        if let Some(kit) = self.kit.as_mut() {
            kit.input(raw);
        }
    }
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i|i.events.iter().any(|e|matches!(e,egui::Event::Key{key:egui::Key::L,pressed:true,repeat:false,modifiers,..} if modifiers.ctrl&&!modifiers.alt&&!modifiers.shift))) {
            self.set_language(ctx,self.lang.other());
        }
        let (focused, down, minimized) = ctx.input(|i| {
            (
                i.focused,
                i.pointer.primary_down(),
                i.viewport().minimized.unwrap_or(false),
            )
        });
        let regained_focus = focused && !self.was_focused;
        self.was_focused = focused;
        self.minimized = minimized;
        if down && (!focused || minimized || self.layer != Layer::None) {
            self.hold_blocked = true;
        }
        if !down {
            self.hold_blocked = false;
        }
        if !down
            || self.minimized
            || !focused
            || self.layer != Layer::None
            || self.pause
            || self.playing.is_some()
        {
            self.talk = None;
        }
        self.pool.reap();
        self.process();
        if self.measured.elapsed() >= Duration::from_secs(1) {
            self.measured = Instant::now();
            self.memory = crate::testkit::usage();
            self.now = st::clock();
        }
        if !self.demo
            && self.kit.is_none()
            && self.theme_mode == ThemeMode::System
            && self.last_theme_check.elapsed() >= Duration::from_secs(2)
        {
            self.last_theme_check = Instant::now();
            let dark = !prefs::windows_prefers_light();
            if dark != self.theme_dark {
                self.theme_dark = dark;
                st::apply_theme(ctx, dark);
            }
        }
        if let Some(mut kit) = self.kit.take() {
            kit.drive(ctx, self);
            self.kit = Some(kit);
        }
        let signed = self.account.is_some() || self.demo;
        if signed {
            self.navigate(ctx);
            if self.auto_refresh
                && !self.demo
                && self.work.is_none()
                && !minimized
                && sync_due(self.last_poll.elapsed(), regained_focus, || {
                    self.catalog
                        .visible(self.size)
                        .iter()
                        .any(|&i| self.catalog.cameras[i].online == Some(false))
                })
            {
                self.last_poll = Instant::now();
                if let Some(c) = self.account.clone() {
                    self.send(ctx, Action::Refresh(c), AUTO_SYNC);
                }
            }
            if !self.demo && self.work.is_none() {
                if let Some(ref id) = self.catalog.selected {
                    if let Some(cam) = self.catalog.cameras.iter().find(|c| &c.id == id) {
                        if cam.online != Some(false) {
                            if !tapo_core::is_ptz_model(&cam.model)
                                && !tapo_core::is_known_fixed_model(&cam.model)
                                && self.probed_ptz.insert(cam.id.clone())
                            {
                                if let Some(c) = self.account.clone() {
                                    self.send(ctx, Action::ProbePtz(c, cam.id.clone()), AUTO_SYNC);
                                }
                            } else if self.state_queried.insert(cam.id.clone()) {
                                if let Some(c) = self.account.clone() {
                                    self.send(
                                        ctx,
                                        Action::QueryState(c, cam.id.clone()),
                                        AUTO_SYNC,
                                    );
                                }
                            }
                        }
                    }
                }
            }
            self.sync_players(ctx);
        }
        let pal = st::palette(self.theme_dark);
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(pal.surface))
            .show(ctx, |ui| {
                let area = ui.max_rect();
                if !signed {
                    self.login(ui, area);
                    return;
                }
                let mut view = ui.new_child(egui::UiBuilder::new().max_rect(area));
                if self.layer != Layer::None {
                    view.disable();
                }
                let side = if self.fullscreen {
                    0.
                } else {
                    (area.width() * 0.20).clamp(220., 270.)
                };
                if side > 0. {
                    self.sidebar(
                        &mut view,
                        st::rect(area.left(), area.top(), side, area.height()),
                    );
                }
                let main = st::rect(
                    area.left() + side,
                    area.top(),
                    area.width() - side,
                    area.height(),
                );
                if let Some(ref id) = self.catalog.selected {
                    if let Some(camera) = self.catalog.cameras.iter().find(|c| &c.id == id).cloned()
                    {
                        self.player(&mut view, main, &camera);
                    }
                } else {
                    self.wall(&mut view, main);
                }
                if self.layer != Layer::None {
                    self.overlay(ui, area);
                }
                if let Some((note, at)) = &self.popup {
                    if at.elapsed().as_secs() < 5 {
                        let note = note.render(self.lang);
                        let w = (note.chars().count() as f32 * 7.2 + 48.)
                            .clamp(240., area.width() - 42.);
                        let r = st::rect(area.center().x - w / 2., area.bottom() - 122., w, 40.);
                        st::fill(ui, r, 20., pal.primary_cont);
                        st::border(ui, r, 20., pal.primary);
                        st::middle(ui, r.center(), note, 13., pal.on_primary_cont);
                    } else {
                        self.popup = None;
                    }
                } else if let Some((note, at)) = &self.popup_text {
                    if at.elapsed().as_secs() < 5 {
                        let w = (note.chars().count() as f32 * 7.0 + 48.)
                            .clamp(240., area.width() - 42.);
                        let r = st::rect(area.center().x - w / 2., area.bottom() - 122., w, 40.);
                        st::fill(ui, r, 20., pal.primary_cont);
                        st::border(ui, r, 20., pal.primary);
                        st::middle(ui, r.center(), note.as_str(), 12.5, pal.on_primary_cont);
                    } else {
                        self.popup_text = None;
                    }
                }
            });
        if self.settings_warning {
            let msg = self.lang.t(
                "Bahasa hanya berlaku selama sesi ini.",
                "Language changed for this session only.",
            );
            let bounds = st::rect(
                ctx.screen_rect().center().x - 176.,
                ctx.screen_rect().bottom() - 28.,
                352.,
                24.,
            );
            let p = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                egui::Id::new("settings-warning"),
            ));
            p.rect_filled(bounds, 12., pal.tert_cont);
            p.text(
                bounds.center(),
                egui::Align2::CENTER_CENTER,
                msg,
                st::normal(12.),
                pal.on_tert_cont,
            );
        }
        if self
            .talk
            .as_ref()
            .is_some_and(|t| self.catalog.selected.as_ref() != Some(&t.id))
        {
            self.talk = None;
        }
        if let Some(talk) = self.talk.as_mut() {
            if let Err(info) = talk.tick() {
                self.hold_blocked = true;
                self.talk = None;
                self.note(info);
            }
        }
        if self.pause || self.minimized || self.layer != Layer::None {
            self.talk = None;
        }
        if self.pause || self.minimized {
            self.pool.reset(self.gl.as_deref());
        }
        let any_recording = self
            .pool
            .live
            .iter()
            .any(|j| j.recording_elapsed().is_some());
        let delay = if minimized {
            500
        } else if self.talk.is_some()
            || self.kit.is_some()
            || self.drag_src.is_some()
            || !self.tile_anim.is_empty()
        {
            16
        } else if any_recording {
            150
        } else if !self.pool.live.is_empty() {
            200
        } else if self.work.is_some() {
            120
        } else {
            400
        };
        ctx.request_repaint_after(Duration::from_millis(delay));
    }
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.talk = None;
        self.pool.reset(gl);
    }
}
