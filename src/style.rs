//! Controls shared by the sign-in screen, camera wall, and focused player.
use egui::*;
pub const BG: Color32 = rgb(13, 18, 23);
pub const SIDE: Color32 = rgb(18, 24, 30);
pub const PANEL: Color32 = rgb(26, 33, 40);
pub const LIFT: Color32 = rgb(35, 44, 53);
pub const LINE: Color32 = rgb(43, 53, 62);
pub const TXT: Color32 = rgb(238, 243, 246);
pub const MUTE: Color32 = rgb(155, 170, 182);
pub const DIM: Color32 = rgb(125, 142, 155);
pub const GREEN: Color32 = rgb(83, 226, 184);
pub const DARK: Color32 = rgb(6, 42, 36);
pub const TINT: Color32 = rgb(24, 57, 52);
pub const GOLD: Color32 = rgb(244, 199, 122);
pub const RED: Color32 = rgb(255, 139, 132);
pub const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
pub fn setup(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let win = std::path::PathBuf::from(
        std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into()),
    )
    .join("Fonts");
    for (name, file) in [
        ("Segoe", "segoeui.ttf"),
        ("Strong", "seguisb.ttf"),
        ("Symbols", "segmdl2.ttf"),
    ] {
        let family = if name == "Segoe" {
            FontFamily::Proportional
        } else {
            FontFamily::Name(name.into())
        };
        let mut chain = fonts.families[&FontFamily::Proportional].clone();
        if let Ok(bytes) = std::fs::read(win.join(file)) {
            fonts
                .font_data
                .insert(name.into(), FontData::from_owned(bytes));
            chain.insert(0, name.to_owned());
        }
        fonts.families.insert(family, chain);
    }
    ctx.set_fonts(fonts);
    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(TextStyle::Body, normal(14.));
    style.text_styles.insert(TextStyle::Button, bold(14.));
    style.visuals = Visuals::dark();
    style.visuals.override_text_color = Some(TXT);
    style.visuals.selection.bg_fill = TINT;
    style.visuals.selection.stroke = Stroke::new(1.4f32, GREEN);
    style.visuals.hyperlink_color = GREEN;
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = SIDE;
    style.visuals.window_rounding = Rounding::same(14.);
    style.visuals.window_stroke = Stroke::new(1.0f32, LINE);
    style.visuals.extreme_bg_color = BG;
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.2f32, GREEN);
    style.visuals.widgets.open.fg_stroke = Stroke::new(1.2f32, GREEN);
    style.spacing.scroll = style::ScrollStyle::floating();
    style.animation_time = 0.08;
    ctx.set_style(style);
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
pub fn border(ui: &Ui, r: Rect, rad: f32, color: Color32) {
    ui.painter().rect_stroke(r, rad, Stroke::new(1.0f32, color));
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
    let layout = ui.painter().layout_no_wrap(t.to_owned(), bold(size), c);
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
    ui.painter().circle_filled(pos2(x, y), 3.25, c);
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
    Danger,
    Disabled,
}
pub fn button(ui: &Ui, r: Rect, id: &str, icon: &str, label: &str, k: Kind) -> Response {
    let response = if k == Kind::Disabled {
        ui.interact(r, ui.id().with(id), Sense::hover())
    } else {
        hit(ui, r, id)
    };
    let hover = response.hovered();
    let (bg, fg) = match k {
        Kind::Primary => (if hover { rgb(119, 238, 203) } else { GREEN }, DARK),
        Kind::Neutral => (if hover { LINE } else { LIFT }, TXT),
        Kind::Soft => (if hover { rgb(27, 71, 62) } else { TINT }, GREEN),
        Kind::Ghost => (
            if hover { LIFT } else { Color32::TRANSPARENT },
            if hover { TXT } else { MUTE },
        ),
        Kind::Danger => (rgb(71, 37, 40), RED),
        Kind::Disabled => (PANEL, DIM),
    };
    fill(ui, r, 8., bg);
    if response.has_focus() {
        border(ui, r, 8., GREEN);
    }
    let icon_size = if label.is_empty() { 17. } else { 15. };
    let offset = if icon.is_empty() {
        0.
    } else if label.is_empty() {
        icon_size
    } else {
        icon_size + 8.
    };
    let mut galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), bold(13.5), fg);
    let available = (r.width() - offset - 8.).max(1.);
    if galley.size().x > available && !label.is_empty() {
        let size = (13.5 * available / galley.size().x).max(11.);
        galley = ui
            .painter()
            .layout_no_wrap(label.to_owned(), bold(size), fg);
    }
    let x = r.center().x - (galley.size().x + offset) * 0.5;
    if !icon.is_empty() {
        glyph(ui, x + icon_size * 0.5, r.center().y, icon, icon_size, fg);
    }
    ui.painter().galley(
        pos2(x + offset, r.center().y - galley.size().y * 0.5 - 0.5),
        galley,
        fg,
    );
    response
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
    fill(ui, r, 9., BG);
    let pad = if icon.is_empty() { 13. } else { 39. };
    if !icon.is_empty() {
        glyph(ui, r.left() + 20., r.center().y, icon, 15., MUTE);
    }
    let inner = rect(
        r.left() + pad,
        r.center().y - 11.,
        r.width() - pad - 12.,
        24.,
    );
    let resp = ui.put(
        inner,
        TextEdit::singleline(buf)
            .id_salt(id)
            .frame(false)
            .password(mask)
            .font(normal(14.))
            .hint_text(hint)
            .desired_width(inner.width())
            .margin(Vec2::ZERO),
    );
    border(ui, r, 9., if resp.has_focus() { GREEN } else { LINE });
    resp
}
pub fn check(ui: &Ui, area: Rect, id: &str, label: &str, value: &mut bool) {
    let h = hit(ui, area, id);
    if h.clicked() {
        *value = !*value;
    }
    let sq = Rect::from_center_size(pos2(area.left() + 9., area.center().y), vec2(17., 17.));
    fill(ui, sq, 4., if *value { GREEN } else { BG });
    if *value {
        glyph(ui, sq.center().x, sq.center().y, "\u{e73e}", 11., DARK);
    } else {
        border(ui, sq, 4., if h.hovered() { GREEN } else { DIM });
    }
    text(
        ui,
        area.left() + 26.,
        area.center().y - 0.5,
        label,
        13.5,
        MUTE,
    );
}
pub fn mark(ui: &Ui, x: f32, y: f32, s: f32) {
    let r = rect(x, y, s, s);
    fill(ui, r, s * 0.24, GREEN);
    let c = r.center();
    ui.painter().circle_filled(c, s * 0.125, DARK);
    let t = Stroke::new(s * 0.07, DARK);
    for (i, j) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        let q = |a: f32, b: f32| c + vec2(i * s * a, j * s * b);
        ui.painter().add(Shape::line(
            vec![q(0.09, 0.28), q(0.21, 0.28), q(0.28, 0.21), q(0.28, 0.09)],
            t,
        ));
    }
}
pub fn brand(ui: &Ui, x: f32, y: f32) {
    mark(ui, x, y, 34.);
    title(ui, x + 44., y + 15., "WinTapo", 21.5, TXT);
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
