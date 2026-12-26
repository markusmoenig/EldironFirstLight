use image::{Rgba, RgbaImage};
use std::collections::HashMap;
use swash::{
    FontRef,
    scale::{Render, ScaleContext, Source},
    shape::ShapeContext,
};

pub type Color = [f32; 4];
pub const fn rgb(c: u32) -> Color {
    [
        ((c >> 16) & 255) as f32 / 255.,
        ((c >> 8) & 255) as f32 / 255.,
        (c & 255) as f32 / 255.,
        1.,
    ]
}
pub const INK: Color = rgb(0x0a1016);
pub const TEXT: Color = rgb(0xefe4cf);
pub const GOLD: Color = rgb(0xffb967);
pub const EDGE: Color = rgb(0x45515a);
pub const MUTED: Color = rgb(0xa5b5bc);
pub const WHITE: Color = [1.; 4];

#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}
impl Rect {
    pub fn inset(self, s: f32) -> Self {
        rect(self.x + s, self.y + s, self.w - 2. * s, self.h - 2. * s)
    }
    pub fn right(self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }
    pub fn cx(self) -> f32 {
        self.x + self.w / 2.
    }
    pub fn cy(self) -> f32 {
        self.y + self.h / 2.
    }
    pub fn has(self, [x, y]: [f32; 2]) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
    pub fn intersect(self, r: Rect) -> Self {
        let x = self.x.max(r.x);
        let y = self.y.max(r.y);
        rect(
            x,
            y,
            self.right().min(r.right()) - x,
            self.bottom().min(r.bottom()) - y,
        )
    }
    pub fn fit(self, w: f32, h: f32) -> Self {
        let k = (self.w / w).min(self.h / h);
        rect(self.cx() - w * k / 2., self.cy() - h * k / 2., w * k, h * k)
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos: [f32; 4],
    pub uv: [f32; 2],
    pub color: Color,
    pub mode: u32,
    pub base: f32,
    pub terrain: [u8; 4],
}

#[derive(Clone, Copy)]
pub enum Face {
    Body,
    Title,
}
struct Font {
    data: &'static [u8],
    key: swash::CacheKey,
}
impl Font {
    fn new(data: &'static [u8]) -> Self {
        Self {
            data,
            key: swash::CacheKey::new(),
        }
    }
    fn get(&self) -> FontRef<'_> {
        FontRef {
            data: self.data,
            offset: 0,
            key: self.key,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Visitor {
    pub icon: u32,
    pub heading: u8,
    pub motion: Option<super::direction::Motion>,
    pub costume: Option<super::direction::Costume>,
}

pub struct Canvas {
    pub(super) visitors: std::collections::BTreeMap<[i32; 2], Visitor>,
    pub capture: Option<Box<Canvas>>,
    pub minute: f32,
    pub(super) mapping: Option<super::colors::Mapping>,
    pub(super) mapped_pixels: Option<RgbaImage>,
    pub(super) colors: super::colors::Uniform,
    pub(super) output_palette: Option<crate::rpg_color::palette::Palette>,
    pub spaces: Vec<u32>,
    pub lighting: Option<super::lighting::Lighting>,
    pub vertices: Vec<Vertex>,
    pub(super) ortho_hits: Vec<(usize, super::Level, super::Point)>,
    pub(super) poses: super::direction::Cache,
    pub uploads: Vec<(u32, u32, RgbaImage)>,
    pub screen: Rect,
    pub clip: Rect,
    pub scale: f32,
    fonts: [Font; 2],
    shaper: ShapeContext,
    scaler: ScaleContext,
    glyphs: HashMap<(usize, u16, u16), (Rect, i32, i32)>,
    pen: [u32; 3],
}
impl Canvas {
    pub fn new() -> Self {
        Self {
            visitors: Default::default(),
            capture: None,
            minute: 720.,
            vertices: Vec::new(),
            ortho_hits: Vec::new(),
            spaces: vec![],
            lighting: None,
            mapping: None,
            mapped_pixels: None,
            colors: Default::default(),
            output_palette: None,
            poses: Default::default(),
            uploads: Vec::new(),
            screen: Rect::default(),
            clip: Rect::default(),
            scale: 1.,
            fonts: [
                Font::new(include_bytes!("../../assets/fonts/Roboto-Variable.ttf")),
                Font::new(include_bytes!("../../assets/fonts/Cinzel-Variable.ttf")),
            ],
            shaper: ShapeContext::new(),
            scaler: ScaleContext::new(),
            glyphs: HashMap::new(),
            pen: [0, super::direction::END + 224, 0],
        }
    }
    pub fn begin(&mut self, size: [u32; 2], scale: f32) {
        self.vertices.clear();
        self.ortho_hits.clear();
        self.poses.begin();
        self.lighting = None;
        self.spaces.clear();
        self.scale = scale;
        self.screen = rect(0., 0., size[0] as f32 / scale, size[1] as f32 / scale);
        self.clip = self.screen;
        if self.pen[1] > super::ATLAS_HEIGHT - 300 {
            self.glyphs.clear();
            self.pen = [0, super::direction::END + 224, 0];
        }
    }
    pub fn pos(&self, x: f32, y: f32) -> [f32; 4] {
        [
            2. * x / self.screen.w - 1.,
            1. - 2. * y / self.screen.h,
            0.,
            1.,
        ]
    }
    pub fn quad(&mut self, r: Rect, uv: Rect, a: Color, b: Color, mode: u32) {
        let v = r.intersect(self.clip);
        if v.w <= 0. || v.h <= 0. {
            return;
        }
        let point = |x, y| {
            let t = (y - r.y) / r.h;
            Vertex {
                pos: self.pos(x, y),
                uv: [uv.x + uv.w * (x - r.x) / r.w, uv.y + uv.h * t],
                color: std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t),
                mode,
                base: 0.,
                terrain: [0; 4],
            }
        };
        let tl = point(v.x, v.y);
        let tr = point(v.right(), v.y);
        let bl = point(v.x, v.bottom());
        let br = point(v.right(), v.bottom());
        self.vertices.extend([tl, bl, tr, tr, bl, br]);
    }
    pub fn fill(&mut self, r: Rect, c: Color) {
        self.quad(r, Rect::default(), c, c, 0)
    }
    pub fn gradient(&mut self, r: Rect, a: Color, b: Color) {
        self.quad(r, Rect::default(), a, b, 0)
    }
    pub fn world_sprite(&mut self, r: Rect, uv: Rect, c: Color) {
        self.quad(r, uv, c, c, 18);
    }
    pub fn sprite(&mut self, r: Rect, uv: Rect, c: Color) {
        self.quad(r, uv, c, c, 1)
    }
    pub fn glow(&mut self, x: f32, y: f32, d: f32, c: Color) {
        self.quad(
            rect(x - d, y - d, d * 2., d * 2.),
            rect(-1., -1., 2., 2.),
            c,
            c,
            2,
        )
    }
    pub fn tri(&mut self, points: [[f32; 2]; 3], c: Color) {
        for [x, y] in points {
            self.vertices.push(Vertex {
                pos: self.pos(x, y),
                uv: [0.; 2],
                color: c,
                mode: 0,
                base: 0.,
                terrain: [0; 4],
            });
        }
    }
    pub fn edge(&mut self, r: Rect, d: f32, c: Color) {
        self.fill(rect(r.x, r.y, r.w, d), c);
        self.fill(rect(r.x, r.bottom() - d, r.w, d), c);
        self.fill(rect(r.x, r.y + d, d, r.h - 2. * d), c);
        self.fill(rect(r.right() - d, r.y + d, d, r.h - 2. * d), c);
    }
    // First Light sheet. The top strip is the skyline, followed by pixel
    // icons and button faces. The repeating slate starts at row 96.
    pub fn ornament(&mut self, r: Rect, uv: Rect, tint: Color) {
        self.quad(r, uv, tint, tint, 16);
    }
    pub fn slate(&mut self, r: Rect, top: f32, bottom: f32) {
        let tone = |k| [k, k, k, 1.];
        self.quad(
            r,
            rect(0., 0., r.w * 0.72, r.h * 0.72),
            tone(top),
            tone(bottom),
            17,
        );
    }
    pub fn frame(&mut self, r: Rect) {
        self.edge(r, 3., INK);
        self.edge(r.inset(1.), 1., EDGE);
        for dx in [1., -1.] {
            for dy in [1., -1.] {
                let x = if dx > 0. { r.x } else { r.right() - 19. };
                let y = if dy > 0. { r.y } else { r.bottom() - 19. };
                self.ornament(
                    rect(x, y, 19., 19.),
                    rect(86. - dx * 6., 70. - dy * 6., 12. * dx, 12. * dy),
                    WHITE,
                );
            }
        }
    }
    pub fn button(&mut self, r: Rect, on: bool, hover: bool) {
        // Nine slices preserve the chipped corners even on narrow controls.
        let cuts = |start: f32, size: f32, border: f32| {
            let d = border.min(size * 0.5);
            [start, start + d, start + size - d, start + size]
        };
        let u = cuts(if on { 150. } else { 100. }, 48., 5.);
        let v = cuts(64., 22., 5.);
        let x = cuts(r.x, r.w, 8.);
        let y = cuts(r.y, r.h, 8.);
        let light = if hover { 1.32 } else { 1. };
        for i in 0..3 {
            for j in 0..3 {
                self.ornament(
                    rect(x[i], y[j], x[i + 1] - x[i], y[j + 1] - y[j]),
                    rect(u[i], v[j], u[i + 1] - u[i], v[j + 1] - v[j]),
                    [light, light, light, 1.],
                );
            }
        }
    }
    pub fn jewel(&mut self, x: f32, y: f32, d: f32) {
        self.ornament(
            rect(x - d * 0.5, y - d * 0.5, d, d),
            rect(80., 80., 9., 9.),
            WHITE,
        );
    }
    pub(super) fn advance(&mut self, text: &str, size: f32) -> f32 {
        let px = (size * self.scale).round();
        let mut shaper = self
            .shaper
            .builder(self.fonts[Face::Body as usize].get())
            .size(px)
            .build();
        shaper.add_str(text);
        let mut width = 0.;
        shaper.shape_with(|cluster| {
            for glyph in cluster.glyphs {
                width += glyph.advance;
            }
        });
        width / self.scale
    }
    pub fn text(&mut self, value: &str, r: Rect, size: f32, face: Face, c: Color, center: bool) {
        if r.intersect(self.clip).h <= 0. || r.w <= 0. {
            return;
        }
        let font = self.fonts[face as usize].get();
        let px = (size * self.scale).round() as u16;
        let mut shaper = self.shaper.builder(font).size(px as f32).build();
        shaper.add_str(value);
        let metrics = shaper.metrics();
        let mut width = 0.;
        let mut glyphs = Vec::new();
        shaper.shape_with(|cluster| {
            for g in cluster.glyphs {
                glyphs.push((g.id, width + g.x, g.y));
                width += g.advance;
            }
        });
        if width > r.w * self.scale + 1. && size > 11. {
            let smaller = (size * r.w * self.scale / width).min(size - 0.5).max(11.);
            self.text(value, r, smaller, face, c, center);
            return;
        }
        let x = if center {
            r.cx() * self.scale - width / 2.
        } else {
            r.x * self.scale
        };
        let base = r.cy() * self.scale + (metrics.ascent - metrics.descent) * 0.5;
        for (id, dx, dy) in glyphs {
            let key = (face as usize, px, id);
            let (uv, left, top) = if let Some(&g) = self.glyphs.get(&key) {
                g
            } else {
                let mut scaler = self
                    .scaler
                    .builder(self.fonts[face as usize].get())
                    .size(px as f32)
                    .hint(true)
                    .build();
                let Some(img) = Render::new(&[Source::Outline]).render(&mut scaler, id) else {
                    continue;
                };
                let p = img.placement;
                let (w, h) = (p.width, p.height);
                if w == 0 || h == 0 {
                    continue;
                }
                if self.pen[0] + w >= super::ART_WIDTH {
                    self.pen = [0, self.pen[1] + self.pen[2] + 1, 0];
                }
                let [gx, gy, _] = self.pen;
                if gy + h >= super::ATLAS_HEIGHT {
                    continue;
                }
                self.pen[0] += w + 1;
                self.pen[2] = self.pen[2].max(h);
                let bitmap = RgbaImage::from_fn(w, h, |i, j| {
                    Rgba([255, 255, 255, img.data[(j * w + i) as usize]])
                });
                self.uploads.push((gx, gy, bitmap));
                let g = (
                    rect(gx as f32, gy as f32, w as f32, h as f32),
                    p.left,
                    p.top,
                );
                self.glyphs.insert(key, g);
                g
            };
            let s = self.scale;
            self.sprite(
                rect(
                    ((x + dx).round() + left as f32) / s,
                    ((base - dy).round() - top as f32) / s,
                    uv.w / s,
                    uv.h / s,
                ),
                uv,
                c,
            );
        }
    }
    pub fn label(&mut self, v: &str, r: Rect, sz: f32, c: Color) {
        self.text(v, r, sz, Face::Body, c, true)
    }
}
