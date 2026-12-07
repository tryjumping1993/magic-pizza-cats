//! 16-bit procedural pixel-art rasterizer for Magic Pizza Cats (HD-2D mode).
//! Exact Rust port of `kds_cards_pix.js`.

use std::f64::consts::{PI, TAU};

pub const N: usize = 40;

/// Packed `0xFF_RR_GG_BB` color; `0` is transparent.
pub type Color = u32;
pub type Ramp = [Color; 5];

pub const TRANSPARENT: Color = 0;
pub const INK: Color = hex(0x170a14);

#[inline]
pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    0xFF00_0000 | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

#[inline]
pub const fn hex(val: u32) -> Color {
    0xFF00_0000 | (val & 0x00FF_FFFF)
}

#[inline]
pub const fn channels(c: Color) -> [u8; 3] {
    [
        ((c >> 16) & 0xFF) as u8,
        ((c >> 8) & 0xFF) as u8,
        (c & 0xFF) as u8,
    ]
}

/// Matches JS `Math.round(x)` (`floor(x + 0.5)`).
#[inline]
pub fn js_round(x: f64) -> i32 {
    (x + 0.5).floor() as i32
}

const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

#[inline]
pub fn bayer(x: i32, y: i32) -> f64 {
    let idx = ((y & 3) as usize) * 4 + ((x & 3) as usize);
    (BAYER[idx] as f64 + 0.5) / 16.0
}

#[inline]
pub fn mix(a: Color, b: Color, t: f64) -> Color {
    let x = channels(a);
    let y = channels(b);
    let r = js_round(x[0] as f64 + (y[0] as f64 - x[0] as f64) * t).clamp(0, 255) as u8;
    let g = js_round(x[1] as f64 + (y[1] as f64 - x[1] as f64) * t).clamp(0, 255) as u8;
    let bl = js_round(x[2] as f64 + (y[2] as f64 - x[2] as f64) * t).clamp(0, 255) as u8;
    rgb(r, g, bl)
}

/// Exact 32-bit FNV-1a + Mulberry32 PRNG matching `seeded(text)` in JS.
#[derive(Clone, Debug)]
pub struct Seeded {
    a: u32,
}

impl Seeded {
    pub fn new(text: &str) -> Self {
        let mut a: u32 = 2166136261;
        for u in text.encode_utf16() {
            a = (a ^ (u as u32)).wrapping_mul(16777619);
        }
        Self { a }
    }

    pub fn next_f64(&mut self) -> f64 {
        self.a = self.a.wrapping_add(0x6D2B_79F5);
        let mut t = (self.a ^ (self.a >> 15)).wrapping_mul(self.a | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }
}

/// 5-step color ramps: `[edge, shadow, base, light, shine]`.
pub mod ramp {
    use super::{Ramp, hex};

    pub const ORANGE: Ramp = [hex(0x3d1016), hex(0xa63a1c), hex(0xe5732a), hex(0xffa84a), hex(0xffe09a)];
    pub const CRIMSON: Ramp = [hex(0x2c0716), hex(0x8c1a2a), hex(0xd03430), hex(0xf5664a), hex(0xffb48c)];
    pub const CREAM: Ramp = [hex(0x4a2e46), hex(0xc49a86), hex(0xecd6b4), hex(0xfff0d6), hex(0xffffff)];
    pub const GOLD: Ramp = [hex(0x43190a), hex(0xb06a12), hex(0xeca81e), hex(0xffd94c), hex(0xfff7b4)];
    pub const EMERALD: Ramp = [hex(0x05241f), hex(0x0f6240), hex(0x1f9e50), hex(0x5cd668), hex(0xc6ffae)];
    pub const OLIVE: Ramp = [hex(0x17200c), hex(0x42561c), hex(0x6c8828), hex(0x9ebc3a), hex(0xe2f384)];
    pub const DRUID: Ramp = [hex(0x2a1008), hex(0x6c3a18), hex(0xa4662a), hex(0xd29648), hex(0xf8d08c)];
    pub const SHADOW: Ramp = [hex(0x06040e), hex(0x19122e), hex(0x2d2450), hex(0x473a76), hex(0x7e6cb8)];
    pub const VAMP: Ramp = [hex(0x07030a), hex(0x19101e), hex(0x2d2136), hex(0x4b3a58), hex(0x8c7098)];
    pub const VIOLET: Ramp = [hex(0x180528), hex(0x47167a), hex(0x7230b2), hex(0xa458e2), hex(0xdea0ff)];
    pub const ASH: Ramp = [hex(0x141018), hex(0x3d3848), hex(0x625b6e), hex(0x90899c), hex(0xcbc5d6)];
    pub const FROST: Ramp = [hex(0x071a3c), hex(0x125398), hex(0x2b95d6), hex(0x6ccef6), hex(0xdcf9ff)];
    pub const ROYAL: Ramp = [hex(0x0a0c36), hex(0x212e92), hex(0x3a5aca), hex(0x6c90f2), hex(0xbcd2ff)];
    pub const IRON: Ramp = [hex(0x10161f), hex(0x43536c), hex(0x72859f), hex(0xa8bbcf), hex(0xe8f1fb)];
    pub const STEEL: Ramp = [hex(0x141926), hex(0x48546e), hex(0x8492ac), hex(0xbfcde2), hex(0xffffff)];
    pub const BLACK: Ramp = [hex(0x050608), hex(0x14171f), hex(0x272c38), hex(0x454c5e), hex(0x8a93a8)];
    pub const WOOD: Ramp = [hex(0x220c06), hex(0x5c2c12), hex(0x8c4a20), hex(0xba763a), hex(0xe8ac64)];
    pub const CRUST: Ramp = [hex(0x3a1406), hex(0x8e4614), hex(0xc67828), hex(0xecae4a), hex(0xffdf90)];
    pub const CHEESE: Ramp = [hex(0x5c2806), hex(0xcc7810), hex(0xf4b22c), hex(0xffde54), hex(0xfff6ac)];
    pub const SAUCE: Ramp = [hex(0x2e0308), hex(0x7c0c12), hex(0xba2218), hex(0xe44e2c), hex(0xff9462)];
    pub const LEAF: Ramp = [hex(0x062414), hex(0x15612c), hex(0x2c9a3a), hex(0x64ce4a), hex(0xc6fa80)];
    pub const FIRE: Ramp = [hex(0x5c060c), hex(0xc22208), hex(0xff680e), hex(0xffb222), hex(0xfff2a4)];
    pub const ICE: Ramp = [hex(0x0a2660), hex(0x2466b6), hex(0x56aeea), hex(0xa8e8ff), hex(0xffffff)];
    pub const MAGIC: Ramp = [hex(0x20043c), hex(0x58168e), hex(0x9c3cda), hex(0xd482ff), hex(0xfadcff)];
    pub const RED: Ramp = [hex(0x2a0308), hex(0x7e0a18), hex(0xbe1a22), hex(0xea4a3a), hex(0xff987a)];
    pub const WHITE: Ramp = [hex(0x534866), hex(0xb2a8bc), hex(0xe2dce4), hex(0xfaf6f4), hex(0xffffff)];
    pub const RAT: Ramp = [hex(0x16101e), hex(0x46404f), hex(0x706a7a), hex(0x9e98a8), hex(0xd0cada)];
    pub const PINK: Ramp = [hex(0x4a1628), hex(0xa8445e), hex(0xe27a8c), hex(0xffb0b6), hex(0xffe4e2)];
    pub const STONE: Ramp = [hex(0x1c181c), hex(0x4c4446), hex(0x7c726c), hex(0xb0a498), hex(0xe6dacc)];
    pub const DOUGH: Ramp = [hex(0x4a2814), hex(0xb28048), hex(0xe4ba7a), hex(0xfbe0a6), hex(0xfff7de)];
    pub const LEATHER: Ramp = [hex(0x1c0a10), hex(0x4e1c24), hex(0x7c3030), hex(0xaa4c3c), hex(0xe08264)];
    pub const SKIN: Ramp = [hex(0x3c1a14), hex(0xa45e42), hex(0xd8946a), hex(0xf6bc8c), hex(0xffe2c4)];
    pub const TEAL: Ramp = [hex(0x042228), hex(0x0e5a60), hex(0x209494), hex(0x5cd0c0), hex(0xc4fff0)];
}

#[derive(Clone, Copy)]
pub struct Coat {
    pub fur: Ramp,
    pub belly: [Color; 3],
    pub stripe: Option<Color>,
    pub eye: Color,
}

pub const COATS: &[(&str, Coat)] = &[
    ("orange", Coat { fur: ramp::ORANGE, belly: [hex(0xd89a6c), hex(0xf8d4a4), hex(0xfff2da)], stripe: Some(hex(0x9c3410)), eye: hex(0xffd83c) }),
    ("crimson", Coat { fur: ramp::CRIMSON, belly: [hex(0xcc7c70), hex(0xf6b8a0), hex(0xffe4d4)], stripe: Some(hex(0x701022)), eye: hex(0xffe24a) }),
    ("cream", Coat { fur: ramp::CREAM, belly: [hex(0xd8c4ac), hex(0xf8ecd8), hex(0xffffff)], stripe: Some(hex(0xc89c70)), eye: hex(0x48c4ff) }),
    ("gold", Coat { fur: ramp::GOLD, belly: [hex(0xd8b060), hex(0xfbe498), hex(0xfffbd8)], stripe: Some(hex(0xa86408)), eye: hex(0x7ae8ff) }),
    ("emerald", Coat { fur: ramp::EMERALD, belly: [hex(0x78b478), hex(0xb8e49c), hex(0xe8ffd0)], stripe: Some(hex(0x0b5236)), eye: hex(0xfff24a) }),
    ("olive", Coat { fur: ramp::OLIVE, belly: [hex(0x98aa58), hex(0xccda88), hex(0xf2f8c4)], stripe: Some(hex(0x364a14)), eye: hex(0xffd83c) }),
    ("druid", Coat { fur: ramp::DRUID, belly: [hex(0xb8906c), hex(0xe6c690), hex(0xfff0cc)], stripe: Some(hex(0x64380e)), eye: hex(0x74ff8c) }),
    ("shadow", Coat { fur: ramp::SHADOW, belly: [hex(0x2f2652), hex(0x463a70), hex(0x665896)], stripe: None, eye: hex(0x96ff5a) }),
    ("vamp", Coat { fur: ramp::VAMP, belly: [hex(0x5c1220), hex(0x8c2432), hex(0xc44a50)], stripe: None, eye: hex(0xff3c34) }),
    ("violet", Coat { fur: ramp::VIOLET, belly: [hex(0x8c66bc), hex(0xbe94e6), hex(0xecd6ff)], stripe: Some(hex(0x3c1070)), eye: hex(0xffe24a) }),
    ("ash", Coat { fur: ramp::ASH, belly: [hex(0x827c90), hex(0xaaa4b6), hex(0xe0dcea)], stripe: Some(hex(0x322d3c)), eye: hex(0xd492ff) }),
    ("frost", Coat { fur: ramp::FROST, belly: [hex(0x92c0de), hex(0xd2ecfa), hex(0xffffff)], stripe: Some(hex(0x13609e)), eye: hex(0xfff47a) }),
    ("royal", Coat { fur: ramp::ROYAL, belly: [hex(0xc0a068), hex(0xecd088), hex(0xfff6c8)], stripe: Some(hex(0x1c308c)), eye: hex(0xffd83c) }),
    ("iron", Coat { fur: ramp::IRON, belly: [hex(0xa4b2c4), hex(0xd4dfea), hex(0xffffff)], stripe: Some(hex(0x46546e)), eye: hex(0xffd83c) }),
    // House cats
    ("tux", Coat { fur: [hex(0x07070d), hex(0x191b2a), hex(0x2c3048), hex(0x5a6490), hex(0xb0c0f0)], belly: [hex(0xa8aac8), hex(0xe8e8f4), hex(0xffffff)], stripe: None, eye: hex(0xc4ff4a) }),
    ("jet", Coat { fur: [hex(0x06070c), hex(0x13161f), hex(0x212636), hex(0x3c4764), hex(0x8294c0)], belly: [hex(0x1e2434), hex(0x2e364c), hex(0x4c5876)], stripe: None, eye: hex(0xffc61e) }),
    ("forest", Coat { fur: [hex(0x24120a), hex(0x583214), hex(0x8a5628), hex(0xb98a4c), hex(0xecd08c)], belly: [hex(0xc0b09a), hex(0xeee4d2), hex(0xffffff)], stripe: Some(hex(0x2a1408)), eye: hex(0xffe040) }),
    ("buff", Coat { fur: [hex(0x4a2a28), hex(0xb4824e), hex(0xe2b678), hex(0xf8d9a2), hex(0xfff6d8)], belly: [hex(0xdcc09a), hex(0xf8e8c8), hex(0xfffaf0)], stripe: Some(hex(0xc08c58)), eye: hex(0x8cf0c8) }),
    ("ginger", Coat { fur: [hex(0x380a10), hex(0x7e1c0e), hex(0xc63c18), hex(0xee6a2a), hex(0xffbc6a)], belly: [hex(0xdc9070), hex(0xf8c8a0), hex(0xffeedc)], stripe: Some(hex(0x7a1608)), eye: hex(0x6cdcff) }),
    ("van", Coat { fur: [hex(0x3c3a58), hex(0xa4a8c8), hex(0xe8e8f4), hex(0xfbfaff), hex(0xffffff)], belly: [hex(0xb4b8d4), hex(0xe8eaf6), hex(0xffffff)], stripe: None, eye: hex(0xffc83c) }),
    ("auburn", Coat { fur: [hex(0x34100a), hex(0x802c14), hex(0xbc5a20), hex(0xe48c40), hex(0xffd48e)], belly: [hex(0xb4b8d4), hex(0xeceef8), hex(0xffffff)], stripe: None, eye: hex(0x6cd8ff) }),
    ("tabby", Coat { fur: [hex(0x1c1814), hex(0x4c4438), hex(0x7c7060), hex(0xa8a086), hex(0xdcd0b0)], belly: [hex(0x8c8472), hex(0xb8b09a), hex(0xe0d8c2)], stripe: Some(hex(0x26201a)), eye: hex(0xffb81c) }),
    ("peach", Coat { fur: [hex(0x5a2c2a), hex(0xcc8860), hex(0xf4b88a), hex(0xffd9b4), hex(0xfff4e0)], belly: [hex(0xf0cca8), hex(0xffe8d0), hex(0xffffff)], stripe: Some(hex(0xe49c70)), eye: hex(0x8c4a2c) }),
];

pub fn coat(name: &str) -> &'static Coat {
    for (k, v) in COATS {
        if *k == name {
            return v;
        }
    }
    &COATS[0].1
}

pub fn fur(name: &str) -> Ramp {
    coat(name).fur
}

pub fn rim_color(scene: &str) -> Color {
    match scene {
        "marinara" => hex(0xffb45a),
        "mozzarella" => hex(0xfff0b4),
        "basil" => hex(0xa4ffb4),
        "truffle" => hex(0xdc9cff),
        "oven" => hex(0xc4f4ff),
        "iron" => hex(0xffb46a),
        "sewer" => hex(0xd4ff7a),
        "crypt" => hex(0xff9ac4),
        "sky" => hex(0xfff0c0),
        "sea" => hex(0xa4f4ff),
        "jungle" => hex(0xfff09a),
        "kitchen" => hex(0xfff2d0),
        "volcano" => hex(0xffb43c),
        "space" => hex(0xa4ffe4),
        "shadow" => hex(0xff7a8c),
        _ => hex(0xffd0a0),
    }
}

/// Software pixel buffer. `0` = transparent, `0xFF_RR_GG_BB` = opaque pixel.
#[derive(Clone)]
pub struct Layer {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Color>,
}

impl Layer {
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            px: vec![TRANSPARENT; w * h],
        }
    }

    pub fn default_40() -> Self {
        Self::new(N, N)
    }

    #[inline]
    pub fn get(&self, x: i32, y: i32) -> Color {
        if x < 0 || y < 0 || (x as usize) >= self.w || (y as usize) >= self.h {
            TRANSPARENT
        } else {
            self.px[(y as usize) * self.w + (x as usize)]
        }
    }

    #[inline]
    pub fn set(&mut self, x: f64, y: f64, col: Color) {
        let xi = js_round(x);
        let yi = js_round(y);
        if col != TRANSPARENT && xi >= 0 && yi >= 0 && (xi as usize) < self.w && (yi as usize) < self.h {
            self.px[(yi as usize) * self.w + (xi as usize)] = col;
        }
    }

    #[inline]
    pub fn set_i(&mut self, x: i32, y: i32, col: Color) {
        if col != TRANSPARENT && x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.px[(y as usize) * self.w + (x as usize)] = col;
        }
    }

    #[inline]
    pub fn blend(&mut self, x: f64, y: f64, col: Color, t: f64) {
        let old = self.get(js_round(x), js_round(y));
        self.set(x, y, if old != TRANSPARENT { mix(old, col, t) } else { col });
    }

    pub fn to_rgba(&self) -> Vec<u8> {
        let mut out = vec![0u8; self.w * self.h * 4];
        for (i, &c) in self.px.iter().enumerate() {
            if c != TRANSPARENT {
                let [r, g, b] = channels(c);
                let idx = i * 4;
                out[idx] = r;
                out[idx + 1] = g;
                out[idx + 2] = b;
                out[idx + 3] = 255;
            }
        }
        out
    }
}

/// The 5-layer drawing context passed to every illustration.
pub struct PixelCtx {
    pub bg: Layer,
    pub back: Layer,
    pub s: Layer,
    pub front: Layer,
    pub light: Layer,
}

impl PixelCtx {
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            bg: Layer::new(w, h),
            back: Layer::new(w, h),
            s: Layer::new(w, h),
            front: Layer::new(w, h),
            light: Layer::new(w, h),
        }
    }
}

// --- Shapes, tested at pixel centres ----------------------------------------

#[derive(Clone)]
pub enum Shape {
    Ellipse { cx: f64, cy: f64, rx: f64, ry: f64 },
    Rect { x0: f64, y0: f64, w: f64, h: f64 },
    Poly { pts: Vec<(f64, f64)>, x0: f64, y0: f64, x1: f64, y1: f64 },
    Stroke { r: f64, pts: Vec<(f64, f64)>, x0: f64, y0: f64, x1: f64, y1: f64 },
    Union { list: Vec<Shape>, x0: f64, y0: f64, x1: f64, y1: f64 },
    Cut { a: Box<Shape>, b: Box<Shape> },
    And { a: Box<Shape>, b: Box<Shape> },
    ArchBox { w: f64, h: f64, top: (f64, f64), bottom: (f64, f64), inset: f64 },
}

impl Shape {
    pub fn bounds(&self) -> (f64, f64, f64, f64) {
        match self {
            Shape::Ellipse { cx, cy, rx, ry } => (cx - rx, cy - ry, cx + rx, cy + ry),
            Shape::Rect { x0, y0, w, h } => (*x0, *y0, x0 + w, y0 + h),
            Shape::Poly { x0, y0, x1, y1, .. } => (*x0, *y0, *x1, *y1),
            Shape::Stroke { x0, y0, x1, y1, .. } => (*x0, *y0, *x1, *y1),
            Shape::Union { x0, y0, x1, y1, .. } => (*x0, *y0, *x1, *y1),
            Shape::Cut { a, .. } => a.bounds(),
            Shape::And { a, .. } => a.bounds(),
            Shape::ArchBox { w, h, .. } => (0.0, 0.0, *w, *h),
        }
    }

    pub fn has(&self, x: f64, y: f64) -> bool {
        match self {
            Shape::Ellipse { cx, cy, rx, ry } => {
                let dx = (x - cx) / rx;
                let dy = (y - cy) / ry;
                dx * dx + dy * dy <= 1.0
            }
            Shape::Rect { x0, y0, w, h } => x >= *x0 && x < x0 + w && y >= *y0 && y < y0 + h,
            Shape::Poly { pts, .. } => {
                let mut inside = false;
                let n = pts.len();
                if n == 0 {
                    return false;
                }
                let mut j = n - 1;
                for i in 0..n {
                    let (xi, yi) = pts[i];
                    let (xj, yj) = pts[j];
                    if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
                        inside = !inside;
                    }
                    j = i;
                }
                inside
            }
            Shape::Stroke { r, pts, .. } => {
                for i in 0..pts.len().saturating_sub(1) {
                    let (ax, ay) = pts[i];
                    let (bx, by) = pts[i + 1];
                    let dx = bx - ax;
                    let dy = by - ay;
                    let d2 = dx * dx + dy * dy;
                    let denom = if d2 == 0.0 { 1.0 } else { d2 };
                    let t = (((x - ax) * dx + (y - ay) * dy) / denom).clamp(0.0, 1.0);
                    if (x - ax - dx * t).hypot(y - ay - dy * t) <= *r {
                        return true;
                    }
                }
                false
            }
            Shape::Union { list, .. } => list.iter().any(|s| s.has(x, y)),
            Shape::Cut { a, b } => a.has(x, y) && !b.has(x, y),
            Shape::And { a, b } => a.has(x, y) && b.has(x, y),
            Shape::ArchBox { w, h, top, bottom, inset } => {
                let i = *inset;
                if x < i || y < i || x > w - i || y > h - i {
                    return false;
                }
                let (rx, ry) = if y < h / 2.0 { *top } else { *bottom };
                let ax = (rx - i).max(0.001);
                let ay = (ry - i).max(0.001);
                let dx = (rx - x.min(w - x)).max(0.0);
                let dy = (ry - y.min(h - y)).max(0.0);
                dx == 0.0 || dy == 0.0 || (dx / ax).powi(2) + (dy / ay).powi(2) <= 1.0
            }
        }
    }
}

pub fn sh_e(cx: f64, cy: f64, rx: f64, ry: f64) -> Shape {
    Shape::Ellipse { cx, cy, rx, ry }
}

pub fn sh_c(cx: f64, cy: f64, r: f64) -> Shape {
    Shape::Ellipse { cx, cy, rx: r, ry: r }
}

pub fn sh_r(x0: f64, y0: f64, w: f64, h: f64) -> Shape {
    Shape::Rect { x0, y0, w, h }
}

pub fn sh_p(pts: &[(f64, f64)]) -> Shape {
    let mut x0 = f64::INFINITY;
    let mut y0 = f64::INFINITY;
    let mut x1 = f64::NEG_INFINITY;
    let mut y1 = f64::NEG_INFINITY;
    for &(x, y) in pts {
        if x < x0 { x0 = x; }
        if y < y0 { y0 = y; }
        if x > x1 { x1 = x; }
        if y > y1 { y1 = y; }
    }
    Shape::Poly { pts: pts.to_vec(), x0, y0, x1, y1 }
}

pub fn sh_l(width: f64, pts: &[(f64, f64)]) -> Shape {
    let r = width / 2.0;
    let mut x0 = f64::INFINITY;
    let mut y0 = f64::INFINITY;
    let mut x1 = f64::NEG_INFINITY;
    let mut y1 = f64::NEG_INFINITY;
    for &(x, y) in pts {
        if x < x0 { x0 = x; }
        if y < y0 { y0 = y; }
        if x > x1 { x1 = x; }
        if y > y1 { y1 = y; }
    }
    Shape::Stroke { r, pts: pts.to_vec(), x0: x0 - r, y0: y0 - r, x1: x1 + r, y1: y1 + r }
}

pub fn sh_u(list: Vec<Shape>) -> Shape {
    let mut x0 = f64::INFINITY;
    let mut y0 = f64::INFINITY;
    let mut x1 = f64::NEG_INFINITY;
    let mut y1 = f64::NEG_INFINITY;
    for s in &list {
        let (ax0, ay0, ax1, ay1) = s.bounds();
        if ax0 < x0 { x0 = ax0; }
        if ay0 < y0 { y0 = ay0; }
        if ax1 > x1 { x1 = ax1; }
        if ay1 > y1 { y1 = ay1; }
    }
    Shape::Union { list, x0, y0, x1, y1 }
}

pub fn sh_cut(a: Shape, b: Shape) -> Shape {
    Shape::Cut { a: Box::new(a), b: Box::new(b) }
}

pub fn sh_and(a: Shape, b: Shape) -> Shape {
    Shape::And { a: Box::new(a), b: Box::new(b) }
}

pub fn arch(x: f64, y: f64, w: f64, h: f64) -> Shape {
    sh_u(vec![
        sh_c(x + w / 2.0, y + w / 2.0, w / 2.0),
        sh_r(x, y + w / 2.0, w, h - w / 2.0),
    ])
}

pub fn turn(cx: f64, cy: f64, angle: f64, pts: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let c = angle.cos();
    let s = angle.sin();
    pts.iter()
        .map(|&(x, y)| (cx + x * c - y * s, cy + x * s + y * c))
        .collect()
}

pub fn each(layer: &mut Layer, s: &Shape, mut f: impl FnMut(&mut Layer, i32, i32)) {
    let (sx0, sy0, sx1, sy1) = s.bounds();
    let x0 = 0.max(sx0.floor() as i32);
    let x1 = (layer.w as i32 - 1).min(sx1.ceil() as i32);
    let y0 = 0.max(sy0.floor() as i32);
    let y1 = (layer.h as i32 - 1).min(sy1.ceil() as i32);
    for y in y0..=y1 {
        for x in x0..=x1 {
            if s.has(x as f64 + 0.5, y as f64 + 0.5) {
                f(layer, x, y);
            }
        }
    }
}

pub fn fill(layer: &mut Layer, s: &Shape, color: Color) {
    each(layer, s, |l, x, y| l.set_i(x, y, color));
}

pub fn tint(layer: &mut Layer, s: &Shape, color: Color, t: f64) {
    each(layer, s, |l, x, y| {
        if l.get(x, y) != TRANSPARENT {
            l.blend(x as f64, y as f64, color, t);
        }
    });
}

const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

#[derive(Clone, Copy)]
pub struct SolidOpts {
    pub edge: bool,
    pub depth: Option<i32>,
    pub spec: bool,
    pub flat: bool,
}

impl Default for SolidOpts {
    fn default() -> Self {
        Self {
            edge: true,
            depth: None,
            spec: true,
            flat: false,
        }
    }
}

impl SolidOpts {
    pub fn no_edge(mut self) -> Self {
        self.edge = false;
        self
    }
    pub fn edge(mut self, v: bool) -> Self {
        self.edge = v;
        self
    }
    pub fn depth(mut self, k: i32) -> Self {
        self.depth = Some(k);
        self
    }
    pub fn no_spec(mut self) -> Self {
        self.spec = false;
        self
    }
    pub fn flat(mut self) -> Self {
        self.flat = true;
        self
    }
}

/// Cel-shaded solid lit from upper-left.
pub fn solid(layer: &mut Layer, s: &Shape, ramp: Ramp, opts: SolidOpts) {
    let inside = |x: i32, y: i32| s.has(x as f64 + 0.5, y as f64 + 0.5);
    let (sx0, sy0, sx1, sy1) = s.bounds();
    let x0 = 0.max(sx0.floor() as i32);
    let x1 = (layer.w as i32 - 1).min(sx1.ceil() as i32);
    let y0 = 0.max(sy0.floor() as i32);
    let y1 = (layer.h as i32 - 1).min(sy1.ceil() as i32);

    let mut cells: Vec<(i32, i32)> = Vec::new();
    for y in y0..=y1 {
        for x in x0..=x1 {
            if inside(x, y) {
                cells.push((x, y));
            }
        }
    }

    if opts.edge {
        for &(x, y) in &cells {
            for (dx, dy) in SIDES {
                if !inside(x + dx, y + dy) && layer.get(x + dx, y + dy) != TRANSPARENT {
                    layer.set_i(x + dx, y + dy, ramp[0]);
                }
            }
        }
    }

    let size = (sx1 - sx0).min(sy1 - sy0);
    let k = opts.depth.unwrap_or_else(|| 1.max(js_round(size * 0.16)));

    for &(x, y) in &cells {
        let mut color = ramp[2];
        if !opts.flat {
            if !inside(x + k, y + k) {
                color = ramp[1];
            } else if !inside(x + k + 1, y + k + 1) && ((x + y) & 1) != 0 {
                color = ramp[1];
            } else if !inside(x - 1, y - 1) && size > 3.0 {
                color = ramp[3];
            }
        }
        layer.set_i(x, y, color);
    }

    if opts.spec && !opts.flat && size >= 7.0 {
        let sx = js_round(sx0 + (sx1 - sx0) * 0.26);
        let sy = js_round(sy0 + (sy1 - sy0) * 0.2);
        if inside(sx, sy) {
            layer.set_i(sx, sy, ramp[4]);
        }
        if inside(sx + 1, sy) {
            layer.set_i(sx + 1, sy, ramp[3]);
        }
    }
}

pub fn line(layer: &mut Layer, x0: f64, y0: f64, x1: f64, y1: f64, color: Color) {
    let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1.0);
    let n = steps.floor() as i32;
    for i in 0..=n {
        let t = (i as f64) / steps;
        layer.set(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, color);
    }
}

pub fn path(layer: &mut Layer, color: Color, pts: &[(f64, f64)]) {
    for i in 0..pts.len().saturating_sub(1) {
        line(layer, pts[i].0, pts[i].1, pts[i + 1].0, pts[i + 1].1, color);
    }
}

pub fn dots(layer: &mut Layer, color: Color, pts: &[(f64, f64)]) {
    for &(x, y) in pts {
        layer.set(x, y, color);
    }
}

pub fn stamp(layer: &mut Layer, rows: &[&str], pal: &[(u8, Color)], x: f64, y: f64, flip: bool) {
    for (j, row) in rows.iter().enumerate() {
        let bytes = row.as_bytes();
        let len = bytes.len();
        for i in 0..len {
            let ch = bytes[if flip { len - 1 - i } else { i }];
            if let Some(&(_, color)) = pal.iter().find(|&&(k, _)| k == ch) {
                layer.set(x + i as f64, y + j as f64, color);
            }
        }
    }
}

/// Trace the silhouette with a darkened echo of whatever it borders.
pub fn outline(layer: &mut Layer, strength: f64) {
    let before = layer.px.clone();
    let w = layer.w;
    let h = layer.h;
    for y in 0..h {
        for x in 0..w {
            if before[y * w + x] != TRANSPARENT {
                continue;
            }
            for (dx, dy) in SIDES {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx < 0 || ny < 0 || (nx as usize) >= w || (ny as usize) >= h {
                    continue;
                }
                let nc = before[(ny as usize) * w + (nx as usize)];
                if nc != TRANSPARENT {
                    layer.set_i(x as i32, y as i32, mix(nc, INK, strength));
                    break;
                }
            }
        }
    }
}

/// Scene light catching the right-hand edge of the figure.
pub fn rim_light(layer: &mut Layer, color: Color, t: f64) {
    let before = layer.px.clone();
    let w = layer.w;
    let h = layer.h;
    for y in 0..h {
        for x in 0..w.saturating_sub(1) {
            let i = y * w + x;
            if before[i] != TRANSPARENT && before[i + 1] == TRANSPARENT {
                layer.px[i] = mix(before[i], color, t);
            }
        }
    }
}

// --- Dithered light and gradients -------------------------------------------

pub fn gradient(layer: &mut Layer, s: &Shape, colors: &[Color], at: impl Fn(f64, f64) -> f64) {
    let last = colors.len() - 1;
    each(layer, s, |l, x, y| {
        let t = at(x as f64 + 0.5, y as f64 + 0.5).clamp(0.0, 0.9999) * (last as f64);
        let i = t.floor() as usize;
        let seam = ((t - i as f64 - 0.3) / 0.4).clamp(0.0, 1.0);
        let c = if seam > bayer(x, y) {
            colors[(i + 1).min(last)]
        } else {
            colors[i]
        };
        l.set_i(x, y, c);
    });
}

pub fn sky(layer: &mut Layer, y0: f64, y1: f64, colors: &[Color]) {
    let w = layer.w as f64;
    gradient(layer, &sh_r(0.0, y0, w, y1 - y0), colors, |_x, y| (y - y0) / (y1 - y0));
}

pub fn bloom(light: &mut Layer, cx: f64, cy: f64, r: f64, color: Color) {
    fill(light, &sh_c(cx, cy, r.max(1.0)), color);
}

pub fn glow(light: Option<&mut Layer>, layer: &mut Layer, cx: f64, cy: f64, r: f64, color: Color, strength: f64) {
    each(layer, &sh_c(cx, cy, r), |l, x, y| {
        let t = 1.0 - (x as f64 + 0.5 - cx).hypot(y as f64 + 0.5 - cy) / r;
        let level = (t * 3.0 + bayer(x, y)).floor() / 3.0;
        if level > 0.0 {
            l.blend(x as f64, y as f64, color, level.min(1.0) * strength);
        }
    });
    if let Some(lt) = light {
        bloom(lt, cx, cy, r * 0.55, color);
    }
}

pub fn sparkle(light: Option<&mut Layer>, layer: &mut Layer, x: f64, y: f64, r: i32, color: Color) {
    layer.set(x, y, hex(0xffffff));
    for i in 1..=r {
        let c = if i == r && r > 1 {
            mix(color, hex(0xff9c2a), 0.35)
        } else {
            color
        };
        let d = i as f64;
        dots(layer, c, &[(x + d, y), (x - d, y), (x, y + d), (x, y - d)]);
    }
    if let Some(lt) = light {
        bloom(lt, x + 0.5, y + 0.5, r as f64, color);
    }
}

pub fn motes(
    light: &mut Layer,
    layer: &mut Layer,
    rand: &mut Seeded,
    n: usize,
    colors: &[Color],
    rect: [f64; 4],
    f: u8,
) {
    let [x0, y0, x1, y1] = rect;
    for i in 0..n {
        let x = js_round(x0 + rand.next_f64() * (x1 - x0)) as f64;
        let rise = if rand.next_f64() > 0.5 { f as f64 } else { 0.0 };
        let y = js_round(y0 + rand.next_f64() * (y1 - y0)) as f64 - rise;
        let color = colors[i % colors.len()];
        if i % 5 == 0 {
            sparkle(Some(light), layer, x, y, 1, color);
        } else {
            layer.set(x, y, color);
            light.set(x, y, color);
        }
    }
}

pub fn rays(layer: &mut Layer, cx: f64, cy: f64, count: f64, color: Color, t: f64, spin: f64) {
    let r = sh_r(0.0, 0.0, layer.w as f64, layer.h as f64);
    each(layer, &r, |l, x, y| {
        let a = (y as f64 + 0.5 - cy).atan2(x as f64 + 0.5 - cx) + spin;
        let v = (a / TAU * count).rem_euclid(1.0);
        if v < 0.42 && l.get(x, y) != TRANSPARENT {
            l.blend(x as f64, y as f64, color, t);
        }
    });
}

/// Round a drawn solid into a cylinder: lit on the left, turning to shade on the right.
pub fn cyl(g: &mut Layer, shape: &Shape, x0: f64, x1: f64, rmp: Ramp, lit: f64) {
    each(g, shape, |l, x, y| {
        if l.get(x, y) == TRANSPARENT {
            return;
        }
        let t = (x as f64 + 0.5 - x0) / (x1 - x0);
        let v = if t < 0.1 { 4.0 } else { lit - (t - 0.1) * 3.1 };
        let fr = v - v.floor();
        let up = if ((fr - 0.35) / 0.3).clamp(0.0, 1.0) > bayer(x, y) { 1 } else { 0 };
        let idx = ((v.floor() as i32) + up).clamp(1, 4) as usize;
        l.set_i(x, y, rmp[idx]);
    });
}

/// Dithered veil with constant alpha.
pub fn haze_const(g: &mut Layer, shape: &Shape, color: Color, a: f64, ox: i32) {
    each(g, shape, |l, x, y| {
        if bayer(x + ox, y) < a {
            l.set_i(x, y, color);
        }
    });
}

/// Dithered veil with spatially varying alpha.
pub fn haze_fn(g: &mut Layer, shape: &Shape, color: Color, a: impl Fn(i32, i32) -> f64, ox: i32) {
    each(g, shape, |l, x, y| {
        if bayer(x + ox, y) < a(x, y) {
            l.set_i(x, y, color);
        }
    });
}

// --- Props ------------------------------------------------------------------

pub fn pizza(layer: &mut Layer, cx: f64, cy: f64, r: f64, squash: f64) {
    solid(layer, &sh_e(cx, cy, r, r * squash), ramp::CRUST, SolidOpts::default());
    solid(
        layer,
        &sh_e(cx, cy, r - 2.0, (r - 2.0) * squash),
        ramp::CHEESE,
        SolidOpts::default().no_edge().no_spec().depth(1),
    );
    let dot = (r * 0.2).max(1.0);
    for (dx, dy) in [(-0.42, -0.3), (0.36, -0.36), (0.02, 0.06), (-0.3, 0.42), (0.46, 0.26)] {
        solid(
            layer,
            &sh_e(cx + dx * r, cy + dy * r * squash, dot, (dot * squash).max(0.8)),
            ramp::SAUCE,
            SolidOpts::default().no_edge().no_spec().depth(1),
        );
    }
    if r > 6.0 {
        dots(
            layer,
            ramp::LEAF[3],
            &[(cx - 1.0, cy - r * 0.4 * squash), (cx + r * 0.2, cy + r * 0.45 * squash)],
        );
    }
}

/// A slice pointing along `angle` (0 is straight down).
pub fn slice(layer: &mut Layer, cx: f64, cy: f64, size: f64, angle: f64) {
    let k = size / 10.0;
    let body = turn(cx, cy, angle, &[(-6.0 * k, -5.0 * k), (6.0 * k, -5.0 * k), (0.0, 8.0 * k)]);
    solid(layer, &sh_p(&body), ramp::CHEESE, SolidOpts::default());
    let cr = turn(cx, cy, angle, &[(-6.0 * k, -5.4 * k), (0.0, -7.0 * k), (6.0 * k, -5.4 * k)]);
    solid(layer, &sh_l((3.0 * k).max(1.8), &cr), ramp::CRUST, SolidOpts::default());
    for (x, y) in turn(cx, cy, angle, &[(-2.0 * k, -2.0 * k), (2.4 * k, -1.0 * k), (0.0, 2.8 * k)]) {
        solid(
            layer,
            &sh_c(x, y, (1.3 * k).max(1.0)),
            ramp::SAUCE,
            SolidOpts::default().no_edge().no_spec(),
        );
    }
}

pub fn skillet(layer: &mut Layer, cx: f64, cy: f64, r: f64, angle: f64, squash: f64) {
    let ex = angle.cos();
    let ey = angle.sin();
    solid(
        layer,
        &sh_l(
            3.4,
            &[
                (cx + ex * r * 0.8, cy + ey * r * 0.8 * squash),
                (cx + ex * (r + 8.0), cy + ey * (r + 8.0) * squash),
            ],
        ),
        ramp::BLACK,
        SolidOpts::default(),
    );
    layer.set(cx + ex * (r + 7.0), cy + ey * (r + 7.0) * squash, INK);
    solid(layer, &sh_e(cx, cy, r, r * squash), ramp::STEEL, SolidOpts::default());
    solid(
        layer,
        &sh_e(cx, cy, r - 2.0, (r - 2.0) * squash),
        ramp::BLACK,
        SolidOpts::default().no_spec(),
    );
    path(
        layer,
        hex(0x7884a0),
        &[
            (cx - r * 0.5, cy - r * 0.1 * squash),
            (cx - r * 0.38, cy - r * 0.42 * squash),
            (cx - r * 0.08, cy - r * 0.54 * squash),
        ],
    );
}

pub fn sword(layer: &mut Layer, hx: f64, hy: f64, tx: f64, ty: f64, blade: Ramp, guard: Ramp, width: f64) {
    let d_raw = (tx - hx).hypot(ty - hy);
    let d = if d_raw == 0.0 { 1.0 } else { d_raw };
    let ux = (tx - hx) / d;
    let uy = (ty - hy) / d;
    let nx = -uy;
    let ny = ux;
    solid(
        layer,
        &sh_p(&[
            (hx + nx * width / 2.0, hy + ny * width / 2.0),
            (tx - ux * 3.0 + nx * width / 2.0, ty - uy * 3.0 + ny * width / 2.0),
            (tx, ty),
            (tx - ux * 3.0 - nx * width / 2.0, ty - uy * 3.0 - ny * width / 2.0),
            (hx - nx * width / 2.0, hy - ny * width / 2.0),
        ]),
        blade,
        SolidOpts::default().no_spec().depth(1),
    );
    line(layer, hx + ux, hy + uy, tx - ux * 3.0, ty - uy * 3.0, blade[4]);
    solid(
        layer,
        &sh_l(2.2, &[(hx + nx * 4.0, hy + ny * 4.0), (hx - nx * 4.0, hy - ny * 4.0)]),
        guard,
        SolidOpts::default().no_spec(),
    );
    solid(
        layer,
        &sh_l(2.0, &[(hx - ux, hy - uy), (hx - ux * 5.0, hy - uy * 5.0)]),
        ramp::WOOD,
        SolidOpts::default().no_spec(),
    );
    solid(
        layer,
        &sh_c(hx - ux * 5.6, hy - uy * 5.6, 1.6),
        guard,
        SolidOpts::default().no_spec(),
    );
}

pub fn flame(light: Option<&mut Layer>, layer: &mut Layer, x: f64, base: f64, w: f64, h: f64, f: u8, lean: f64) {
    let sway = lean + if f != 0 { 1.0 } else { -1.0 };
    let body = |k: f64, kh: f64| {
        sh_p(&[
            (x - w / 2.0 * k, base - h * kh * 0.22),
            (x - w * 0.34 * k, base - h * kh * 0.55),
            (x + sway * kh, base - h * kh),
            (x + w * 0.22 * k, base - h * kh * 0.62),
            (x + w * 0.46 * k, base - h * kh * 0.74),
            (x + w / 2.0 * k, base - h * kh * 0.3),
            (x + w * 0.3 * k, base),
            (x - w * 0.3 * k, base),
        ])
    };
    fill(layer, &body(1.0, 1.0), ramp::FIRE[1]);
    fill(layer, &body(0.74, 0.78), ramp::FIRE[2]);
    fill(layer, &body(0.5, 0.56), ramp::FIRE[3]);
    fill(layer, &body(0.28, 0.34), ramp::FIRE[4]);
    if let Some(lt) = light {
        bloom(lt, x, base - h * 0.4, h * 0.3, hex(0xff7a1a));
    }
}

pub fn crystal(layer: &mut Layer, x: f64, y: f64, w: f64, h: f64, angle: f64, rmp: Ramp) {
    let pts = turn(
        x,
        y,
        angle,
        &[
            (0.0, -h),
            (w / 2.0, -h * 0.66),
            (w * 0.4, 0.0),
            (-w * 0.4, 0.0),
            (-w / 2.0, -h * 0.66),
        ],
    );
    solid(layer, &sh_p(&pts), rmp, SolidOpts::default().no_spec());
    let ridge = turn(x, y, angle, &[(0.0, -h + 1.0), (w * 0.08, -h * 0.62), (0.0, -1.0)]);
    path(layer, rmp[4], &ridge);
    let side = turn(x, y, angle, &[(w, -h * 0.66), (w, 0.0)]);
    let shadow_poly = sh_p(&[ridge[1], side[0], side[1], ridge[2]]);
    fill(layer, &sh_and(sh_p(&pts), shadow_poly), rmp[1]);
}

pub fn leaf(layer: &mut Layer, x: f64, y: f64, len: f64, angle: f64, rmp: Ramp) {
    let w = len * 0.42;
    let pts = turn(
        x,
        y,
        angle,
        &[
            (0.0, 0.0),
            (len * 0.3, -w),
            (len * 0.68, -w * 0.8),
            (len, 0.0),
            (len * 0.68, w * 0.8),
            (len * 0.3, w),
        ],
    );
    solid(layer, &sh_p(&pts), rmp, SolidOpts::default().no_spec().depth(1));
    if len > 5.0 {
        let vein = turn(x, y, angle, &[(1.0, 0.0), (len * 0.75, 0.0)]);
        path(layer, rmp[4], &vein);
    }
}

pub fn steam(layer: &mut Layer, x: f64, y: f64, f: u8) {
    let ff = f as f64;
    for (dx, rise) in [(-6.0, 0.0), (1.0, 2.0), (8.0, 1.0)] {
        path(
            layer,
            hex(0xefe4ec),
            &[
                (x + dx, y - rise - ff),
                (x + dx + 1.0, y - rise - 2.0 - ff),
                (x + dx - 1.0, y - rise - 4.0 - ff),
                (x + dx, y - rise - 6.0 - ff),
            ],
        );
    }
}

pub fn coin(layer: &mut Layer, x: f64, y: f64, r: f64) {
    solid(layer, &sh_c(x, y, r), ramp::GOLD, SolidOpts::default().no_spec());
    line(layer, x - 1.0, y - 1.0, x - 1.0, y, ramp::GOLD[4]);
    layer.set(x, y, ramp::GOLD[1]);
}

pub fn heart(layer: &mut Layer, x: f64, y: f64) {
    stamp(
        layer,
        &[".o.o.", "orwro", "orrro", ".oro.", "..o.."],
        &[(b'o', hex(0x4a0616)), (b'r', hex(0xec3a54)), (b'w', hex(0xffc4ce))],
        x,
        y,
        false,
    );
}

pub fn bolt(light: &mut Layer, layer: &mut Layer, x: f64, y: f64, k: f64) {
    let pts = [
        (x + 4.0 * k, y),
        (x - 4.0 * k, y + 11.0 * k),
        (x, y + 11.0 * k),
        (x - 3.0 * k, y + 20.0 * k),
        (x + 6.0 * k, y + 8.0 * k),
        (x + 2.0 * k, y + 8.0 * k),
        (x + 7.0 * k, y),
    ];
    let rmp = [hex(0x7a3a02), hex(0xf29a0c), hex(0xffdc3a), hex(0xfff4a0), hex(0xffffff)];
    solid(layer, &sh_p(&pts), rmp, SolidOpts::default().no_spec().depth(1));
    bloom(light, x, y + 10.0 * k, 7.0 * k, hex(0xffd02a));
}

pub fn skull(light: &mut Layer, layer: &mut Layer, x: f64, y: f64, eyes_col: Color, rmp: Ramp) {
    solid(
        layer,
        &sh_u(vec![sh_e(x, y, 5.5, 4.6), sh_r(x - 3.0, y + 2.0, 6.0, 5.0)]),
        rmp,
        SolidOpts::default().no_spec(),
    );
    fill(
        layer,
        &sh_u(vec![sh_r(x - 4.0, y - 1.0, 3.0, 3.0), sh_r(x + 1.0, y - 1.0, 3.0, 3.0)]),
        INK,
    );
    dots(layer, eyes_col, &[(x - 3.0, y), (x + 2.0, y)]);
    dots(
        layer,
        INK,
        &[
            (x - 1.0, y + 3.0),
            (x, y + 3.0),
            (x - 2.0, y + 6.0),
            (x, y + 6.0),
            (x + 2.0, y + 6.0),
        ],
    );
    bloom(light, x - 2.5, y + 0.5, 2.0, eyes_col);
    bloom(light, x + 2.5, y + 0.5, 2.0, eyes_col);
}

// --- Wings and clothes ------------------------------------------------------

pub fn bat_wings(layer: &mut Layer, cx: f64, cy: f64, rmp: Ramp, span: f64, f: f64) {
    for s in [-1.0, 1.0] {
        let at = |x: f64, y: f64| (cx + s * x, cy + y);
        solid(
            layer,
            &sh_p(&[
                at(4.0, 0.0),
                at(span * 0.45, -10.0 - f),
                at(span, -11.0 - f * 2.0),
                at(span - 1.0, -4.0 - f),
                at(span - 3.0, 2.0),
                at(span * 0.64, -1.0),
                at(span * 0.58, 5.0),
                at(span * 0.36, 3.0),
                at(5.0, 8.0),
            ]),
            rmp,
            SolidOpts::default().no_spec().depth(1),
        );
        path(layer, rmp[0], &[at(5.0, 1.0), at(span * 0.46, -8.0 - f), at(span - 1.0, -10.0 - f * 2.0)]);
        path(layer, rmp[0], &[at(span * 0.46, -8.0 - f), at(span * 0.63, -2.0)]);
        path(layer, rmp[3], &[at(span * 0.5, -9.0 - f), at(span - 3.0, -10.0 - f * 2.0)]);
    }
}

pub fn feather_wings(layer: &mut Layer, cx: f64, cy: f64, rmp: Ramp, span: f64, f: u8) {
    let ff = f as f64;
    for s in [-1.0, 1.0] {
        for i in (0..=3).rev() {
            let fi = i as f64;
            let tip_x = cx + s * (span - fi * 2.2);
            let tip_y = cy - 10.0 + fi * 5.0 - if i < 2 { ff } else { 0.0 };
            solid(
                layer,
                &sh_l(
                    4.2,
                    &[
                        (cx + s * 4.0, cy + fi * 1.6),
                        (cx + s * span * 0.55, cy - 4.0 + fi * 3.0),
                        (tip_x, tip_y),
                    ],
                ),
                rmp,
                SolidOpts::default().no_spec().depth(1),
            );
        }
    }
}

pub fn cape(layer: &mut Layer, x: f64, y: f64, rmp: Ramp, collar: Option<Ramp>) {
    solid(
        layer,
        &sh_p(&[
            (x - 7.0, y + 25.0),
            (x + 7.0, y + 25.0),
            (x + 13.0, y + 33.0),
            (x + 17.0, y + 40.0),
            (x + 9.0, y + 37.0),
            (x + 4.0, y + 40.0),
            (x - 4.0, y + 38.0),
            (x - 10.0, y + 40.0),
            (x - 17.0, y + 38.0),
            (x - 13.0, y + 32.0),
        ]),
        rmp,
        SolidOpts::default().depth(2).no_spec(),
    );
    path(layer, rmp[1], &[(x - 9.0, y + 29.0), (x - 12.0, y + 37.0)]);
    path(layer, rmp[1], &[(x + 9.0, y + 29.0), (x + 11.0, y + 36.0)]);
    if let Some(col) = collar {
        for s in [-1.0, 1.0] {
            solid(
                layer,
                &sh_p(&[
                    (x + s * 4.0, y + 28.0),
                    (x + s * 15.0, y + 13.0),
                    (x + s * 14.0, y + 27.0),
                    (x + s * 8.0, y + 31.0),
                ]),
                col,
                SolidOpts::default().no_spec(),
            );
        }
    }
}

// Hats are placed from the middle of the head.
pub fn toque(layer: &mut Layer, x: f64, y: f64) {
    solid(
        layer,
        &sh_u(vec![
            sh_e(x - 5.0, y - 11.0, 4.5, 4.0),
            sh_e(x + 5.0, y - 11.0, 4.5, 4.0),
            sh_e(x, y - 13.0, 5.5, 4.5),
        ]),
        ramp::WHITE,
        SolidOpts::default().depth(1),
    );
    solid(
        layer,
        &sh_r(x - 7.0, y - 10.0, 14.0, 5.0),
        ramp::WHITE,
        SolidOpts::default().no_spec().depth(1),
    );
    dots(
        layer,
        ramp::WHITE[1],
        &[
            (x - 3.0, y - 8.0),
            (x - 3.0, y - 7.0),
            (x + 1.0, y - 8.0),
            (x + 1.0, y - 7.0),
            (x + 4.0, y - 8.0),
            (x + 4.0, y - 7.0),
        ],
    );
}

pub fn goggles(layer: &mut Layer, x: f64, y: f64, rim: Ramp, glass: Ramp) {
    line(layer, x - 11.0, y - 5.0, x + 10.0, y - 5.0, ramp::LEATHER[1]);
    for s in [-5.0, 5.0] {
        solid(layer, &sh_e(x + s, y - 6.0, 3.6, 3.0), rim, SolidOpts::default().no_spec().depth(1));
        fill(layer, &sh_e(x + s, y - 6.0, 2.0, 1.6), glass[2]);
        layer.set(x + s - 1.0, y - 7.0, glass[4]);
    }
}

pub fn hood(layer: &mut Layer, x: f64, y: f64, rmp: Ramp) {
    let outer = sh_p(&[
        (x - 13.0, y + 9.0),
        (x - 13.0, y - 3.0),
        (x - 8.0, y - 11.0),
        (x, y - 15.0),
        (x + 8.0, y - 11.0),
        (x + 13.0, y - 3.0),
        (x + 13.0, y + 9.0),
    ]);
    let cut = sh_u(vec![sh_e(x, y + 2.0, 9.4, 8.4), sh_r(x - 10.0, y + 6.0, 20.0, 6.0)]);
    solid(layer, &sh_cut(outer, cut), rmp, SolidOpts::default().depth(1).no_spec());
    path(layer, rmp[3], &[(x - 9.0, y - 7.0), (x - 2.0, y - 12.0), (x + 1.0, y - 12.0)]);
}

pub fn helm(layer: &mut Layer, x: f64, y: f64, rmp: Ramp, plm: Option<Ramp>) {
    solid(
        layer,
        &sh_cut(sh_e(x, y - 4.0, 11.0, 8.0), sh_r(x - 12.0, y - 2.0, 24.0, 10.0)),
        rmp,
        SolidOpts::default().depth(2),
    );
    line(layer, x - 10.0, y - 3.0, x + 9.0, y - 3.0, ramp::GOLD[3]);
    solid(
        layer,
        &sh_r(x - 1.0, y - 12.0, 2.0, 11.0),
        ramp::GOLD,
        SolidOpts::default().no_spec().no_edge(),
    );
    if let Some(p_rmp) = plm {
        solid(
            layer,
            &sh_p(&[
                (x - 1.0, y - 11.0),
                (x + 1.0, y - 16.0),
                (x + 8.0, y - 16.0),
                (x + 13.0, y - 12.0),
                (x + 7.0, y - 13.0),
                (x + 5.0, y - 9.0),
            ]),
            p_rmp,
            SolidOpts::default().no_spec(),
        );
    }
}

pub fn crown(layer: &mut Layer, x: f64, y: f64) {
    solid(
        layer,
        &sh_p(&[
            (x - 7.0, y - 7.0),
            (x - 8.0, y - 15.0),
            (x - 4.0, y - 11.0),
            (x, y - 16.0),
            (x + 4.0, y - 11.0),
            (x + 8.0, y - 15.0),
            (x + 7.0, y - 7.0),
        ]),
        ramp::GOLD,
        SolidOpts::default().no_spec().depth(1),
    );
    dots(layer, hex(0xff4a5a), &[(x - 1.0, y - 9.0), (x, y - 9.0)]);
    dots(layer, hex(0x6ad8ff), &[(x - 5.0, y - 9.0), (x + 4.0, y - 9.0)]);
}

pub fn straw_hat(layer: &mut Layer, x: f64, y: f64) {
    solid(layer, &sh_e(x, y - 6.0, 15.0, 3.0), ramp::CHEESE, SolidOpts::default().no_spec().depth(1));
    solid(
        layer,
        &sh_cut(sh_e(x, y - 8.0, 7.5, 7.0), sh_r(x - 9.0, y - 6.0, 18.0, 8.0)),
        ramp::CHEESE,
        SolidOpts::default().depth(1).no_spec(),
    );
    line(layer, x - 7.0, y - 8.0, x + 6.0, y - 8.0, ramp::LEAF[2]);
    leaf(layer, x + 5.0, y - 9.0, 6.0, -0.9, ramp::LEAF);
}

pub fn headband(layer: &mut Layer, x: f64, y: f64, rmp: Ramp, knot: Color) {
    solid(
        layer,
        &sh_l(2.6, &[(x - 10.0, y - 4.0), (x, y - 6.4), (x + 10.0, y - 4.0)]),
        rmp,
        SolidOpts::default().no_spec().depth(1),
    );
    path(layer, rmp[2], &[(x + 11.0, y - 4.0), (x + 15.0, y - 6.0), (x + 17.0, y - 4.0)]);
    path(layer, rmp[3], &[(x + 11.0, y - 3.0), (x + 14.0, y - 1.0), (x + 17.0, y)]);
    dots(layer, knot, &[(x - 1.0, y - 6.0), (x, y - 6.0)]);
}

pub fn halo(light: &mut Layer, layer: &mut Layer, x: f64, y: f64) {
    fill(layer, &sh_cut(sh_e(x, y, 8.0, 2.8), sh_e(x, y, 5.6, 1.2)), hex(0xffdc48));
    line(layer, x - 5.0, y - 3.0, x + 3.0, y - 3.0, hex(0xfff6b0));
    bloom(light, x, y, 6.0, hex(0xffd23c));
}

pub fn horns(layer: &mut Layer, x: f64, y: f64) {
    for d in [-1.0, 1.0] {
        solid(
            layer,
            &sh_p(&[
                (x + d * 3.0, y - 8.0),
                (x + d * 5.0, y - 14.0),
                (x + d * 10.0, y - 17.0),
                (x + d * 7.0, y - 12.0),
                (x + d * 7.0, y - 7.0),
            ]),
            ramp::DOUGH,
            SolidOpts::default().no_spec().depth(1),
        );
    }
}

pub fn apron(layer: &mut Layer, x: f64, rmp: Ramp) {
    solid(
        layer,
        &sh_p(&[(x - 5.0, 27.0), (x + 5.0, 27.0), (x + 7.0, 40.0), (x - 7.0, 40.0)]),
        rmp,
        SolidOpts::default().no_spec().depth(1),
    );
    line(layer, x - 5.0, 27.0, x - 7.0, 24.0, rmp[1]);
    line(layer, x + 4.0, 27.0, x + 6.0, 24.0, rmp[1]);
    line(layer, x - 3.0, 33.0, x + 2.0, 33.0, rmp[1]);
}

pub fn streaks(layer: &mut Layer, color: Color, rows: &[(f64, f64, f64)]) {
    for &(y, x0, x1) in rows {
        line(layer, x0, y, x1, y, color);
        layer.set(x1 + 1.0, y, hex(0xffffff));
    }
}

// --- Faces ------------------------------------------------------------------

pub fn eyes(light: &mut Layer, layer: &mut Layer, x: f64, y: f64, color: Color, mood: &str, gap: i32) {
    let pair: (&[&str], &[&str]) = match mood {
        "fierce" => (&["oo...", "oooo.", ".ekeo", "..oo."], &["...oo", ".oooo", "oeke.", ".oo.."]),
        "cute" => (&[".oo.", "owko", "okko", "oeeo", ".oo."], &[".oo.", "owko", "okko", "oeeo", ".oo."]),
        "happy" => (&["....", ".oo.", "o..o", "...."], &["....", ".oo.", "o..o", "...."]),
        "glow" => (&["oo...", "oeeo.", ".eweo", "..oo."], &["...oo", ".oeeo", "oewe.", ".oo.."]),
        "dizzy" => (&["o..o", ".oo.", ".oo.", "o..o"], &["o..o", ".oo.", ".oo.", "o..o"]),
        _ => (&[".oo.", "oeko", "oeko", ".oo."], &[".oo.", "okeo", "okeo", ".oo."]),
    };
    let k_col = if mood == "glow" { color } else { INK };
    let pal = [(b'o', INK), (b'e', color), (b'k', k_col), (b'w', hex(0xffffff))];
    let lx = x - gap as f64 - pair.0[0].len() as f64;
    let rx = x + gap as f64;
    stamp(layer, pair.0, &pal, lx, y, false);
    stamp(layer, pair.1, &pal, rx, y, false);
    if mood == "calm" || mood == "fierce" {
        let dy = if mood == "calm" { 1.0 } else { 2.0 };
        let rx_off = if mood == "calm" { 2.0 } else { 1.0 };
        dots(layer, mix(color, hex(0xffffff), 0.6), &[(lx + 1.0, y + dy), (rx + rx_off, y + dy)]);
    }
    if mood == "glow" {
        bloom(light, lx + 2.5, y + 2.0, 2.6, color);
        bloom(light, rx + 2.5, y + 2.0, 2.6, color);
    }
}

pub fn mouth(layer: &mut Layer, x: f64, y: f64, kind: &str) {
    let rows: &[&str] = match kind {
        "calm" => &["...nn...", "..m.m...", "...m.m.."],
        "fangs" => &["...nn...", ".m.mm.m.", "..mmmm..", "..w..w.."],
        "roar" => &["...nn...", ".oooooo.", "owrrrrwo", "orrrrrro", "orwttwro", ".oooooo."],
        "tongue" => &["...nn...", ".m.mm.m.", "..mttm..", "...tt..."],
        _ => &["...nn...", ".m.mm.m.", "..m..m.."],
    };
    let pal = [
        (b'n', hex(0xf0647c)),
        (b'm', hex(0x3c1218)),
        (b'w', hex(0xfffaf0)),
        (b'o', INK),
        (b'r', hex(0x8c1428)),
        (b't', hex(0xf4708a)),
    ];
    stamp(layer, rows, &pal, x - 4.0, y, false);
}

// --- The cats ---------------------------------------------------------------

/// Ring of fur spikes around `(cx, cy)`.
pub fn fluff(cx: f64, cy: f64, rx: f64, ry: f64, from: f64, to: f64, n: usize, spike: f64, droop: f64) -> Vec<(f64, f64)> {
    let mut pts = Vec::with_capacity(n * 2 + 1);
    for i in 0..=(n * 2) {
        let a = from + (to - from) * (i as f64) / ((n * 2) as f64);
        let out = if i % 2 != 0 {
            0.0
        } else {
            spike * (0.72 + 0.28 * ((i as f64) * 2.7 + 1.0).sin())
        };
        pts.push((cx + a.cos() * (rx + out), cy + a.sin() * (ry + out) + out * droop));
    }
    pts
}

/// Fluffy tail / plume with optional ringed stripes.
pub fn plume(layer: &mut Layer, rmp: Ramp, pts: &[(f64, f64)], radii: &[f64], ring: Option<Ramp>, band: f64) {
    let list: Vec<Shape> = pts
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| sh_e(x, y, radii[i], radii[i] * 0.96))
        .collect();
    let shape = sh_u(list);
    solid(layer, &shape, rmp, SolidOpts::default().no_spec().depth(2));
    let Some(ring_rmp) = ring else {
        return;
    };
    let mut lens = vec![0.0; pts.len()];
    for i in 1..pts.len() {
        lens[i] = lens[i - 1] + (pts[i].0 - pts[i - 1].0).hypot(pts[i].1 - pts[i - 1].1);
    }
    each(layer, &shape, |l, x, y| {
        let mut best = 1e9_f64;
        let mut along = 0.0;
        let px = x as f64 + 0.5;
        let py = y as f64 + 0.5;
        for i in 0..pts.len().saturating_sub(1) {
            let (ax, ay) = pts[i];
            let (bx, by) = pts[i + 1];
            let dx = bx - ax;
            let dy = by - ay;
            let d2 = dx * dx + dy * dy;
            let denom = if d2 == 0.0 { 1.0 } else { d2 };
            let t = (((px - ax) * dx + (py - ay) * dy) / denom).clamp(0.0, 1.0);
            let d = (px - ax - dx * t).hypot(py - ay - dy * t);
            if d < best {
                best = d;
                along = lens[i] + dx.hypot(dy) * t;
            }
        }
        if ((along / band).floor() as i32) % 2 == 0 {
            return;
        }
        let cur = l.get(x, y);
        let at = rmp.iter().position(|&c| c == cur).unwrap_or(2);
        l.set_i(x, y, ring_rmp[at]);
    });
}

#[derive(Clone, Copy)]
pub enum Tufts {
    None,
    Line,
    Lynx,
}

#[derive(Clone, Copy)]
pub struct CatHeadOpts<'a> {
    pub mood: &'a str,
    pub jaw: Option<&'a str>,
    pub tufts: Tufts,
    pub whiskers: bool,
    pub size: f64,
    pub ear: f64,
    pub ruff: f64,
    pub blaze: bool,
    pub scar: bool,
    pub tabby: bool,
}

impl Default for CatHeadOpts<'_> {
    fn default() -> Self {
        Self {
            mood: "calm",
            jaw: None,
            tufts: Tufts::None,
            whiskers: true,
            size: 1.0,
            ear: 1.0,
            ruff: 0.0,
            blaze: false,
            scar: false,
            tabby: false,
        }
    }
}

pub fn cat_head(p: &mut PixelCtx, x: f64, y: f64, coat_name: &str, o: CatHeadOpts<'_>) {
    let k = coat(coat_name);
    let s = &mut p.s;
    let z = o.size;
    let hx = |n: f64| x + n * z;
    let hy = |n: f64| y + n * z;
    let rz = |n: f64| js_round(n * z) as f64;
    let bib: Ramp = [k.fur[1], k.belly[0], k.belly[1], k.belly[2], hex(0xffffff)];
    let ex = if o.ear == 1.0 { 10.5 } else { 10.5 + (o.ear - 1.0) * 1.5 };
    let ey = if o.ear == 1.0 { 13.4 } else { 13.4 + (o.ear - 1.0) * 8.0 };

    for d in [-1.0, 1.0] {
        solid(
            s,
            &sh_p(&[(hx(d * 3.0), hy(-6.0)), (hx(d * ex), hy(-ey)), (hx(d * ex), hy(-2.0))]),
            k.fur,
            SolidOpts::default().no_spec().depth(1),
        );
        fill(
            s,
            &sh_p(&[
                (hx(d * 5.6), hy(-6.0)),
                (hx(d * (ex - 1.2)), hy(3.0 - ey)),
                (hx(d * (ex - 1.3)), hy(-4.0)),
            ]),
            ramp::PINK[2],
        );
        s.set(x + rz(if d < 0.0 { -9.0 } else { 8.0 }), y + rz(-9.0), ramp::PINK[3]);
        match o.tufts {
            Tufts::None => {}
            Tufts::Line => {
                line(
                    s,
                    x + if d < 0.0 { -11.0 } else { 10.0 },
                    y - 14.0,
                    x + if d < 0.0 { -12.0 } else { 11.0 },
                    y - 16.0,
                    k.fur[1],
                );
            }
            Tufts::Lynx => {
                let tx = hx(d * ex);
                let ty = hy(-ey);
                solid(
                    s,
                    &sh_p(&[(tx - d * 1.4, ty + 4.0), (tx + d * 1.2, ty - 4.0), (tx + d * 3.4, ty + 3.0)]),
                    k.fur,
                    SolidOpts::default().no_spec().depth(1),
                );
                line(s, tx + d * 1.2, ty - 3.0, tx + d * 1.4, ty - 1.0, k.fur[0]);
            }
        }
    }

    if o.ruff != 0.0 {
        let cy = y + 3.0 * z;
        let spike = (1.6 + o.ruff * 0.62) * z;
        let mut pts = vec![(hx(-8.0), hy(-3.0))];
        pts.extend(fluff(x, cy, (10.6 + o.ruff) * z, (8.8 + o.ruff * 0.8) * z, PI * 1.1, -PI * 0.1, 9, spike, 0.5));
        pts.push((hx(8.0), hy(-3.0)));
        solid(s, &sh_p(&pts), k.fur, SolidOpts::default().depth(2).no_spec());

        let bib_pts = fluff(x, y + 5.0 * z, (6.4 + o.ruff * 0.5) * z, (8.4 + o.ruff * 0.7) * z, PI * 0.88, PI * 0.12, 5, spike * 0.9, 0.5);
        solid(s, &sh_p(&bib_pts), bib, SolidOpts::default().no_edge().depth(1).no_spec());
    }

    let head_shape = sh_u(vec![
        sh_e(x, y, 10.2 * z, 8.4 * z),
        sh_p(&[
            (hx(-9.0), hy(-1.0)),
            (hx(-13.4), hy(5.0)),
            (hx(-8.0), hy(5.0)),
            (hx(-9.0), hy(8.0)),
            (hx(-3.0), hy(6.0)),
        ]),
        sh_p(&[
            (hx(9.0), hy(-1.0)),
            (hx(13.4), hy(5.0)),
            (hx(8.0), hy(5.0)),
            (hx(9.0), hy(8.0)),
            (hx(3.0), hy(6.0)),
        ]),
    ]);
    solid(s, &head_shape, k.fur, SolidOpts::default().depth(2).edge(o.ruff == 0.0));

    if let Some(st) = k.stripe {
        let brow = [
            (-1.0, -8.0), (0.0, -8.0), (-1.0, -7.0), (0.0, -7.0), (-1.0, -6.0), (0.0, -6.0),
            (-5.0, -7.0), (-4.0, -6.0), (4.0, -7.0), (3.0, -6.0),
        ];
        for (a, b) in brow {
            s.set(x + rz(a), y + rz(b), st);
        }
        let cheek = [
            (-11.0, 1.0), (-10.0, 1.0), (-11.0, 3.0), (-10.0, 3.0),
            (10.0, 1.0), (9.0, 1.0), (10.0, 3.0), (9.0, 3.0),
        ];
        for (a, b) in cheek {
            s.set(x + rz(a), y + rz(b), st);
        }
    }

    if o.tabby {
        if let Some(st) = k.stripe {
            for d in [-1.0, 1.0] {
                let adj = if d > 0.0 { 1.0 } else { 0.0 };
                dots(
                    s,
                    st,
                    &[
                        (x + d * 3.0 - adj, y - 8.0),
                        (x + d * 4.0 - adj, y - 7.0),
                        (x + d * 7.0 - adj, y - 6.0),
                        (x + d * 8.0 - adj, y - 5.0),
                    ],
                );
                path(s, st, &[(x + d * 9.0 - adj, y + 5.0), (x + d * 7.0 - adj, y + 6.0)]);
            }
        }
    }

    solid(
        s,
        &sh_u(vec![
            sh_e(x - 2.2 * z, y + 4.4 * z, 3.4 * z, 2.6 * z),
            sh_e(x + 2.2 * z, y + 4.4 * z, 3.4 * z, 2.6 * z),
            sh_e(x, y + 6.0 * z, 2.6 * z, 2.0 * z),
        ]),
        bib,
        SolidOpts::default().no_edge().no_spec().depth(1),
    );

    if o.blaze {
        solid(
            s,
            &sh_p(&[(hx(-1.4), hy(-8.0)), (hx(1.4), hy(-8.0)), (hx(2.6), hy(3.0)), (hx(-2.6), hy(3.0))]),
            bib,
            SolidOpts::default().no_edge().no_spec().depth(1),
        );
    }

    let look = match o.mood {
        "roar" => "fierce",
        "calm" | "fierce" | "cute" | "happy" | "glow" | "dizzy" => o.mood,
        _ => "calm",
    };
    eyes(
        &mut p.light,
        &mut p.s,
        x,
        y - if look == "cute" { 3.0 } else { 2.0 },
        k.eye,
        look,
        2,
    );
    let jaw_kind = o.jaw.unwrap_or(if o.mood == "roar" {
        "roar"
    } else if o.mood == "cute" || o.mood == "happy" {
        "tongue"
    } else {
        "smile"
    });
    mouth(&mut p.s, x, y + 3.0, jaw_kind);

    if o.scar {
        path(
            &mut p.s,
            hex(0xf8eadc),
            &[(x - 6.0, y - 8.0), (x - 5.0, y - 4.0), (x - 4.0, y), (x - 3.0, y + 3.0)],
        );
        path(&mut p.s, hex(0xf8eadc), &[(x - 5.0, y - 8.0), (x - 4.0, y - 4.0), (x - 3.0, y)]);
        dots(&mut p.s, hex(0xb86c60), &[(x - 7.0, y - 7.0), (x - 6.0, y - 3.0), (x - 2.0, y + 2.0)]);
    }

    if o.mood == "cute" || o.mood == "happy" {
        dots(
            &mut p.s,
            hex(0xf48c96),
            &[(x + rz(-8.0), y + 3.0), (x + rz(-7.0), y + 3.0), (x + rz(6.0), y + 3.0), (x + rz(7.0), y + 3.0)],
        );
    }

    if o.whiskers {
        let pale = mix(k.belly[2], k.fur[3], 0.25);
        for d in [-1.0, 1.0] {
            let at = |n: f64| x + d * n - if d > 0.0 { 1.0 } else { 0.0 };
            line(&mut p.front, at(rz(9.0)), y + 4.0, at(rz(15.0)), y + 3.0, pale);
            line(&mut p.front, at(rz(9.0)), y + 6.0, at(rz(14.0)), y + 7.0, pale);
        }
    }
}

pub struct CatOpts<'a> {
    pub coat: &'a str,
    pub head_coat: Option<&'a str>,
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub girth: f64,
    pub lean: f64,
    pub still: bool,
    pub tail: bool,
    pub head: CatHeadOpts<'a>,
    pub behind: Option<Box<dyn FnOnce(&mut Layer, &mut Layer, f64, f64) + 'a>>,
    pub body: Option<Box<dyn FnOnce(&mut Layer, &mut Layer, f64, f64) + 'a>>,
    pub hat: Option<Box<dyn FnOnce(&mut Layer, &mut Layer, f64, f64) + 'a>>,
}

impl Default for CatOpts<'_> {
    fn default() -> Self {
        Self {
            coat: "orange",
            head_coat: None,
            x: 20.0,
            y: 0.0,
            size: 1.0,
            girth: 1.0,
            lean: 0.0,
            still: false,
            tail: true,
            head: CatHeadOpts::default(),
            behind: None,
            body: None,
            hat: None,
        }
    }
}

pub fn cat(p: &mut PixelCtx, f: u8, o: CatOpts<'_>) -> (f64, f64) {
    let k = coat(o.coat);
    let x = o.x;
    let dy = o.y;
    let z = o.size;
    let g = o.girth;
    let hy = js_round(39.0 + (18.0 - 39.0) * z) as f64 + dy + if f != 0 && !o.still { 1.0 } else { 0.0 };
    let hx = x + o.lean;
    let bx = |n: f64| if z == 1.0 && g == 1.0 { x + n } else { x + n * z * g };
    let by = |n: f64| if z == 1.0 { n + dy } else { 39.0 + dy + (n - 39.0) * z };
    let rx = |n: f64| n * z * g;
    let ry = |n: f64| n * z;
    let bib: Ramp = [k.fur[1], k.belly[0], k.belly[1], k.belly[2], hex(0xffffff)];

    if let Some(behind_fn) = o.behind {
        behind_fn(&mut p.s, &mut p.light, x, dy);
    }

    if o.tail {
        let flick = if f != 0 { 1.0 } else { 0.0 };
        let tail_sh = sh_l(
            3.4 * z,
            &[
                (bx(6.0), by(37.0)),
                (bx(12.0), by(37.0)),
                (bx(15.0), by(33.0)),
                (bx(15.0 + flick), by(28.0)),
                (bx(13.0 + flick * 2.0), by(25.0)),
            ],
        );
        solid(&mut p.s, &tail_sh, k.fur, SolidOpts::default().no_spec().depth(1));
        if let Some(st) = k.stripe {
            dots(
                &mut p.s,
                st,
                &[
                    (bx(14.0), by(33.0)),
                    (bx(15.0), by(32.0)),
                    (bx(15.0), by(29.0)),
                    (bx(16.0), by(29.0)),
                ],
            );
        }
    }

    for d in [-1.0, 1.0] {
        solid(
            &mut p.s,
            &sh_e(bx(d * 7.4), by(35.6), rx(4.2), ry(4.6)),
            k.fur,
            SolidOpts::default().no_spec().depth(1),
        );
    }
    solid(
        &mut p.s,
        &sh_p(&[
            (bx(-5.4), by(24.0)),
            (bx(5.4), by(24.0)),
            (bx(7.6), by(31.0)),
            (bx(6.0), by(39.0)),
            (bx(-6.0), by(39.0)),
            (bx(-7.6), by(31.0)),
        ]),
        k.fur,
        SolidOpts::default().no_spec().depth(2),
    );
    solid(
        &mut p.s,
        &sh_p(&[
            (bx(-4.6), by(24.0)),
            (bx(4.6), by(24.0)),
            (bx(3.8), by(30.0)),
            (bx(1.6), by(29.0)),
            (bx(0.0), by(33.0)),
            (bx(-1.6), by(29.0)),
            (bx(-3.8), by(30.0)),
        ]),
        bib,
        SolidOpts::default().no_edge().no_spec().depth(1),
    );
    line(&mut p.s, bx(-1.0), by(33.0), bx(-1.0), by(38.0), k.fur[0]);
    line(&mut p.s, bx(0.0), by(33.0), bx(0.0), by(38.0), k.fur[1]);

    let paw_ramp: Ramp = [k.fur[0], k.belly[0], k.belly[1], k.belly[2], hex(0xffffff)];
    for d in [-1.0, 1.0] {
        let px = bx(if d < 0.0 { -4.0 } else { 3.0 });
        let lx = bx(if d < 0.0 { -6.0 } else { 5.0 });
        line(&mut p.s, lx, by(31.0), lx, by(36.0), k.fur[1]);
        solid(
            &mut p.s,
            &sh_e(px + 0.5, by(38.2), rx(3.3), ry(2.1)),
            paw_ramp,
            SolidOpts::default().no_spec().depth(1),
        );
        dots(&mut p.s, k.belly[0], &[(px - 1.0, by(39.0)), (px + 1.0, by(39.0))]);
    }

    if let Some(body_fn) = o.body {
        body_fn(&mut p.s, &mut p.light, x, dy);
    }

    cat_head(p, hx, hy, o.head_coat.unwrap_or(o.coat), o.head);

    if let Some(hat_fn) = o.hat {
        hat_fn(&mut p.s, &mut p.light, hx, hy);
    }
    (hx, hy)
}

/// Small kitten for crowds and mirrors.
pub fn kitten(layer: &mut Layer, x: f64, y: f64, coat_name: &str, f: u8) {
    let ff = f as f64;
    let k = match coat_name {
        "cream" => ramp::CREAM,
        "gold" => ramp::GOLD,
        "iron" => ramp::IRON,
        _ => ramp::ORANGE,
    };
    solid(layer, &sh_c(x, y + 7.0 + ff, 4.0), k, SolidOpts::default().no_spec().depth(1));
    for d in [-1.0, 1.0] {
        solid(
            layer,
            &sh_p(&[(x + d, y - 3.0 + ff), (x + d * 5.6, y - 6.0 + ff), (x + d * 5.6, y + 1.0 + ff)]),
            k,
            SolidOpts::default().no_spec().depth(1),
        );
    }
    solid(layer, &sh_e(x, y + ff, 5.4, 4.4), k, SolidOpts::default().no_spec().depth(1));
    fill(layer, &sh_e(x, y + 2.4 + ff, 2.8, 1.8), k[4]);
    dots(
        layer,
        INK,
        &[
            (x - 3.0, y - 1.0 + ff),
            (x - 3.0, y + ff),
            (x + 2.0, y - 1.0 + ff),
            (x + 2.0, y + ff),
        ],
    );
    dots(layer, hex(0xf0647c), &[(x - 1.0, y + 1.0 + ff), (x, y + 1.0 + ff)]);
}

pub fn chef(p: &mut PixelCtx, f: u8, x: f64, mood: &str) {
    let ff = f as f64;
    cat(
        p,
        f,
        CatOpts {
            coat: "orange",
            x,
            y: 2.0,
            head: CatHeadOpts { mood, ..Default::default() },
            body: Some(Box::new(|s, _, cx, _| apron(s, cx, ramp::WHITE))),
            hat: Some(Box::new(|s, _, hx, hy| toque(s, hx, hy))),
            ..Default::default()
        },
    );
    slice(&mut p.s, x - 13.0, 31.0 - ff, 10.0, -0.5);
    solid(
        &mut p.s,
        &sh_e(x - 8.0, 36.0 - ff, 2.8, 2.2),
        ramp::ORANGE,
        SolidOpts::default().no_spec().depth(1),
    );
}

pub fn mirror(p: &mut PixelCtx, x: f64, f: u8) {
    solid(&mut p.s, &sh_e(x, 20.0, 8.6, 15.0), ramp::GOLD, SolidOpts::default());
    let glass = sh_e(x, 20.0, 6.4, 12.6);
    gradient(
        &mut p.s,
        &glass,
        &[hex(0xd8f4ff), hex(0x6c9cec), hex(0x3a48b0), hex(0x2c1c6c)],
        |px, py| (px - x + py - 8.0) / 26.0,
    );
    kitten(&mut p.s, x, 21.0, "gold", f);
    path(&mut p.s, hex(0xffffff), &[(x - 5.0, 15.0), (x - 2.0, 10.0)]);
    path(&mut p.s, hex(0xbfe0ff), &[(x - 4.0, 19.0), (x + 1.0, 11.0)]);
    solid(&mut p.s, &sh_c(x, 4.6, 2.2), ramp::ICE, SolidOpts::default().no_spec());
}

pub fn blob(layer: &mut Layer, f: u8, rmp: Ramp, pts: &[(f64, f64)]) {
    let ff = f as f64;
    let shifted: Vec<(f64, f64)> = pts
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| (x, y + if i % 3 == 0 { ff } else { 0.0 }))
        .collect();
    solid(layer, &sh_p(&shifted), rmp, SolidOpts::default().depth(3).no_spec());
}

pub fn tentacle(layer: &mut Layer, rmp: Ramp, pts: &[(f64, f64)]) {
    solid(layer, &sh_l(4.2, pts), rmp, SolidOpts::default().no_spec().depth(1));
}

// --- Other creatures --------------------------------------------------------

pub struct RodentOpts<'a> {
    pub fur: Ramp,
    pub belly: Option<Ramp>,
    pub paws: Ramp,
    pub nose: Ramp,
    pub mask: Option<Ramp>,
    pub floppy: Option<Ramp>,
    pub wag: Option<Ramp>,
    pub bushy: bool,
    pub stripe: bool,
    pub fangs: bool,
    pub tongue: bool,
    pub eyes: Color,
    pub look: &'a str,
    pub behind: Option<Box<dyn FnOnce(&mut Layer, &mut Layer, f64, f64) + 'a>>,
    pub hat: Option<Box<dyn FnOnce(&mut Layer, &mut Layer, f64, f64) + 'a>>,
    pub front: Option<Box<dyn FnOnce(&mut Layer, &mut Layer, f64, f64) + 'a>>,
}

impl Default for RodentOpts<'_> {
    fn default() -> Self {
        Self {
            fur: ramp::RAT,
            belly: None,
            paws: ramp::PINK,
            nose: ramp::PINK,
            mask: None,
            floppy: None,
            wag: None,
            bushy: false,
            stripe: false,
            fangs: false,
            tongue: false,
            eyes: hex(0xff4a3c),
            look: "glow",
            behind: None,
            hat: None,
            front: None,
        }
    }
}

pub fn rodent(p: &mut PixelCtx, f: u8, o: RodentOpts<'_>) {
    let fur = o.fur;
    let ff = f as f64;
    let x = 20.0;
    let y = 17.0 + if f != 0 { 1.0 } else { 0.0 };

    if let Some(behind_fn) = o.behind {
        behind_fn(&mut p.s, &mut p.light, x, 0.0);
    }

    if o.bushy {
        solid(
            &mut p.s,
            &sh_l(9.0, &[(26.0, 36.0), (32.0, 33.0), (34.0, 24.0), (31.0, 15.0 + ff), (26.0, 12.0 + ff)]),
            fur,
            SolidOpts::default().no_spec().depth(2),
        );
        solid(
            &mut p.s,
            &sh_l(3.0, &[(28.0, 34.0), (32.0, 30.0), (32.0, 20.0), (28.0, 15.0 + ff)]),
            ramp::WHITE,
            SolidOpts::default().no_edge().no_spec(),
        );
    } else if let Some(wag_rmp) = o.wag {
        solid(
            &mut p.s,
            &sh_l(4.0, &[(26.0, 35.0), (32.0, 32.0), (33.0 + ff * 2.0, 25.0)]),
            wag_rmp,
            SolidOpts::default().no_spec().depth(1),
        );
    } else {
        solid(
            &mut p.s,
            &sh_l(2.2, &[(26.0, 37.0), (32.0, 37.0), (35.0, 33.0), (33.0, 29.0 + ff), (35.0, 26.0 + ff)]),
            ramp::PINK,
            SolidOpts::default().no_spec().depth(1),
        );
    }

    solid(&mut p.s, &sh_e(x, 32.0, 9.0, 8.0), fur, SolidOpts::default().depth(2).no_spec());
    let belly = o.belly.unwrap_or([fur[1], fur[2], fur[3], fur[4], fur[4]]);
    solid(&mut p.s, &sh_e(x, 33.4, 5.0, 5.6), belly, SolidOpts::default().no_edge().no_spec());
    for d in [-1.0, 1.0] {
        solid(&mut p.s, &sh_e(x + d * 5.4, 38.6, 3.4, 1.6), o.paws, SolidOpts::default().no_spec().depth(1));
    }

    for d in [-1.0, 1.0] {
        if let Some(fl) = o.floppy {
            solid(
                &mut p.s,
                &sh_p(&[
                    (x + d * 5.0, y - 7.0),
                    (x + d * 12.0, y - 7.0),
                    (x + d * 14.0, y + 4.0),
                    (x + d * 10.0, y + 7.0),
                    (x + d * 8.0, y - 2.0),
                ]),
                fl,
                SolidOpts::default().no_spec(),
            );
        } else {
            solid(&mut p.s, &sh_e(x + d * 9.4, y - 7.0, 5.0, 5.2), fur, SolidOpts::default().no_spec());
            solid(
                &mut p.s,
                &sh_e(x + d * 9.4, y - 6.8, 2.8, 3.0),
                ramp::PINK,
                SolidOpts::default().no_edge().no_spec().depth(1),
            );
        }
    }

    solid(
        &mut p.s,
        &sh_u(vec![
            sh_e(x, y - 1.0, 9.4, 8.0),
            sh_p(&[(x - 8.6, y), (x + 8.6, y), (x + 3.0, y + 10.0), (x - 3.0, y + 10.0)]),
        ]),
        fur,
        SolidOpts::default().depth(2),
    );
    if let Some(msk) = o.mask {
        solid(
            &mut p.s,
            &sh_p(&[
                (x - 6.0, y - 6.0),
                (x, y - 2.0),
                (x + 6.0, y - 6.0),
                (x + 7.0, y + 3.0),
                (x + 3.0, y + 9.0),
                (x - 3.0, y + 9.0),
                (x - 7.0, y + 3.0),
            ]),
            msk,
            SolidOpts::default().no_edge().no_spec(),
        );
    }
    if o.stripe {
        fill(
            &mut p.s,
            &sh_p(&[(x - 2.0, y - 9.0), (x + 2.0, y - 9.0), (x + 1.0, y + 6.0), (x - 1.0, y + 6.0)]),
            ramp::WHITE[3],
        );
    }

    eyes(&mut p.light, &mut p.s, x, y - 4.0, o.eyes, o.look, 1);
    solid(&mut p.s, &sh_e(x, y + 8.6, 2.6, 1.9), o.nose, SolidOpts::default().no_spec().depth(1));
    p.s.set(x - 1.0, y + 8.0, hex(0xffffff));

    if o.fangs {
        dots(
            &mut p.s,
            hex(0xfffaf0),
            &[
                (x - 3.0, y + 11.0),
                (x - 3.0, y + 12.0),
                (x - 2.0, y + 11.0),
                (x + 1.0, y + 11.0),
                (x + 2.0, y + 11.0),
                (x + 2.0, y + 12.0),
            ],
        );
    } else if o.tongue {
        fill(&mut p.s, &sh_r(x - 2.0, y + 11.0, 4.0, 4.0), ramp::PINK[2]);
    } else {
        fill(&mut p.s, &sh_r(x - 2.0, y + 11.0, 4.0, 3.0), hex(0xfff2c8));
        line(&mut p.s, x, y + 11.0, x, y + 13.0, hex(0xb89860));
    }

    if o.wag.is_none() {
        for d in [-1.0, 1.0] {
            let at = |n: f64| x + d * n - if d > 0.0 { 1.0 } else { 0.0 };
            line(&mut p.front, at(5.0), y + 7.0, at(13.0), y + 5.0, hex(0xd8d0dc));
            line(&mut p.front, at(5.0), y + 9.0, at(12.0), y + 10.0, hex(0xd8d0dc));
        }
    }

    if let Some(hat_fn) = o.hat {
        hat_fn(&mut p.s, &mut p.light, x, y);
    }
    for d in [-1.0, 1.0] {
        solid(&mut p.s, &sh_e(x + d * 5.0, 31.0, 2.4, 2.8), o.paws, SolidOpts::default().no_spec().depth(1));
    }
    if let Some(front_fn) = o.front {
        front_fn(&mut p.s, &mut p.light, x, y);
    }
}

pub struct BirdOpts {
    pub body: Ramp,
    pub belly: Ramp,
    pub head: Ramp,
    pub wing: Ramp,
    pub neck: Option<Color>,
    pub eyes: Color,
}

pub fn bird(p: &mut PixelCtx, f: u8, o: BirdOpts) {
    let x = 20.0;
    let hy = 13.0 + if f != 0 { 1.0 } else { 0.0 };
    feather_wings(&mut p.s, x, 25.0, o.wing, 17.0, f);
    for d in [-1.0, 1.0] {
        line(&mut p.s, x + d * 3.0, 34.0, x + d * 3.0, 38.0, ramp::GOLD[2]);
        path(&mut p.s, ramp::GOLD[2], &[(x + d, 39.0), (x + d * 3.0, 38.0), (x + d * 6.0, 39.0)]);
    }
    solid(&mut p.s, &sh_e(x, 27.0, 8.0, 8.4), o.body, SolidOpts::default().depth(2));
    solid(&mut p.s, &sh_e(x, 29.4, 4.6, 5.4), o.belly, SolidOpts::default().no_edge().no_spec());
    solid(&mut p.s, &sh_e(x, hy, 7.4, 7.0), o.head, SolidOpts::default().depth(2));
    if let Some(nc) = o.neck {
        path(&mut p.s, nc, &[(x - 5.0, hy + 7.0), (x, hy + 9.0), (x + 4.0, hy + 7.0)]);
    }
    eyes(&mut p.light, &mut p.s, x, hy - 3.0, o.eyes, "fierce", 0);
    solid(
        &mut p.s,
        &sh_p(&[(x - 3.6, hy + 1.0), (x + 3.6, hy + 1.0), (x + 0.6, hy + 9.0), (x - 0.6, hy + 9.0)]),
        ramp::GOLD,
        SolidOpts::default().no_spec().depth(1),
    );
    line(&mut p.s, x - 2.0, hy + 4.0, x + 1.0, hy + 4.0, ramp::GOLD[0]);
}

pub struct DragonOpts {
    pub scales: Ramp,
    pub belly: Ramp,
    pub horn: Ramp,
    pub wings: Option<Ramp>,
    pub eyes: Color,
    pub cracks: Option<Color>,
}

pub fn dragon(p: &mut PixelCtx, f: u8, o: DragonOpts) {
    let scale = o.scales;
    let x = 20.0;
    let y = 17.0 + if f != 0 { 1.0 } else { 0.0 };
    if let Some(w) = o.wings {
        bat_wings(&mut p.s, x, 24.0, w, 19.0, f as f64);
    }
    solid(
        &mut p.s,
        &sh_p(&[
            (x - 6.0, y + 6.0),
            (x + 6.0, y + 6.0),
            (x + 10.0, 33.0),
            (x + 10.0, 40.0),
            (x - 10.0, 40.0),
            (x - 10.0, 33.0),
        ]),
        scale,
        SolidOpts::default().depth(2).no_spec(),
    );
    for i in 0..4 {
        let fi = i as f64;
        fill(&mut p.s, &sh_r(x - 4.0, 28.0 + fi * 3.0, 8.0, 2.0), o.belly[2]);
        line(&mut p.s, x - 4.0, 30.0 + fi * 3.0, x + 3.0, 30.0 + fi * 3.0, o.belly[1]);
    }
    for d in [-1.0, 1.0] {
        solid(
            &mut p.s,
            &sh_p(&[
                (x + d * 4.0, y - 7.0),
                (x + d * 9.0, y - 15.0),
                (x + d * 16.0, y - 16.0),
                (x + d * 11.0, y - 12.0),
                (x + d * 10.0, y - 4.0),
            ]),
            o.horn,
            SolidOpts::default().no_spec().depth(1),
        );
        solid(
            &mut p.s,
            &sh_p(&[
                (x + d * 8.0, y - 3.0),
                (x + d * 17.0, y - 6.0),
                (x + d * 13.0, y - 1.0),
                (x + d * 17.0, y + 3.0),
                (x + d * 8.0, y + 4.0),
            ]),
            scale,
            SolidOpts::default().no_spec().depth(1),
        );
    }
    solid(
        &mut p.s,
        &sh_u(vec![
            sh_e(x, y - 2.0, 10.0, 8.6),
            sh_p(&[
                (x - 7.0, y + 2.0),
                (x + 7.0, y + 2.0),
                (x + 8.0, y + 9.0),
                (x + 4.0, y + 13.0),
                (x - 4.0, y + 13.0),
                (x - 8.0, y + 9.0),
            ]),
        ]),
        scale,
        SolidOpts::default().depth(2),
    );
    solid(
        &mut p.s,
        &sh_p(&[(x - 1.6, y - 9.0), (x, y - 15.0), (x + 1.6, y - 9.0)]),
        o.horn,
        SolidOpts::default().no_spec().depth(1),
    );
    eyes(&mut p.light, &mut p.s, x, y - 4.0, o.eyes, "glow", 1);
    line(&mut p.s, x - 9.0, y - 7.0, x - 3.0, y - 4.0, scale[0]);
    line(&mut p.s, x + 8.0, y - 7.0, x + 2.0, y - 4.0, scale[0]);
    dots(&mut p.s, INK, &[(x - 3.0, y + 4.0), (x - 3.0, y + 5.0), (x + 2.0, y + 4.0), (x + 2.0, y + 5.0)]);
    fill(&mut p.s, &sh_r(x - 6.0, y + 8.0, 12.0, 4.0), hex(0x32040a));
    fill(&mut p.s, &sh_e(x, y + 11.0, 3.4, 1.6), hex(0xf06a14));
    let mut i = -6;
    while i < 6 {
        let fi = i as f64;
        dots(&mut p.s, hex(0xfffaf0), &[(x + fi, y + 8.0), (x + fi + 1.0, y + 8.0), (x + fi, y + 9.0)]);
        i += 3;
    }
    dots(&mut p.s, hex(0xfffaf0), &[(x - 5.0, y + 11.0), (x - 2.0, y + 11.0), (x + 1.0, y + 11.0), (x + 4.0, y + 11.0)]);
    if let Some(cr) = o.cracks {
        path(&mut p.s, cr, &[(x - 8.0, y - 6.0), (x - 6.0, y - 4.0), (x - 7.0, y + 1.0)]);
        path(&mut p.s, cr, &[(x + 7.0, y - 7.0), (x + 5.0, y - 4.0), (x + 8.0, y + 1.0)]);
        path(&mut p.s, cr, &[(x - 7.0, 31.0), (x - 8.0, 34.0), (x - 6.0, 37.0)]);
        path(&mut p.s, cr, &[(x + 6.0, 30.0), (x + 8.0, 35.0)]);
        bloom(&mut p.light, x - 7.0, y - 3.0, 3.0, cr);
        bloom(&mut p.light, x + 7.0, 33.0, 3.0, cr);
    }
}

pub fn face(p: &mut PixelCtx, x: f64, y: f64, color: Color, gap: i32, wide: i32) {
    eyes(&mut p.light, &mut p.s, x, y, color, "glow", gap);
    let fg = gap as f64;
    let fw = wide as f64;
    line(&mut p.s, x - fg - 6.0, y - 3.0, x - fg - 1.0, y, INK);
    line(&mut p.s, x + fg + 5.0, y - 3.0, x + fg, y, INK);
    fill(
        &mut p.s,
        &sh_p(&[(x - fw, y + 7.0), (x + fw, y + 7.0), (x + fw - 2.0, y + 12.0), (x - fw + 2.0, y + 12.0)]),
        hex(0x38060a),
    );
    let mut i = -wide + 1;
    while i < wide - 1 {
        let fi = i as f64;
        dots(&mut p.s, hex(0xfff6e4), &[(x + fi, y + 7.0), (x + fi + 1.0, y + 7.0), (x + fi, y + 8.0)]);
        i += 3;
    }
    dots(&mut p.s, hex(0xfff6e4), &[(x - 2.0, y + 11.0), (x + 1.0, y + 11.0)]);
    dots(&mut p.s, hex(0xe8506a), &[(x - 1.0, y + 10.0), (x, y + 10.0)]);
}

// --- Scenery ----------------------------------------------------------------

fn bricks(layer: &mut Layer, rand: &mut Seeded, cols: [Color; 4], bw: i32, bh: i32, until: i32) {
    let [mortar, dark, base, lite] = cols;
    fill(layer, &sh_r(0.0, 0.0, N as f64, until as f64), mortar);
    let mut row = 0;
    while row * bh < until {
        let max_i = (N as f64 / bw as f64) + 1.0;
        let mut i = -1;
        while (i as f64) < max_i {
            let x = i * bw + if row % 2 != 0 { bw / 2 } else { 0 };
            let y = row * bh;
            let body = if rand.next_f64() > 0.62 { dark } else { base };
            fill(layer, &sh_r(x as f64, y as f64, (bw - 1) as f64, (bh - 1) as f64), body);
            line(layer, x as f64, y as f64, (x + bw - 3) as f64, y as f64, if body == base { lite } else { base });
            if rand.next_f64() > 0.8 {
                let dx = 2 + (rand.next_f64() * ((bw - 4) as f64)).floor() as i32;
                layer.set_i(x + dx, y + 2, mortar);
            }
            i += 1;
        }
        row += 1;
    }
}

fn hills(layer: &mut Layer, rand: &mut Seeded, base: f64, amp: f64, color: Color, lite: Option<Color>, step: i32) {
    let mut pts = vec![(-1.0, (N + 1) as f64), (-1.0, base)];
    let mut x = 0;
    while x <= N as i32 + step {
        pts.push((x as f64, base - js_round(rand.next_f64() * amp) as f64));
        x += step;
    }
    pts.push(((N + 1) as f64, (N + 1) as f64));
    let s = sh_p(&pts);
    fill(layer, &s, color);
    if let Some(lc) = lite {
        each(layer, &s, |l, px, py| {
            if !s.has(px as f64 + 0.5, py as f64 - 0.5) {
                l.set_i(px, py, lc);
            }
        });
    }
}

pub fn draw_scene(scene: &str, p: &mut PixelCtx, rand: &mut Seeded, f: u8) {
    let ff = f as f64;
    match scene {
        "marinara" => {
            bricks(&mut p.bg, rand, [hex(0x220707), hex(0x4c110c), hex(0x6e1d12), hex(0x8e2c18)], 9, 5, N as i32);
            fill(&mut p.bg, &arch(3.0, 3.0, 34.0, 40.0), hex(0xa45a32));
            fill(&mut p.bg, &arch(4.0, 4.0, 32.0, 40.0), hex(0x6c3018));
            for a in 0..=8 {
                let ang = (a as f64) / 8.0 * PI;
                line(
                    &mut p.bg,
                    20.0 - ang.cos() * 16.0,
                    20.0 - ang.sin() * 16.0,
                    20.0 - ang.cos() * 18.0,
                    20.0 - ang.sin() * 18.0,
                    hex(0x3a1208),
                );
            }
            gradient(
                &mut p.bg,
                &arch(6.0, 6.0, 28.0, 36.0),
                &[hex(0xfcb43a), hex(0xe0601a), hex(0x8c200c), hex(0x44090a), hex(0x1e0406)],
                |x, y| (x - 20.0).hypot((y - 36.0) * 1.05) / 30.0,
            );
            for i in 0..6 {
                let fh = 7.0 + js_round(rand.next_f64() * 8.0) as f64;
                flame(Some(&mut p.light), &mut p.bg, 8.0 + i as f64 * 5.0, 36.0, 5.0, fh, (f + i as u8) % 2, 0.0);
            }
            fill(&mut p.bg, &sh_r(0.0, 35.0, N as f64, 5.0), hex(0x2c0c08));
            let mut x = 0;
            while x < N as i32 {
                let ox = (rand.next_f64() * 2.0).floor() as i32;
                let c = if rand.next_f64() > 0.5 { hex(0xff8a1e) } else { hex(0xa82c0c) };
                p.bg.set_i(x + ox, 36, c);
                x += 2;
            }
            motes(&mut p.light, &mut p.bg, rand, 9, &[hex(0xffd45a), hex(0xff7a1e)], [8.0, 10.0, 32.0, 30.0], f);
        }
        "mozzarella" => {
            sky(&mut p.bg, 0.0, 27.0, &[hex(0x7a4616), hex(0xa86a22), hex(0xd49638), hex(0xe8b450)]);
            fill(&mut p.bg, &arch(8.0, 2.0, 24.0, 28.0), hex(0x6c3c12));
            gradient(
                &mut p.bg,
                &arch(9.0, 3.0, 22.0, 27.0),
                &[hex(0xfffbe0), hex(0xffeaa0), hex(0xf8c860), hex(0xdc9838)],
                |x, y| (x - 20.0).hypot(y - 12.0) / 20.0,
            );
            line(&mut p.bg, 20.0, 3.0, 20.0, 28.0, hex(0x8c5218));
            line(&mut p.bg, 9.0, 15.0, 30.0, 15.0, hex(0x8c5218));
            rays(&mut p.bg, 20.0, 8.0, 11.0, hex(0xfff0b4), 0.22, ff * 0.08);
            fill(&mut p.bg, &sh_r(0.0, 28.0, N as f64, 1.0), hex(0x4a2408));
            let ys = [0.0, 2.0, 6.0];
            let hs = [2.0, 4.0, 5.0];
            for row in 0..3 {
                let y = 29.0 + ys[row];
                let h = hs[row];
                let w = 5.0 + row as f64 * 2.0;
                for i in -6..7 {
                    let fi = i as f64;
                    let col = if ((i + row as i32) & 1) != 0 { hex(0x8c2218) } else { hex(0xe4c896) };
                    fill(
                        &mut p.bg,
                        &sh_p(&[
                            (20.0 + fi * w, y),
                            (20.0 + (fi + 1.0) * w, y),
                            (20.0 + (fi + 1.0) * (w + 2.0), y + h),
                            (20.0 + fi * (w + 2.0), y + h),
                        ]),
                        col,
                    );
                }
            }
            motes(&mut p.light, &mut p.bg, rand, 7, &[hex(0xfffbe0), hex(0xffe27a)], [3.0, 3.0, 37.0, 26.0], f);
        }
        "basil" => {
            sky(&mut p.bg, 0.0, 30.0, &[hex(0x08152c), hex(0x0c2c40), hex(0x12504c), hex(0x227654)]);
            glow(Some(&mut p.light), &mut p.bg, 29.0, 10.0, 10.0, hex(0xc8ffe0), 0.5);
            solid(
                &mut p.bg,
                &sh_c(29.0, 10.0, 5.0),
                [hex(0xa8d8c0), hex(0xb8e0c8), hex(0xe4fbe8), hex(0xffffff), hex(0xffffff)],
                SolidOpts::default().no_edge().no_spec(),
            );
            dots(&mut p.bg, hex(0xb8dcc4), &[(30.0, 9.0), (31.0, 11.0), (28.0, 12.0)]);
            for _ in 0..12 {
                let sx = (rand.next_f64() * 26.0).floor() as i32;
                let sy = (rand.next_f64() * 16.0).floor() as i32;
                p.bg.set_i(sx, sy, hex(0xd8ffe8));
            }
            hills(&mut p.bg, rand, 29.0, 9.0, hex(0x135238), Some(hex(0x2a7a4c)), 8);
            hills(&mut p.bg, rand, 35.0, 6.0, hex(0x0b3424), Some(hex(0x1c5c34)), 6);
            let lrmp = [hex(0x041c10), hex(0x0c3c1e), hex(0x18602c), hex(0x2c8a3a), hex(0x60b84c)];
            for i in 0..16 {
                let left = i % 2 == 0;
                let ly = js_round(rand.next_f64() * 38.0) as f64;
                let llen = 6.0 + rand.next_f64() * 5.0;
                let lang = (if left { 0.0 } else { PI }) + (rand.next_f64() - 0.5) * 1.8;
                leaf(&mut p.bg, if left { -1.0 } else { 41.0 }, ly, llen, lang, lrmp);
            }
            motes(&mut p.light, &mut p.bg, rand, 8, &[hex(0xe4ff7a), hex(0xfff48a)], [4.0, 6.0, 36.0, 34.0], f);
        }
        "truffle" => {
            bricks(&mut p.bg, rand, [hex(0x0e0618), hex(0x1e0e34), hex(0x301850), hex(0x462470)], 11, 6, N as i32);
            fill(&mut p.bg, &arch(5.0, 4.0, 30.0, 38.0), hex(0x5c3c88));
            gradient(
                &mut p.bg,
                &arch(7.0, 6.0, 26.0, 36.0),
                &[hex(0x9c5ae0), hex(0x6a30a8), hex(0x431c70), hex(0x240c40), hex(0x12051f)],
                |x, y| (x - 20.0).hypot(y - 19.0) / 21.0,
            );
            hills(&mut p.bg, rand, 36.0, 3.0, hex(0x160a26), Some(hex(0x34185c)), 5);
            for (x, y, r) in [(4.0, 36.0, 3.4), (9.0, 38.0, 2.2), (35.0, 35.0, 4.0), (30.0, 39.0, 2.0)] {
                fill(&mut p.bg, &sh_r(x - 1.0, y - 1.0, 2.0, 4.0), hex(0xcdb4e8));
                solid(
                    &mut p.bg,
                    &sh_cut(sh_e(x, y - 1.0, r + 0.6, r), sh_r(x - r - 2.0, y - 1.0, r * 2.0 + 4.0, r + 1.0)),
                    ramp::MAGIC,
                    SolidOpts::default().no_spec().depth(1),
                );
                p.bg.set(x - 1.0, y - 3.0, hex(0xffe4ff));
                bloom(&mut p.light, x, y - 2.0, r, hex(0xb45aff));
            }
            motes(&mut p.light, &mut p.bg, rand, 11, &[hex(0xe09aff), hex(0xff9ae8)], [5.0, 6.0, 35.0, 32.0], f);
        }
        "oven" => {
            sky(&mut p.bg, 0.0, 32.0, &[hex(0x060b2a), hex(0x0c1e50), hex(0x16447e), hex(0x2c76ae), hex(0x6cbcdc)]);
            for i in 0..3 {
                let col = if i % 2 != 0 { hex(0xb48cff) } else { hex(0x5cffc8) };
                for x in 0..N as i32 {
                    let y = js_round(5.0 + i as f64 * 5.0 + ((x + i * 9) as f64 / 6.0).sin() * 3.0);
                    if bayer(x, y) < 0.55 {
                        p.bg.blend(x as f64, y as f64, col, 0.45);
                    }
                    if bayer(x, y) < 0.3 {
                        p.bg.blend(x as f64, (y + 1) as f64, col, 0.3);
                    }
                }
            }
            for i in 0..22 {
                let sx = (rand.next_f64() * N as f64).floor() as i32;
                let sy = (rand.next_f64() * 18.0).floor() as i32;
                let c = if (i + f as usize) % 4 != 0 { hex(0xbcdcff) } else { hex(0xffffff) };
                p.bg.set_i(sx, sy, c);
            }
            hills(&mut p.bg, rand, 30.0, 14.0, hex(0x24588e), Some(hex(0xa8e0f8)), 9);
            hills(&mut p.bg, rand, 35.0, 8.0, hex(0x5ca4ce), Some(hex(0xe4fbff)), 7);
            hills(&mut p.bg, rand, 39.0, 3.0, hex(0xbce4f4), Some(hex(0xffffff)), 5);
            for (x, h, a) in [(3.0, 11.0, -0.3), (7.0, 7.0, 0.2), (36.0, 13.0, 0.28), (32.0, 6.0, -0.15)] {
                crystal(&mut p.bg, x, 40.0, 5.0, h, a, ramp::ICE);
            }
            motes(&mut p.light, &mut p.bg, rand, 8, &[hex(0xffffff), hex(0xc4f0ff)], [2.0, 2.0, 38.0, 38.0], f);
        }
        "iron" => {
            bricks(&mut p.bg, rand, [hex(0x0c0e12), hex(0x1c2029), hex(0x2a303c), hex(0x404a5a)], 14, 8, N as i32);
            gradient(
                &mut p.bg,
                &sh_r(0.0, 22.0, N as f64, 18.0),
                &[hex(0x2a2832), hex(0x4c2420), hex(0x8c3414), hex(0xd4621a)],
                |x, y| (y - 22.0) / 18.0 - (x - 20.0).abs() / 55.0,
            );
            for x in [3.0, 36.0] {
                for i in 0..6 {
                    let fi = i as f64;
                    let odd = i % 2 != 0;
                    fill(
                        &mut p.bg,
                        &sh_cut(
                            sh_e(x + 0.5, 2.0 + fi * 4.0, if odd { 1.2 } else { 2.2 }, 2.8),
                            sh_e(x + 0.5, 2.0 + fi * 4.0, if odd { 0.1 } else { 0.9 }, 1.4),
                        ),
                        hex(0x0a0b10),
                    );
                    p.bg.set(x - if odd { 0.0 } else { 1.0 }, 1.0 + fi * 4.0, hex(0x5c6678));
                }
            }
            for (x, y) in [(9, 3), (30, 3), (9, 18), (30, 18)] {
                p.bg.set_i(x, y, hex(0x8a94a8));
                p.bg.set_i(x + 1, y + 1, hex(0x0a0b10));
            }
            for i in 0..7 {
                let fh = 4.0 + js_round(rand.next_f64() * 5.0) as f64;
                flame(Some(&mut p.light), &mut p.bg, 3.0 + i as f64 * 6.0, 40.0, 5.0, fh, (f + i as u8) % 2, 0.0);
            }
            motes(&mut p.light, &mut p.bg, rand, 8, &[hex(0xffd45a), hex(0xff8a1e)], [3.0, 12.0, 37.0, 34.0], f);
        }
        "sewer" => {
            bricks(&mut p.bg, rand, [hex(0x0a120c), hex(0x17261a), hex(0x243a26), hex(0x385638)], 9, 5, N as i32);
            fill(&mut p.bg, &arch(6.0, 4.0, 28.0, 30.0), hex(0x4c6a44));
            gradient(
                &mut p.bg,
                &arch(8.0, 6.0, 24.0, 28.0),
                &[hex(0x8cc04a), hex(0x3c6c28), hex(0x183416), hex(0x08160a)],
                |x, y| (x - 20.0).hypot(y - 18.0) / 17.0,
            );
            for x in [14.0, 20.0, 26.0] {
                line(&mut p.bg, x, 7.0, x, 32.0, hex(0x0c180c));
            }
            sky(&mut p.bg, 33.0, 40.0, &[hex(0x4a7a2c), hex(0x2c5420), hex(0x163010)]);
            for _ in 0..9 {
                let x = (rand.next_f64() * 34.0).floor();
                let y = 34.0 + (rand.next_f64() * 6.0).floor();
                line(&mut p.bg, x + ff, y, x + 3.0 + ff, y, hex(0x9cd45a));
            }
            for (x, y) in [(3.0, 12.0), (35.0, 20.0)] {
                line(&mut p.bg, x, y, x, y + 7.0, hex(0x74c43c));
                p.bg.set(x, y + 9.0 + ff, hex(0xb4ff6a));
            }
            motes(&mut p.light, &mut p.bg, rand, 6, &[hex(0xc8ff5a)], [4.0, 6.0, 36.0, 30.0], f);
        }
        "crypt" => {
            bricks(&mut p.bg, rand, [hex(0x0e0810), hex(0x201424), hex(0x331e36), hex(0x4a2e4c)], 10, 6, N as i32);
            for (x, w) in [(2.0, 9.0), (29.0, 9.0)] {
                fill(&mut p.bg, &arch(x, 5.0, w, 22.0), hex(0x5c3c64));
                gradient(
                    &mut p.bg,
                    &arch(x + 1.0, 6.0, w - 2.0, 20.0),
                    &[hex(0xff8aa0), hex(0xa8346c), hex(0x481646)],
                    |_px, py| (py - 6.0) / 20.0,
                );
                line(&mut p.bg, x + 4.0, 7.0, x + 4.0, 25.0, hex(0x22102a));
                line(&mut p.bg, x + 1.0, 15.0, x + w - 2.0, 15.0, hex(0x22102a));
                bloom(&mut p.light, x + 4.5, 14.0, 3.0, hex(0xa8345c));
            }
            glow(Some(&mut p.light), &mut p.bg, 20.0, 12.0, 12.0, hex(0xb43c6c), 0.45);
            fill(&mut p.bg, &sh_r(0.0, 33.0, N as f64, 7.0), hex(0x150a18));
            line(&mut p.bg, 0.0, 33.0, 39.0, 33.0, hex(0x4c2c50));
            for x in [6.0, 33.0] {
                fill(&mut p.bg, &sh_r(x, 28.0, 2.0, 6.0), hex(0xe4d4b8));
                flame(Some(&mut p.light), &mut p.bg, x + 1.0, 28.0, 3.0, 5.0, f, 0.0);
            }
            motes(&mut p.light, &mut p.bg, rand, 6, &[hex(0xff9ab4), hex(0xd4a0ff)], [4.0, 4.0, 36.0, 30.0], f);
        }
        "sky" => {
            sky(
                &mut p.bg,
                0.0,
                N as f64,
                &[hex(0x1c4c9c), hex(0x3478c8), hex(0x62a8e4), hex(0xa4d4f0), hex(0xffe4b4), hex(0xffbc80)],
            );
            glow(Some(&mut p.light), &mut p.bg, 32.0, 31.0, 11.0, hex(0xfff4c0), 0.8);
            let cloud_rmp = [hex(0xa8c8e8), hex(0xbcd8f0), hex(0xe8f4fc), hex(0xffffff), hex(0xffffff)];
            for (x, y, w) in [(7.0, 8.0, 7.0), (31.0, 15.0, 6.0), (12.0, 32.0, 9.0), (34.0, 4.0, 4.0)] {
                let c = sh_u(vec![
                    sh_e(x + ff, y, w, 2.4),
                    sh_e(x - 2.0 + ff, y - 2.0, w * 0.5, 2.4),
                    sh_e(x + 3.0 + ff, y - 1.0, w * 0.45, 2.2),
                ]);
                solid(&mut p.bg, &c, cloud_rmp, SolidOpts::default().no_edge().no_spec().depth(1));
            }
            hills(&mut p.bg, rand, 39.0, 4.0, hex(0x8c5c6c), Some(hex(0xc88478)), 8);
        }
        "sea" => {
            sky(&mut p.bg, 0.0, 18.0, &[hex(0x38206c), hex(0x8c3c80), hex(0xe4706c), hex(0xffb45c)]);
            solid(
                &mut p.bg,
                &sh_cut(sh_c(10.0, 18.0, 7.0), sh_r(0.0, 18.0, N as f64, 10.0)),
                [hex(0xffb44c), hex(0xffc858), hex(0xffe488), hex(0xfff6c0), hex(0xffffff)],
                SolidOpts::default().no_edge().no_spec(),
            );
            bloom(&mut p.light, 10.0, 15.0, 5.0, hex(0xffb04a));
            sky(&mut p.bg, 18.0, N as f64, &[hex(0x1c7c9c), hex(0x125c86), hex(0x0c3c68), hex(0x08244c)]);
            for i in 0..26 {
                let x = (rand.next_f64() * 38.0).floor();
                let y = 19.0 + (rand.next_f64() * 20.0).floor();
                let w = 1.0 + ((y - 18.0) / 6.0).floor();
                let dx = if i % 2 != 0 { ff } else { -ff };
                line(&mut p.bg, x + dx, y, x + w + dx, y, if y < 24.0 { hex(0xffc890) } else { hex(0x6cd0dc) });
            }
        }
        "jungle" => {
            sky(&mut p.bg, 0.0, 30.0, &[hex(0x2c5c3c), hex(0x689c4c), hex(0xc4c460), hex(0xf4d878)]);
            solid(
                &mut p.bg,
                &sh_p(&[(16.0, 28.0), (27.0, 11.0), (31.0, 11.0), (42.0, 28.0)]),
                [hex(0x3c4c34), hex(0x4c5c3c), hex(0x687448), hex(0x8c9458), hex(0x8c9458)],
                SolidOpts::default().no_edge().no_spec(),
            );
            flame(Some(&mut p.light), &mut p.bg, 29.0, 12.0, 4.0, 6.0, f, 0.0);
            hills(&mut p.bg, rand, 31.0, 8.0, hex(0x28603c), Some(hex(0x4c9048)), 6);
            hills(&mut p.bg, rand, 37.0, 6.0, hex(0x12402a), Some(hex(0x287040)), 5);
            let lrmp = [hex(0x04200e), hex(0x0e421c), hex(0x1c6c28), hex(0x3c9c34), hex(0x80cc48)];
            for i in 0..14 {
                let left = i % 2 == 0;
                let ly = js_round(rand.next_f64() * 14.0) as f64 + if i > 8 { 26.0 } else { -2.0 };
                let llen = 8.0 + rand.next_f64() * 6.0;
                let lang = (if left { 0.3 } else { PI - 0.3 }) + (rand.next_f64() - 0.5);
                leaf(&mut p.bg, if left { -2.0 } else { 42.0 }, ly, llen, lang, lrmp);
            }
            motes(&mut p.light, &mut p.bg, rand, 5, &[hex(0xfff4a0)], [8.0, 6.0, 32.0, 28.0], f);
        }
        "kitchen" => {
            fill(&mut p.bg, &sh_r(0.0, 0.0, N as f64, N as f64), hex(0x5c7478));
            let mut y = 0;
            while y < 30 {
                let mut x = 0;
                while x < N as i32 {
                    let c = if rand.next_f64() > 0.8 { hex(0x3c7c8c) } else { hex(0xa8bcb4) };
                    fill(&mut p.bg, &sh_r(x as f64, y as f64, 5.0, 5.0), c);
                    line(
                        &mut p.bg,
                        x as f64,
                        y as f64,
                        (x + 3) as f64,
                        y as f64,
                        if c == hex(0x3c7c8c) { hex(0x5ca4ac) } else { hex(0xd4e4d4) },
                    );
                    x += 6;
                }
                y += 6;
            }
            each(&mut p.bg, &sh_r(0.0, 0.0, N as f64, 30.0), |l, x, y| {
                if bayer(x, y) < (y as f64 - 8.0) / 40.0 {
                    l.blend(x as f64, y as f64, hex(0x2c1c2c), 0.45);
                }
            });
            solid(&mut p.bg, &sh_r(0.0, 30.0, N as f64, 4.0), ramp::WOOD, SolidOpts::default().no_edge().no_spec().depth(1));
            fill(&mut p.bg, &sh_r(0.0, 34.0, N as f64, 6.0), hex(0x4c2410));
            let mut x = 5;
            while x < N as i32 {
                line(&mut p.bg, x as f64, 34.0, x as f64, 39.0, hex(0x2c1208));
                x += 12;
            }
            for (jx, rmp) in [(2.0, ramp::SAUCE), (34.0, ramp::LEAF)] {
                solid(&mut p.bg, &sh_r(jx, 22.0, 5.0, 8.0), rmp, SolidOpts::default().no_edge().no_spec());
                fill(&mut p.bg, &sh_r(jx, 20.0, 5.0, 2.0), hex(0xc8a874));
            }
        }
        "volcano" => {
            sky(&mut p.bg, 0.0, 32.0, &[hex(0x240814), hex(0x541018), hex(0xa4281a), hex(0xe86a1e), hex(0xffb43c)]);
            let ash_rmp = [hex(0x200c14), hex(0x341420), hex(0x4c2028), hex(0x6c3030), hex(0x6c3030)];
            for (x, y, w) in [(8.0, 5.0, 8.0), (30.0, 9.0, 9.0), (18.0, 2.0, 7.0)] {
                solid(
                    &mut p.bg,
                    &sh_u(vec![sh_e(x + ff, y, w, 2.6), sh_e(x + 3.0 + ff, y - 2.0, w * 0.5, 2.4)]),
                    ash_rmp,
                    SolidOpts::default().no_edge().no_spec(),
                );
            }
            solid(
                &mut p.bg,
                &sh_p(&[(-4.0, 36.0), (14.0, 17.0), (26.0, 17.0), (44.0, 36.0)]),
                [hex(0x140808), hex(0x240e10), hex(0x3c1816), hex(0x5c2820), hex(0x5c2820)],
                SolidOpts::default().no_edge().no_spec().depth(2),
            );
            path(&mut p.bg, hex(0xff8a1e), &[(18.0, 17.0), (16.0, 22.0), (17.0, 26.0), (13.0, 31.0)]);
            path(&mut p.bg, hex(0xffd23c), &[(23.0, 17.0), (25.0, 23.0), (23.0, 27.0), (26.0, 33.0)]);
            bloom(&mut p.light, 20.0, 17.0, 7.0, hex(0xff6a14));
            sky(&mut p.bg, 33.0, N as f64, &[hex(0xffb42a), hex(0xe0540e), hex(0x8c1c08)]);
            for _ in 0..12 {
                let x = (rand.next_f64() * 36.0).floor();
                let y = 34.0 + (rand.next_f64() * 6.0).floor();
                line(&mut p.bg, x + ff, y, x + 3.0 + ff, y, hex(0xfff08a));
            }
            motes(&mut p.light, &mut p.bg, rand, 10, &[hex(0xffd45a), hex(0xff6a1e)], [3.0, 3.0, 37.0, 32.0], f);
        }
        "space" => {
            gradient(
                &mut p.bg,
                &sh_r(0.0, 0.0, N as f64, N as f64),
                &[hex(0x3c1c64), hex(0x201046), hex(0x0c0828), hex(0x04030f)],
                |x, y| (x - 8.0).hypot(y - 32.0) / 40.0,
            );
            for i in 0..40 {
                let sx = (rand.next_f64() * N as f64).floor() as i32;
                let sy = (rand.next_f64() * N as f64).floor() as i32;
                let c = if (i + f as usize) % 5 != 0 { hex(0x8c9cd8) } else { hex(0xffffff) };
                p.bg.set_i(sx, sy, c);
            }
            solid(&mut p.bg, &sh_c(33.0, 8.0, 6.0), ramp::TEAL, SolidOpts::default().no_edge());
            fill(&mut p.bg, &sh_cut(sh_e(33.0, 8.0, 10.0, 2.4), sh_e(33.0, 7.0, 7.0, 1.4)), hex(0xd4a0ff));
            sparkle(Some(&mut p.light), &mut p.bg, 6.0, 8.0, 2, hex(0xc4e4ff));
        }
        "shadow" => {
            gradient(
                &mut p.bg,
                &sh_r(0.0, 0.0, N as f64, N as f64),
                &[hex(0xd4304c), hex(0x8c1448), hex(0x48083c), hex(0x200424), hex(0x0a020e)],
                |x, y| (x - 20.0).hypot(y - 18.0) / 27.0,
            );
            rays(&mut p.bg, 20.0, 17.0, 14.0, hex(0xff6a3c), 0.22, ff * 0.1);
            for i in 0..10 {
                let a = (i as f64) / 10.0 * TAU + ff * 0.16;
                let x = js_round(20.0 + a.cos() * 17.0) as f64;
                let y = js_round(19.0 + a.sin() * 17.0) as f64;
                dots(&mut p.bg, hex(0xffb45a), &[(x, y), (x + 1.0, y + 1.0), (x - 1.0, y + 1.0), (x, y + 2.0)]);
                bloom(&mut p.light, x, y + 1.0, 1.6, hex(0xff7a2a));
            }
            hills(&mut p.bg, rand, 37.0, 5.0, hex(0x14040e), Some(hex(0x5c1030)), 4);
            motes(&mut p.light, &mut p.bg, rand, 9, &[hex(0xff8a3c), hex(0xff4a8a)], [3.0, 3.0, 37.0, 34.0], f);
        }
        _ => {}
    }
}
