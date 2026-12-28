//! GPU video: upload I420 planes as textures and convert YUV→RGB (and scale) in a fragment
//! shader, via an egui glow paint callback. Keeps the CPU out of per-pixel work.

use crate::decode::YuvFrame;
use eframe::egui_glow;
use eframe::glow::{self, HasContext};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

/// Shared video surface: the UI pushes the latest frame; the paint callback uploads and draws it.
#[derive(Clone)]
pub struct GpuVideo {
    frame: Arc<Mutex<Option<Arc<YuvFrame>>>>,
    released: Arc<AtomicBool>,
    gl: Arc<Mutex<Option<GlObjects>>>,
}

struct GlObjects {
    program: glow::Program,
    vao: glow::VertexArray,
    view: glow::UniformLocation,
    shape: glow::UniformLocation,
    tex: [glow::Texture; 3],
    size: (usize, usize),
}

impl GpuVideo {
    pub fn new() -> Self {
        GpuVideo {
            frame: Arc::new(Mutex::new(None)),
            released: Arc::new(AtomicBool::new(false)),
            gl: Arc::new(Mutex::new(None)),
        }
    }

    pub fn set_frame(&self, f: Arc<YuvFrame>) {
        *self.frame.lock().unwrap() = Some(f);
    }

    pub fn release(&self, gl: &glow::Context) {
        self.released.store(true, Ordering::Release);
        if let Some(objects) = self.gl.lock().unwrap().take() {
            unsafe {
                for tex in objects.tex {
                    gl.delete_texture(tex);
                }
                gl.delete_program(objects.program);
                gl.delete_vertex_array(objects.vao);
            }
        }
        self.frame.lock().unwrap().take();
    }

    /// Paint the current frame into `rect` (letterboxed by the caller's sizing).
    pub fn paint(&self, ui: &egui::Ui, rect: egui::Rect, view: egui::Rect, top_radius: f32) {
        let frame = self.frame.clone();
        let gl_state = self.gl.clone();
        let released = self.released.clone();
        let cb = egui_glow::CallbackFn::new(move |info, painter| {
            // A click may have retired this surface *after* the callback was
            // queued. Never create orphan textures after a pause or sign-out.
            if released.load(Ordering::Acquire) {
                return;
            }
            let gl = painter.gl();
            let mut guard = gl_state.lock().unwrap();
            if guard.is_none() {
                match GlObjects::new(gl) {
                    Some(o) => *guard = Some(o),
                    None => return,
                }
            }
            let objs = guard.as_mut().unwrap();
            let next = frame.lock().unwrap().take();
            unsafe {
                objs.draw(gl, next.as_deref(), &info, view, top_radius);
            }
        });
        ui.painter().add(egui::PaintCallback {
            rect,
            callback: Arc::new(cb),
        });
    }
}

const VERT: &str = r#"#version 330 core
out vec2 uv;
out vec2 screen_uv;
uniform vec3 camera_view;
void main() {
    // Fullscreen triangle from the vertex id; flip V so texture row 0 is at the top.
    vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    screen_uv = vec2(p.x, 1.0 - p.y);
    uv = camera_view.xy + screen_uv * camera_view.z;
    gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}
"#;

const FRAG: &str = r#"#version 330 core
in vec2 uv;
in vec2 screen_uv;
uniform vec3 card_shape;
out vec4 color;
uniform sampler2D texY;
uniform sampler2D texU;
uniform sampler2D texV;
void main() {
    float y = texture(texY, uv).r;
    float u = texture(texU, uv).r - 0.5;
    float v = texture(texV, uv).r - 0.5;
    // BT.601 full-range
    float r = y + 1.402 * v;
    float g = y - 0.344 * u - 0.714 * v;
    float b = y + 1.772 * u;
    // Clip the two outer corners of the preview to the card. Work in
    // screen pixels so the corners stay put when a camera is magnified.
    vec2 edge = vec2(min(screen_uv.x, 1.0 - screen_uv.x), screen_uv.y) * card_shape.xy;
    float coverage = 1.0;
    if (max(edge.x, edge.y) < card_shape.z) {
        coverage = 1.0 - smoothstep(card_shape.z - 0.5, card_shape.z + 0.5,
                                     length(vec2(card_shape.z) - edge));
    }
    color = vec4(r, g, b, 1.0) * coverage;
}
"#;

impl GlObjects {
    fn new(gl: &glow::Context) -> Option<Self> {
        unsafe {
            let program = gl.create_program().ok()?;
            for (ty, src) in [(glow::VERTEX_SHADER, VERT), (glow::FRAGMENT_SHADER, FRAG)] {
                let sh = gl.create_shader(ty).ok()?;
                gl.shader_source(sh, src);
                gl.compile_shader(sh);
                if !gl.get_shader_compile_status(sh) {
                    gl.delete_shader(sh);
                    gl.delete_program(program);
                    return None;
                }
                gl.attach_shader(program, sh);
                gl.delete_shader(sh);
            }
            gl.link_program(program);
            if !gl.get_program_link_status(program) {
                gl.delete_program(program);
                return None;
            }
            let view = gl.get_uniform_location(program, "camera_view")?;
            let shape = gl.get_uniform_location(program, "card_shape")?;
            let vao = gl.create_vertex_array().ok()?;
            let tex = [make_tex(gl)?, make_tex(gl)?, make_tex(gl)?];
            gl.use_program(Some(program));
            for (unit, name) in ["texY", "texU", "texV"].into_iter().enumerate() {
                if let Some(loc) = gl.get_uniform_location(program, name) {
                    gl.uniform_1_i32(Some(&loc), unit as i32);
                }
            }
            gl.use_program(None);
            Some(GlObjects {
                program,
                vao,
                view,
                shape,
                tex,
                size: (0, 0),
            })
        }
    }

    unsafe fn draw(
        &mut self,
        gl: &glow::Context,
        frame: Option<&YuvFrame>,
        info: &egui::PaintCallbackInfo,
        view: egui::Rect,
        top_radius: f32,
    ) {
        if self.size == (0, 0) && frame.is_none() {
            return;
        }
        let vp = info.viewport_in_pixels();
        gl.viewport(vp.left_px, vp.from_bottom_px, vp.width_px, vp.height_px);
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1); // R8 rows aren't 4-byte aligned
        gl.use_program(Some(self.program));
        gl.uniform_3_f32(Some(&self.view), view.left(), view.top(), view.width());
        gl.uniform_3_f32(
            Some(&self.shape),
            vp.width_px as f32,
            vp.height_px as f32,
            (top_radius * info.pixels_per_point).min(vp.width_px.min(vp.height_px) as f32 * 0.5),
        );
        for (unit, tex) in self.tex.iter().enumerate() {
            gl.active_texture(glow::TEXTURE0 + unit as u32);
            gl.bind_texture(glow::TEXTURE_2D, Some(*tex));
            if let Some(f) = frame {
                let (w, h, data) = match unit {
                    0 => (f.w, f.h, &f.y),
                    1 => (f.w / 2, f.h / 2, &f.u),
                    _ => (f.w / 2, f.h / 2, &f.v),
                };
                if self.size != (f.w, f.h) {
                    gl.tex_image_2d(
                        glow::TEXTURE_2D,
                        0,
                        glow::R8 as i32,
                        w as i32,
                        h as i32,
                        0,
                        glow::RED,
                        glow::UNSIGNED_BYTE,
                        Some(data),
                    );
                } else {
                    gl.tex_sub_image_2d(
                        glow::TEXTURE_2D,
                        0,
                        0,
                        0,
                        w as i32,
                        h as i32,
                        glow::RED,
                        glow::UNSIGNED_BYTE,
                        glow::PixelUnpackData::Slice(data),
                    );
                }
            }
        }
        if let Some(f) = frame {
            self.size = (f.w, f.h);
        }
        gl.bind_vertex_array(Some(self.vao));
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
        // Leave no camera texture on auxiliary units when the egui painter
        // resumes, especially when the next update will retire this tile.
        gl.bind_vertex_array(None);
        gl.use_program(None);
        for unit in (0..3).rev() {
            gl.active_texture(glow::TEXTURE0 + unit);
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 4);
    }
}

unsafe fn make_tex(gl: &glow::Context) -> Option<glow::Texture> {
    let t = gl.create_texture().ok()?;
    gl.bind_texture(glow::TEXTURE_2D, Some(t));
    gl.tex_parameter_i32(
        glow::TEXTURE_2D,
        glow::TEXTURE_MIN_FILTER,
        glow::LINEAR as i32,
    );
    gl.tex_parameter_i32(
        glow::TEXTURE_2D,
        glow::TEXTURE_MAG_FILTER,
        glow::LINEAR as i32,
    );
    gl.tex_parameter_i32(
        glow::TEXTURE_2D,
        glow::TEXTURE_WRAP_S,
        glow::CLAMP_TO_EDGE as i32,
    );
    gl.tex_parameter_i32(
        glow::TEXTURE_2D,
        glow::TEXTURE_WRAP_T,
        glow::CLAMP_TO_EDGE as i32,
    );
    Some(t)
}
