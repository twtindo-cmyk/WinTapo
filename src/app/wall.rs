use super::*;
use crate::stream::Metrics;
use st::*;

const DRAG_THRESHOLD: f32 = 6.;
const DOUBLE_CLICK: Duration = Duration::from_millis(320);

#[cfg(test)]
mod layout_tests {
    use super::*;

    #[test]
    fn grid_cells_match_the_frame_in_every_layout() {
        for (w, h) in [(664., 380.), (972., 466.), (1620., 510.), (640., 950.)] {
            let region = rect(26., 138., w, h);
            for count in 1..=9 {
                for aspects in [
                    vec![16. / 9.; count],
                    vec![4. / 3.; count],
                    (0..count)
                        .map(|i| [16. / 9., 4. / 3., 1., 9. / 16.][i % 4])
                        .collect(),
                ] {
                    let (footer, slots) = preview_tiles(region, &aspects);
                    assert_eq!(slots.len(), count);
                    for (i, r) in slots.iter().enumerate() {
                        assert!(r.width() > 0. && r.height() > footer);
                        assert!(region.expand(0.01).contains_rect(*r));
                        assert!(slots[..i].iter().all(|other| !other.intersects(*r)));
                        assert!((r.width() - (r.height() - footer) * aspects[i]).abs() < 0.001);
                    }
                }
            }
        }
        assert_eq!(frame_ratio((0, 0)), 16. / 9.);
        assert_eq!(frame_ratio((1280, 720)), frame_ratio((640, 360)));
    }

    #[test]
    fn quality_only_includes_explicit_frame_rate_and_uses_local_separator() {
        assert_eq!(stream_quality(Lang::Id, 720, None), "720p");
        assert_eq!(
            stream_quality(Lang::Id, 360, Some(14.25)),
            "360p · 14,2 fps"
        );
        assert_eq!(
            stream_quality(Lang::EnGb, 360, Some(14.3)),
            "360p · 14.3 fps"
        );
    }
}

fn frame_ratio(dims: (usize, usize)) -> f32 {
    match dims {
        (0, _) | (_, 0) => 16. / 9.,
        (w, h) => w as f32 / h as f32,
    }
}

/// Lay out the video first, then attach the caption. A row shares a
/// video height, not a forced width. This keeps all four camera edges
/// visible even if, for example, a 4:3 feed sits beside a 16:9 feed.
fn preview_tiles(region: Rect, ratios: &[f32]) -> (f32, Vec<Rect>) {
    let cols = match ratios.len() {
        0 => return (0., Vec::new()),
        1 => 1,
        2..=4 => 2,
        _ => 3,
    };
    let rows = ratios.len().div_ceil(cols);
    let dense = rows > 2 || region.height() < 400.;
    let gap = if dense { 10. } else { 14. };
    let footer = if dense { 32. } else { 36. };
    let row_height = (region.height() - gap * (rows - 1) as f32) / rows as f32;
    let mut video_height = (row_height - footer).max(0.);
    for row in ratios.chunks(cols) {
        let width = (region.width() - gap * (row.len() - 1) as f32).max(0.);
        video_height = video_height.min(width / row.iter().sum::<f32>());
    }
    let height = video_height + footer;
    let mut y = region.center().y - (rows as f32 * (height + gap) - gap) * 0.5;
    let mut tiles = Vec::with_capacity(ratios.len());
    let mut left = region.left();
    for row in ratios.chunks(cols) {
        let width = row.iter().sum::<f32>() * video_height + gap * (row.len() - 1) as f32;
        if row.len() == cols {
            left = region.center().x - width * 0.5;
        }
        let mut x = left.min(region.right() - width).max(region.left());
        for ratio in row {
            let w = video_height * ratio;
            tiles.push(rect(x, y, w, height));
            x += w + gap;
        }
        y += height + gap;
    }
    (footer, tiles)
}

fn stream_quality(lang: Lang, height: usize, fps: Option<f32>) -> String {
    match fps {
        Some(rate) => {
            let text = format!("{height}p · {rate:.1} fps");
            if lang == Lang::Id {
                text.replace('.', ",")
            } else {
                text
            }
        }
        None => format!("{height}p"),
    }
}

fn quality_tooltip(ui: &mut Ui, lang: Lang, hd: bool, metrics: Metrics) {
    let tier = if hd { "HD" } else { "SD" };
    let (w, h) = metrics.dims;
    ui.label(match lang {
        Lang::Id => format!("Diminta {tier} · Diterima {w} × {h}"),
        Lang::EnGb => format!("Requested {tier} · Received {w} × {h}"),
    });
    if let Some(rate) = metrics.fps() {
        ui.label(stream_quality(lang, h, Some(rate)));
    }
    ui.label(lang.t(
        "Resolusi tiap kamera bisa berbeda.",
        "Resolution can vary by camera.",
    ));
}

impl App {
    pub(super) fn window_pin(&mut self, ui: &Ui, r: Rect, id: &str) {
        let l = self.lang;
        let pin = pin_button(ui, r, id, self.pinned);
        if pin.clicked() {
            self.toggle_pin(ui.ctx());
            ui.ctx().request_repaint();
        }
        pin.on_hover_text(if self.pinned {
            l.t(
                "WinTapo disematkan di atas · Klik untuk melepas",
                "Pinned above other windows · Click to unpin",
            )
        } else {
            l.t(
                "Sematkan WinTapo di atas jendela lain",
                "Always on top · Keep WinTapo above other windows",
            )
        });
    }

    pub(super) fn sidebar(&mut self, ui: &mut Ui, r: Rect) {
        let l = self.lang;
        let pal = p(ui);
        let x = r.left();
        let w = r.width();
        let b = r.bottom();
        let y = r.top();
        fill(ui, r, 0., pal.surf_low);
        line(ui, r.right_top(), r.right_bottom(), pal.outline_var);
        brand(ui, x + 14., y + 20.);
        if self.demo {
            pill(
                ui,
                rect(r.right() - 62., y + 24., 48., 22.),
                "DEMO",
                pal.on_tert_cont,
                pal.tert_cont,
            );
        }
        let active = self.catalog.selected.is_none() && self.catalog.picked.is_empty();
        let all = rect(x + 12., y + 74., w - 24., 40.);
        let a = hit(ui, all, "all-cameras");
        if a.hovered() || active {
            fill(
                ui,
                all,
                20.,
                if active {
                    pal.primary_cont
                } else {
                    pal.surf_med
                },
            );
        }
        let col = if active {
            pal.on_primary_cont
        } else {
            pal.on_surface
        };
        glyph(ui, all.left() + 21., all.center().y, "\u{e8a9}", 15.5, col);
        title(
            ui,
            all.left() + 42.,
            all.center().y,
            l.t("Semua kamera", "All cameras"),
            13.5,
            col,
        );
        right(
            ui,
            all.right() - 15.,
            all.center().y,
            self.catalog.shown,
            13.5,
            col,
        );
        if a.clicked() {
            self.show_all();
        }
        let feed = rect(x + 12., y + 119., w - 24., 38.);
        let a = hit(ui, feed, "notifications");
        if a.hovered() {
            fill(ui, feed, 19., pal.surf_med);
        }
        glyph(
            ui,
            feed.left() + 21.,
            feed.center().y,
            "\u{e7f4}",
            15.5,
            pal.on_surf_var,
        );
        title(
            ui,
            feed.left() + 42.,
            feed.center().y,
            l.t("Aktivitas", "Activity"),
            13.5,
            pal.on_surf_var,
        );
        if a.clicked() {
            self.layer = Layer::Events;
            self.reload_events(ui.ctx());
        }
        let search = rect(x + 12., y + 168., w - 24., 36.);
        if entry(
            ui,
            search,
            "search",
            &mut self.catalog.query,
            l.t("Cari kamera", "Search cameras"),
            false,
            "\u{e721}",
        )
        .changed()
        {
            if self.catalog.picked.is_empty() {
                self.catalog.page = 0;
            }
            self.catalog.apply_filter(self.size);
        }
        if button(
            ui,
            rect(x + 12., y + 214., w - 62., 32.),
            "manage-cameras",
            "\u{e713}",
            l.t("Kelola", "Manage"),
            Soft,
        )
        .on_hover_text(l.t("Sembunyikan atau tampilkan kamera", "Hide or show cameras"))
        .clicked()
        {
            self.layer = Layer::Manage;
        }
        if icon_button(
            ui,
            rect(r.right() - 44., y + 214., 32., 32.),
            "add-camera",
            "\u{e710}",
            false,
            Neutral,
        )
        .on_hover_text(l.t("Tambah kamera", "Add camera"))
        .clicked()
        {
            self.layer = Layer::Add;
        }

        let list = rect(x + 8., y + 256., w - 16., b - y - 324.);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list));
        child.set_clip_rect(list);
        child.spacing_mut().item_spacing.y = 2.;
        let mut pick = None;
        let mut hide = None;
        let mut drag_start = None;
        let mut drop_target = None;
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let ptr_down = ui.input(|i| i.pointer.primary_down());
        let indices = self.catalog.filtered.clone();
        if indices.is_empty() {
            text(
                &child,
                list.left() + 12.,
                list.top() + 20.,
                l.t("Tidak ada hasil", "No results"),
                13.,
                pal.on_surf_var,
            );
        }
        let can_drag = self.catalog.query.trim().is_empty() && indices.len() > 1;
        egui::ScrollArea::vertical()
            .id_salt("cameras")
            .auto_shrink([false, false])
            .max_height(list.height())
            .show_rows(&mut child, 46., indices.len(), |ui, rows| {
                for idx in rows {
                    let c = &self.catalog.cameras[indices[idx]];
                    let (_, r) = ui.allocate_space(vec2(list.width() - 3., 46.));
                    let area = r.shrink2(vec2(2., 1.));
                    let focus = self.catalog.selected.as_ref() == Some(&c.id);
                    let checked = self.catalog.picked.contains(&c.id);
                    let cam_paused = self.is_cam_paused(&c.id);
                    let is_drag_src = self.drag_src.as_deref() == Some(c.id.as_str());
                    let is_hover_target = can_drag
                        && self.drag_src.is_some()
                        && !is_drag_src
                        && pointer.is_some_and(|pt| area.contains(pt));
                    if is_hover_target {
                        drop_target = Some(c.id.clone());
                    }
                    let a = ui
                        .interact(
                            area,
                            ui.id().with(("camera", &c.id)),
                            Sense::click_and_drag(),
                        )
                        .on_hover_cursor(if is_drag_src {
                            CursorIcon::Grabbing
                        } else {
                            CursorIcon::PointingHand
                        });
                    if can_drag && a.drag_started() {
                        if let Some(pt) = pointer {
                            let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or(pt);
                            if pt.distance(origin) >= DRAG_THRESHOLD {
                                drag_start = Some(c.id.clone());
                            }
                        }
                    } else if can_drag && a.dragged() && self.drag_src.is_none() {
                        if let Some(pt) = pointer {
                            let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or(pt);
                            if pt.distance(origin) >= DRAG_THRESHOLD {
                                drag_start = Some(c.id.clone());
                            }
                        }
                    }
                    let playing = !self.pause
                        && !cam_paused
                        && self.pool.get(&c.id).is_some_and(|job| job.read().fresh());
                    let highlight = if focus || checked {
                        pal.on_primary_cont
                    } else if cam_paused {
                        pal.on_surf_var
                    } else {
                        pal.on_surface
                    };
                    if is_hover_target {
                        fill(ui, area, 12., pal.surf_high);
                        border_w(ui, area, 12., 1.8, pal.primary);
                    } else if is_drag_src {
                        fill(ui, area, 12., pal.surf_med);
                        border(ui, area, 12., pal.primary);
                    } else if focus || checked {
                        fill(ui, area, 22., pal.primary_cont);
                    } else if a.hovered() && self.drag_src.is_none() {
                        fill(ui, area, 12., pal.surf_med);
                    }
                    let cy = area.center().y;
                    if can_drag && (a.hovered() || is_hover_target) {
                        drag_grip(ui, area.left() + 10., cy, pal.primary);
                    }
                    let ix = area.left() + if can_drag { 24. } else { 18. };
                    if checked {
                        glyph(ui, ix, cy, "\u{e73e}", 14.5, pal.on_primary_cont);
                    }
                    let tx = if checked { ix + 14. } else { ix - 5. };
                    let label = rect(tx, cy - 17., area.right() - tx - 22., 19.);
                    camera_name(ui, label, &self.catalog.name(c, l), 13., highlight);
                    camera_details(
                        ui,
                        rect(tx, cy + 1., label.width(), 16.),
                        l,
                        c,
                        "",
                        11.,
                        pal.on_surf_var,
                    );
                    if cam_paused {
                        ui.painter().circle_stroke(
                            pos2(area.right() - 12., cy),
                            3.3,
                            egui::Stroke::new(1.5_f32, pal.warn),
                        );
                    } else if playing {
                        dot(ui, area.right() - 12., cy, pal.primary);
                    } else if c.online == Some(true) {
                        dot(ui, area.right() - 12., cy, pal.outline);
                    } else {
                        ui.painter().circle_stroke(
                            pos2(area.right() - 12., cy),
                            3.,
                            egui::Stroke::new(1.0_f32, pal.outline),
                        );
                    }
                    a.context_menu(|ui| {
                        if ui
                            .button(l.t("Sembunyikan di laptop ini", "Hide on this laptop"))
                            .clicked()
                        {
                            hide = Some(c.id.clone());
                            ui.close_menu();
                        }
                    });
                    let hint = if can_drag {
                        l.t(
                            "Seret untuk tukar urutan · Ctrl+klik pilih beberapa",
                            "Drag to swap order · Ctrl+click to multi-select",
                        )
                    } else {
                        l.t("Ctrl+klik pilih beberapa", "Ctrl+click to multi-select")
                    };
                    if self.drag_src.is_none() && a.clicked() {
                        pick = Some((c.id.clone(), ui.input(|i| i.modifiers.ctrl)));
                    }
                    if self.drag_src.is_none() && ui.rect_contains_pointer(label) {
                        let status = if cam_paused || self.pause {
                            l.t("Dijeda", "Paused")
                        } else if playing {
                            l.t("Aktif", "Active")
                        } else if c.online == Some(false) {
                            "Offline"
                        } else {
                            l.t("Tidak ditayangkan", "Not streaming")
                        };
                        a.on_hover_text(format!(
                            "{} · {status}\n{}\n{hint}",
                            self.catalog.name(c, l),
                            l.camera_label(c, false)
                        ));
                    }
                }
            });
        if let Some(id) = drag_start {
            self.drag_src = Some(id);
            self.drag_from_sidebar = true;
        }
        if self.drag_from_sidebar {
            self.drag_over = drop_target.clone();
            if !ptr_down {
                if let (Some(src), Some(dst)) = (self.drag_src.take(), self.drag_over.take()) {
                    self.swap_cameras(&src, &dst);
                }
                self.drag_src = None;
                self.drag_over = None;
                self.drag_from_sidebar = false;
            }
        }
        if let Some(id) = hide {
            self.set_hidden(&id, true);
        } else if let Some((id, ctrl)) = pick {
            if ctrl {
                self.toggle_pick(&id);
            } else {
                self.focus(Some(id));
            }
        }
        line(
            ui,
            pos2(x + 16., b - 60.),
            pos2(r.right() - 16., b - 60.),
            pal.outline_var,
        );
        let config = rect(x + 12., b - 49., w - 68., 38.);
        let a = hit(ui, config, "config");
        if a.hovered() {
            fill(ui, config, 19., pal.surf_med);
        }
        glyph(ui, x + 32., b - 30., "\u{e713}", 16., pal.on_surf_var);
        title(
            ui,
            x + 52.,
            b - 30.,
            l.t("Pengaturan", "Settings"),
            13.5,
            pal.on_surf_var,
        );
        if a.on_hover_text(l.t(
            "Tema, bahasa, dan pengaturan  ·  Ctrl+L",
            "Theme, language and settings  ·  Ctrl+L",
        ))
        .clicked()
        {
            self.layer = Layer::Options;
        }
        if sign_out_button(ui, rect(r.right() - 48., b - 49., 36., 36.))
            .on_hover_text(if self.demo {
                l.t("Keluar demo", "Exit demo")
            } else {
                l.t("Keluar dari akun", "Sign out")
            })
            .clicked()
        {
            if self.demo {
                self.logout(ui.ctx());
            } else {
                self.layer = Layer::SignOut;
            }
        }
    }

    pub(super) fn wall(&mut self, ui: &mut Ui, r: Rect) {
        let l = self.lang;
        let pal = p(ui);
        let margin = if r.width() < 815. { 18. } else { 26. };
        let x = r.left() + margin;
        let end = r.right() - margin;
        let w = end - x;
        let t = r.top() + 20.;
        let b = r.bottom();
        let compact = w < 725.;
        let playing = self.pool.live.iter().filter(|j| j.read().fresh()).count();
        let custom = !self.catalog.picked.is_empty();
        title(
            ui,
            x,
            t + 14.,
            if custom {
                l.t("Pilihan", "Selection")
            } else {
                l.t("Pantauan", "Overview")
            },
            25.,
            pal.on_surface,
        );
        if self.demo && self.fullscreen {
            pill(
                ui,
                rect(x + 136., t + 4., 106., 22.),
                l.t("Demo offline", "Offline demo"),
                pal.on_tert_cont,
                pal.tert_cont,
            );
        }
        let paused_shown = self
            .catalog
            .cameras
            .iter()
            .filter(|c| !self.catalog.is_hidden(&c.id) && self.is_cam_paused(&c.id))
            .count();
        let dots = if self.pause { pal.warn } else { pal.primary };
        dot(ui, x + 4., t + 44., dots);
        let info = if self.pause {
            l.t("Semua video dijeda", "All video paused").to_string()
        } else if self.work.is_some() {
            l.msg(self.busy_note).into()
        } else if custom {
            let n = self.catalog.picked.len();
            match l {
                Lang::Id => format!("{playing} aktif  ·  {n} dipilih"),
                Lang::EnGb => format!("{playing} active  ·  {n} selected"),
            }
        } else {
            match (l, paused_shown) {
                (Lang::Id, 0) => format!("{playing} aktif"),
                (Lang::EnGb, 0) => format!("{playing} active"),
                (Lang::Id, n) => format!("{playing} aktif  ·  {n} dijeda"),
                (Lang::EnGb, n) => format!("{playing} active  ·  {n} paused"),
            }
        };
        text(ui, x + 15., t + 43., info, 12.5, pal.on_surf_var);
        if !compact {
            right(ui, end - 94., t + 13., hms(self.now), 16., pal.on_surface);
            right(
                ui,
                end - 94.,
                t + 36.,
                l.date(self.now.date()),
                11.5,
                pal.on_surf_var,
            );
        }
        self.window_pin(ui, rect(end - 76., t + 8., 34., 34.), "pin");
        if icon_button(
            ui,
            rect(end - 34., t + 8., 34., 34.),
            "fullwall",
            if self.fullscreen {
                "\u{e73f}"
            } else {
                "\u{e740}"
            },
            self.fullscreen,
            Neutral,
        )
        .on_hover_text(l.t("Layar penuh · F11", "Full screen · F11"))
        .clicked()
        {
            self.toggle_fullscreen(ui.ctx());
        }

        let toolbar = t + 70.;
        if custom {
            if button(
                ui,
                rect(x, toolbar, 178., 34.),
                "clear-picks",
                "\u{e711}",
                l.t("Hapus pilihan", "Clear selection"),
                Soft,
            )
            .clicked()
            {
                self.show_all();
            }
        } else {
            // Single animated expandable grid-size trigger button.
            let size_label = match self.size {
                1 => "1×1",
                4 => "2×2",
                9 => "3×3",
                _ => "3×2",
            };
            let trigger = rect(x, toolbar, 94., 34.);
            if button(
                ui,
                trigger,
                "grid-toggle",
                "\u{e8a9}",
                &format!("{size_label}   "),
                if self.grid_menu_open { Soft } else { Neutral },
            )
            .on_hover_text(l.t("Ubah tata letak grid", "Change grid layout"))
            .clicked()
            {
                self.grid_menu_open = !self.grid_menu_open;
            }
            let chev_col = if self.grid_menu_open {
                pal.on_primary_cont
            } else {
                pal.on_surface
            };
            let cx = trigger.right() - 16.;
            let cy = trigger.center().y;
            let chev_stroke = egui::Stroke::new(1.6_f32, chev_col);
            if self.grid_menu_open {
                ui.painter()
                    .line_segment([pos2(cx + 2.5, cy - 4.), pos2(cx - 2., cy)], chev_stroke);
                ui.painter()
                    .line_segment([pos2(cx - 2., cy), pos2(cx + 2.5, cy + 4.)], chev_stroke);
            } else {
                ui.painter()
                    .line_segment([pos2(cx - 3.8, cy - 1.5), pos2(cx, cy + 2.5)], chev_stroke);
                ui.painter()
                    .line_segment([pos2(cx, cy + 2.5), pos2(cx + 3.8, cy - 1.5)], chev_stroke);
            }
            let anim = ui
                .ctx()
                .animate_bool_responsive(ui.id().with("grid-tray"), self.grid_menu_open);
            if anim > 0.02 {
                let tray_w = 210. * anim;
                let tray_rect = rect(x + 102., toolbar, tray_w, 34.);
                let mut tray = ui.new_child(egui::UiBuilder::new().max_rect(tray_rect));
                tray.set_clip_rect(tray_rect);
                for (n, (size, label)) in [(1, "1×1"), (4, "2×2"), (6, "3×2"), (9, "3×3")]
                    .into_iter()
                    .enumerate()
                {
                    if connected_button(
                        &tray,
                        rect(x + 102. + n as f32 * 52., toolbar, 50., 34.),
                        label,
                        label,
                        n,
                        4,
                        size == self.size,
                    )
                    .on_hover_text(match l {
                        Lang::Id => format!("Maksimal {size} video aktif"),
                        Lang::EnGb if size == 1 => "One active video".into(),
                        Lang::EnGb => format!("Up to {size} active videos"),
                    })
                    .clicked()
                    {
                        self.set_size(size);
                        self.grid_menu_open = false;
                    }
                }
            }
        }
        let pause_label = if self.pause {
            l.t("Lanjutkan", "Resume all")
        } else {
            l.t("Jeda semua", "Pause all")
        };
        if button(
            ui,
            rect(end - 118., toolbar, 118., 34.),
            "pause-grid",
            if self.pause { "\u{e768}" } else { "\u{e769}" },
            pause_label,
            Neutral,
        )
        .clicked()
        {
            self.pause_toggle();
        }
        let region = rect(x, toolbar + 48., w, b - toolbar - 110.);
        let visible = self.catalog.visible(self.size);
        if !ui.is_enabled()
            || self.grid_menu_open
            || self.pause
            || self.minimized
            || self.pending_tile.as_ref().is_some_and(|(id, _, _)| {
                !visible.iter().any(|&i| self.catalog.cameras[i].id == *id)
            })
        {
            self.pending_tile = None;
        }
        if visible.is_empty() {
            let all_hidden = self.catalog.shown == 0 && !self.catalog.cameras.is_empty();
            middle(
                ui,
                region.center(),
                if self.catalog.cameras.is_empty() {
                    l.t(
                        "Belum ada kamera di akun ini.",
                        "This account has no cameras yet.",
                    )
                } else if all_hidden {
                    l.t("Semua kamera disembunyikan.", "All cameras are hidden.")
                } else {
                    l.t("Tidak ada kamera yang cocok.", "No matching cameras.")
                },
                20.,
                pal.on_surf_var,
            );
            if button(
                ui,
                Rect::from_center_size(region.center() + vec2(0., 55.), vec2(176., 38.)),
                "empty",
                "",
                if all_hidden {
                    l.t("Kelola kamera", "Manage cameras")
                } else {
                    l.t("Tampilkan semua", "Show all")
                },
                Soft,
            )
            .clicked()
            {
                self.catalog.query.clear();
                self.catalog.apply_filter(self.size);
                if self.catalog.cameras.is_empty() {
                    self.layer = Layer::Add;
                } else if all_hidden {
                    self.layer = Layer::Manage;
                }
            }
        } else {
            let count = visible.len();
            // One snapshot feeds the card geometry, status and caption. Do not
            // pair a previous stream's dimensions with a newly connected feed.
            let metrics: Vec<_> = visible
                .iter()
                .map(|&i| {
                    self.pool
                        .get(&self.catalog.cameras[i].id)
                        .map(|job| job.read())
                        .unwrap_or_default()
                })
                .collect();
            let ratios: Vec<_> = metrics.iter().map(|m| frame_ratio(m.dims)).collect();
            let (foot, slots) = preview_tiles(region, &ratios);
            let ptr = ui.input(|i| i.pointer.interact_pos());
            let ptr_down = ui.input(|i| i.pointer.primary_down());
            let mut choose = None;
            let mut toggle_pause_id = None;
            let mut shot_cam = None;
            let mut rec_cam = None;
            let mut grid_drag_start = None;
            let mut grid_drop_target = None;
            let mut animating = false;
            let now = Instant::now();
            let can_drag_grid = count > 1;

            for (n, &i) in visible.iter().enumerate() {
                let c = self.catalog.cameras[i].clone();
                let m = metrics[n];
                let slot_rect = slots[n];
                let target_pos = slot_rect.min;
                let (tw, th) = (slot_rect.width(), slot_rect.height());
                // Detect layout swap transitions and smoothly slide tile to its new slot.
                if let Some(&prev) = self.tile_last_pos.get(&c.id) {
                    if prev.distance(target_pos) > 4. && !self.tile_anim.contains_key(&c.id) {
                        self.tile_anim.insert(c.id.clone(), (prev, target_pos, now));
                    }
                }
                let draw_pos = if let Some(&(from, to, start)) = self.tile_anim.get(&c.id) {
                    let frac = (start.elapsed().as_secs_f32() / 0.16).min(1.);
                    if frac < 1. {
                        animating = true;
                        let ease = 1. - (1. - frac).powi(3);
                        pos2(
                            from.x + (to.x - from.x) * ease,
                            from.y + (to.y - from.y) * ease,
                        )
                    } else {
                        self.tile_anim.remove(&c.id);
                        target_pos
                    }
                } else {
                    target_pos
                };
                self.tile_last_pos.insert(c.id.clone(), target_pos);

                let tile = rect(draw_pos.x, draw_pos.y, tw, th);
                let video = rect(tile.left(), tile.top(), tw, th - foot);
                let cam_paused = self.is_cam_paused(&c.id);
                let is_drag_src = self.drag_src.as_deref() == Some(c.id.as_str());
                let is_drop_tgt = can_drag_grid
                    && self.drag_src.is_some()
                    && !is_drag_src
                    && ptr.is_some_and(|pt| slot_rect.contains(pt));
                if is_drop_tgt {
                    grid_drop_target = Some(c.id.clone());
                }
                let tile_hovered =
                    ui.is_enabled() && self.drag_src.is_none() && ui.rect_contains_pointer(tile);
                let active_stream = !cam_paused
                    && !self.pause
                    && !self.minimized
                    && m.fresh()
                    && self
                        .pool
                        .get(&c.id)
                        .is_some_and(|job| job.source.playback == self.playing);
                let mut zoom = self.tile_zoom.get(&c.id).copied().unwrap_or_default();
                let pan = active_stream
                    && zoom.active()
                    && ui
                        .input(|i| i.pointer.press_origin())
                        .or(ptr)
                        .is_some_and(|pt| video.contains(pt));

                let a = ui
                    .interact(tile, ui.id().with(("tile", &c.id)), Sense::click_and_drag())
                    .on_hover_cursor(if is_drag_src || (pan && ptr_down) {
                        CursorIcon::Grabbing
                    } else if pan {
                        CursorIcon::Grab
                    } else {
                        CursorIcon::PointingHand
                    });
                if a.dragged() {
                    self.pending_tile = None;
                    if pan {
                        zoom.pan(video, a.drag_delta());
                    }
                }
                if can_drag_grid
                    && !pan
                    && !self.drag_from_sidebar
                    && a.dragged()
                    && self.drag_src.is_none()
                {
                    if let Some(pt) = ptr {
                        let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or(pt);
                        if pt.distance(origin) >= DRAG_THRESHOLD {
                            grid_drag_start = Some(c.id.clone());
                        }
                    }
                }

                fill(ui, tile, 16., pal.surf_med);
                fill(
                    ui,
                    video,
                    16.,
                    if cam_paused {
                        pal.surf_low
                    } else {
                        pal.surf_lowest
                    },
                );
                if cam_paused {
                    let badge_r =
                        Rect::from_center_size(video.center() + vec2(0., -18.), vec2(118., 24.));
                    pill(
                        ui,
                        badge_r,
                        l.t("Stream dijeda", "Stream paused"),
                        pal.on_tert_cont,
                        pal.tert_cont,
                    );
                    if button(
                        ui,
                        Rect::from_center_size(video.center() + vec2(0., 16.), vec2(112., 30.)),
                        &format!("resume-{}", c.id),
                        "\u{e768}",
                        l.t("Lanjutkan", "Resume"),
                        Soft,
                    )
                    .clicked()
                    {
                        toggle_pause_id = Some(c.id.clone());
                    }
                } else {
                    self.picture(ui, video, &c, false, m, zoom);
                }

                let mid = tile.bottom() - foot * 0.5;
                if can_drag_grid && (tile_hovered || is_drop_tgt) {
                    drag_grip(ui, tile.left() + 12., mid, pal.primary);
                }
                if cam_paused {
                    ui.painter().circle_stroke(
                        pos2(tile.left() + 24., mid),
                        3.3,
                        egui::Stroke::new(1.5_f32, pal.warn),
                    );
                } else {
                    dot(
                        ui,
                        tile.left() + 24.,
                        mid,
                        if active_stream {
                            pal.primary
                        } else {
                            pal.outline
                        },
                    );
                }
                let name = self.catalog.name(&c, l);
                // Reuse the same caption height on hover. Revealing the model
                // must never resize, obscure or nudge the camera under the mouse.
                let details = tile_hovered && tw >= 146.;
                let title_y = if details { mid - 6.5 } else { mid };
                let mut name_end = tile.right() - 12.;
                if active_stream && tw >= 112. {
                    let fps = m.fps().filter(|_| tile_hovered && tw >= 215.);
                    let mut quality = stream_quality(l, m.dims.1, fps);
                    if zoom.active() && !tile_hovered && tw >= 150. {
                        quality = format!("{}% · {quality}", zoom.percent());
                    }
                    let width = ui
                        .painter()
                        .layout_no_wrap(quality.clone(), normal(11.5), pal.on_surf_var)
                        .size()
                        .x;
                    let quality_box = rect(name_end - width - 4., title_y - 9., width + 8., 18.);
                    right(ui, name_end, title_y, quality, 11.5, pal.on_surf_var);
                    name_end = quality_box.left() - 6.;
                    if tile_hovered && ui.rect_contains_pointer(quality_box) {
                        if let Some(job) = self.pool.get(&c.id) {
                            a.clone()
                                .on_hover_ui(|ui| quality_tooltip(ui, l, job.source.hd, m));
                        }
                    }
                }
                let name_box = rect(
                    tile.left() + 34.,
                    title_y - 9.,
                    name_end - tile.left() - 34.,
                    18.,
                );
                camera_name(
                    ui,
                    name_box,
                    &name,
                    13.5,
                    if cam_paused {
                        pal.on_surf_var
                    } else {
                        pal.on_surface
                    },
                );
                if details {
                    camera_details(
                        ui,
                        rect(tile.left() + 34., mid + 1., tw - 46., 14.),
                        l,
                        &c,
                        "",
                        if foot > 32. { 11. } else { 10.5 },
                        pal.on_surf_var,
                    );
                }
                if tile_hovered && !ptr_down && (!details || ui.rect_contains_pointer(name_box)) {
                    a.clone()
                        .on_hover_text(format!("{name}\n{}", l.camera_label(&c, false)));
                }

                // Zoom tools disappear with the other hover actions. Only a
                // small percentage in the caption remains when magnified.
                let mut action_clicked = false;
                let tile_click = if a.clicked() && !ui.input(|i| i.modifiers.ctrl) {
                    a.interact_pointer_pos()
                } else {
                    None
                };
                if !cam_paused && !self.pause && tile_hovered && video.width() >= 180. {
                    let bar = rect(video.left(), video.bottom() - 40., video.width(), 40.);
                    fill(ui, bar, 0., Color32::from_black_alpha(152));
                    let rec_active = self
                        .pool
                        .get(&c.id)
                        .and_then(|j| j.recording_elapsed())
                        .is_some();
                    let shot_r = rect(bar.left() + 8., bar.center().y - 13., 28., 26.);
                    if icon_button(
                        ui,
                        shot_r,
                        &format!("shot-{}", c.id),
                        "\u{e722}",
                        false,
                        Neutral,
                    )
                    .on_hover_text(l.t("Screenshot ke Desktop", "Screenshot to Desktop"))
                    .clicked()
                    {
                        shot_cam = Some(c.clone());
                        action_clicked = true;
                    }
                    let rec_r = rect(bar.left() + 41., bar.center().y - 13., 28., 26.);
                    let rec_resp =
                        hit(ui, rec_r, ("rec-tile", &c.id)).on_hover_text(if rec_active {
                            l.t("Hentikan rekaman", "Stop recording")
                        } else {
                            l.t("Rekam MP4 ke Desktop", "Record MP4 to Desktop")
                        });
                    fill(
                        ui,
                        rec_r,
                        if rec_active { 8. } else { 13. },
                        if rec_active {
                            pal.err_cont
                        } else if rec_resp.hovered() {
                            pal.surf_highest
                        } else {
                            pal.sec_cont
                        },
                    );
                    if rec_active {
                        fill(
                            ui,
                            Rect::from_center_size(rec_r.center(), vec2(9., 9.)),
                            2.,
                            pal.err,
                        );
                    } else {
                        ui.painter().circle_filled(rec_r.center(), 4.5, pal.err);
                    }
                    if rec_resp.clicked() {
                        rec_cam = Some(c.clone());
                        action_clicked = true;
                    }
                    let pw = if video.width() < 268. { 28. } else { 74. };
                    let pr = rect(bar.right() - pw - 8., bar.center().y - 13., pw, 26.);
                    if active_stream {
                        let start = rec_r.right() + 4.;
                        let room = pr.left() - start - 4.;
                        let width = room.min(104.);
                        let bounds =
                            rect(start + (room - width) * 0.5, pr.top(), width, pr.height());
                        action_clicked |= zoom_buttons(ui, bounds, &c.id, l, &mut zoom, tile_click);
                    }
                    if button(
                        ui,
                        pr,
                        &format!("pause-tile-{}", c.id),
                        "\u{e769}",
                        if video.width() < 268. {
                            ""
                        } else {
                            l.t("Jeda", "Pause")
                        },
                        Soft,
                    )
                    .on_hover_text(l.t("Hentikan stream kamera ini", "Pause this camera stream"))
                    .clicked()
                    {
                        toggle_pause_id = Some(c.id.clone());
                        action_clicked = true;
                    }
                } else if tile_hovered && active_stream && video.width() >= 88. {
                    let bounds = Rect::from_center_size(
                        pos2(video.center().x, video.bottom() - 17.),
                        vec2((video.width() - 8.).min(100.), 26.),
                    );
                    action_clicked |= zoom_buttons(ui, bounds, &c.id, l, &mut zoom, tile_click);
                }

                // Drop highlight overlay during drag-and-drop swap.
                if is_drop_tgt {
                    fill(
                        ui,
                        video,
                        14.,
                        Color32::from_rgba_unmultiplied(6, 82, 63, 140),
                    );
                    pill(
                        ui,
                        Rect::from_center_size(video.center(), vec2(150., 28.)),
                        l.t("Lepas untuk tukar", "Release to swap"),
                        DARK_PAL.primary,
                        DARK_PAL.surface,
                    );
                    border_w(ui, tile, 16., 2.2, pal.primary);
                } else if is_drag_src {
                    fill(ui, tile, 16., Color32::from_black_alpha(70));
                    border_w(ui, tile, 16., 2.0, pal.primary);
                } else if tile_hovered {
                    border_w(ui, tile, 16., 1.6, pal.primary);
                } else {
                    border(ui, tile, 16., pal.outline_var);
                }

                if action_clicked {
                    self.pending_tile = None;
                } else if self.drag_src.is_none() && a.clicked() {
                    let ctrl = ui.input(|i| i.modifiers.ctrl);
                    let point = a.interact_pointer_pos().unwrap_or(tile.center());
                    let previous = self.pending_tile.take();
                    if cam_paused {
                        toggle_pause_id = Some(c.id.clone());
                    } else if ctrl || !active_stream || !video.contains(point) {
                        choose = Some((c.id.clone(), ctrl));
                    } else if previous.is_some_and(|(id, origin, time)| {
                        id == c.id
                            && now.duration_since(time) <= DOUBLE_CLICK
                            && point.distance(origin) <= 10.
                    }) {
                        zoom.toggle(video, point);
                    } else {
                        // A single click still opens this camera after the
                        // short double-click window. Ctrl+click is immediate.
                        self.pending_tile = Some((c.id.clone(), point, now));
                    }
                }
                if zoom.active() {
                    self.tile_zoom.insert(c.id.clone(), zoom);
                } else {
                    self.tile_zoom.remove(&c.id);
                }
            }
            if let Some((_, _, started)) = &self.pending_tile {
                let remaining = DOUBLE_CLICK.saturating_sub(started.elapsed());
                if remaining.is_zero() && !ptr_down {
                    if let Some((id, _, _)) = self.pending_tile.take() {
                        choose = Some((id, false));
                    }
                } else {
                    ui.ctx()
                        .request_repaint_after(remaining.max(Duration::from_millis(16)));
                }
            }
            if animating {
                ui.ctx().request_repaint();
            }
            if let Some(id) = grid_drag_start {
                self.drag_src = Some(id);
                self.drag_from_sidebar = false;
            }
            if self.drag_src.is_some() && !self.drag_from_sidebar {
                self.drag_over = grid_drop_target.clone();
                if !ptr_down {
                    if let (Some(src), Some(dst)) = (self.drag_src.take(), self.drag_over.take()) {
                        self.swap_cameras(&src, &dst);
                    }
                    self.drag_src = None;
                    self.drag_over = None;
                }
            }
            if let Some(c) = shot_cam {
                self.take_screenshot(&c);
            }
            if let Some(c) = rec_cam {
                self.toggle_record(&c);
            }
            if let Some(id) = toggle_pause_id {
                self.toggle_cam_pause(&id);
            }
            if let Some((id, ctrl)) = choose {
                if ctrl {
                    self.toggle_pick(&id);
                } else {
                    self.focus(Some(id));
                }
            }
        }

        // Draw floating ghost pill under pointer while dragging a camera.
        if let (Some(src_id), Some(pt)) = (&self.drag_src, ui.input(|i| i.pointer.interact_pos())) {
            let label = self
                .catalog
                .cameras
                .iter()
                .find(|c| &c.id == src_id)
                .map(|c| self.catalog.name(c, l).to_string())
                .unwrap_or_default();
            let ghost_w = (label.chars().count() as f32 * 7.2 + 52.).clamp(130., 250.);
            let ghost_r = Rect::from_center_size(pt + vec2(0., -18.), vec2(ghost_w, 34.));
            let painter = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                egui::Id::new("drag-ghost"),
            ));
            painter.rect_filled(ghost_r, 17., pal.primary_cont);
            painter.rect_stroke(ghost_r, 17., egui::Stroke::new(1.8_f32, pal.primary));
            painter.text(
                ghost_r.center(),
                egui::Align2::CENTER_CENTER,
                format!("⇄  {label}"),
                bold(12.5),
                pal.on_primary_cont,
            );
            ui.ctx().request_repaint();
        }

        let page = self.catalog.page;
        let pages = self.catalog.pages(self.size);
        let mid = b - 31.;
        if connected_button(
            ui,
            rect(x, mid - 15., 34., 30.),
            "previous",
            "‹",
            0,
            3,
            false,
        )
        .clicked()
            && page > 0
        {
            self.change_page(false);
        }
        connected_button(
            ui,
            rect(x + 37., mid - 15., 66., 30.),
            "page-num",
            &format!("{} / {}", page + 1, pages),
            1,
            3,
            true,
        );
        if connected_button(
            ui,
            rect(x + 106., mid - 15., 34., 30.),
            "next",
            "›",
            2,
            3,
            false,
        )
        .clicked()
            && page + 1 < pages
        {
            self.change_page(true);
        }
        if w > 640. {
            text(
                ui,
                x + 156.,
                mid,
                if w > 740. {
                    l.t(
                        "Klik dua kali untuk zoom · Seret nama untuk tukar · Ctrl+klik untuk pilih",
                        "Double-click to zoom · Drag names to swap · Ctrl+click to select",
                    )
                } else {
                    l.t(
                        "Klik dua kali untuk zoom · Seret nama untuk tukar",
                        "Double-click to zoom · Drag names to swap",
                    )
                },
                12.,
                pal.on_surf_var,
            );
        }
        let memory = format!("RAM  {} MiB", self.memory.resident());
        right(ui, end, mid, memory, 12.5, pal.on_surf_var);
    }

    /// Top-left stays clear so the camera's own date/time OSD is never covered.
    pub(super) fn picture(
        &self,
        ui: &Ui,
        r: Rect,
        c: &Camera,
        focus: bool,
        m: Metrics,
        zoom: crate::zoom::Zoom,
    ) {
        let l = self.lang;
        let pal = p(ui);
        let job = self.pool.get(&c.id);
        if !self.pause
            && !self.minimized
            && m.fresh()
            && job.is_some_and(|j| j.source.playback == self.playing)
        {
            let pic = if focus {
                fit(r, frame_ratio(m.dims))
            } else {
                r
            };
            if let Some(job) = job {
                job.paint(ui, pic, zoom, if focus { 0. } else { 16. });
            }
            let rec_elapsed = job.and_then(|j| j.recording_elapsed());
            // A recording must remain visible even when the pointer leaves.
            // The grid otherwise keeps every camera pixel free of status UI.
            if !focus && rec_elapsed.is_none() {
                return;
            }
            let (badge, bw, dot_col, badge_bg) = if let Some(dur) = rec_elapsed {
                let secs = dur.as_secs();
                (
                    format!("REC {:02}:{:02}", secs / 60, secs % 60),
                    92.,
                    DARK_PAL.err,
                    Color32::from_rgba_unmultiplied(105, 35, 35, 224),
                )
            } else if self.demo {
                (
                    "DEMO".to_owned(),
                    66.,
                    DARK_PAL.warn,
                    Color32::from_black_alpha(188),
                )
            } else if self.playing.is_some() {
                (
                    l.t("REKAMAN", "RECORDING").to_owned(),
                    98.,
                    DARK_PAL.primary,
                    Color32::from_black_alpha(188),
                )
            } else {
                (
                    "LIVE".to_owned(),
                    62.,
                    DARK_PAL.primary,
                    Color32::from_black_alpha(188),
                )
            };
            // Top-right: LIVE / DEMO / REC badge.
            let br = rect(pic.right() - bw - 10., pic.top() + 8., bw, 22.);
            fill(ui, br, 11., badge_bg);
            dot(ui, br.left() + 11., br.center().y, dot_col);
            title(
                ui,
                br.left() + 20.,
                br.center().y,
                badge,
                10.5,
                DARK_PAL.on_surface,
            );
            if focus {
                let fps = m
                    .fps()
                    .filter(|_| !self.demo && self.playing.is_none() && pic.width() >= 220.);
                let q = stream_quality(l, m.dims.1, fps);
                let width = if fps.is_some() { 108. } else { 52. };
                let boxr = rect(pic.right() - width - 10., pic.top() + 34., width, 21.);
                fill(ui, boxr, 10.5, Color32::from_black_alpha(178));
                middle(ui, boxr.center(), q, 10.5, DARK_PAL.on_surface);
                if let Some(job) = job.filter(|_| !self.demo && self.playing.is_none()) {
                    ui.interact(boxr, ui.id().with(("quality", &c.id)), Sense::hover())
                        .on_hover_ui(|ui| quality_tooltip(ui, l, job.source.hd, m));
                }
            }
        } else {
            let (msg, icon, col) = if self.pause {
                (
                    l.t("Dijeda", "Paused").to_owned(),
                    "\u{e769}",
                    pal.on_surf_var,
                )
            } else if job.is_none() && !focus && c.online == Some(false) {
                (
                    l.t("Offline · Klik untuk coba", "Offline · Click to try")
                        .to_owned(),
                    "\u{e7ba}",
                    pal.warn,
                )
            } else {
                match m.phase {
                    Phase::Retry(n) => (
                        match l {
                            Lang::Id => format!("Coba lagi dalam {n} dtk"),
                            Lang::EnGb => format!("Retrying in {n}s"),
                        },
                        "\u{e72c}",
                        pal.warn,
                    ),
                    Phase::Error(e) => (l.msg(e).into(), "\u{e783}", pal.warn),
                    Phase::Ended => (
                        l.t("Rekaman selesai", "Recording ended").into(),
                        "\u{e73e}",
                        pal.primary,
                    ),
                    Phase::Playing => (
                        l.t("Tayangan terhenti", "Video stalled").into(),
                        "\u{e7ba}",
                        pal.warn,
                    ),
                    _ => (
                        l.t("Menghubungkan…", "Connecting…").into(),
                        "\u{e774}",
                        pal.outline,
                    ),
                }
            };
            if r.height() > 88. {
                glyph(ui, r.center().x, r.center().y - 14., icon, 22., col);
            }
            middle(
                ui,
                r.center() + vec2(0., if r.height() > 88. { 14. } else { 0. }),
                msg,
                if r.width() < 230. { 11. } else { 13. },
                col,
            );
        }
    }
}
