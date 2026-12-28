//! Digital zoom is a view into the decoded texture. Capture, recording,
//! playback and PTZ always keep the original camera frame.
use egui::{pos2, vec2, Pos2, Rect, Vec2};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Zoom {
    tenths: i32,
    offset: Vec2,
}

impl Default for Zoom {
    fn default() -> Self {
        Self {
            tenths: 10,
            offset: Vec2::ZERO,
        }
    }
}

impl Zoom {
    pub fn active(self) -> bool {
        self.tenths > 10
    }
    pub fn percent(self) -> i32 {
        self.tenths * 10
    }
    fn span(self) -> f32 {
        10. / self.tenths as f32
    }
    fn clamp(&mut self) {
        let limit = 1. - self.span();
        self.offset = self.offset.clamp(Vec2::ZERO, vec2(limit, limit));
    }
    fn set(&mut self, tenths: i32, anchor: Vec2) {
        let before = self.span();
        self.tenths = tenths.clamp(10, 40);
        self.offset += anchor * (before - self.span());
        self.clamp();
    }
    pub fn step(&mut self, direction: i32) {
        if direction == 0 {
            *self = Self::default();
        } else {
            self.set(self.tenths + direction, vec2(0.5, 0.5));
        }
    }
    pub fn toggle(&mut self, area: Rect, point: Pos2) {
        let point = area.clamp(point);
        let anchor = (point - area.min) / area.size().max(vec2(1., 1.));
        self.set(if self.active() { 10 } else { 20 }, anchor);
    }
    pub fn pan(&mut self, area: Rect, drag: Vec2) {
        self.offset -= drag * self.span() / area.size().max(vec2(1., 1.));
        self.clamp();
    }
    pub fn texture(self) -> Rect {
        Rect::from_min_size(pos2(self.offset.x, self.offset.y), Vec2::splat(self.span()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_are_exact_bounded_and_reversible() {
        let mut z = Zoom::default();
        for n in 1..=45 {
            z.step(1);
            assert_eq!(z.percent(), (100 + n * 10).min(400));
            assert!(z.texture().center().distance(pos2(0.5, 0.5)) < 0.00001);
        }
        for _ in 0..50 {
            z.step(-1);
        }
        assert_eq!(z, Zoom::default());
        z.step(1);
        z.step(0);
        assert_eq!(z, Zoom::default());
    }
    #[test]
    fn double_click_anchors_point_and_pan_stays_inside_the_frame() {
        let r = Rect::from_min_size(pos2(20., 11.), vec2(640., 360.));
        let mut z = Zoom::default();
        z.toggle(r, pos2(500., 101.));
        assert_eq!(z.percent(), 200);
        assert_eq!(z.texture().min, pos2(0.375, 0.125));
        z.pan(r, vec2(160., 90.));
        assert_eq!(z.texture().min, pos2(0.25, 0.0));
        z.pan(r, vec2(-1000., -1000.));
        assert_eq!(z.texture().max, pos2(1., 1.));
        z.toggle(r, r.center());
        assert_eq!(z.texture(), Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)));
    }
}
