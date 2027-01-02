//! Material 3 Expressive semantic tokens and controls shared across WinTapo.
use egui::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub dark: bool,
    pub surface: Color32,
    pub surf_lowest: Color32,
    pub surf_low: Color32,
    pub surf_med: Color32,
    pub surf_high: Color32,
    pub surf_highest: Color32,
    pub on_surface: Color32,
    pub on_surf_var: Color32,
    pub outline: Color32,
    pub outline_var: Color32,
    pub primary: Color32,
    pub primary_hover: Color32,
    pub on_primary: Color32,
    pub primary_cont: Color32,
    pub primary_cont_hover: Color32,
    pub on_primary_cont: Color32,
    pub sec_cont: Color32,
    pub on_sec_cont: Color32,
    pub tert_cont: Color32,
    pub on_tert_cont: Color32,
    pub err: Color32,
    pub err_cont: Color32,
    pub on_err_cont: Color32,
    pub warn: Color32,
}

pub const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub const DARK_PAL: Palette = Palette {
    dark: true,
    surface: rgb(14, 20, 19),
    surf_lowest: rgb(8, 13, 12),
    surf_low: rgb(21, 28, 27),
    surf_med: rgb(27, 35, 34),
    surf_high: rgb(36, 46, 44),
    surf_highest: rgb(46, 58, 56),
    on_surface: rgb(227, 235, 232),
    on_surf_var: rgb(164, 181, 175),
    outline: rgb(85, 102, 97),
    outline_var: rgb(46, 59, 56),
    primary: rgb(99, 223, 183),
    primary_hover: rgb(134, 235, 202),
    on_primary: rgb(0, 56, 42),
    primary_cont: rgb(6, 82, 63),
    primary_cont_hover: rgb(10, 99, 77),
    on_primary_cont: rgb(166, 245, 216),
    sec_cont: rgb(38, 55, 51),
    on_sec_cont: rgb(204, 232, 223),
    tert_cont: rgb(76, 59, 21),
    on_tert_cont: rgb(250, 224, 156),
    err: rgb(255, 180, 171),
    err_cont: rgb(105, 35, 35),
    on_err_cont: rgb(255, 218, 214),
    warn: rgb(240, 194, 107),
};

pub const LIGHT_PAL: Palette = Palette {
    dark: false,
    surface: rgb(244, 250, 247),
    surf_lowest: rgb(16, 22, 21),
    surf_low: rgb(234, 242, 238),
    surf_med: rgb(225, 236, 231),
    surf_high: rgb(213, 227, 220),
    surf_highest: rgb(204, 219, 212),
    on_surface: rgb(22, 29, 27),
    on_surf_var: rgb(71, 85, 80),
    outline: rgb(112, 126, 121),
    outline_var: rgb(194, 209, 203),
    primary: rgb(0, 107, 83),
    primary_hover: rgb(0, 128, 99),
    on_primary: rgb(255, 255, 255),
    primary_cont: rgb(143, 244, 209),
    primary_cont_hover: rgb(118, 235, 195),
    on_primary_cont: rgb(0, 33, 23),
    sec_cont: rgb(207, 230, 221),
    on_sec_cont: rgb(18, 44, 36),
    tert_cont: rgb(249, 224, 162),
    on_tert_cont: rgb(60, 43, 0),
    err: rgb(186, 26, 26),
    err_cont: rgb(255, 218, 214),
    on_err_cont: rgb(65, 0, 2),
    warn: rgb(184, 124, 0),
};

pub fn palette(dark: bool) -> Palette {
    if dark {
        DARK_PAL
    } else {
        LIGHT_PAL
    }
}

pub fn p(ui: &Ui) -> Palette {
    palette(ui.visuals().dark_mode)
}

pub fn setup(ctx: &Context, dark: bool) {
    let mut fonts = FontDefinitions::default();
    // egui 0.29 has no weight axis. Ship the same offline faces as Android.
    for (name, family, bytes) in [
        (
            "Google Sans Flex",
            FontFamily::Proportional,
            &include_bytes!("../assets/fonts/GoogleSansFlex-Regular.ttf")[..],
        ),
        (
            "Google Sans Flex SemiBold",
            FontFamily::Name("Strong".into()),
            &include_bytes!("../assets/fonts/GoogleSansFlex-SemiBold.ttf")[..],
        ),
    ] {
        let mut chain = fonts.families[&FontFamily::Proportional].clone();
        fonts
            .font_data
            .insert(name.into(), FontData::from_static(bytes));
        chain.insert(0, name.to_owned());
        fonts.families.insert(family, chain);
    }
    // Preserve Windows' private-use icon glyphs separately from app text.
    let win = std::path::PathBuf::from(
        std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into()),
    )
    .join("Fonts");
    if let Ok(bytes) = std::fs::read(win.join("segoeui.ttf")) {
        fonts
            .font_data
            .insert("Fallback".into(), FontData::from_owned(bytes));
        for role in [FontFamily::Proportional, FontFamily::Name("Strong".into())] {
            let chain = fonts.families.get_mut(&role).unwrap();
            chain.insert(chain.len().min(2), "Fallback".to_owned());
        }
    }
    let mut chain = fonts.families[&FontFamily::Proportional].clone();
    if let Ok(bytes) = std::fs::read(win.join("segmdl2.ttf")) {
        fonts
            .font_data
            .insert("Symbols".into(), FontData::from_owned(bytes));
        chain.insert(0, "Symbols".to_owned());
    }
    fonts
        .families
        .insert(FontFamily::Name("Symbols".into()), chain);
    ctx.set_fonts(fonts);
    apply_theme(ctx, dark);
}

pub fn apply_theme(ctx: &Context, dark: bool) {
    let pal = palette(dark);
    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(TextStyle::Body, normal(14.));
    style.text_styles.insert(TextStyle::Button, bold(14.));
    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.dark_mode = dark;
    visuals.override_text_color = Some(pal.on_surface);
    visuals.selection.bg_fill = pal.primary_cont;
    visuals.selection.stroke = Stroke::new(1.5f32, pal.primary);
    visuals.hyperlink_color = pal.primary;
    visuals.panel_fill = pal.surface;
    visuals.window_fill = pal.surf_low;
    visuals.window_rounding = Rounding::same(12.);
    visuals.window_stroke = Stroke::new(1.0f32, pal.outline_var);
    visuals.extreme_bg_color = pal.surface;
    visuals.widgets.inactive.weak_bg_fill = pal.surf_low;
    visuals.widgets.inactive.bg_fill = pal.surf_high;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0f32, pal.on_surface);
    visuals.widgets.hovered.weak_bg_fill = pal.surf_high;
    visuals.widgets.hovered.bg_fill = pal.surf_highest;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0f32, pal.outline_var);
    visuals.widgets.active.fg_stroke = Stroke::new(1.2f32, pal.primary);
    visuals.widgets.open.fg_stroke = Stroke::new(1.2f32, pal.primary);
    style.visuals = visuals;
    style.spacing.scroll = style::ScrollStyle::floating();
    style.animation_time = 0.14;
    // Pin both variants so Windows system theme flips never desync tooltips or context menus.
    ctx.set_theme(if dark { Theme::Dark } else { Theme::Light });
    ctx.set_style_of(Theme::Dark, style.clone());
    ctx.set_style_of(Theme::Light, style);
}

pub fn normal(s: f32) -> FontId {
    FontId::proportional(s)
}
pub fn bold(s: f32) -> FontId {
    FontId::new(s, FontFamily::Name("Strong".into()))
}
pub fn sym(s: f32) -> FontId {
    FontId::new(s, FontFamily::Name("Symbols".into()))
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w.max(0.), h.max(0.)))
}
pub fn fit(bounds: Rect, ratio: f32) -> Rect {
    let w = bounds.width().min(bounds.height() * ratio);
    Rect::from_center_size(bounds.center(), vec2(w, w / ratio))
}
pub fn fill(ui: &Ui, r: Rect, rad: f32, color: Color32) {
    ui.painter().rect_filled(r, rad, color);
}
pub fn fill_round(ui: &Ui, r: Rect, rad: Rounding, color: Color32) {
    ui.painter().rect_filled(r, rad, color);
}
pub fn border(ui: &Ui, r: Rect, rad: f32, color: Color32) {
    ui.painter().rect_stroke(r, rad, Stroke::new(1.0f32, color));
}
pub fn border_w(ui: &Ui, r: Rect, rad: f32, width: f32, color: Color32) {
    ui.painter().rect_stroke(r, rad, Stroke::new(width, color));
}
pub fn line(ui: &Ui, a: Pos2, b: Pos2, color: Color32) {
    ui.painter()
        .line_segment([a, b], Stroke::new(1.0f32, color));
}
pub fn text(ui: &Ui, x: f32, y: f32, t: impl ToString, size: f32, c: Color32) {
    ui.painter()
        .text(pos2(x, y), Align2::LEFT_CENTER, t, normal(size), c);
}
pub fn title(ui: &Ui, x: f32, y: f32, t: impl ToString, size: f32, c: Color32) {
    ui.painter()
        .text(pos2(x, y), Align2::LEFT_CENTER, t, bold(size), c);
}
pub fn middle(ui: &Ui, p: Pos2, t: impl ToString, size: f32, c: Color32) {
    ui.painter()
        .text(p, Align2::CENTER_CENTER, t, bold(size), c);
}
pub fn right(ui: &Ui, x: f32, y: f32, t: impl ToString, size: f32, c: Color32) {
    ui.painter()
        .text(pos2(x, y), Align2::RIGHT_CENTER, t, normal(size), c);
}
pub fn glyph(ui: &Ui, x: f32, y: f32, t: &str, size: f32, c: Color32) {
    ui.painter()
        .text(pos2(x, y), Align2::CENTER_CENTER, t, sym(size), c);
}
pub fn clipped(ui: &Ui, r: Rect, t: &str, size: f32, c: Color32) {
    clipped_font(ui, r, t, bold(size), c);
}
/// Preserve the distinguishing number of a long numbered camera name.
pub fn camera_name(ui: &Ui, r: Rect, name: &str, size: f32, c: Color32) {
    if r.width() < 16. {
        return;
    }
    let prefix = name.trim_end_matches(|ch: char| ch.is_ascii_digit());
    let suffix = &name[prefix.len()..];
    if !suffix.is_empty() && !prefix.is_empty() {
        let width = |s: &str| {
            ui.painter()
                .layout_no_wrap(s.to_owned(), bold(size), c)
                .size()
                .x
        };
        if width(name) > r.width() {
            let suffix_w = width(suffix);
            if r.width() > 22. + suffix_w {
                let mut first = r;
                first.max.x -= suffix_w + 2.;
                clipped(ui, first, prefix.trim_end(), size, c);
                title(ui, r.right() - suffix_w, r.center().y, suffix, size, c);
                return;
            }
        }
    }
    clipped(ui, r, name, size, c);
}

/// The percentage in the middle also returns to the complete frame.
pub fn zoom_buttons(
    ui: &Ui,
    r: Rect,
    key: &str,
    lang: crate::i18n::Lang,
    zoom: &mut crate::zoom::Zoom,
    tile_click: Option<Pos2>,
) -> bool {
    let pal = p(ui);
    let side = ((r.width() - 36.) * 0.5).clamp(18., r.height());
    let percent = zoom.percent();
    let label = format!("{percent}%");
    let mut changed = false;
    fill(ui, r, r.height() * 0.5, pal.sec_cont);
    for (step, x, width, text, help) in [
        (
            -1,
            r.left(),
            side,
            "−",
            lang.t("Perkecil 10%", "Zoom out 10%"),
        ),
        (
            0,
            r.left() + side,
            r.width() - 2. * side,
            label.as_str(),
            lang.t("Kembali ke 100%", "Reset to 100%"),
        ),
        (
            1,
            r.right() - side,
            side,
            "+",
            lang.t("Perbesar 10%", "Zoom in 10%"),
        ),
    ] {
        let button = rect(x, r.top(), width, r.height());
        let enabled = match step {
            -1 => percent > 100,
            1 => percent < 400,
            _ => true,
        };
        let target = hit(ui, button, ("zoom", key, step)).on_hover_text(help);
        if enabled && target.hovered() {
            fill(ui, button, r.height() * 0.5, pal.primary_cont_hover);
        }
        middle(
            ui,
            button.center(),
            text,
            if step == 0 {
                if width >= 43. {
                    12.
                } else {
                    10.5
                }
            } else {
                17.
            },
            if enabled {
                pal.on_sec_cont
            } else {
                pal.outline
            },
        );
        // A quick move and click can both arrive on the first hover frame.
        // In that case egui routed the press to the underlying tile because
        // the hover controls were not present in the prior frame.
        if !changed && (target.clicked() || tile_click.is_some_and(|p| button.contains(p))) {
            if enabled {
                zoom.step(step);
            }
            changed = true;
        }
    }
    changed
}
fn clipped_font(ui: &Ui, r: Rect, t: &str, font: FontId, c: Color32) {
    let size = font.size;
    let layout = ui.painter().layout_no_wrap(t.to_owned(), font, c);
    let wide = layout.rect.width() > r.width();
    let width = if wide { r.width() - 15. } else { r.width() };
    let clip = rect(r.left(), r.top(), width, r.height());
    ui.painter()
        .with_clip_rect(clip.intersect(ui.clip_rect()))
        .galley(
            pos2(r.left(), r.center().y - layout.size().y * 0.5),
            layout,
            c,
        );
    if wide {
        right(ui, r.right(), r.center().y, "…", size, c);
    }
}
/// In Manage and the player, offer the full label on hover if space is tight.
pub fn camera_details(
    ui: &Ui,
    bounds: Rect,
    language: crate::i18n::Lang,
    camera: &tapo_core::Camera,
    extra: &str,
    size: f32,
    colour: Color32,
) {
    let label = |compact| {
        let model = language.camera_label(camera, compact);
        if extra.is_empty() {
            model
        } else {
            format!("{model}  ·  {extra}")
        }
    };
    let full = label(false);
    let font = normal(size);
    let width = ui
        .painter()
        .layout_no_wrap(full.clone(), font.clone(), colour)
        .size()
        .x;
    if width <= bounds.width() {
        text(ui, bounds.left(), bounds.center().y, full, size, colour);
    } else {
        let mut short = label(true);
        if let Some(hw) = &camera.hardware_version {
            if ui
                .painter()
                .layout_no_wrap(short.clone(), font.clone(), colour)
                .size()
                .x
                > bounds.width()
            {
                short = format!("{} · HW {hw}", camera.model_name());
                if !extra.is_empty() {
                    short.push_str("  ·  ");
                    short.push_str(extra);
                }
            }
        }
        clipped_font(ui, bounds, &short, font, colour);
        if ui.is_enabled()
            && ui.rect_contains_pointer(bounds)
            && !ui.input(|i| i.pointer.any_down())
        {
            egui::show_tooltip_at_pointer(
                ui.ctx(),
                ui.layer_id(),
                ui.id().with(("details", &camera.id)),
                |ui| {
                    ui.label(full);
                },
            );
        }
    }
}
pub fn wrap(ui: &Ui, r: Rect, t: &str, size: f32, c: Color32) {
    let l = ui
        .painter()
        .layout(t.to_string(), normal(size), c, r.width());
    ui.painter()
        .with_clip_rect(r.intersect(ui.clip_rect()))
        .galley(r.min, l, c);
}
pub fn pill(ui: &Ui, r: Rect, t: &str, fg: Color32, bg: Color32) {
    fill(ui, r, r.height() * 0.5, bg);
    middle(ui, r.center(), t, 11.5, fg);
}
pub fn dot(ui: &Ui, x: f32, y: f32, c: Color32) {
    ui.painter().circle_filled(pos2(x, y), 3.3, c);
}
/// Six-dot vector grip handle (font-independent).
pub fn drag_grip(ui: &Ui, cx: f32, cy: f32, c: Color32) {
    for dx in [-2.2f32, 2.2] {
        for dy in [-4.0f32, 0.0, 4.0] {
            ui.painter().circle_filled(pos2(cx + dx, cy + dy), 1.15, c);
        }
    }
}
pub fn hit(ui: &Ui, r: Rect, id: impl std::hash::Hash) -> Response {
    ui.interact(r, ui.id().with(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Primary,
    Neutral,
    Soft,
    Ghost,
    Outlined,
    Danger,
    Disabled,
}

fn kind_colors(pal: Palette, k: Kind, hover: bool) -> (Color32, Color32, Option<Color32>) {
    match k {
        Kind::Primary => (
            if hover {
                pal.primary_hover
            } else {
                pal.primary
            },
            pal.on_primary,
            None,
        ),
        Kind::Neutral => (
            if hover {
                pal.surf_highest
            } else {
                pal.sec_cont
            },
            pal.on_sec_cont,
            None,
        ),
        Kind::Soft => (
            if hover {
                pal.primary_cont_hover
            } else {
                pal.primary_cont
            },
            pal.on_primary_cont,
            None,
        ),
        Kind::Ghost => (
            if hover {
                pal.surf_high
            } else {
                Color32::TRANSPARENT
            },
            if hover {
                pal.on_surface
            } else {
                pal.on_surf_var
            },
            None,
        ),
        Kind::Outlined => (
            if hover {
                pal.surf_high
            } else {
                Color32::TRANSPARENT
            },
            pal.on_surface,
            Some(pal.outline_var),
        ),
        Kind::Danger => (pal.err_cont, pal.on_err_cont, None),
        Kind::Disabled => (pal.surf_med, pal.outline, None),
    }
}

fn button_surface(ui: &Ui, r: Rect, id: &str, k: Kind, rad: f32) -> (Response, Color32) {
    let pal = p(ui);
    let response = if k == Kind::Disabled {
        ui.interact(r, ui.id().with(id), Sense::hover())
    } else {
        hit(ui, r, id)
    };
    let (bg, fg, stroke) = kind_colors(pal, k, response.hovered());
    fill(ui, r, rad, bg);
    if let Some(sc) = stroke {
        border(ui, r, rad, sc);
    }
    if response.has_focus() {
        border_w(ui, r, rad, 1.5, pal.primary);
    }
    (response, fg)
}

pub fn button_rad(
    ui: &Ui,
    r: Rect,
    id: &str,
    icon: &str,
    label: &str,
    k: Kind,
    rad: f32,
) -> Response {
    let (response, fg) = button_surface(ui, r, id, k, rad);
    let icon_size = if label.is_empty() { 16. } else { 14. };
    let offset = if icon.is_empty() {
        0.
    } else if label.is_empty() {
        icon_size
    } else {
        icon_size + 7.
    };
    let mut galley = ui.painter().layout_no_wrap(label.to_owned(), bold(13.), fg);
    let available = (r.width() - offset - 10.).max(1.);
    if galley.size().x > available && !label.is_empty() {
        let size = (13. * available / galley.size().x).max(10.5);
        galley = ui
            .painter()
            .layout_no_wrap(label.to_owned(), bold(size), fg);
    }
    let x = r.center().x - (galley.size().x + offset) * 0.5;
    if !icon.is_empty() {
        glyph(ui, x + icon_size * 0.5, r.center().y, icon, icon_size, fg);
    }
    if !label.is_empty() {
        ui.painter().galley(
            pos2(x + offset, r.center().y - galley.size().y * 0.5 - 0.5),
            galley,
            fg,
        );
    }
    response
}

pub fn button(ui: &Ui, r: Rect, id: &str, icon: &str, label: &str, k: Kind) -> Response {
    button_rad(ui, r, id, icon, label, k, r.height() * 0.5)
}

/// M3 Expressive icon button: morphs from circle to rounded squircle when active.
pub fn icon_button(ui: &Ui, r: Rect, id: &str, icon: &str, active: bool, k: Kind) -> Response {
    let t = ui
        .ctx()
        .animate_bool_responsive(ui.id().with(("morph", id)), active);
    let rad = (r.height() * 0.5) * (1. - t) + 10. * t;
    button_rad(ui, r, id, icon, "", k, rad)
}

/// An open door and an outward arrow, independent of the installed symbol font.
pub fn sign_out_button(ui: &Ui, r: Rect) -> Response {
    let (response, fg) = button_surface(ui, r, "sign-out", Kind::Outlined, r.height() * 0.5);
    let stroke = Stroke::new(1.7_f32, fg);
    let pt = |x, y| r.center() + vec2(x, y);
    ui.painter().add(Shape::line(
        vec![
            pt(-1., -8.),
            pt(-6., -8.),
            pt(-7.5, -6.5),
            pt(-7.5, 6.5),
            pt(-6., 8.),
            pt(-1., 8.),
        ],
        stroke,
    ));
    ui.painter().line_segment([pt(-2., 0.), pt(8., 0.)], stroke);
    ui.painter().add(Shape::line(
        vec![pt(3.5, -4.5), pt(8., 0.), pt(3.5, 4.5)],
        stroke,
    ));
    response
}

/// Rotate the pin from pointing left to pointing down as the button locks in.
pub fn pin_button(ui: &Ui, r: Rect, id: &str, pinned: bool) -> Response {
    // Carry the rotation across the overview and the single-camera player.
    let t = ui.ctx().animate_bool_with_time_and_easing(
        Id::new("window-pin-rotation"),
        pinned,
        0.22,
        emath::easing::cubic_in_out,
    );
    let kind = if pinned { Kind::Primary } else { Kind::Neutral };
    let rad = r.height() * 0.5 * (1. - t) + 10. * t;
    let (response, fg) = button_surface(ui, r, id, kind, rad);
    let rotation = emath::Rot2::from_angle((1. - t) * std::f32::consts::FRAC_PI_2);
    let pt = |x, y| r.center() + rotation * vec2(x, y);
    let stroke = Stroke::new(1.6_f32, fg);
    ui.painter()
        .line_segment([pt(-4.8, -8.), pt(4.8, -8.)], stroke);
    ui.painter().add(Shape::line(
        vec![
            pt(-3., -8.),
            pt(-3., -1.5),
            pt(-6., 1.),
            pt(-6., 2.5),
            pt(6., 2.5),
            pt(6., 1.),
            pt(3., -1.5),
            pt(3., -8.),
        ],
        stroke,
    ));
    ui.painter()
        .line_segment([pt(0., 2.5), pt(0., 8.5)], stroke);
    response
}

/// M3 Expressive connected button segment: outer ends 16px, inner joins 5px, active morphs to pill.
pub fn connected_button(
    ui: &Ui,
    r: Rect,
    id: &str,
    label: &str,
    index: usize,
    count: usize,
    active: bool,
) -> Response {
    let pal = p(ui);
    let resp = hit(ui, r, id);
    let t = ui
        .ctx()
        .animate_bool_responsive(ui.id().with(("conn", id)), active);
    let pill_r = (r.height() * 0.5).min(16.);
    let left_base = if index == 0 { pill_r } else { 5. };
    let right_base = if index + 1 == count { pill_r } else { 5. };
    let lr = left_base + (pill_r - left_base) * t;
    let rr = right_base + (pill_r - right_base) * t;
    let rounding = Rounding {
        nw: lr,
        sw: lr,
        ne: rr,
        se: rr,
    };
    let (bg, fg) = if active {
        (
            if resp.hovered() {
                pal.primary_cont_hover
            } else {
                pal.primary_cont
            },
            pal.on_primary_cont,
        )
    } else {
        (
            if resp.hovered() {
                pal.surf_highest
            } else {
                pal.surf_high
            },
            pal.on_surf_var,
        )
    };
    fill_round(ui, r, rounding, bg);
    if resp.has_focus() {
        ui.painter()
            .rect_stroke(r, rounding, Stroke::new(1.5_f32, pal.primary));
    }
    let mut galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), bold(12.5), fg);
    let avail = (r.width() - 8.).max(1.);
    if galley.size().x > avail {
        let sz = (12.5 * avail / galley.size().x).max(10.5);
        galley = ui.painter().layout_no_wrap(label.to_owned(), bold(sz), fg);
    }
    ui.painter().galley(
        pos2(
            r.center().x - galley.size().x * 0.5,
            r.center().y - galley.size().y * 0.5 - 0.5,
        ),
        galley,
        fg,
    );
    resp
}

/// M3 toggle switch with animated thumb growth. Returns click response so callers can confirm.
pub fn m3_switch(
    ui: &Ui,
    track: Rect,
    id: impl std::hash::Hash,
    on: bool,
    enabled: bool,
) -> Response {
    let pal = p(ui);
    let resp = if enabled {
        hit(ui, track.expand(4.), id)
    } else {
        ui.interact(track, ui.id().with(id), Sense::hover())
    };
    let t = ui
        .ctx()
        .animate_bool_responsive(ui.id().with(("sw", resp.id)), on);
    let rad = track.height() * 0.5;
    let bg = if !enabled {
        pal.surf_med
    } else if on {
        pal.primary
    } else {
        pal.surf_highest
    };
    fill(ui, track, rad, bg);
    if !on || !enabled {
        border_w(
            ui,
            track,
            rad,
            1.5,
            if enabled {
                pal.outline
            } else {
                pal.outline_var
            },
        );
    }
    let thumb_d = 12. + 6. * t;
    let min_x = track.left() + track.height() * 0.5;
    let max_x = track.right() - track.height() * 0.5;
    let cx = min_x + (max_x - min_x) * t;
    let thumb_col = if !enabled {
        pal.outline
    } else if on {
        pal.on_primary
    } else {
        pal.on_surf_var
    };
    ui.painter()
        .circle_filled(pos2(cx, track.center().y), thumb_d * 0.5, thumb_col);
    resp
}

pub fn entry(
    ui: &mut Ui,
    r: Rect,
    id: &str,
    buf: &mut String,
    hint: &str,
    mask: bool,
    icon: &str,
) -> Response {
    let pal = p(ui);
    let rad = (r.height() * 0.5).min(16.);
    fill(ui, r, rad, pal.surf_high);
    let pad = if icon.is_empty() { 14. } else { 38. };
    if !icon.is_empty() {
        glyph(
            ui,
            r.left() + 20.,
            r.center().y,
            icon,
            14.5,
            pal.on_surf_var,
        );
    }
    let inner = rect(
        r.left() + pad,
        r.center().y - 11.,
        r.width() - pad - 14.,
        24.,
    );
    let resp = ui.put(
        inner,
        TextEdit::singleline(buf)
            .id_salt(id)
            .frame(false)
            .password(mask)
            .font(normal(13.5))
            .hint_text(hint)
            .desired_width(inner.width())
            .margin(Vec2::ZERO),
    );
    if resp.has_focus() {
        border_w(ui, r, rad, 1.5, pal.primary);
    } else {
        border(ui, r, rad, pal.outline_var);
    }
    resp
}

pub fn mark(ui: &Ui, x: f32, y: f32, s: f32) {
    let key = Id::new("wintapo-brand");
    let icon = ui
        .data(|d| d.get_temp::<TextureHandle>(key))
        .unwrap_or_else(|| {
            let image = ColorImage::from_rgba_unmultiplied([64, 64], &crate::mark::mark(64));
            let handle = ui
                .ctx()
                .load_texture("WinTapo", image, TextureOptions::LINEAR);
            ui.data_mut(|d| d.insert_temp(key, handle.clone()));
            handle
        });
    ui.painter().image(
        icon.id(),
        rect(x, y, s, s),
        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
        Color32::WHITE,
    );
}

pub fn brand(ui: &Ui, x: f32, y: f32) {
    let pal = p(ui);
    mark(ui, x, y, 32.);
    title(ui, x + 42., y + 16., "WinTapo", 21., pal.on_surface);
}

pub fn clock() -> time::OffsetDateTime {
    time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc())
}
pub fn hms(t: time::OffsetDateTime) -> String {
    format!("{:02}:{:02}:{:02}", t.hour(), t.minute(), t.second())
}
pub fn stamp(t: i64) -> String {
    time::OffsetDateTime::from_unix_timestamp(t)
        .map(|v| hms(v.to_offset(clock().offset())))
        .unwrap_or_else(|_| "—".to_owned())
}
pub fn datestamp(d: time::Date) -> String {
    format!("{:04}{:02}{:02}", d.year(), d.month() as u8, d.day())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_and_light_themes_pin_both_variants() {
        let ctx = Context::default();
        setup(&ctx, true);
        assert_eq!(ctx.theme(), Theme::Dark);
        assert_eq!(
            ctx.style_of(Theme::Dark).visuals.window_fill,
            DARK_PAL.surf_low
        );
        assert_eq!(
            ctx.style_of(Theme::Light).visuals.window_fill,
            DARK_PAL.surf_low
        );
        apply_theme(&ctx, false);
        assert_eq!(ctx.theme(), Theme::Light);
        assert_eq!(
            ctx.style_of(Theme::Dark).visuals.window_fill,
            LIGHT_PAL.surf_low
        );
        assert_eq!(
            ctx.style_of(Theme::Light).visuals.override_text_color,
            Some(LIGHT_PAL.on_surface)
        );
    }
}
