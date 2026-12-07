//! 5-layer HD-2D artwork composition pipeline and procedural UI chrome rasterizer
//! (`kds_cards_pixel.js` composer + `kds_cards_pix_ui.js`).

use std::f64::consts::TAU;

use super::art_cats;
use super::art_core;
use super::art_foes;
use super::art_menu;
use super::art_perm;
use super::pix::*;

/// Composed rasterized illustration ready for GPU upload:
/// - `base_rgba`: crisp pixel-art RGBA (`width * height * 4`)
/// - `light_rgba`: box-filtered downsampled bloom RGBA (`light_w * light_h * 4`)
#[derive(Clone)]
pub struct ComposedArt {
    pub width: usize,
    pub height: usize,
    pub base_rgba: Vec<u8>,
    pub light_w: usize,
    pub light_h: usize,
    pub light_rgba: Vec<u8>,
}

/// All 92 card art keys (46 core + 9 house cats + 17 menu/pantry + 20 enchantments/ability cats).
pub const ALL_CARD_ART_KEYS: &[&str] = &[
    // Core (46)
    "pep_prowler",
    "sriracha_tabby",
    "calzone_bomber",
    "oven_spark_kit",
    "woodfired_drake",
    "blaze_spell",
    "hot_honey_spell",
    "flash_bake",
    "crust_sentinel",
    "mozz_cleric",
    "parm_paladin",
    "dough_squire",
    "kitten_barracks",
    "skillet_shield",
    "basil_blessing",
    "grand_feast",
    "herb_gardener",
    "pesto_panther",
    "olive_stalker",
    "sourdough_golem",
    "giant_doughball",
    "extra_proofing",
    "fresh_oregano",
    "alley_cat",
    "vamp_whiskers",
    "truffle_assassin",
    "ash_necro",
    "charred_hex",
    "oven_ash_nova",
    "midnight_snack",
    "dough_acrobat",
    "freezer_lynx",
    "sphinx_chef",
    "recipe_scroll",
    "peel_bounce",
    "deep_chill",
    "twin_slice",
    "delivery_kitten",
    "garlic_wall",
    "cast_iron_pan",
    "golden_cutter",
    "burnt_crust",
    "moldy_dough",
    "grease_fire",
    "unpaid_invoice",
    "kitten_slice",
    // House cats (9)
    "cat_raven",
    "cat_boomer",
    "cat_arya",
    "cat_sansa",
    "cat_eevee",
    "cat_scar",
    "cat_slinky",
    "cat_rosa",
    "cat_chichi",
    // Menu / pantry / accelerants (17)
    "pantry_red",
    "pantry_white",
    "pantry_green",
    "pantry_black",
    "pantry_blue",
    "preheat",
    "second_oven",
    "pantry_run",
    "classic_pepperoni",
    "daily_special",
    "build_your_own",
    "house_salad",
    "curdle",
    "greek_salad",
    "the_penny",
    "classic_cheese",
    "breakfast_pizza",
    // Enchantments & ability cats (20)
    "sous_chef",
    "grill_cat",
    "herb_witch",
    "nap_tabby",
    "pizza_stone",
    "heat_lamp",
    "recipe_box",
    "catnip_garden",
    "warm_welcome",
    "cat_tree",
    "sizzling_griddle",
    "lucky_collar",
    "treat_jar",
    "open_kitchen",
    "wake_of_whiskers",
    "dough_altar",
    "ledger_cat",
    "foam_cat",
    "pilot_light",
    "sourdough_culture",
];

pub fn all_card_art_keys() -> &'static [&'static str] {
    ALL_CARD_ART_KEYS
}

pub fn all_foe_art_keys() -> &'static [&'static str] {
    art_foes::FOE_ART_KEYS
}

pub fn has_card_art(id: &str) -> bool {
    art_core::scene_for(id).is_some()
        || art_cats::scene_for(id).is_some()
        || art_menu::scene_for(id).is_some()
        || art_perm::scene_for(id).is_some()
}

pub fn has_foe_art(id: &str) -> bool {
    art_foes::scene_for(id).is_some()
}

fn card_scene(id: &str) -> Option<&'static str> {
    art_core::scene_for(id)
        .or_else(|| art_cats::scene_for(id))
        .or_else(|| art_menu::scene_for(id))
        .or_else(|| art_perm::scene_for(id))
}

fn draw_card(id: &str, p: &mut PixelCtx, f: u8, rand: &mut Seeded) -> bool {
    art_core::draw(id, p, f, rand)
        || art_cats::draw(id, p, f, rand)
        || art_menu::draw(id, p, f, rand)
        || art_perm::draw(id, p, f, rand)
}

/// Area/box-filter downsampling of a light layer to `ceil(w/3) x ceil(h/3)` RGBA.
fn downsample_light(light: &Layer) -> (usize, usize, Vec<u8>) {
    let sw = light.w;
    let sh = light.h;
    let dw = sw.div_ceil(3).max(1);
    let dh = sh.div_ceil(3).max(1);
    let mut out = vec![0u8; dw * dh * 4];
    let sx_scale = sw as f64 / dw as f64;
    let sy_scale = sh as f64 / dh as f64;

    for dy in 0..dh {
        let y0 = dy as f64 * sy_scale;
        let y1 = (dy + 1) as f64 * sy_scale;
        let iy0 = (y0.floor() as usize).min(sh.saturating_sub(1));
        let iy1 = ((y1.ceil() as usize).max(iy0 + 1)).min(sh);

        for dx in 0..dw {
            let x0 = dx as f64 * sx_scale;
            let x1 = (dx + 1) as f64 * sx_scale;
            let ix0 = (x0.floor() as usize).min(sw.saturating_sub(1));
            let ix1 = ((x1.ceil() as usize).max(ix0 + 1)).min(sw);

            let mut acc_r = 0.0;
            let mut acc_g = 0.0;
            let mut acc_b = 0.0;
            let mut acc_a = 0.0;
            let mut area = 0.0;

            for sy in iy0..iy1 {
                let wy = ((sy as f64 + 1.0).min(y1) - (sy as f64).max(y0)).max(0.0);
                for sx in ix0..ix1 {
                    let wx = ((sx as f64 + 1.0).min(x1) - (sx as f64).max(x0)).max(0.0);
                    let w = wx * wy;
                    area += w;
                    let c = light.px[sy * sw + sx];
                    if c != TRANSPARENT {
                        let [r, g, b] = channels(c);
                        acc_r += r as f64 * w;
                        acc_g += g as f64 * w;
                        acc_b += b as f64 * w;
                        acc_a += w;
                    }
                }
            }

            if area > 0.0 && acc_a > 0.0 {
                let idx = (dy * dw + dx) * 4;
                out[idx] = js_round(acc_r / acc_a).clamp(0, 255) as u8;
                out[idx + 1] = js_round(acc_g / acc_a).clamp(0, 255) as u8;
                out[idx + 2] = js_round(acc_b / acc_a).clamp(0, 255) as u8;
                out[idx + 3] = js_round((acc_a / area) * 255.0).clamp(0, 255) as u8;
            }
        }
    }

    (dw, dh, out)
}

/// 5-layer HD-2D composition pipeline matching `compose(key, f)` in `kds_cards_pixel.js`.
///
/// Keys: `card:<cardId>`, `foe:<spriteKey>`, `hero:chef`, `back`, `pack:0`, `pack:1`.
pub fn compose(key: &str, frame: u8) -> ComposedArt {
    let f = frame & 1;
    let mut parts = key.splitn(2, ':');
    let kind = parts.next().unwrap_or("");
    let id = parts.next().unwrap_or("");

    if kind == "back" {
        let (pix, light) = art_core::card_back();
        let (light_w, light_h, light_rgba) = downsample_light(&light);
        return ComposedArt {
            width: pix.w,
            height: pix.h,
            base_rgba: pix.to_rgba(),
            light_w,
            light_h,
            light_rgba,
        };
    }

    if kind == "pack" {
        let idx = if id.parse::<i32>().unwrap_or(0) != 0 { 1 } else { 0 };
        let (pix, light) = art_core::booster_pack(idx, f);
        let (light_w, light_h, light_rgba) = downsample_light(&light);
        return ComposedArt {
            width: pix.w,
            height: pix.h,
            base_rgba: pix.to_rgba(),
            light_w,
            light_h,
            light_rgba,
        };
    }

    let scene = match kind {
        "hero" => "mozzarella",
        "foe" => art_foes::scene_for(id).unwrap_or("sewer"),
        _ => card_scene(id).unwrap_or("marinara"),
    };

    let mut p = PixelCtx::new(N, N);
    let mut scene_rand = Seeded::new(&format!("{scene}{key}"));
    draw_scene(scene, &mut p, &mut scene_rand, f);

    for c in &mut p.bg.px {
        let base = if *c != TRANSPARENT { *c } else { INK };
        *c = mix(base, hex(0x150822), 0.18);
    }

    let mut art_rand = Seeded::new(key);
    match kind {
        "hero" => chef(&mut p, f, 22.0, "happy"),
        "foe" => {
            if !art_foes::draw(id, &mut p, f) {
                art_foes::draw("rat", &mut p, f);
            }
        }
        _ => {
            if !draw_card(id, &mut p, f, &mut art_rand) {
                art_core::draw("pep_prowler", &mut p, f, &mut art_rand);
            }
        }
    }

    rim_light(&mut p.s, rim_color(scene), 0.6);
    outline(&mut p.s, 0.8);

    let mut out = Layer::new(N, N);
    let half = N as f64 / 2.0;
    for y in 0..N as i32 {
        for x in 0..N as i32 {
            let bg_c = p.bg.get(x, y);
            let mut color = if bg_c != TRANSPARENT { bg_c } else { INK };
            if p.s.get(x - 2, y - 1) != TRANSPARENT {
                color = mix(color, hex(0x07020c), 0.45);
            }
            let front_c = p.front.get(x, y);
            let s_c = p.s.get(x, y);
            let back_c = p.back.get(x, y);
            color = if front_c != TRANSPARENT {
                front_c
            } else if s_c != TRANSPARENT {
                s_c
            } else if back_c != TRANSPARENT {
                back_c
            } else {
                color
            };
            let edge = ((x as f64 + 0.5 - half) / half).hypot((y as f64 + 0.5 - half) / half);
            if s_c == TRANSPARENT && edge > 0.9 && bayer(x, y) < (edge - 0.9) * 2.6 {
                color = mix(color, hex(0x0b0314), 0.5);
            }
            out.set_i(x, y, color);
        }
    }

    let (light_w, light_h, light_rgba) = downsample_light(&p.light);
    ComposedArt {
        width: out.w,
        height: out.h,
        base_rgba: out.to_rgba(),
        light_w,
        light_h,
        light_rgba,
    }
}

// ============================================================================
// Procedural UI chrome, glyphs, gems, orbs, stones, and dithering
// (Exact port of `kds_cards_pix_ui.js`)
// ============================================================================

pub const CARD_COLOR_IDS: &[&str] = &[
    "marinara",
    "mozzarella",
    "basil",
    "truffle",
    "oven",
    "iron",
    "curse",
];

pub fn card_color_pair(color: &str) -> (Color, Color) {
    match color {
        "marinara" => (hex(0xe04f3e), hex(0x541812)),
        "mozzarella" => (hex(0xeab308), hex(0x4a3710)),
        "basil" => (hex(0x22c55e), hex(0x113c23)),
        "truffle" => (hex(0xa855f7), hex(0x2d1548)),
        "oven" => (hex(0x38bdf8), hex(0x0f2c47)),
        "curse" => (hex(0x7c6a8c), hex(0x1c1226)),
        _ => (hex(0x94a3b8), hex(0x1e2530)), // iron
    }
}

pub const PAIR_COLORS: [Color; 5] = [
    hex(0x38e0f0),
    hex(0xff58d0),
    hex(0xa8f028),
    hex(0xffa028),
    hex(0xa084ff),
];

fn box_depth(x: i32, y: i32, w: i32, h: i32, cut: i32) -> i32 {
    let dx = x.min(w - 1 - x);
    let dy = y.min(h - 1 - y);
    dx.min(dy).min(dx + dy - cut)
}

pub struct BoxSpec<'a> {
    pub w: usize,
    pub h: usize,
    pub cut: i32,
    pub rings: &'a [(Color, Color)],
    pub fills: &'a [Color],
    pub lip: Option<(Color, i32)>,
    pub studs: Option<(Color, Color)>,
    pub planks: Option<(Color, i32)>,
}

pub fn box_layer(spec: &BoxSpec<'_>) -> Layer {
    let w = spec.w;
    let h = spec.h;
    let wi = w as i32;
    let hi = h as i32;
    let mut layer = Layer::new(w, h);
    for y in 0..hi {
        for x in 0..wi {
            let d = box_depth(x, y, wi, hi, spec.cut);
            if d < 0 {
                continue;
            }
            let lit = y.min(x) <= (hi - 1 - y).min(wi - 1 - x);
            let mut color = if (d as usize) < spec.rings.len() {
                let (a, b) = spec.rings[d as usize];
                if lit { a } else { b }
            } else {
                let idx = (((y as f64 / h as f64) * spec.fills.len() as f64).floor() as usize)
                    .min(spec.fills.len() - 1);
                spec.fills[idx]
            };
            if let Some((lc, rows)) = spec.lip {
                if d >= 1 && y >= hi - 1 - rows {
                    color = lc;
                }
            }
            if let Some((pc, px)) = spec.planks {
                if (d as usize) >= spec.rings.len() && x == px {
                    color = pc;
                }
            }
            layer.set_i(x, y, color);
        }
    }
    if let Some((s0, s1)) = spec.studs {
        let at = spec.rings.len() as i32 - 1;
        for x in [at, wi - 2 - at] {
            for y in [at, hi - 2 - at] {
                fill(&mut layer, &sh_r(x as f64, y as f64, 2.0, 2.0), s0);
                layer.set_i(x, y, s1);
            }
        }
    }
    layer
}

const INKED: (Color, Color) = (INK, INK);

fn ui_button(lit: Color, shade: Color, top: Color, bottom: Color, lip_col: Color, extra: Option<(Color, Color)>) -> Layer {
    let mut rings = vec![INKED, (lit, shade)];
    if let Some(ex) = extra {
        rings.push(ex);
    }
    box_layer(&BoxSpec {
        w: 16,
        h: 18,
        cut: 2,
        rings: &rings,
        fills: &[top, top, bottom, bottom],
        lip: Some((lip_col, 2)),
        studs: None,
        planks: None,
    })
}

fn ui_pane(lit: Color, shade: Color, top: Color, bottom: Color, studs: bool) -> Layer {
    let rings = [
        INKED,
        (lit, shade),
        (hex(0x140a05), hex(0x140a05)),
        (mix(bottom, lit, 0.22), mix(bottom, INK, 0.3)),
    ];
    box_layer(&BoxSpec {
        w: 18,
        h: 18,
        cut: 2,
        rings: &rings,
        fills: &[top, bottom],
        lip: None,
        studs: if studs { Some((lit, hex(0xffffff))) } else { None },
        planks: None,
    })
}

fn ui_chip(lit: Color, shade: Color, top: Color, bottom: Color) -> Layer {
    box_layer(&BoxSpec {
        w: 12,
        h: 12,
        cut: 2,
        rings: &[INKED, (lit, shade)],
        fills: &[top, bottom],
        lip: None,
        studs: None,
        planks: None,
    })
}

fn ui_slot(lit: Color, shade: Color, empty: bool) -> Layer {
    let fills_empty = [hex(0x170c07), hex(0x100804)];
    let fills_full = [hex(0x5c4030), hex(0x3a2416), hex(0x241409)];
    let mut layer = box_layer(&BoxSpec {
        w: 20,
        h: 20,
        cut: 6,
        rings: &[INKED, (lit, shade), INKED],
        fills: if empty { &fills_empty } else { &fills_full },
        lip: None,
        studs: None,
        planks: None,
    });
    if empty {
        for y in 0..20 {
            for x in 0..20 {
                if box_depth(x, y, 20, 20, 6) == 1 && (((x + y) >> 1) & 1) != 0 {
                    layer.set_i(x, y, hex(0x241409));
                }
            }
        }
    }
    layer
}

fn ui_banner(base: Color, light: Color, dark: Color, trim: Color) -> Layer {
    let (w, h) = (44usize, 20usize);
    let mut layer = Layer::new(w, h);
    let has = |x: i32, y: i32| -> bool {
        if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
            return false;
        }
        let half = (h as f64 - 1.0) / 2.0;
        let notch = js_round(7.0 * (1.0 - ((y as f64 - half).abs() / half)));
        x >= notch && x <= w as i32 - 1 - notch
    };
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            if !has(x, y) {
                continue;
            }
            let edge = !has(x - 1, y) || !has(x + 1, y) || !has(x, y - 1) || !has(x, y + 1);
            let mut color = if y < 8 { light } else if y < 15 { base } else { dark };
            if y == 2 || y == h as i32 - 3 {
                color = trim;
            }
            if y == 3 || y == h as i32 - 4 {
                color = mix(dark, INK, 0.35);
            }
            layer.set_i(x, y, if edge { INK } else { color });
        }
    }
    layer
}

pub fn ink_around(mut layer: Layer) -> Layer {
    let mut add = Vec::new();
    for y in 0..layer.h as i32 {
        for x in 0..layer.w as i32 {
            if layer.get(x, y) == TRANSPARENT
                && (layer.get(x - 1, y) != TRANSPARENT
                    || layer.get(x + 1, y) != TRANSPARENT
                    || layer.get(x, y - 1) != TRANSPARENT
                    || layer.get(x, y + 1) != TRANSPARENT)
            {
                add.push((x, y));
            }
        }
    }
    for (x, y) in add {
        layer.set_i(x, y, INK);
    }
    layer
}

pub fn ui_coin() -> Layer {
    let mut s = Layer::new(12, 12);
    solid(&mut s, &sh_c(6.0, 6.0, 5.0), ramp::GOLD, SolidOpts::default().depth(1).no_spec());
    line(&mut s, 5.0, 4.0, 5.0, 7.0, ramp::GOLD[0]);
    line(&mut s, 6.0, 4.0, 6.0, 7.0, ramp::GOLD[4]);
    dots(&mut s, ramp::GOLD[4], &[(3.0, 3.0), (4.0, 2.0)]);
    ink_around(s)
}

pub fn ui_ember() -> Layer {
    let mut s = Layer::new(16, 17);
    fill(&mut s, &sh_p(&[(8.0, 1.0), (15.0, 5.0), (15.0, 12.0), (8.0, 16.0), (1.0, 12.0), (1.0, 5.0)]), ramp::GOLD[3]);
    fill(&mut s, &sh_p(&[(8.0, 2.4), (13.6, 5.6), (13.6, 11.4), (8.0, 14.6), (2.4, 11.4), (2.4, 5.6)]), ramp::FIRE[2]);
    fill(&mut s, &sh_p(&[(8.0, 2.4), (13.6, 5.6), (8.0, 8.6), (2.4, 5.6)]), ramp::FIRE[3]);
    fill(&mut s, &sh_p(&[(8.0, 8.6), (13.6, 5.6), (13.6, 11.4), (8.0, 14.6)]), ramp::FIRE[1]);
    dots(&mut s, ramp::FIRE[4], &[(5.0, 4.0), (6.0, 3.0), (7.0, 3.0)]);
    ink_around(s)
}

pub fn ui_blade() -> Layer {
    let mut s = Layer::new(17, 17);
    fill(&mut s, &sh_p(&[(1.0, 16.0), (3.0, 9.0), (8.0, 14.0)]), ramp::STEEL[3]);
    line(&mut s, 2.0, 14.0, 5.0, 11.0, ramp::STEEL[4]);
    solid(&mut s, &sh_c(9.5, 8.0, 6.8), ramp::GOLD, SolidOpts::default().depth(2).no_spec());
    solid(
        &mut s,
        &sh_c(9.5, 8.0, 4.8),
        [hex(0x5c2c04), hex(0x8c5006), hex(0xb87408), hex(0xd8981a), hex(0xf0c040)],
        SolidOpts::default().no_edge().no_spec().depth(1),
    );
    dots(&mut s, ramp::GOLD[4], &[(6.0, 3.0), (7.0, 2.0), (8.0, 2.0)]);
    ink_around(s)
}

pub fn ui_heart() -> Layer {
    let mut s = Layer::new(17, 17);
    let heart_sh = sh_u(vec![
        sh_c(5.2, 5.8, 4.4),
        sh_c(11.8, 5.8, 4.4),
        sh_p(&[(1.0, 7.0), (16.0, 7.0), (8.5, 16.0)]),
    ]);
    fill(&mut s, &heart_sh, ramp::RED[2]);
    let cut_sh = sh_u(vec![
        sh_c(3.6, 4.2, 4.4),
        sh_c(10.2, 4.2, 4.4),
        sh_p(&[(-0.6, 5.4), (14.4, 5.4), (6.9, 14.4)]),
    ]);
    fill(&mut s, &sh_cut(heart_sh, cut_sh), ramp::RED[1]);
    dots(&mut s, ramp::RED[4], &[(3.0, 4.0), (4.0, 3.0), (5.0, 3.0), (10.0, 3.0), (11.0, 3.0)]);
    dots(&mut s, ramp::RED[3], &[(3.0, 5.0), (3.0, 6.0), (6.0, 3.0), (12.0, 4.0)]);
    ink_around(s)
}

pub fn ui_diamond(rmp: Ramp) -> Layer {
    let mut s = Layer::new(9, 9);
    fill(&mut s, &sh_p(&[(4.5, 1.0), (8.0, 4.5), (4.5, 8.0), (1.0, 4.5)]), rmp[2]);
    fill(&mut s, &sh_p(&[(4.5, 1.0), (4.5, 4.5), (1.0, 4.5)]), rmp[4]);
    fill(&mut s, &sh_p(&[(4.5, 8.0), (4.5, 4.5), (8.0, 4.5)]), rmp[1]);
    ink_around(s)
}

pub fn ui_round(rmp: Ramp, size: usize) -> Layer {
    let mut s = Layer::new(size, size);
    let half = size as f64 / 2.0;
    solid(&mut s, &sh_c(half, half, half - 1.0), rmp, SolidOpts::default().depth(2).no_spec());
    dots(&mut s, rmp[4], &[(3.0, 3.0), (4.0, 2.0)]);
    ink_around(s)
}

pub fn ui_crystal(full: bool) -> Layer {
    let mut s = Layer::new(9, 10);
    let hex_sh = sh_p(&[(4.5, 0.8), (8.2, 3.0), (8.2, 7.0), (4.5, 9.2), (0.8, 7.0), (0.8, 3.0)]);
    fill(&mut s, &hex_sh, if full { ramp::FIRE[2] } else { hex(0x2a1a14) });
    fill(&mut s, &sh_p(&[(4.5, 0.8), (8.2, 3.0), (4.5, 5.0), (0.8, 3.0)]), if full { ramp::FIRE[3] } else { hex(0x3c2820) });
    fill(&mut s, &sh_p(&[(4.5, 5.0), (8.2, 3.0), (8.2, 7.0), (4.5, 9.2)]), if full { ramp::FIRE[1] } else { hex(0x1c100c) });
    if full {
        dots(&mut s, ramp::FIRE[4], &[(3.0, 2.0), (4.0, 2.0), (3.0, 3.0)]);
    }
    ink_around(s)
}

pub fn ui_burst() -> Layer {
    let mut s = Layer::new(28, 28);
    let mut points = Vec::with_capacity(20);
    for i in 0..20 {
        let a = (i as f64) / 20.0 * TAU;
        let r = if i % 2 != 0 { 8.4 } else { 13.0 - if i % 4 != 0 { 1.6 } else { 0.0 } };
        points.push((14.0 + a.cos() * r, 14.0 + a.sin() * r));
    }
    fill(&mut s, &sh_p(&points), ramp::RED[1]);
    let inner: Vec<(f64, f64)> = points.iter().map(|&(x, y)| (14.0 + (x - 14.0) * 0.72, 14.0 + (y - 14.0) * 0.72)).collect();
    fill(&mut s, &sh_p(&inner), ramp::FIRE[1]);
    fill(&mut s, &sh_c(14.0, 14.0, 5.4), ramp::FIRE[2]);
    ink_around(s)
}

pub fn ui_shield() -> Layer {
    let mut s = Layer::new(50, 64);
    let at = |dx: f64, dy: f64| {
        sh_p(&[
            (1.0 + dx, 5.0 + dy), (8.0, 1.0 + dy), (17.0, 3.0 + dy), (25.0, 1.0 + dy),
            (33.0, 3.0 + dy), (42.0, 1.0 + dy), (49.0 - dx, 5.0 + dy), (49.0 - dx, 36.0),
            (45.0 - dx, 48.0), (36.0, 57.0 - dy), (25.0, 63.0 - dy), (14.0, 57.0 - dy),
            (5.0 + dx, 48.0), (1.0 + dx, 36.0),
        ])
    };
    solid(&mut s, &at(0.0, 0.0), ramp::STEEL, SolidOpts::default().depth(3).no_spec());
    solid(&mut s, &at(4.0, 3.0), ramp::IRON, SolidOpts::default().edge(true).depth(2).no_spec());
    for (x, y) in [(4.0, 9.0), (45.0, 9.0), (4.0, 32.0), (45.0, 32.0)] {
        fill(&mut s, &sh_r(x, y, 2.0, 2.0), ramp::STEEL[4]);
        s.set(x + 1.0, y + 1.0, ramp::STEEL[1]);
    }
    ink_around(s)
}

fn arch_shape(w: f64, h: f64, top: (f64, f64), bottom: (f64, f64), inset: f64) -> Shape {
    Shape::ArchBox { w, h, top, bottom, inset }
}

pub fn ui_ring(kind: &str, rmp: Ramp) -> Layer {
    let (w, h, steps): (usize, usize, [Shape; 4]) = match kind {
        "oval" => (
            39,
            35,
            [0.0, 1.0, 2.0, 3.0].map(|i| sh_e(19.5, 17.5, 19.5 - i, 17.5 - i)),
        ),
        "spell" => (
            42,
            35,
            [0.0, 1.0, 2.0, 3.0].map(|i| arch_shape(42.0, 35.0, (4.0, 4.0), (10.0, 10.0), i)),
        ),
        "aura" => (
            39,
            35,
            [0.0, 1.0, 2.0, 3.0].map(|i| arch_shape(39.0, 35.0, (19.0, 15.0), (4.0, 4.0), i)),
        ),
        "portrait" => (
            40,
            46,
            [0.0, 1.0, 2.0, 3.0].map(|i| arch_shape(40.0, 46.0, (20.0, 20.0), (6.0, 5.0), i)),
        ),
        _ => (
            44,
            44,
            [0.0, 1.0, 2.0, 3.0].map(|i| sh_e(22.0, 22.0, 22.0 - i, 22.0 - i)),
        ),
    };
    let mut layer = Layer::new(w, h);
    let wf = w as f64;
    let hf = h as f64;
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let px = x as f64 + 0.5;
            let py = y as f64 + 0.5;
            if !steps[0].has(px, py) || steps[3].has(px, py) {
                continue;
            }
            let sum = x as f64 / wf + y as f64 / hf;
            let lit = sum < 0.9;
            let dim = sum > 1.15;
            let col = if !steps[1].has(px, py) {
                INK
            } else if !steps[2].has(px, py) {
                rmp[if lit { 4 } else if dim { 1 } else { 3 }]
            } else {
                rmp[if lit { 3 } else if dim { 0 } else { 2 }]
            };
            layer.set_i(x, y, col);
        }
    }
    layer
}

pub fn stone(color: &str) -> Layer {
    let (h_col, dark) = card_color_pair(color);
    let (w, h) = (48usize, 67usize);
    let mut layer = Layer::new(w, h);
    let mut rand = Seeded::new(color);
    let steps = [0.0, 1.0, 2.0, 3.0, 4.0].map(|i| arch_shape(w as f64, h as f64, (8.0, 8.0), (5.0, 5.0), i));
    let bands = [
        mix(h_col, hex(0xe8d4b8), 0.52),
        mix(h_col, hex(0xb89878), 0.46),
        mix(h_col, hex(0x7c5c48), 0.46),
        mix(h_col, hex(0x52382c), 0.56),
        mix(dark, hex(0x1c0e08), 0.3),
    ];
    let wf = w as f64;
    let hf = h as f64;
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let px = x as f64 + 0.5;
            let py = y as f64 + 0.5;
            if !steps[0].has(px, py) {
                continue;
            }
            let lit = x as f64 / wf + y as f64 / hf < 1.0;
            let col = if !steps[1].has(px, py) {
                INK
            } else if !steps[2].has(px, py) {
                if lit { mix(h_col, hex(0xfff2d8), 0.62) } else { mix(dark, hex(0x000000), 0.1) }
            } else if !steps[3].has(px, py) {
                if lit { hex(0xe8bc74) } else { hex(0x8c5c28) }
            } else if !steps[4].has(px, py) {
                mix(dark, INK, 0.45)
            } else {
                let t = ((y as f64 / hf) * (bands.len() - 1) as f64 + (bayer(x, y) - 0.5) * 0.7)
                    .min(bands.len() as f64 - 1.001);
                let mut c = bands[js_round(t).max(0) as usize];
                let grain = rand.next_f64();
                if grain > 0.94 {
                    c = mix(c, hex(0xfff0d8), 0.22);
                } else if grain < 0.07 {
                    c = mix(c, INK, 0.28);
                }
                c
            };
            layer.set_i(x, y, col);
        }
    }
    for (x, y) in [(6, 61), (40, 61), (6, 40), (40, 40)] {
        fill(&mut layer, &sh_r(x as f64, y as f64, 2.0, 2.0), hex(0xe8bc74));
        layer.set_i(x + 1, y + 1, hex(0x6c4018));
    }
    layer
}

pub fn nameplate() -> Layer {
    let mut s = Layer::new(50, 11);
    fill(
        &mut s,
        &sh_p(&[
            (1.0, 3.0), (5.0, 1.4), (14.0, 2.0), (25.0, 0.8), (36.0, 2.0), (45.0, 1.4),
            (49.0, 3.0), (47.4, 9.0), (41.0, 8.4), (25.0, 10.4), (9.0, 8.4), (2.6, 9.0),
        ]),
        hex(0xb88450),
    );
    fill(&mut s, &sh_p(&[(9.0, 3.0), (25.0, 1.6), (41.0, 3.0), (41.0, 5.0), (9.0, 5.0)]), hex(0xd8aa70));
    fill(&mut s, &sh_p(&[(1.0, 3.0), (6.0, 2.0), (6.0, 8.6), (2.6, 9.0)]), hex(0x6c4220));
    fill(&mut s, &sh_p(&[(49.0, 3.0), (44.0, 2.0), (44.0, 8.6), (47.4, 9.0)]), hex(0x6c4220));
    line(&mut s, 8.0, 8.0, 41.0, 8.0, hex(0x8c5c30));
    line(&mut s, 14.0, 2.0, 36.0, 2.0, hex(0xf4d49c));
    ink_around(s)
}

pub fn deck_box(color: &str) -> Layer {
    let (h_col, dark) = card_color_pair(color);
    let base = mix(dark, h_col, 0.24);
    box_layer(&BoxSpec {
        w: 24,
        h: 24,
        cut: 3,
        rings: &[INKED, (hex(0xf0cc84), hex(0x8c5c28)), INKED, (mix(base, h_col, 0.5), mix(base, INK, 0.4))],
        fills: &[base],
        lip: None,
        studs: Some((hex(0xe8bc74), hex(0xfff6d0))),
        planks: Some((mix(base, INK, 0.45), 15)),
    })
}

pub fn ui_counter() -> Layer {
    box_layer(&BoxSpec {
        w: 24,
        h: 24,
        cut: 3,
        rings: &[INKED, (hex(0xd8a460), hex(0x6c4018)), INKED, (hex(0x7c502c), hex(0x2a1608))],
        fills: &[hex(0x432713)],
        lip: None,
        studs: Some((hex(0xe8bc74), hex(0xfff6d0))),
        planks: Some((hex(0x2c180a), 15)),
    })
}

pub fn woodwork() -> Layer {
    let mut s = Layer::new(32, 16);
    let mut rand = Seeded::new("bar");
    for y in 0..16 {
        for x in 0..32 {
            let mut color = if y < 8 { hex(0x4c2e1a) } else { hex(0x3c2314) };
            if y == 0 || y == 8 {
                color = hex(0x6c4426);
            }
            if y == 7 || y == 15 {
                color = hex(0x1c0e07);
            }
            if x == if y < 8 { 9 } else { 25 } {
                color = hex(0x241309);
            } else if rand.next_f64() > 0.9 && y != 7 && y != 15 {
                let tgt = if rand.next_f64() > 0.5 { hex(0x9c6c40) } else { hex(0x170a04) };
                color = mix(color, tgt, 0.3);
            }
            s.set_i(x, y, color);
        }
    }
    s
}

pub fn vellum() -> Layer {
    let size = 48usize;
    let mut layer = Layer::new(size, size);
    let mut rand = Seeded::new("road");
    for y in 0..size as i32 {
        for x in 0..size as i32 {
            let roll = rand.next_f64();
            let c = if roll > 0.965 {
                hex(0xc8a66c)
            } else if roll > 0.86 {
                hex(0xdcc08a)
            } else if roll < 0.05 {
                hex(0xf4e0b4)
            } else {
                hex(0xe6cc96)
            };
            layer.set_i(x, y, c);
        }
    }
    let si = size as i32;
    for _ in 0..5 {
        let cx = (rand.next_f64() * size as f64).floor() as i32;
        let cy = (rand.next_f64() * size as f64).floor() as i32;
        let r = 2 + (rand.next_f64() * 3.0).floor() as i32;
        for y in -r..=r {
            for x in -r..=r {
                if x * x + y * y <= r * r && (x + y) % 2 == 0 {
                    layer.set_i((cx + x + si) % si, (cy + y + si) % si, hex(0xd4b67c));
                }
            }
        }
    }
    layer
}

pub fn unit_frame(color: &str) -> Layer {
    let (h_col, dark) = card_color_pair(color);
    box_layer(&BoxSpec {
        w: 20,
        h: 20,
        cut: 3,
        rings: &[
            INKED,
            (mix(h_col, hex(0xfff2d8), 0.5), mix(dark, hex(0x000000), 0.1)),
            (mix(h_col, hex(0xfff2d8), 0.12), mix(h_col, dark, 0.55)),
            (hex(0xf0cc80), hex(0x9c6c2c)),
            INKED,
        ],
        fills: &[mix(dark, h_col, 0.3), mix(dark, hex(0x120804), 0.25)],
        lip: None,
        studs: None,
        planks: None,
    })
}

pub fn unit_title(color: &str) -> Layer {
    let (h_col, _) = card_color_pair(color);
    let pale = mix(h_col, hex(0xfff4dc), 0.74);
    box_layer(&BoxSpec {
        w: 12,
        h: 12,
        cut: 2,
        rings: &[INKED, (hex(0xfffaf0), mix(h_col, hex(0x5c3418), 0.5))],
        fills: &[mix(pale, hex(0xffffff), 0.3), pale, pale, mix(h_col, hex(0xe8c8a0), 0.56)],
        lip: None,
        studs: None,
        planks: None,
    })
}

pub fn faction_orb(color: &str) -> Layer {
    let (h_col, _) = card_color_pair(color);
    let rmp: Ramp = [
        INK,
        mix(h_col, INK, 0.45),
        h_col,
        mix(h_col, hex(0xffffff), 0.35),
        mix(h_col, hex(0xffffff), 0.7),
    ];
    ui_round(rmp, 11)
}

pub fn brackets() -> Layer {
    let size = 18i32;
    let mut layer = Layer::new(size as usize, size as usize);
    for y in 0..size {
        for x in 0..size {
            let dx = x.min(size - 1 - x);
            let dy = y.min(size - 1 - y);
            let d = dx.min(dy);
            let along = dx.max(dy);
            if d > 3 || along > 6 {
                continue;
            }
            let c = if d == 0 || d == 3 || along == 6 {
                INK
            } else if d == 1 {
                hex(0xffffff)
            } else {
                hex(0xffd84a)
            };
            layer.set_i(x, y, c);
        }
    }
    layer
}

fn glyph_color(ch: u8) -> Option<Color> {
    match ch {
        b'w' => Some(hex(0xfff8e8)),
        b'y' => Some(hex(0xffd84a)),
        b'o' => Some(hex(0xf0881c)),
        b'r' => Some(hex(0xe84230)),
        b'R' => Some(hex(0x96180e)),
        b'b' => Some(hex(0x6cccff)),
        b'B' => Some(hex(0x2670c0)),
        b'g' => Some(hex(0xb4c0d0)),
        b'G' => Some(hex(0x68768c)),
        b'n' => Some(hex(0xa86c34)),
        b'N' => Some(hex(0x64381a)),
        b'l' => Some(hex(0x8cec54)),
        b'L' => Some(hex(0x38942a)),
        b'p' => Some(hex(0xff8cc0)),
        b'k' => Some(hex(0x170a14)),
        _ => None,
    }
}

pub fn glyph(rows: &[&str]) -> Layer {
    let max_w = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut layer = Layer::new(max_w + 2, rows.len() + 2);
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            if let Some(c) = glyph_color(ch) {
                layer.set_i(x as i32 + 1, y as i32 + 1, c);
            }
        }
    }
    ink_around(layer)
}

pub const GLYPHS: &[(&str, &[&str])] = &[
    (
        "kw-haste",
        &[
            "......yyy..", ".....yyy...", "....yyy....", "...yyy.....", "..yyyyyyy..", "..ooyyyyo..",
            ".....yyo...", "....yyo....", "...yyo.....", "...yo......", "..yo.......",
        ],
    ),
    (
        "kw-flying",
        &[
            "...........", "..........w", "w.......www", "www...wwwwg", "wwwwwwwwwgg", "wwwwwwwwgg.",
            "gwwwwwwgg..", ".ggwwwgg...", "...gwwg....", "....gg.....", "...........",
        ],
    ),
    (
        "kw-defender",
        &[
            "ggggggggggg", "gbbbbwBBBBg", "gbbbbwBBBBg", "gbbbbwBBBBg", "gwwwwwwwwwg", "gBBBBwbbbbg",
            "gBBBBwbbbbg", ".gBBBwbbbg.", "..gBBwbbg..", "...gBwbg...", "....ggg....",
        ],
    ),
    (
        "kw-first-strike",
        &[
            ".........ww", "........wwg", ".......wwg.", "......wwg..", ".y...wwg...", ".yy.wwg....",
            "..yywg.....", "...yy......", "..nnoy.....", ".nN..oy....", "yy.........",
        ],
    ),
    (
        "kw-deathtouch",
        &[
            "...wwwww...", ".wwwwwwwww.", "wwwwwwwwwww", "wllwwwwwllw", "wlLLwwwLLlw", "wLLLwwwLLLw",
            "wwwwwgwwwww", ".wwwgggwww.", "..wwwwwww..", "..wgwgwgw..", "..wgwgwgw..",
        ],
    ),
    (
        "kw-lifelink",
        &[
            "..rrr.rrr..", ".rppwrrrrr.", "rppwrrrrrrr", "rpwrrrrrrrr", "rwrrrrrrrrR", "rrrrrrrrrRR",
            ".rrrrrrrRR.", "..rrrrrRR..", "...rrrRR...", "....rRR....", ".....R.....",
        ],
    ),
    (
        "kw-trample",
        &[
            "w.........w", "wg.......gw", "wwg.....gww", ".wwnnnnnww.", "..nnnnnnn..", "..nynnnyn..",
            "..nnnnnnn..", "...nNNNn...", "...pppppp..", "...pkppkp..", "....pppp...",
        ],
    ),
    (
        "kw-reach",
        &[
            ".....w.....", "....www....", "...wwwww...", "..wwwnwww..", ".....n.....", ".....n.....",
            ".....n.....", "....lnl....", "...llnll...", "..ll.n.ll..", "..l..n..l..",
        ],
    ),
    (
        "kw-flash",
        &[
            ".....b.....", ".....b.....", "....bwb....", "....bwb....", ".bbbbwbbbb.", "bwwwwwwwwwb",
            ".bbbbwbbbb.", "....bwb....", "....bwb....", ".....b.....", ".....b.....",
        ],
    ),
    (
        "ico-swords",
        &[
            "ww.......ww", "www.....www", ".wwg...gww.", "..wwg.gww..", "...wwgww...", "....gww....",
            "...wwgww...", ".ywwg.gwwy.", "..yy...yy..", ".nnyy.yynn.", "nn.......nn",
        ],
    ),
    (
        "ico-guard",
        &[
            "yyyyyyyyyyy", "ywwbbbbbBBy", "ywbbbwbbBBy", "ybbbwwwbBBy", "ybbwwwwwBBy", "ybbbwwwbBBy",
            ".ybbbwbBBy.", ".ybbbbbBBy.", "..ybbbBBy..", "...ybBBy...", "....yyy....",
        ],
    ),
    (
        "ico-quest",
        &[
            "...yyyyyy...", "..yyyyyyyy..", ".yyyoooyyyy.", ".yyo....yyy.", "........yyy.", ".......yyyo.", ".....yyyyo..",
            ".....yyyo...", ".....yyo....", ".....ooo....", "............", ".....yyy....", ".....yyo....",
        ],
    ),
    (
        "ico-bag",
        &[
            "....nnnnn....", ".....nnn.....", "....yyyyy....", ".....nnn.....", "...nnnnnnn...", "..nnnnynnnn..", ".nnnyyyyynnn.",
            "nnnnyynnnnnnN", "nnnnnyyyynnnN", "nnnnnnnyynnNN", ".nnyyyyynnNN.", "..nnnnynNNN..", "...NNNNNNN...",
        ],
    ),
    (
        "ico-fire",
        &[
            "......r......", ".....rr......", ".....rrr.r...", "...r.rorrr...", "...rrooorr...", "..rrooyoorr..", "..rooyyyorr..",
            ".rroyywyyorr.", "..royyyyyor..", "...ooyyyoo...", ".nn..ooo..nn.", "..NNnnnnnNN..", ".nnNNNNNNNnn.",
        ],
    ),
    (
        "ico-chest",
        &[
            "...nnnnnnn...", "..nnnnnnnnn..", ".nyynnnnnyyn.", "nnyynnnnnyynn", "yyyyyyyyyyyyy", "NyyNNyyyNNyyN", "nyynnyNynnyyn",
            "nyynnyyynnyyn", "nyynnnnnnnyyn", "nyynnnnnnnyyn", "NNNNNNNNNNNNN",
        ],
    ),
    (
        "ico-crown",
        &[
            ".............", "y.....w.....y", "yy...yyy...yy", "yyy.yyyyy.yyy", "yyyyyyyyyyyyy", "yyryyybyyyryy", "yrrryybyyrrry",
            "yyryyyyyyyryy", "ooooooooooooo", "ooooooooooooo",
        ],
    ),
    (
        "ico-skull",
        &[
            "....wwwww....", "..wwwwwwwww..", ".wwwwwwwwwww.", "wwwwwwwwwwwww", "wwRRRwwwRRRww", "wRrrrRwRrrrRw",
            "wRrrrRwRrrrRw", "wwRRRwkwRRRww", ".wwwwkkkwwww.", "..gwwwwwwwg..", "...wkwkwkw...", "...wkwkwkw...", "....ggggg....",
        ],
    ),
];

/// Rasterize any UI texture by name (glyphs, gems, badges, orbs, stones, buttons, panes, rings, etc.).
pub fn ui_texture(name: &str) -> Option<Layer> {
    if let Some(&(_, rows)) = GLYPHS.iter().find(|&&(k, _)| k == name) {
        return Some(glyph(rows));
    }
    if let Some(col) = name.strip_prefix("orb-") {
        return Some(faction_orb(col));
    }
    if let Some(col) = name.strip_prefix("stone-") {
        return Some(stone(col));
    }
    if let Some(col) = name.strip_prefix("box-") {
        return Some(deck_box(col));
    }
    if let Some(col) = name.strip_prefix("frame-") {
        return Some(unit_frame(col));
    }
    if let Some(col) = name.strip_prefix("title-") {
        return Some(unit_title(col));
    }
    if let Some(idx_str) = name.strip_prefix("pair-") {
        if let Ok(idx) = idx_str.parse::<usize>() {
            if (1..=5).contains(&idx) {
                let c = PAIR_COLORS[idx - 1];
                return Some(ui_chip(
                    mix(c, hex(0xffffff), 0.62),
                    mix(c, INK, 0.45),
                    mix(c, INK, 0.18),
                    mix(c, INK, 0.5),
                ));
            }
        }
    }

    match name {
        "btn-wood" => Some(ui_button(hex(0xe0b070), hex(0x6c4424), hex(0x8c603c), hex(0x6c4428), hex(0x3a2210), None)),
        "btn-hot" => Some(ui_button(hex(0xffc492), hex(0x8c240c), hex(0xec6830), hex(0xc83e16), hex(0x681406), None)),
        "btn-gold" => Some(ui_button(hex(0xfff8c4), hex(0xb06c08), hex(0xffd43c), hex(0xf0a418), hex(0x8c4e06), Some((hex(0xffe67c), hex(0xc88410))))),
        "btn-fire" => Some(ui_button(hex(0xffd0a0), hex(0x8c1c04), hex(0xff7c30), hex(0xd83e0c), hex(0x6c1004), Some((hex(0xff9c58), hex(0xa82a08))))),
        "btn-green" => Some(ui_button(hex(0xeaffb8), hex(0x2c7c10), hex(0x84e048), hex(0x4cb022), hex(0x1c5408), Some((hex(0xaef070), hex(0x369416))))),
        "pane" => Some(ui_pane(hex(0xe4b870), hex(0x8c5c2c), hex(0x3c2616), hex(0x2c1a0e), true)),
        "pane-red" => Some(ui_pane(hex(0xffa866), hex(0x8c3014), hex(0x55161a), hex(0x3a0e16), true)),
        "pane-blue" => Some(ui_pane(hex(0xb4ecff), hex(0x2c60a4), hex(0x1c3c6c), hex(0x122850), true)),
        "pane-purple" => Some(ui_pane(hex(0xe8b4ff), hex(0x70309c), hex(0x46205c), hex(0x2c1244), true)),
        "pane-gold" => Some(ui_pane(hex(0xfff0a4), hex(0xa87408), hex(0x5c3e10), hex(0x432c08), true)),
        "parch" => Some(box_layer(&BoxSpec {
            w: 14,
            h: 14,
            cut: 2,
            rings: &[(hex(0x3a2008), hex(0x3a2008)), (hex(0xfff8e0), hex(0xb08c54)), (hex(0xf4e2b8), hex(0xd8bc88))],
            fills: &[hex(0xf6e6c0), hex(0xf0dcae)],
            lip: None,
            studs: None,
            planks: None,
        })),
        "chip" => Some(ui_chip(hex(0xd8ac68), hex(0x80542a), hex(0x4c341e), hex(0x301e10))),
        "chip-gold" => Some(ui_chip(hex(0xfff2b0), hex(0xb07c10), hex(0x74501a), hex(0x50340a))),
        "chip-red" => Some(ui_chip(hex(0xffb08c), hex(0x8c2410), hex(0xa8301c), hex(0x781a10))),
        "chip-blue" => Some(ui_chip(hex(0xc4f0ff), hex(0x24609c), hex(0x2c74b8), hex(0x184480))),
        "slot-empty" => Some(ui_slot(hex(0x8c6c48), hex(0x4c3420), true)),
        "slot-common" => Some(ui_slot(hex(0xf0cc90), hex(0x80582c), false)),
        "slot-uncommon" => Some(ui_slot(hex(0xc4f0ff), hex(0x2c70b4), false)),
        "slot-rare" => Some(ui_slot(hex(0xfff2a0), hex(0xc06c0c), false)),
        "banner" => Some(ui_banner(hex(0x8c2616), hex(0xac3c24), hex(0x64180e), hex(0xffd084))),
        "banner-loss" => Some(ui_banner(hex(0x46325c), hex(0x5e4678), hex(0x2c1e40), hex(0xc4aedc))),
        "coin" => Some(ui_coin()),
        "ember" => Some(ui_ember()),
        "blade" => Some(ui_blade()),
        "heart" => Some(ui_heart()),
        "burst" => Some(ui_burst()),
        "gem-common" => Some(ui_diamond(ramp::STEEL)),
        "gem-uncommon" => Some(ui_diamond(ramp::ICE)),
        "gem-rare" => Some(ui_diamond(ramp::FIRE)),
        "seal" => Some(ui_round(ramp::RED, 11)),
        "seal-holo" => Some(ui_round(ramp::MAGIC, 11)),
        "seal-golden" => Some(ui_round(ramp::GOLD, 11)),
        "badge" => Some(ui_round([hex(0x170a06), hex(0x3a2414), hex(0x56381f), hex(0x7c542e), hex(0xe8c080)], 11)),
        "crystal-full" => Some(ui_crystal(true)),
        "crystal-empty" => Some(ui_crystal(false)),
        "nameplate" => Some(nameplate()),
        "counter" => Some(ui_counter()),
        "woodwork" => Some(woodwork()),
        "vellum" => Some(vellum()),
        "shield" => Some(ui_shield()),
        "pt-plate" => Some(box_layer(&BoxSpec {
            w: 14,
            h: 14,
            cut: 3,
            rings: &[INKED, (hex(0xffe8a0), hex(0xa8701c)), INKED],
            fills: &[hex(0x4a3422), hex(0x2c1c10)],
            lip: None,
            studs: None,
            planks: None,
        })),
        "mark" => Some(brackets()),
        "ring-oval" => Some(ui_ring("oval", ramp::GOLD)),
        "ring-spell" => Some(ui_ring("spell", ramp::GOLD)),
        "ring-aura" => Some(ui_ring("aura", ramp::GOLD)),
        "ring-chef" => Some(ui_ring("portrait", ramp::IRON)),
        "ring-boss" => Some(ui_ring("portrait", ramp::LEATHER)),
        "ring-gold" => Some(ui_ring("portrait", ramp::GOLD)),
        "ring-circle" => Some(ui_ring("circle", ramp::GOLD)),
        "ring-circle-loss" => Some(ui_ring("circle", ramp::ASH)),
        _ => None,
    }
}

/// Ordered 4x4 Bayer dithering over an RGBA buffer (used for board backdrops).
pub fn dither_rgba(data: &mut [u8], w: usize, h: usize, step: f64) {
    if step <= 0.0 {
        return;
    }
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            if i + 2 >= data.len() {
                break;
            }
            let nudge = (bayer(x as i32, y as i32) - 0.5) * step;
            for j in 0..3 {
                let q = js_round((data[i + j] as f64 + nudge) / step) as f64 * step;
                data[i + j] = js_round(q).clamp(0, 255) as u8;
            }
        }
    }
}
