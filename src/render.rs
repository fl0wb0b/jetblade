//! OpenGL-Darstellung: Schatten, HDR-Szene, Leuchten, Tempo-Unschärfe.
use crate::craft::{self, Mesh, Vert};
use crate::world::{Look, World};
use eframe::glow::{self, HasContext};
use glam::{Mat4, Vec3};
use std::collections::HashMap;

type Tex = glow::Texture;

struct Prog {
    p: glow::Program,
    u: HashMap<String, glow::UniformLocation>,
}

pub struct GpuMesh {
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    ibo: glow::Buffer,
    /// Räumliche Kacheln: untere und obere Ecke, erster Index, Anzahl.
    parts: Vec<(Vec3, Vec3, i32, i32)>,
}

struct Target {
    w: i32,
    h: i32,
    samples: i32,
    ms: glow::Framebuffer,
    ms_c: glow::Renderbuffer,
    ms_d: glow::Renderbuffer,
    hdr: (glow::Framebuffer, Tex),
    bloom: Vec<(glow::Framebuffer, Tex, i32, i32)>,
    /// Umgebungsverdeckung in halber Auflösung.
    ao: (glow::Framebuffer, Tex, i32, i32),
}

pub struct ShipDraw {
    pub craft: usize,
    pub model: Mat4,
    pub hurt: f32,
    pub visible: bool,
    /// Leuchtender Rand beim Angriff: Farbe links und rechts, schwarz heißt aus.
    pub edge: [Vec3; 2],
}

/// Additive Leuchtpunkte: Position, uv, Farbe, Stärke.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Spark {
    pub p: [f32; 3],
    pub uv: [f32; 2],
    pub c: [f32; 4],
}

pub struct View {
    pub cam: Vec3,
    pub fwd: Vec3,
    pub up: Vec3,
    pub fov: f32,
    /// Rechteck im Fenster in Pixeln (x, y von unten, b, h)
    pub rect: [i32; 4],
    pub flow: Vec3,
    pub warn: f32,
    pub focus: Vec3,
    pub skip: Option<usize>,
}

#[derive(Default)]
pub struct Scene {
    pub views: Vec<View>,
    pub ships: Vec<ShipDraw>,
    /// Je Ansicht ein Satz, weil die Punkte zur Kamera zeigen.
    pub sparks: Vec<Vec<Spark>>,
    pub glows: Vec<(Vec3, f32, Vec3)>,
    pub time: f32,
    pub flash: f32,
    pub fade: f32,
    pub quality: usize,
    /// 0 Klar, 1 Plakat, 2 Beton, 3 Glas
    pub style: usize,
    pub showroom: bool,
}

pub struct Renderer {
    lit: Prog,
    depth: Prog,
    sky: Prog,
    add: Prog,
    post: Prog,
    empty: glow::VertexArray,
    skies: Vec<Tex>,
    tex: [[Tex; 4]; 4],
    shadow: (glow::Framebuffer, Tex),
    /// Fernschatten der stehenden Welt, je Ansicht mit dem Ort, für den er gilt.
    far: Vec<(glow::Framebuffer, Tex, Option<(Vec3, Mat4)>)>,
    ships: Vec<GpuMesh>,
    pub world: Option<(GpuMesh, Look)>,
    room: (GpuMesh, Look),
    stream: (glow::VertexArray, glow::Buffer),
    targets: Vec<Target>,
}

const SHADOW: i32 = 2048;
/// Halbe Kantenlänge des Fernschattens und wie weit die Ansicht wandern darf, bis er neu entsteht.
const FAR_SPAN: f32 = 700.0;
const FAR_MOVE: f32 = 90.0;

/// Sortiert die Dreiecke in Kacheln, damit nur Sichtbares gezeichnet wird.
fn chunk(m: &Mesh) -> (Vec<u32>, Vec<(Vec3, Vec3, i32, i32)>) {
    let at = |i: u32| Vec3::from(m.v[i as usize].p);
    let mut cells = std::collections::BTreeMap::<(bool, i32, i32), Vec<u32>>::new();
    for t in m.i.chunks_exact(3) {
        let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
        let mid = (a + b + c) / 3.0;
        // Große Bodenstücke in groben Kacheln, sonst zieht ein einzelnes Dreieck jede Kachel auf
        let wide = (a.max(b).max(c) - a.min(b).min(c)).max_element() > 90.0;
        let size = if wide { 2400.0 } else { 260.0 };
        cells.entry((wide, (mid.x / size).floor() as i32, (mid.z / size).floor() as i32)).or_default().extend(t);
    }
    let mut order = Vec::with_capacity(m.i.len());
    let parts = cells.into_values().map(|c| {
        let (lo, hi) = c.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &i| (lo.min(at(i)), hi.max(at(i))));
        let first = order.len() as i32;
        order.extend(&c);
        (lo, hi, first, c.len() as i32)
    }).collect();
    (order, parts)
}

/// Liegt der Quader ganz oder teilweise im Sichtkörper der Matrix?
fn visible(vp: &Mat4, lo: Vec3, hi: Vec3) -> bool {
    let w = vp.row(3);
    [w + vp.row(0), w - vp.row(0), w + vp.row(1), w - vp.row(1), w + vp.row(2), w - vp.row(2)].iter().all(|p| {
        let n = p.truncate();
        n.dot(Vec3::select(n.cmpge(Vec3::ZERO), hi, lo)) + p.w >= 0.0
    })
}

fn look_to(eye: Vec3, dir: Vec3, up: Vec3) -> Mat4 {
    let f = dir.normalize();
    let s = f.cross(up).normalize();
    let u = s.cross(f);
    Mat4::from_cols_array(&[s.x, u.x, -f.x, 0.0, s.y, u.y, -f.y, 0.0, s.z, u.z, -f.z, 0.0, -s.dot(eye), -u.dot(eye), f.dot(eye), 1.0])
}
fn ortho(l: f32, r: f32, b: f32, t: f32, n: f32, f: f32) -> Mat4 {
    Mat4::from_cols_array(&[2.0 / (r - l), 0.0, 0.0, 0.0, 0.0, 2.0 / (t - b), 0.0, 0.0, 0.0, 0.0, -2.0 / (f - n), 0.0,
        -(r + l) / (r - l), -(t + b) / (t - b), -(f + n) / (f - n), 1.0])
}
fn persp(fovy: f32, aspect: f32, n: f32, f: f32) -> Mat4 {
    let k = 1.0 / (fovy * 0.5).tan();
    Mat4::from_cols_array(&[k / aspect, 0.0, 0.0, 0.0, 0.0, k, 0.0, 0.0, 0.0, 0.0, (f + n) / (n - f), -1.0, 0.0, 0.0, 2.0 * f * n / (n - f), 0.0])
}

unsafe fn program(gl: &glow::Context, vs: &str, fs: &str) -> Prog {
    unsafe {
        let p = gl.create_program().unwrap();
        for (k, src) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
            let s = gl.create_shader(k).unwrap();
            gl.shader_source(s, src);
            gl.compile_shader(s);
            if !gl.get_shader_compile_status(s) {
                panic!("Shader: {}", gl.get_shader_info_log(s));
            }
            gl.attach_shader(p, s);
        }
        gl.link_program(p);
        if !gl.get_program_link_status(p) {
            panic!("Shader-Link: {}", gl.get_program_info_log(p));
        }
        let mut u = HashMap::new();
        for i in 0..gl.get_active_uniforms(p) {
            if let Some(a) = gl.get_active_uniform(p, i) {
                if let Some(l) = gl.get_uniform_location(p, &a.name) {
                    u.insert(a.name.trim_end_matches("[0]").to_string(), l);
                }
            }
        }
        Prog { p, u }
    }
}

impl Prog {
    unsafe fn f(&self, gl: &glow::Context, n: &str, v: f32) {
        unsafe { gl.uniform_1_f32(self.u.get(n), v) }
    }
    unsafe fn i(&self, gl: &glow::Context, n: &str, v: i32) {
        unsafe { gl.uniform_1_i32(self.u.get(n), v) }
    }
    unsafe fn v3(&self, gl: &glow::Context, n: &str, v: Vec3) {
        unsafe { gl.uniform_3_f32(self.u.get(n), v.x, v.y, v.z) }
    }
    unsafe fn m(&self, gl: &glow::Context, n: &str, v: Mat4) {
        unsafe { gl.uniform_matrix_4_f32_slice(self.u.get(n), false, &v.to_cols_array()) }
    }
}

fn bytes<T: Copy>(v: &[T]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) }
}

unsafe fn upload(gl: &glow::Context, m: &Mesh) -> GpuMesh {
    unsafe {
        let vao = gl.create_vertex_array().unwrap();
        let vbo = gl.create_buffer().unwrap();
        let ibo = gl.create_buffer().unwrap();
        let (order, parts) = chunk(m);
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&m.v), glow::STATIC_DRAW);
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ibo));
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, bytes(&order), glow::STATIC_DRAW);
        let st = std::mem::size_of::<Vert>() as i32;
        for (i, (n, o)) in [(3, 0), (3, 12), (2, 24), (3, 32), (1, 44)].into_iter().enumerate() {
            gl.enable_vertex_attrib_array(i as u32);
            gl.vertex_attrib_pointer_f32(i as u32, n, glow::FLOAT, false, st, o);
        }
        gl.bind_vertex_array(None);
        GpuMesh { vao, vbo, ibo, parts }
    }
}

unsafe fn picture(gl: &glow::Context, data: &[u8], clamp: bool) -> Tex {
    let img = image::load_from_memory(data).expect("Bild").to_rgb8();
    unsafe {
        let t = gl.create_texture().unwrap();
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::SRGB8 as i32, img.width() as i32, img.height() as i32, 0, glow::RGB, glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(&img)));
        gl.generate_mipmap(glow::TEXTURE_2D);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
        let w = if clamp { glow::CLAMP_TO_EDGE } else { glow::REPEAT } as i32;
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, w);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, w);
        if !clamp && gl.supported_extensions().contains("GL_EXT_texture_filter_anisotropic") {
            gl.tex_parameter_f32(glow::TEXTURE_2D, 0x84FE, 8.0);
        }
        t
    }
}

unsafe fn color_target(gl: &glow::Context, w: i32, h: i32) -> (glow::Framebuffer, Tex) {
    unsafe {
        let t = gl.create_texture().unwrap();
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA16F as i32, w, h, 0, glow::RGBA, glow::HALF_FLOAT, glow::PixelUnpackData::Slice(None));
        for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
        }
        let f = gl.create_framebuffer().unwrap();
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(t), 0);
        (f, t)
    }
}

unsafe fn shadow_target(gl: &glow::Context) -> (glow::Framebuffer, Tex) {
    unsafe {
        let st = gl.create_texture().unwrap();
        gl.bind_texture(glow::TEXTURE_2D, Some(st));
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::DEPTH_COMPONENT24 as i32, SHADOW, SHADOW, 0, glow::DEPTH_COMPONENT, glow::UNSIGNED_INT, glow::PixelUnpackData::Slice(None));
        for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE), (glow::TEXTURE_COMPARE_MODE, glow::COMPARE_REF_TO_TEXTURE), (glow::TEXTURE_COMPARE_FUNC, glow::LEQUAL)] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
        }
        let sf = gl.create_framebuffer().unwrap();
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(sf));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D, Some(st), 0);
        gl.draw_buffers(&[glow::NONE]);
        gl.read_buffer(glow::NONE);
        (sf, st)
    }
}

impl Target {
    unsafe fn new(gl: &glow::Context, w: i32, h: i32, samples: i32) -> Target {
        unsafe {
            let ms = gl.create_framebuffer().unwrap();
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(ms));
            let ms_c = gl.create_renderbuffer().unwrap();
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(ms_c));
            gl.renderbuffer_storage_multisample(glow::RENDERBUFFER, samples, glow::RGBA16F, w, h);
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::RENDERBUFFER, Some(ms_c));
            let ms_d = gl.create_renderbuffer().unwrap();
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(ms_d));
            gl.renderbuffer_storage_multisample(glow::RENDERBUFFER, samples, glow::DEPTH_COMPONENT32F, w, h);
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::RENDERBUFFER, Some(ms_d));
            let hdr = color_target(gl, w, h);
            let mut bloom = vec![];
            let (mut bw, mut bh) = (w / 2, h / 2);
            for _ in 0..6 {
                let (f, t) = color_target(gl, bw.max(2), bh.max(2));
                bloom.push((f, t, bw.max(2), bh.max(2)));
                bw /= 2;
                bh /= 2;
            }
            let (aw, ah) = ((w / 2).max(2), (h / 2).max(2));
            let (f, t) = color_target(gl, aw, ah);
            Target { w, h, samples, ms, ms_c, ms_d, hdr, bloom, ao: (f, t, aw, ah) }
        }
    }
    unsafe fn drop(self, gl: &glow::Context) {
        unsafe {
            gl.delete_framebuffer(self.ms);
            gl.delete_renderbuffer(self.ms_c);
            gl.delete_renderbuffer(self.ms_d);
            gl.delete_framebuffer(self.hdr.0);
            gl.delete_texture(self.hdr.1);
            for b in self.bloom.into_iter().chain([self.ao]) {
                gl.delete_framebuffer(b.0);
                gl.delete_texture(b.1);
            }
        }
    }
}

const FULL: &str = "#version 330 core
out vec2 vUV;
void main() { vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); vUV = p; gl_Position = vec4(p * 2.0 - 1.0, 1.0, 1.0); }";
const ADD_V: &str = "#version 330 core
layout(location=0) in vec3 aP; layout(location=1) in vec2 aUV; layout(location=2) in vec4 aC;
uniform mat4 uVP; out vec2 vUV; out vec4 vC; flat out ivec2 vK;
void main() { vec2 k = floor((aUV + 2.0) / 4.0); vK = ivec2(k); vUV = aUV - 4.0 * k; vC = aC; gl_Position = uVP * vec4(aP, 1.0); }";
const ADD_F: &str = include_str!("shaders/spark.frag");
const DEPTH_F: &str = "#version 330 core
void main() {}";

impl Renderer {
    pub fn new(gl: &glow::Context) -> Renderer {
        let common = include_str!("shaders/common.glsl");
        let vs = include_str!("shaders/lit.vert");
        unsafe {
            let lit = program(gl, vs, &format!("{common}\n{}", include_str!("shaders/lit.frag")));
            let depth = program(gl, vs, DEPTH_F);
            let sky = program(gl, FULL, &format!("{common}\n{}", include_str!("shaders/sky.frag")));
            let add = program(gl, ADD_V, ADD_F);
            let post = program(gl, FULL, include_str!("shaders/post.frag"));
            let skies: Vec<Tex> = [
                &include_bytes!("../assets/sky/sky_amber.png")[..],
                include_bytes!("../assets/sky/sky_coral.png"),
                include_bytes!("../assets/sky/sky_ice.png"),
                include_bytes!("../assets/sky/sky_rust.png"),
                include_bytes!("../assets/sky/sky_night.png"),
                include_bytes!("../assets/sky/sky_storm.png"),
                include_bytes!("../assets/sky/sky_blue.png"),
            ]
            .iter()
            .map(|d| picture(gl, d, true))
            .collect();
            let tex = [
                [
                    picture(gl, include_bytes!("../assets/tex/klar/rock.png"), false),
                    picture(gl, include_bytes!("../assets/tex/klar/hull.png"), false),
                    picture(gl, include_bytes!("../assets/tex/klar/facade.png"), false),
                    picture(gl, include_bytes!("../assets/tex/klar/deck.png"), false),
                ],
                [
                    picture(gl, include_bytes!("../assets/tex/plakat/rock.png"), false),
                    picture(gl, include_bytes!("../assets/tex/plakat/hull.png"), false),
                    picture(gl, include_bytes!("../assets/tex/plakat/facade.png"), false),
                    picture(gl, include_bytes!("../assets/tex/plakat/deck.png"), false),
                ],
                [
                    picture(gl, include_bytes!("../assets/tex/beton/rock.png"), false),
                    picture(gl, include_bytes!("../assets/tex/beton/hull.png"), false),
                    picture(gl, include_bytes!("../assets/tex/beton/facade.png"), false),
                    picture(gl, include_bytes!("../assets/tex/beton/deck.png"), false),
                ],
                [
                    picture(gl, include_bytes!("../assets/tex/rock.png"), false),
                    picture(gl, include_bytes!("../assets/tex/hull.png"), false),
                    picture(gl, include_bytes!("../assets/tex/facade.png"), false),
                    picture(gl, include_bytes!("../assets/tex/deck.png"), false),
                ],
            ];
            let (sf, st) = shadow_target(gl);

            let ships = craft::CRAFTS.iter().map(|c| upload(gl, &craft::build(c).mesh)).collect();
            let r = crate::world::showroom();
            let room = (upload(gl, &r.solid), r.look);
            let sv = gl.create_vertex_array().unwrap();
            let sb = gl.create_buffer().unwrap();
            gl.bind_vertex_array(Some(sv));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(sb));
            for (i, (n, o)) in [(3, 0), (2, 12), (4, 20)].into_iter().enumerate() {
                gl.enable_vertex_attrib_array(i as u32);
                gl.vertex_attrib_pointer_f32(i as u32, n, glow::FLOAT, false, 36, o);
            }
            let empty = gl.create_vertex_array().unwrap();
            gl.bind_vertex_array(None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            Renderer { lit, depth, sky, add, post, empty, skies, tex, shadow: (sf, st), far: vec![], ships, world: None, room, stream: (sv, sb), targets: vec![] }
        }
    }

    pub fn clear_world(&mut self, gl: &glow::Context) {
        for f in &mut self.far {
            f.2 = None;
        }
        unsafe {
            if let Some((m, _)) = self.world.take() {
                gl.delete_vertex_array(m.vao);
                gl.delete_buffer(m.vbo);
                gl.delete_buffer(m.ibo);
            }
        }
    }

    pub fn set_world(&mut self, gl: &glow::Context, w: &World) {
        self.clear_world(gl);
        unsafe {
            self.world = Some((upload(gl, &w.solid), w.look));
        }
    }

    unsafe fn sky_uniforms(&self, gl: &glow::Context, p: &Prog, l: &Look, s: &Scene, cam: Vec3) {
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.skies[l.sky]));
            p.i(gl, "uSky", 0);
            p.v3(gl, "uSun", l.sun);
            p.v3(gl, "uSunCol", l.sun_col);
            p.v3(gl, "uGround", l.ground);
            p.v3(gl, "uCam", cam);
            p.f(gl, "uSkyGain", l.sky_gain);
            p.f(gl, "uTime", s.time % 1000.0);
            p.f(gl, "uKind", if s.showroom { -1.0 } else { l.kind });
            p.f(gl, "uFlash", s.flash);
            p.i(gl, "uStyle", s.style as i32);
        }
    }

    /// Zeichnet die Kacheln im Sichtkörper von `mvp`, benachbarte in einem Aufruf.
    unsafe fn draw(gl: &glow::Context, m: &GpuMesh, mvp: &Mat4) {
        unsafe {
            gl.bind_vertex_array(Some(m.vao));
            let mut run = (0, 0);
            for (_, _, first, n) in m.parts.iter().filter(|p| visible(mvp, p.0, p.1)) {
                if run.0 + run.1 == *first {
                    run.1 += n;
                } else {
                    if run.1 > 0 {
                        gl.draw_elements(glow::TRIANGLES, run.1, glow::UNSIGNED_INT, run.0 * 4);
                    }
                    run = (*first, *n);
                }
            }
            if run.1 > 0 {
                gl.draw_elements(glow::TRIANGLES, run.1, glow::UNSIGNED_INT, run.0 * 4);
            }
        }
    }

    pub fn render(&mut self, gl: &glow::Context, s: &Scene, out: Option<glow::Framebuffer>) {
        unsafe {
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::BLEND);
            gl.disable(glow::FRAMEBUFFER_SRGB);
            for i in 0..s.views.len() {
                self.view(gl, s, i, out);
            }
            gl.bind_vertex_array(None);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_framebuffer(glow::FRAMEBUFFER, out);
            gl.disable(glow::DEPTH_TEST);
            gl.depth_mask(true);
            gl.enable(glow::BLEND);
        }
    }

    unsafe fn view(&mut self, gl: &glow::Context, s: &Scene, idx: usize, out: Option<glow::Framebuffer>) {
        let v = &s.views[idx];
        let (scale, samples) = [(0.62, 2), (0.85, 4), (1.0, 4)][s.quality.min(2)];
        let (w, h) = (((v.rect[2] as f32 * scale) as i32).max(8), ((v.rect[3] as f32 * scale) as i32).max(8));
        unsafe {
            if self.targets.get(idx).is_none_or(|t| (t.w, t.h, t.samples) != (w, h, samples)) {
                let t = Target::new(gl, w, h, samples);
                if idx < self.targets.len() {
                    std::mem::replace(&mut self.targets[idx], t).drop(gl);
                } else {
                    self.targets.push(t);
                }
            }
            while self.far.len() <= idx {
                let (f, t) = shadow_target(gl);
                self.far.push((f, t, None));
            }
            let t = &self.targets[idx];
            let (mesh, look) = match (&self.world, s.showroom) {
                (Some(w), false) => (&w.0, w.1),
                _ => (&self.room.0, self.room.1),
            };

            // Schatten
            let span = if s.showroom { 14.0 } else { 105.0 };
            let c = v.focus;
            let up = if look.sun.y > 0.95 { Vec3::X } else { Vec3::Y };
            let light = look_to(Vec3::ZERO, -look.sun, up);
            // auf Texel einrasten, damit Kanten nicht flimmern
            let q = light.transform_point3(c);
            let tx = 2.0 * span / SHADOW as f32;
            let q = Vec3::new((q.x / tx).round() * tx, (q.y / tx).round() * tx, q.z);
            let sm = ortho(q.x - span, q.x + span, q.y - span, q.y + span, -q.z - 420.0, -q.z + 420.0) * light;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.shadow.0));
            gl.viewport(0, 0, SHADOW, SHADOW);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.depth_mask(true);
            gl.clear_depth_f32(1.0);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            gl.enable(glow::POLYGON_OFFSET_FILL);
            gl.polygon_offset(2.0, 4.0);
            gl.use_program(Some(self.depth.p));
            self.depth.m(gl, "uVP", sm);
            self.depth.m(gl, "uModel", Mat4::IDENTITY);
            Self::draw(gl, mesh, &sm);
            // Im Hangar besitzt jede Kamera ein eigenes Modell samt Schatten und Licht.
            let ships = s
                .ships
                .iter()
                .enumerate()
                .filter(|(i, _)| !s.showroom || *i == idx);
            for (_, sh) in ships.clone() {
                // Geister und ausgeschiedene Gleiter werfen keinen Schatten.
                if !sh.visible || sh.hurt < 0.0 {
                    continue;
                }
                self.depth.m(gl, "uModel", sh.model);
                Self::draw(gl, &self.ships[sh.craft], &(sm * sh.model));
            }
            // Fernschatten: nur die stehende Welt, deshalb reicht ein neues Bild alle FAR_MOVE Meter
            let distant = !s.showroom && s.quality > 0;
            if distant {
                let c = v.focus + v.fwd * (FAR_SPAN * 0.55);
                if self.far[idx].2.is_none_or(|(at, _)| at.distance(c) > FAR_MOVE) {
                    let q = light.transform_point3(c);
                    let m = ortho(q.x - FAR_SPAN, q.x + FAR_SPAN, q.y - FAR_SPAN, q.y + FAR_SPAN, -q.z - 1800.0, -q.z + 1800.0) * light;
                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.far[idx].0));
                    gl.clear(glow::DEPTH_BUFFER_BIT);
                    self.depth.m(gl, "uVP", m);
                    self.depth.m(gl, "uModel", Mat4::IDENTITY);
                    Self::draw(gl, mesh, &m);
                    self.far[idx].2 = Some((c, m));
                }
            }
            gl.disable(glow::POLYGON_OFFSET_FILL);

            // Szene
            let proj = persp(v.fov.to_radians(), w as f32 / h as f32, if s.showroom { 0.1 } else { 0.6 }, 16_000.0);
            let vp = proj * look_to(v.cam, v.fwd, v.up);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.ms));
            gl.viewport(0, 0, w, h);
            gl.clear_color(0.0, 0.0, 0.0, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            gl.use_program(Some(self.lit.p));
            self.sky_uniforms(gl, &self.lit, &look, s, v.cam);
            for (i, (n, tex)) in [("uRock", self.tex[s.style.min(3)][0]), ("uHull", self.tex[s.style.min(3)][1]), ("uFacade", self.tex[s.style.min(3)][2]), ("uDeck", self.tex[s.style.min(3)][3]), ("uShadow", self.shadow.1), ("uFarShadow", self.far[idx].1)].into_iter().enumerate() {
                gl.active_texture(glow::TEXTURE1 + i as u32);
                gl.bind_texture(glow::TEXTURE_2D, Some(tex));
                self.lit.i(gl, n, i as i32 + 1);
            }
            self.lit.m(gl, "uVP", vp);
            self.lit.m(gl, "uModel", Mat4::IDENTITY);
            self.lit.m(gl, "uShadowM", sm);
            self.lit.m(gl, "uFarM", self.far[idx].2.map_or(Mat4::IDENTITY, |f| f.1));
            self.lit.i(gl, "uFar", distant as i32);
            self.lit.v3(gl, "uAccA", look.acc_a);
            self.lit.v3(gl, "uAccB", look.acc_b);
            self.lit.f(gl, "uFog", if s.showroom { 0.012 } else { look.fog });
            self.lit.f(gl, "uLamps", look.lamps);
            self.lit.f(gl, "uGlowGain", 1.0);
            self.lit.f(gl, "uHurt", 0.0);
            self.lit.i(gl, "uVeil", 0);
            self.lit.f(gl, "uShell", 0.0);
            self.lit.v3(gl, "uEdgeL", Vec3::ZERO);
            self.lit.v3(gl, "uEdgeR", Vec3::ZERO);
            let mut near: Vec<&(Vec3, f32, Vec3)> = Vec::new();
            if !s.showroom {
                near.extend(s.glows.iter());
                near.sort_by(|a, b| {
                    a.0.distance_squared(v.focus)
                        .total_cmp(&b.0.distance_squared(v.focus))
                });
            }
            let (mut gp, mut gc) = ([0.0f32; 32], [0.0f32; 24]);
            let lights = near
                .into_iter()
                .chain(s.glows.get(idx).filter(|_| s.showroom));
            for (i, g) in lights.take(8).enumerate() {
                gp[i * 4..i * 4 + 4].copy_from_slice(&[g.0.x, g.0.y, g.0.z, g.1]);
                gc[i * 3..i * 3 + 3].copy_from_slice(&g.2.to_array());
            }
            gl.uniform_4_f32_slice(self.lit.u.get("uGlowP"), &gp);
            gl.uniform_3_f32_slice(self.lit.u.get("uGlowC"), &gc);
            Self::draw(gl, mesh, &vp);
            self.lit.i(gl, "uVeil", !s.showroom as i32);
            for (i, sh) in ships {
                if !sh.visible || v.skip == Some(i) {
                    continue;
                }
                self.lit.m(gl, "uModel", sh.model);
                self.lit.f(gl, "uHurt", sh.hurt);
                self.lit.v3(gl, "uEdgeL", sh.edge[0]);
                self.lit.v3(gl, "uEdgeR", sh.edge[1]);
                Self::draw(gl, &self.ships[sh.craft], &(vp * sh.model));
                if sh.edge != [Vec3::ZERO; 2] {
                    // Leuchtende Hülle knapp über dem Rumpf, sichtbar als Saum um die Kontur
                    gl.enable(glow::BLEND);
                    gl.blend_equation(glow::FUNC_ADD);
                    gl.blend_func_separate(glow::ONE, glow::ONE_MINUS_SRC_ALPHA, glow::ZERO, glow::ONE);
                    gl.depth_mask(false);
                    for k in 1..=[1, 3, 4][s.quality.min(2)] {
                        self.lit.f(gl, "uShell", k as f32);
                        Self::draw(gl, &self.ships[sh.craft], &(vp * sh.model));
                    }
                    self.lit.f(gl, "uShell", 0.0);
                    gl.depth_mask(true);
                    gl.disable(glow::BLEND);
                }
            }
            // Himmel
            gl.use_program(Some(self.sky.p));
            self.sky_uniforms(gl, &self.sky, &look, s, v.cam);
            self.sky.m(gl, "uInvVP", vp.inverse());
            gl.bind_vertex_array(Some(self.empty));
            gl.depth_mask(false);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            // Umgebungsverdeckung aus der Tiefe, vor den Leuchteffekten, damit sie diese nicht dämpft
            let resolve = || {
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(t.ms));
                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(t.hdr.0));
                gl.blit_framebuffer(0, 0, w, h, 0, 0, w, h, glow::COLOR_BUFFER_BIT, glow::NEAREST);
            };
            if s.quality > 0 {
                resolve();
                gl.disable(glow::DEPTH_TEST);
                gl.use_program(Some(self.post.p));
                self.post.i(gl, "uTex", 0);
                self.post.i(gl, "uBloom", 1);
                self.post.i(gl, "uStyle", s.style as i32);
                let half = (v.fov.to_radians() * 0.5).tan();
                gl.uniform_2_f32(self.post.u.get("uProj"), half * w as f32 / h as f32, half);
                gl.uniform_2_f32(self.post.u.get("uPx"), 1.0 / w as f32, 1.0 / h as f32);
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D, Some(t.hdr.1));
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.ao.0));
                gl.viewport(0, 0, t.ao.2, t.ao.3);
                self.post.i(gl, "uSteps", if s.quality == 1 { 7 } else { 14 });
                self.post.i(gl, "uPass", 4);
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
                gl.active_texture(glow::TEXTURE1);
                gl.bind_texture(glow::TEXTURE_2D, Some(t.ao.1));
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.ms));
                gl.viewport(0, 0, w, h);
                gl.enable(glow::BLEND);
                gl.blend_equation(glow::FUNC_ADD);
                gl.blend_func_separate(glow::DST_COLOR, glow::ZERO, glow::ZERO, glow::ONE);
                self.post.i(gl, "uPass", 5);
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
                gl.disable(glow::BLEND);
                gl.enable(glow::DEPTH_TEST);
            }
            // Leuchteffekte
            if let Some(sparks) = s.sparks.get(idx).filter(|x| !x.is_empty()) {
                gl.enable(glow::BLEND);
                gl.blend_equation(glow::FUNC_ADD);
                // Leuchtendes hat Deckkraft 0 und addiert sich, Rauch deckt. Die Tiefe im Alphakanal bleibt.
                gl.blend_func_separate(glow::ONE, glow::ONE_MINUS_SRC_ALPHA, glow::ZERO, glow::ONE);
                gl.use_program(Some(self.add.p));
                self.add.f(gl, "uTime", s.time % 1000.0);
                self.add.m(gl, "uVP", vp);
                gl.bind_vertex_array(Some(self.stream.0));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.stream.1));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(sparks), glow::STREAM_DRAW);
                gl.draw_arrays(glow::TRIANGLES, 0, sparks.len() as i32);
                gl.disable(glow::BLEND);
            }
            gl.depth_mask(true);
            gl.disable(glow::DEPTH_TEST);

            // Zusammenführen und Leuchten
            resolve();
            gl.use_program(Some(self.post.p));
            gl.bind_vertex_array(Some(self.empty));
            gl.active_texture(glow::TEXTURE0);
            self.post.i(gl, "uTex", 0);
            self.post.i(gl, "uBloom", 1);
            let mut src = (t.hdr.1, w, h);
            for (i, b) in t.bloom.iter().enumerate() {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(b.0));
                gl.viewport(0, 0, b.2, b.3);
                gl.bind_texture(glow::TEXTURE_2D, Some(src.0));
                self.post.i(gl, "uPass", if i == 0 { 0 } else { 1 });
                gl.uniform_2_f32(self.post.u.get("uPx"), 1.0 / src.1 as f32, 1.0 / src.2 as f32);
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
                src = (b.1, b.2, b.3);
            }
            gl.enable(glow::BLEND);
            gl.blend_equation(glow::FUNC_ADD);
            gl.blend_func(glow::ONE, glow::ONE);
            // Sonnenstrahlen in die zweite Leuchtstufe, das Hochrechnen macht sie weich
            let sun = vp * look.sun.extend(0.0);
            if s.quality > 0 && !s.showroom && sun.w > 0.05 {
                let b = &t.bloom[1];
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(b.0));
                gl.viewport(0, 0, b.2, b.3);
                gl.bind_texture(glow::TEXTURE_2D, Some(t.hdr.1));
                gl.uniform_2_f32(self.post.u.get("uSunAt"), sun.x / sun.w * 0.5 + 0.5, sun.y / sun.w * 0.5 + 0.5);
                self.post.v3(gl, "uRay", look.sun_col * crate::track::smooth(0.05, 0.5, sun.w));
                self.post.i(gl, "uPass", 6);
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
            }
            self.post.i(gl, "uPass", 2);
            for i in (0..t.bloom.len() - 1).rev() {
                let (small, big) = (&t.bloom[i + 1], &t.bloom[i]);
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(big.0));
                gl.viewport(0, 0, big.2, big.3);
                gl.bind_texture(glow::TEXTURE_2D, Some(small.1));
                gl.uniform_2_f32(self.post.u.get("uPx"), 1.0 / small.2 as f32, 1.0 / small.3 as f32);
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
            }
            gl.disable(glow::BLEND);

            // Ausgabe
            gl.bind_framebuffer(glow::FRAMEBUFFER, out);
            gl.viewport(v.rect[0], v.rect[1], v.rect[2], v.rect[3]);
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, Some(t.bloom[0].1));
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(t.hdr.1));
            self.post.i(gl, "uPass", 3);
            self.post.v3(gl, "uFlow", v.flow);
            self.post.f(gl, "uExposure", look.exposure);
            self.post.f(gl, "uTime", s.time);
            self.post.i(gl, "uStyle", s.style as i32);
            gl.uniform_2_f32(self.post.u.get("uPx"), 1.0 / w as f32, 1.0 / h as f32);
            self.post.f(gl, "uFade", s.fade);
            self.post.f(gl, "uWarn", v.warn);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_keep_every_triangle_and_culling_never_drops_a_visible_one() {
        let tr = crate::track::track(1);
        let m = crate::world::build(&tr).solid;
        let (order, parts) = chunk(&m);
        let sorted = |v: &[u32]| {
            let mut t: Vec<[u32; 3]> = v.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
            t.sort_unstable();
            t
        };
        assert_eq!(sorted(&order), sorted(&m.i));
        let mut drawn = 0;
        for q in 0..8 {
            let a = tr.at(tr.len * q as f32 / 8.0);
            let vp = persp(1.1, 16.0 / 9.0, 0.6, 16_000.0) * look_to(a.pos + a.u * 6.0, a.t, a.u);
            for (lo, hi, first, n) in &parts {
                if visible(&vp, *lo, *hi) {
                    drawn += *n as usize;
                    continue;
                }
                for &i in &order[*first as usize..(first + n) as usize] {
                    let p = vp * Vec3::from(m.v[i as usize].p).extend(1.0);
                    assert!(p.x.abs() > p.w || p.y.abs() > p.w || p.z.abs() > p.w, "sichtbare Ecke verworfen");
                }
            }
        }
        // Sonst lohnt der Aufwand nicht
        assert!(drawn / 8 < m.i.len() * 6 / 10, "{} von {}", drawn / 8, m.i.len());
    }
}
