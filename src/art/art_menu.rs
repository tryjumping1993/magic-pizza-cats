//! Pantry, accelerant, and menu-item card illustrations (`kds_cards_art_menu.js`).

use std::f64::consts::PI;

use super::pix::*;

const COPPER: Ramp = [hex(0x2e0e06), hex(0x7e3412), hex(0xc4682a), hex(0xf2a25a), hex(0xffe4b8)];
const TERRA: Ramp = [hex(0x2c0e08), hex(0x74281a), hex(0xb44e2a), hex(0xdc7a46), hex(0xfcb67e)];
const SHRED: Ramp = [hex(0x4a3418), hex(0xb0884a), hex(0xecd48c), hex(0xfff0b4), hex(0xffffff)];
const BACON: Ramp = [hex(0x3a0810), hex(0x8a1c22), hex(0xc4403a), hex(0xe8705a), hex(0xffb09a)];
const FAT: Ramp = [hex(0xa0603c), hex(0xd8a07c), hex(0xf6d4b0), hex(0xfff0dc), hex(0xffffff)];
const GARLIC: Ramp = [hex(0x5c4a72), hex(0xb8a8cc), hex(0xf0e8ee), hex(0xfffaf6), hex(0xffffff)];
const PORCELAIN: Ramp = [hex(0x2c2a52), hex(0x7c80b4), hex(0xcfd6ee), hex(0xf2f6ff), hex(0xffffff)];
const WHITE_SAUCE: Ramp = [hex(0xa89478), hex(0xe4d4b4), hex(0xfff2cc), hex(0xfffae6), hex(0xffffff)];

const OVEN_TAN: Ramp = [hex(0x2c1c14), hex(0x6c4c3c), hex(0xa88060), hex(0xd4ac84), hex(0xf4d8b0)];
const SAUSAGE: Ramp = [hex(0x240c06), hex(0x5a2814), hex(0x8a4426), hex(0xb8683c), hex(0xe0a070)];
const PORK: Ramp = [hex(0x3a1408), hex(0x7a3418), hex(0xa85a2c), hex(0xd08848), hex(0xf0c080)];
const GRAVY: Ramp = [hex(0x6c5030), hex(0xb89868), hex(0xe4cc9c), hex(0xf8e8c4), hex(0xfffbe8)];
const SLATE: Ramp = [hex(0x08120e), hex(0x14281f), hex(0x1e3a2e), hex(0x2c5444), hex(0x3f7060)];
const FETA: Ramp = [hex(0x5c5470), hex(0x9c96b2), hex(0xe0dcea), hex(0xf8f6fc), hex(0xffffff)];
const PEPPER: Ramp = [hex(0x2c3a08), hex(0x6c8a1c), hex(0xa8c440), hex(0xd8e872), hex(0xf6ffb4)];
const CURD: Ramp = [hex(0x7a7cae), hex(0xa6a8d0), hex(0xecf0fa), hex(0xfffdf6), hex(0xffffff)];
const OLIVE: Ramp = [hex(0x0a0a10), hex(0x2c2034), hex(0x4a3a58), hex(0x78668c), hex(0xb4a4c8)];

fn shelf(g: &mut Layer, y: f64) {
    solid(g, &sh_r(-2.0, y, 44.0, 40.0 - y + 2.0), ramp::WOOD, SolidOpts::default().no_edge().no_spec().depth(1));
    line(g, 0.0, y, 39.0, y, ramp::WOOD[4]);
    line(g, 0.0, y + 1.0, 39.0, y + 1.0, ramp::WOOD[3]);
    for (x, yy, n) in [(3.0, y + 3.0, 8.0), (20.0, y + 4.0, 10.0), (30.0, y + 2.0, 7.0)] {
        line(g, x, yy, x + n, yy, ramp::WOOD[1]);
    }
}

fn tomato(g: &mut Layer, x: f64, y: f64, r: f64) {
    let ry = r * 0.88;
    let top = js_round(y - ry) as f64;
    solid(g, &sh_e(x, y, r, ry), ramp::RED, SolidOpts::default().depth(1).no_spec());
    dots(g, ramp::RED[4], &[(x - r * 0.55, y - ry * 0.35), (x - r * 0.55, y - ry * 0.35 + 1.0)]);
    dots(g, ramp::LEAF[3], &[(x - 1.0, top), (x, top), (x - 2.0, top + 1.0), (x + 1.0, top + 1.0)]);
    dots(g, ramp::LEAF[2], &[(x - 1.0, top + 1.0), (x, top + 1.0), (x - 1.0, top - 1.0)]);
}

fn garlic(g: &mut Layer, x: f64, y: f64, r: f64) {
    solid(
        g,
        &sh_u(vec![
            sh_e(x, y + 1.0, r, r * 0.86),
            sh_p(&[(x - 1.6, y - r * 0.5), (x + 1.6, y - r * 0.5), (x + 0.7, y - r - 3.0), (x - 0.7, y - r - 3.0)]),
        ]),
        GARLIC,
        SolidOpts::default().depth(1).no_spec(),
    );
    for t in [-0.5, 0.0, 0.5] {
        path(g, GARLIC[1], &[(x + t * r * 0.5, y - r * 0.5), (x + t * r * 1.3, y + 1.0), (x + t * r * 0.8, y + r * 0.8)]);
    }
    dots(g, GARLIC[4], &[(x - r * 0.5, y - 1.0), (x - r * 0.5, y)]);
    dots(g, hex(0xb89870), &[(x - 1.0, y + r * 0.8 + 1.0), (x, y + r * 0.8 + 1.0), (x + 1.0, y + r * 0.8 + 1.0)]);
}

fn shreds(g: &mut Layer, shape: &Shape, rmp: Ramp, rand: &mut Seeded, n: usize) {
    let (x0, y0, x1, y1) = shape.bounds();
    let idx_pat = [1, 3, 1, 4, 2, 3];
    for i in 0..n {
        let x = x0 + rand.next_f64() * (x1 - x0);
        let y = y0 + rand.next_f64() * (y1 - y0);
        let dx = if rand.next_f64() > 0.5 { 1.0 } else { -1.0 };
        let c = rmp[idx_pat[i % 6]];
        for k in 0..3 {
            let kx = x + dx * k as f64;
            let ky = y + (k >> 1) as f64;
            if shape.has(js_round(kx) as f64 + 0.5, js_round(ky) as f64 + 0.5) {
                g.set(kx, ky, c);
            }
        }
    }
}

fn bowl(g: &mut Layer, x: f64, y: f64, rx: f64, ry: f64, h: f64, rmp: Ramp, inner: Color) {
    solid(
        g,
        &sh_cut(sh_e(x, y, rx, h), sh_r(x - rx - 1.0, y - h - 1.0, rx * 2.0 + 2.0, h + 1.0)),
        rmp,
        SolidOpts::default().depth(2).no_spec(),
    );
    solid(g, &sh_e(x, y, rx + 0.4, ry), rmp, SolidOpts::default().depth(1).no_spec().no_edge());
    fill(g, &sh_e(x, y + 0.3, rx - 1.6, ry - 1.0), inner);
}

fn lip(g: &mut Layer, x: f64, y: f64, rx: f64, ry: f64, color: Color, shade: Option<Color>) {
    let mut a = 0.0;
    while a <= PI {
        g.set(x + a.cos() * (rx + 0.2), y + a.sin() * (ry + 0.2), color);
        if let Some(sh) = shade {
            g.set(x + a.cos() * (rx + 0.2), y + a.sin() * (ry + 0.2) + 1.0, sh);
        }
        a += 0.07;
    }
}

fn smoke(g: &mut Layer, x0: f64, f: u8, ph: f64, y0: i32, y1: i32) {
    let ff = f as f64;
    for y in (y0..=y1).rev() {
        let t = (y - y0) as f64 / (y1 - y0) as f64;
        let x = js_round(x0 + (y as f64 / 3.2 + ph + ff * 1.2).sin() * (1.3 + (1.0 - t) * 1.5));
        let a = 0.3 + t * 0.9;
        if bayer(x, y) < a {
            g.set_i(x, y, if t > 0.5 { hex(0xa89cc4) } else { hex(0xd4cce6) });
        }
        if bayer(x + 1, y + 1) < a {
            g.set_i(x + 1, y, if t > 0.5 { hex(0xcfc6e0) } else { hex(0xece6f6) });
        }
    }
}

fn pep(g: &mut Layer, x: f64, y: f64, r: f64) {
    solid(g, &sh_e(x, y, r, r * 0.74), ramp::RED, SolidOpts::default().depth(1).no_spec());
    fill(g, &sh_e(x + 0.3, y + 0.3, r * 0.64, r * 0.44), ramp::RED[1]);
    dots(g, ramp::RED[4], &[(x - r * 0.45, y - r * 0.4), (x + r * 0.35, y + r * 0.3)]);
    dots(g, ramp::RED[0], &[(x + r * 0.5, y - r * 0.1)]);
}

fn vapor(g: &mut Layer, x: f64, y: f64, f: u8, n: usize) {
    let ff = f as f64;
    for i in 0..n {
        let x0 = x + (i as f64 - (n as f64 - 1.0) / 2.0) * 6.4;
        for k in 0..12 {
            if k > 7 && k % 2 != 0 {
                continue;
            }
            let xx = js_round(x0 + (k as f64 / 3.0 + i as f64 * 1.9 + ff * 1.4).sin() * 1.3) as f64;
            let yy = y - k as f64 - ((i % 2) * 2) as f64;
            g.set(xx, yy, if k < 4 { hex(0xfff6ec) } else { hex(0xefe4ec) });
            if k > 1 && k < 9 {
                g.set(xx + 1.0, yy, hex(0xcfc4dc));
            }
        }
    }
}

fn jar(g: &mut Layer, x: f64, y: f64, w: f64, h: f64, rmp: Ramp, label: Option<Color>) {
    solid(g, &sh_r(x, y, w, h), rmp, SolidOpts::default().depth(2).no_spec());
    solid(g, &sh_r(x + 1.0, y - 2.0, w - 2.0, 3.0), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
    line(g, x + 1.0, y + 2.0, x + 1.0, y + h - 3.0, rmp[4]);
    if let Some(lc) = label {
        let ly = y + js_round(h * 0.45) as f64;
        let lh = (js_round(h * 0.3)).max(2) as f64;
        fill(g, &sh_r(x + 2.0, ly, w - 4.0, lh), ramp::CREAM[3]);
        dots(g, lc, &[(x + 3.0, ly + 1.0), (x + 4.0, ly + 1.0)]);
    }
}

fn cheese_slice(g: &mut Layer, cx: f64, cy: f64, size: f64, angle: f64) {
    let k = size / 10.0;
    let body = turn(cx, cy, angle, &[(-6.0 * k, -5.0 * k), (6.0 * k, -5.0 * k), (0.0, 8.0 * k)]);
    solid(g, &sh_p(&body), ramp::CHEESE, SolidOpts::default());
    let cr = turn(cx, cy, angle, &[(-6.0 * k, -5.4 * k), (0.0, -7.0 * k), (6.0 * k, -5.4 * k)]);
    solid(g, &sh_l((3.0 * k).max(1.8), &cr), ramp::CRUST, SolidOpts::default());
    for (x, y) in turn(cx, cy, angle, &[(-2.2 * k, -1.4 * k), (2.4 * k, -2.6 * k), (0.4 * k, 2.6 * k)]) {
        solid(
            g,
            &sh_e(x, y, (1.2 * k).max(1.0), (1.0 * k).max(0.8)),
            ramp::CRUST,
            SolidOpts::default().no_edge().no_spec().depth(1),
        );
    }
}

pub const MENU_ART_KEYS: &[&str] = &[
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
];

pub fn scene_for(id: &str) -> Option<&'static str> {
    match id {
        "pantry_red" | "preheat" | "classic_pepperoni" => Some("marinara"),
        "pantry_white" | "greek_salad" | "classic_cheese" | "breakfast_pizza" => Some("mozzarella"),
        "pantry_green" | "pantry_run" | "house_salad" => Some("basil"),
        "pantry_black" | "the_penny" => Some("truffle"),
        "pantry_blue" | "curdle" => Some("oven"),
        "second_oven" | "daily_special" | "build_your_own" => Some("iron"),
        _ => None,
    }
}

pub fn draw(id: &str, p: &mut PixelCtx, f: u8, rand: &mut Seeded) -> bool {
    let ff = f as f64;
    match id {
        "pantry_red" => {
            bloom(&mut p.light, 14.0, 24.0, 15.0, hex(0xff7a1e));
            shelf(&mut p.s, 34.0);
            for (x0, x1) in [(2.0, -0.5), (25.0, 27.5)] {
                solid(
                    &mut p.s,
                    &sh_l(2.2, &[(x0, 21.0), (x1, 22.0), (x1, 27.0), (x0, 28.0)]),
                    ramp::STEEL,
                    SolidOpts::default().depth(1).no_spec(),
                );
            }
            let body = sh_p(&[(2.0, 17.0), (25.0, 17.0), (24.0, 34.0), (3.0, 34.0)]);
            solid(&mut p.s, &body, ramp::STEEL, SolidOpts::default().depth(3).no_spec());
            cyl(&mut p.s, &body, 2.0, 25.0, ramp::STEEL, 3.4);
            line(&mut p.s, 3.0, 28.0, 24.0, 28.0, ramp::STEEL[1]);
            line(&mut p.s, 3.0, 29.0, 23.0, 29.0, ramp::STEEL[3]);
            solid(&mut p.s, &sh_e(13.5, 17.0, 12.0, 3.4), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
            gradient(
                &mut p.s,
                &sh_e(13.5, 17.4, 10.0, 2.3),
                &[ramp::SAUCE[3], ramp::SAUCE[2], ramp::SAUCE[1]],
                |x, y| (x - 3.5) / 22.0 + (y - 15.0) / 7.0,
            );
            for (x, y) in [(8.0 + ff, 17.0), (16.0 - ff, 18.0), (20.0, 16.0 + ff)] {
                dots(&mut p.s, ramp::SAUCE[4], &[(x, y)]);
                dots(&mut p.s, ramp::SAUCE[3], &[(x + 1.0, y)]);
            }
            solid(&mut p.s, &sh_l(2.0, &[(20.0, 7.0), (27.0, 5.0), (35.0, 1.6)]), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
            dots(&mut p.s, ramp::STEEL[3], &[(36.0, 1.0), (37.0, 2.0)]);
            solid(&mut p.s, &sh_e(17.0, 8.0, 4.4, 2.9), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
            fill(&mut p.s, &sh_e(17.0, 8.2, 3.2, 1.8), ramp::SAUCE[2]);
            dots(&mut p.s, ramp::SAUCE[4], &[(15.0, 7.0), (16.0, 7.0)]);
            line(&mut p.s, 17.0, 11.0, 17.0, 13.0 + ff, ramp::SAUCE[2]);
            dots(&mut p.s, ramp::SAUCE[3], &[(17.0, 14.0 + ff)]);
            tomato(&mut p.s, 30.0, 30.0, 4.8);
            tomato(&mut p.s, 35.5, 33.5, 3.6);
            steam(&mut p.front, 5.0, 12.0, f);
            motes(&mut p.light, &mut p.front, rand, 7, &[hex(0xffd45a), hex(0xff7a1e)], [3.0, 3.0, 37.0, 26.0], f);
            true
        }
        "pantry_white" => {
            shelf(&mut p.s, 34.0);
            solid(&mut p.s, &sh_l(1.8, &[(26.0, 12.5), (26.5, 8.0), (32.0, 8.0), (32.5, 12.5)]), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_p(&[(24.0, 12.0), (34.0, 12.0), (37.0, 33.0), (21.0, 33.0)]), ramp::STEEL, SolidOpts::default().depth(2).no_spec());
            let mut r = 0;
            let mut y = 15;
            while y < 31 {
                let mut x = 25.0 + ((r % 2) * 2) as f64 - r as f64 * 0.5;
                while x < 34.0 + r as f64 * 0.6 {
                    dots(&mut p.s, ramp::STEEL[0], &[(x, y as f64)]);
                    dots(&mut p.s, ramp::STEEL[4], &[(x + 1.0, y as f64)]);
                    x += 4.0;
                }
                r += 1;
                y += 3;
            }
            bowl(&mut p.s, 12.0, 27.0, 11.6, 2.8, 7.0, ramp::ROYAL, hex(0x1c2468));
            let heap = sh_p(&[(3.4, 29.0), (4.6, 24.0), (8.0, 19.4), (12.0, 15.6), (16.0, 19.4), (19.4, 24.0), (20.6, 29.0)]);
            solid(&mut p.s, &heap, SHRED, SolidOpts::default().depth(3).no_spec());
            shreds(&mut p.s, &heap, SHRED, rand, 120);
            lip(&mut p.s, 12.0, 27.0, 11.6, 2.8, ramp::ROYAL[3], Some(ramp::ROYAL[2]));
            let mut a = 0.15;
            while a < PI - 0.1 {
                p.s.set(12.0 + a.cos() * 9.8, 30.2 + a.sin() * 1.8, hex(0xeef4ff));
                a += 0.2;
            }
            solid(&mut p.s, &sh_p(&[(22.0, 34.0), (22.0, 27.0), (38.0, 34.0)]), ramp::CHEESE, SolidOpts::default().depth(2).no_spec());
            solid(&mut p.s, &sh_p(&[(22.0, 27.0), (26.0, 24.6), (38.4, 33.4), (38.0, 34.0)]), ramp::CHEESE, SolidOpts::default().depth(1).no_spec().no_edge());
            line(&mut p.s, 23.0, 27.0, 26.0, 25.0, ramp::CHEESE[4]);
            for (x, y) in [(25.0, 30.0), (29.0, 32.0), (24.0, 33.0)] {
                fill(&mut p.s, &sh_r(x, y, 2.0, 2.0), ramp::CHEESE[1]);
            }
            sparkle(Some(&mut p.light), &mut p.front, 6.0, 10.0 - ff, 2, hex(0xffffff));
            sparkle(Some(&mut p.light), &mut p.front, 34.0, 19.0 + ff, 1, hex(0xffffff));
            motes(&mut p.light, &mut p.front, rand, 6, &[hex(0xff9a2a), hex(0xffd45a)], [3.0, 3.0, 37.0, 20.0], f);
            true
        }
        "pantry_green" => {
            bloom(&mut p.light, 20.0, 24.0, 13.0, hex(0xffb43c));
            shelf(&mut p.s, 34.0);
            let pot = sh_p(&[(11.0, 25.0), (29.0, 25.0), (26.5, 34.0), (13.5, 34.0)]);
            solid(&mut p.s, &pot, TERRA, SolidOpts::default().depth(2).no_spec());
            cyl(&mut p.s, &pot, 11.0, 29.0, TERRA, 3.0);
            let sway = if f != 0 { 0.1 } else { 0.0 };
            let stems = [
                (-2.75, 13.0, ramp::EMERALD, 15.0),
                (-0.4, 13.0, ramp::EMERALD, 25.0),
                (-2.4, 14.0, ramp::LEAF, 17.0),
                (-0.75, 14.0, ramp::LEAF, 23.0),
                (-2.0, 15.0, ramp::EMERALD, 18.0),
                (-1.12, 15.0, ramp::EMERALD, 22.0),
                (-1.57, 16.0, ramp::LEAF, 20.0),
                (-2.15, 10.0, ramp::LEAF, 19.0),
                (-0.95, 10.0, ramp::LEAF, 21.0),
            ];
            for (a, len, rmp, bx) in stems {
                let a: f64 = a;
                let top = (a + 1.57).abs() < 0.6;
                let ang: f64 = a + if top { sway } else { 0.0 };
                line(&mut p.s, bx, 24.0, bx + ang.cos() * len * 0.35, 24.0 + ang.sin() * len * 0.35, ramp::LEAF[1]);
                leaf(&mut p.s, bx + ang.cos() * len * 0.3, 24.0 + ang.sin() * len * 0.3, len * 0.78, ang, rmp);
            }
            solid(&mut p.s, &sh_r(9.0, 22.0, 22.0, 4.0), TERRA, SolidOpts::default().depth(1).no_spec());
            line(&mut p.s, 10.0, 22.0, 30.0, 22.0, TERRA[4]);
            dots(&mut p.s, TERRA[1], &[(14.0, 29.0), (14.0, 30.0), (22.0, 31.0), (23.0, 31.0), (18.0, 32.0)]);
            tomato(&mut p.s, 5.5, 31.0, 3.8);
            tomato(&mut p.s, 34.0, 30.0, 4.8);
            leaf(&mut p.s, 27.0, 35.0, 6.0, -0.4, ramp::LEAF);
            sparkle(Some(&mut p.light), &mut p.front, 31.0, 11.0 + ff, 2, hex(0xcaff7a));
            motes(&mut p.light, &mut p.front, rand, 8, &[hex(0xe4ff7a), hex(0xffd45a)], [3.0, 3.0, 37.0, 24.0], f);
            true
        }
        "pantry_black" => {
            shelf(&mut p.s, 34.0);
            bloom(&mut p.light, 20.0, 35.0, 9.0, hex(0xff7a1e));
            solid(&mut p.s, &sh_r(-1.0, 1.0, 42.0, 4.0), ramp::IRON, SolidOpts::default().depth(1).no_spec());
            for (cx, len) in [(8.0, 22), (20.0, 25), (32.0, 20)] {
                path(&mut p.s, ramp::IRON[3], &[(cx, 5.0), (cx, 8.0), (cx + 1.0, 9.0), (cx, 10.0)]);
                let wave = |y: f64| js_round(((y - 7.0) / 3.1 + ff * 0.9 + cx).sin() * 1.3) as f64;
                let mut pts = Vec::new();
                let mut y = 9;
                while y <= 9 + len {
                    pts.push((cx - 3.4 + wave(y as f64), y as f64));
                    y += 2;
                }
                let mut y = 9 + len;
                while y >= 9 {
                    pts.push((cx + 3.4 + wave((y + 1) as f64), y as f64));
                    y -= 2;
                }
                let strip = sh_p(&pts);
                solid(&mut p.s, &strip, BACON, SolidOpts::default().depth(1).no_spec());
                each(&mut p.s, &strip, |l, x, y| {
                    let u = x as f64 - cx - wave(y as f64) + (y as f64 / 2.6 + cx).sin() * 0.6;
                    let fat = u < -2.2 || (u > -0.9 && u < 0.1) || u > 1.8;
                    let right_edge = !strip.has(x as f64 + 1.5, y as f64 + 0.5);
                    let col = if fat {
                        if right_edge { FAT[1] } else { FAT[2] }
                    } else if right_edge {
                        BACON[1]
                    } else if u < -1.0 {
                        BACON[3]
                    } else {
                        BACON[2]
                    };
                    l.set_i(x, y, col);
                });
            }
            solid(&mut p.s, &sh_cut(sh_e(20.0, 33.0, 14.0, 5.0), sh_r(0.0, 28.0, 40.0, 5.0)), ramp::IRON, SolidOpts::default().depth(2).no_spec());
            let mut x = 8;
            while x < 33 {
                let c = if (x + f as i32) % 4 != 0 { ramp::FIRE[2] } else { ramp::FIRE[4] };
                dots(&mut p.s, c, &[(x as f64, 32.0), ((x + 1) as f64, 33.0)]);
                x += 2;
            }
            dots(&mut p.s, ramp::FIRE[3], &[(13.0, 31.0), (19.0 + ff, 31.0), (26.0, 31.0), (22.0, 30.0)]);
            smoke(&mut p.front, 14.0, f, 0.0, 5, 31);
            smoke(&mut p.front, 26.0, f, 2.3, 8, 31);
            motes(&mut p.light, &mut p.front, rand, 6, &[hex(0xffb45a), hex(0xff7a1e)], [6.0, 20.0, 34.0, 31.0], f);
            true
        }
        "pantry_blue" => {
            shelf(&mut p.s, 34.0);
            solid(&mut p.s, &sh_l(2.8, &[(20.0, 17.0), (26.0, 17.0), (27.0, 24.0), (21.0, 28.0)]), PORCELAIN, SolidOpts::default().depth(1).no_spec());
            let jug = sh_p(&[(7.0, 34.0), (5.0, 28.0), (6.0, 22.0), (9.0, 17.0), (10.0, 14.0), (19.0, 14.0), (20.0, 17.0), (23.0, 22.0), (24.0, 28.0), (22.0, 34.0)]);
            solid(&mut p.s, &jug, PORCELAIN, SolidOpts::default().depth(3).no_spec());
            solid(&mut p.s, &sh_p(&[(10.0, 14.0), (5.5, 12.5), (9.0, 17.0)]), PORCELAIN, SolidOpts::default().depth(1).no_spec());
            cyl(&mut p.s, &jug, 5.0, 24.0, PORCELAIN, 3.4);
            each(&mut p.s, &sh_r(4.0, 24.0, 22.0, 3.0), |l, x, y| {
                if l.get(x, y) != TRANSPARENT {
                    l.set_i(x, y, if y == 24 { ramp::ROYAL[3] } else if y == 25 { ramp::ROYAL[2] } else { ramp::ROYAL[1] });
                }
            });
            dots(&mut p.s, PORCELAIN[4], &[(8.0, 20.0), (8.0, 21.0), (8.0, 29.0), (8.0, 30.0)]);
            solid(&mut p.s, &sh_e(14.5, 14.0, 5.2, 1.9), WHITE_SAUCE, SolidOpts::default().depth(1).no_spec());
            fill(&mut p.s, &sh_p(&[(10.5, 14.0), (13.5, 14.0), (13.0, 21.0), (11.5, 23.0), (10.5, 19.0)]), WHITE_SAUCE[2]);
            dots(&mut p.s, WHITE_SAUCE[4], &[(11.0, 15.0), (11.0, 16.0)]);
            solid(&mut p.s, &sh_l(1.8, &[(37.0, 1.5), (24.0, 6.0)]), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_e(21.5, 7.0, 3.6, 2.0), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            fill(&mut p.s, &sh_e(21.2, 6.8, 2.6, 1.2), WHITE_SAUCE[3]);
            path(&mut p.s, WHITE_SAUCE[3], &[(19.0, 8.0), (18.0 - ff, 10.0), (17.0, 11.0), (17.0, 13.0)]);
            garlic(&mut p.s, 31.0, 29.5, 4.8);
            garlic(&mut p.s, 24.5, 32.0, 3.6);
            solid(&mut p.s, &sh_p(&[(35.0, 34.0), (36.0, 31.0), (38.0, 34.0)]), GARLIC, SolidOpts::default().depth(1).no_spec());
            sparkle(Some(&mut p.light), &mut p.front, 5.0, 7.0 + ff, 2, hex(0xe4faff));
            motes(&mut p.light, &mut p.front, rand, 7, &[hex(0xffffff), hex(0xffd45a)], [3.0, 3.0, 37.0, 24.0], f);
            true
        }
        "preheat" => {
            glow(Some(&mut p.light), &mut p.back, 20.0, 32.0, 20.0, hex(0xff6a14), 0.8);
            let dome = sh_u(vec![
                sh_cut(sh_e(20.0, 28.0, 18.8, 19.0), sh_r(0.0, 28.0, 40.0, 21.0)),
                sh_r(1.2, 28.0, 37.6, 12.0),
            ]);
            solid(&mut p.s, &dome, OVEN_TAN, SolidOpts::default().depth(3).no_spec());
            each(&mut p.s, &dome, |l, x, y| {
                let row = y / 4;
                if y % 4 == 3 || (x + (row % 2) * 4) % 8 == 7 {
                    let cur = l.get(x, y);
                    l.set_i(x, y, mix(cur, OVEN_TAN[0], 0.5));
                }
            });
            let mouth_sh = arch(11.0, 21.0, 18.0, 19.0);
            fill(&mut p.s, &sh_cut(arch(9.0, 19.0, 22.0, 21.0), mouth_sh.clone()), hex(0x2a100c));
            path(&mut p.s, OVEN_TAN[3], &[(9.0, 27.0), (10.0, 23.0), (14.0, 20.0), (20.0, 19.0), (26.0, 20.0), (30.0, 23.0), (31.0, 27.0)]);
            gradient(
                &mut p.s,
                &mouth_sh,
                &[hex(0xfff6b0), hex(0xffcf3a), hex(0xff8a1e), hex(0xd4380c), hex(0x6a0c08)],
                |x, y| (x - 20.0).hypot((y - 39.0) * 0.9) / 19.0,
            );
            flame(Some(&mut p.light), &mut p.s, 14.0, 39.0, 7.0, 12.0, f, 0.0);
            flame(Some(&mut p.light), &mut p.s, 20.0, 39.0, 9.0, 17.0, 1 - f, 0.0);
            flame(Some(&mut p.light), &mut p.s, 26.0, 39.0, 7.0, 11.0, f, 0.0);
            solid(&mut p.s, &sh_c(20.0, 12.5, 5.6), ramp::GOLD, SolidOpts::default().depth(1));
            fill(&mut p.s, &sh_c(20.0, 12.5, 4.1), hex(0xfff4d8));
            for a in [-3.1_f64, -2.6, -2.1, -1.65] {
                dots(&mut p.s, INK, &[(20.0 + a.cos() * 3.3, 12.5 + a.sin() * 3.3)]);
            }
            let mut a = -1.35_f64;
            while a <= 0.5 {
                dots(&mut p.s, hex(0xe0301c), &[(20.0 + a.cos() * 3.3, 12.5 + a.sin() * 3.3)]);
                a += 0.27;
            }
            line(&mut p.s, 20.0, 12.5, 23.0, 11.0 + ff, INK);
            dots(&mut p.s, ramp::GOLD[2], &[(20.0, 12.0), (20.0, 13.0)]);
            flame(Some(&mut p.light), &mut p.front, 9.0, 36.0, 5.0, 15.0, f, -1.0);
            flame(Some(&mut p.light), &mut p.front, 31.0, 36.0, 5.0, 13.0, 1 - f, 1.0);
            bloom(&mut p.light, 20.0, 32.0, 11.0, hex(0xff7a14));
            motes(&mut p.light, &mut p.front, rand, 12, &[hex(0xffe27a), hex(0xff7a20), hex(0xffffff)], [3.0, 2.0, 37.0, 24.0], f);
            true
        }
        "second_oven" => {
            glow(Some(&mut p.light), &mut p.back, 20.0, 28.0, 20.0, hex(0xff7a14), 0.6);
            for (x, y, w, d, stack_key, ph) in [(1.5, 8.0, 17.0, 8.0, "smoke3.5", 0u8), (21.5, 13.0, 17.0, 6.0, "smoke30", 1u8)] {
                let cx = x + w / 2.0;
                let h = 38.0 - y;
                solid(&mut p.s, &sh_r(cx - 2.6, y - 7.0, 5.2, 9.0), ramp::IRON, SolidOpts::default().depth(1).no_spec());
                solid(&mut p.s, &sh_r(cx - 3.8, y - 8.0, 7.6, 2.4), ramp::IRON, SolidOpts::default().depth(1).no_spec());
                for dx in [-1.0, 1.0] {
                    solid(&mut p.s, &sh_r(cx + dx * (w / 2.0 - 2.0) - 2.0, 37.0, 4.0, 3.0), ramp::IRON, SolidOpts::default().depth(1).no_spec());
                }
                let body = arch(x, y, w, h);
                solid(&mut p.s, &body, ramp::IRON, SolidOpts::default().depth(3).no_spec());
                cyl(&mut p.s, &body, x, x + w, ramp::IRON, 3.2);
                let door = arch(x + 3.2, y + 7.0, w - 6.4, h - 11.0);
                fill(&mut p.s, &sh_cut(arch(x + 2.0, y + 5.8, w - 4.0, h - 8.8), door.clone()), ramp::BLACK[1]);
                let cols = if ph != 0 {
                    [hex(0xffffff), hex(0xfff0a0), hex(0xffc02a), hex(0xff7a14), hex(0x8c260c)]
                } else {
                    [hex(0xfff0a0), hex(0xffc02a), hex(0xff7a14), hex(0xc4260c), hex(0x4c0808)]
                };
                gradient(&mut p.s, &door, &cols, |px, py| (px - cx).hypot((py - 36.0) * 0.9) / (w * 0.8));
                flame(Some(&mut p.light), &mut p.s, cx - 2.6, 37.0, 5.0, 8.0 + d * 0.5, (f + ph) % 2, 0.0);
                flame(Some(&mut p.light), &mut p.s, cx + 2.4, 37.0, 5.0, 6.0 + d * 0.5, 1 - (f + ph) % 2, 0.0);
                solid(&mut p.s, &sh_r(cx - 2.4, y + 3.0, 4.8, 2.0), ramp::GOLD, SolidOpts::default().depth(1).no_spec());
                solid(&mut p.s, &sh_r(x + w - 6.4, y + 17.0, 5.4, 2.0), ramp::GOLD, SolidOpts::default().depth(1).no_spec());
                dots(&mut p.s, ramp::GOLD[4], &[(x + w - 6.0, y + 17.0)]);
                let ring = (w - 4.0) / 2.0;
                let rc = y + 5.8 + ring;
                for a in [-2.9_f64, -2.4, -1.9, -1.2, -0.7, -0.2] {
                    dots(&mut p.s, ramp::IRON[4], &[(cx + a.cos() * (ring + 0.6), rc + a.sin() * (ring + 0.6))]);
                }
                for ry in [rc + 4.0, rc + 9.0, rc + 14.0] {
                    dots(&mut p.s, ramp::IRON[4], &[(x + 1.5, ry), (x + w - 2.5, ry)]);
                }
                bloom(&mut p.light, cx, 31.0, 7.0, hex(0xff7a14));
                let mut sm_rand = Seeded::new(stack_key);
                motes(&mut p.light, &mut p.front, &mut sm_rand, 4, &[hex(0xffe27a), hex(0xff8a2a)], [cx - 3.0, y - 14.0, cx + 3.0, y - 8.0], f);
            }
            sparkle(Some(&mut p.light), &mut p.front, 20.0, 12.0 + ff, 2, hex(0xffd84a));
            motes(&mut p.light, &mut p.front, rand, 8, &[hex(0xffe27a), hex(0xff7a20)], [3.0, 4.0, 37.0, 30.0], f);
            true
        }
        "pantry_run" => {
            solid(&mut p.s, &sh_r(-2.0, 17.0, 44.0, 3.0), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_r(-2.0, 35.0, 44.0, 6.0), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            line(&mut p.s, 0.0, 17.0, 39.0, 17.0, ramp::WOOD[4]);
            line(&mut p.s, 0.0, 35.0, 39.0, 35.0, ramp::WOOD[4]);
            jar(&mut p.s, 3.0, 7.0, 8.0, 10.0, ramp::RED, Some(ramp::RED[1]));
            jar(&mut p.s, 13.0, 5.0, 7.0, 12.0, ramp::LEAF, Some(ramp::LEAF[1]));
            jar(&mut p.s, 24.0, 8.0, 9.0, 9.0, ramp::CHEESE, Some(ramp::CHEESE[1]));
            jar(&mut p.s, 34.0, 10.0, 7.0, 7.0, ramp::VIOLET, None);
            jar(&mut p.s, 2.0, 25.0, 9.0, 10.0, ramp::VIOLET, Some(ramp::VIOLET[1]));
            jar(&mut p.s, 12.0, 28.0, 6.0, 7.0, ramp::RED, None);
            let lift = if f != 0 { 1.0 } else { 0.0 };
            jar(&mut p.s, 16.0 - lift, 21.0 - lift, 9.0, 11.0, ramp::GOLD, Some(ramp::GOLD[1]));
            fill(&mut p.s, &sh_e(21.5, 35.5, 5.0, 1.0), ramp::WOOD[1]);
            solid(&mut p.s, &sh_l(7.0, &[(41.0, 27.0 - lift), (34.0, 25.0 - lift), (29.0, 24.0 - lift)]), ramp::ORANGE, SolidOpts::default().depth(2).no_spec());
            for (x, y) in [(36.0, 26.0), (38.0, 27.0), (33.0, 23.0)] {
                dots(&mut p.s, hex(0x9c3410), &[(x - lift, y - lift), (x + 1.0 - lift, y - lift)]);
            }
            solid(&mut p.s, &sh_e(26.0 - lift, 23.0 - lift, 5.4, 4.4), ramp::ORANGE, SolidOpts::default().depth(1));
            for dy in [-2.4, 0.0, 2.4] {
                solid(&mut p.s, &sh_e(21.4 - lift, 23.0 - lift + dy, 1.9, 1.5), ramp::ORANGE, SolidOpts::default().depth(1).no_spec());
            }
            for dy in [-1.0, 1.5] {
                dots(&mut p.s, hex(0xfffaf0), &[(19.6 - lift, 21.6 - lift + dy * 1.3)]);
            }
            line(&mut p.front, 31.0 + ff, 18.0, 39.0, 18.0, hex(0xe4ff9a));
            line(&mut p.front, 29.0 + ff * 2.0, 31.0, 38.0, 31.0, hex(0xe4ff9a));
            line(&mut p.front, 35.0, 34.0 - ff, 39.0, 34.0 - ff, hex(0xffffff));
            sparkle(Some(&mut p.light), &mut p.front, 20.0, 17.0 - ff, 1, hex(0xffffff));
            motes(&mut p.light, &mut p.front, rand, 5, &[hex(0xfff6a0)], [3.0, 3.0, 37.0, 16.0], f);
            true
        }
        "classic_pepperoni" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "orange",
                    x: 20.0,
                    y: -4.0,
                    tail: false,
                    head: CatHeadOpts { mood: "happy", whiskers: false, ..Default::default() },
                    ..Default::default()
                },
            );
            solid(&mut p.s, &sh_e(20.0, 33.0, 19.4, 9.6), ramp::CRUST, SolidOpts::default().depth(2));
            solid(&mut p.s, &sh_e(20.0, 32.6, 16.8, 7.6), ramp::CHEESE, SolidOpts::default().depth(2).no_edge().no_spec());
            for dx in [-1.0, 1.0] {
                solid(
                    &mut p.s,
                    &sh_e(20.0 + dx * 10.6, 25.0 + if dx > 0.0 { ff } else { 0.0 }, 3.6, 3.0),
                    ramp::ORANGE,
                    SolidOpts::default().depth(1).no_spec(),
                );
            }
            for (x, y, r) in [
                (9.0, 33.0, 3.2),
                (15.0, 29.0, 3.4),
                (22.0, 31.6, 3.6),
                (29.0, 29.0, 3.4),
                (32.0, 34.0, 3.0),
                (14.0, 36.0, 3.2),
                (24.0, 36.6, 3.2),
                (19.0, 26.4, 2.6),
            ] {
                pep(&mut p.s, x, y, r);
            }
            for (x, y) in [(17.0, 33.0), (27.0, 32.0), (11.0, 30.0)] {
                dots(&mut p.s, ramp::CHEESE[4], &[(x, y), (x + 1.0, y)]);
            }
            for (x, y) in [(16.0, 28.0), (30.0, 28.0), (23.0, 30.4)] {
                p.front.set(x, y, hex(0xffffff));
            }
            sparkle(Some(&mut p.light), &mut p.front, 6.0, 8.0 + ff, 2, hex(0xffe9a8));
            motes(&mut p.light, &mut p.front, rand, 5, &[hex(0xffd45a), hex(0xff7a1e)], [3.0, 3.0, 37.0, 20.0], f);
            true
        }
        "daily_special" => {
            glow(Some(&mut p.light), &mut p.back, 20.0, 18.0, 17.0, hex(0xffd878), 0.35);
            solid(&mut p.s, &sh_l(2.4, &[(11.0, 28.0), (5.0, 38.0)]), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_l(2.4, &[(29.0, 28.0), (35.0, 38.0)]), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_r(5.0, 2.0, 30.0, 28.0), ramp::WOOD, SolidOpts::default().depth(2).no_spec());
            solid(&mut p.s, &sh_r(8.0, 5.0, 24.0, 22.0), SLATE, SolidOpts::default().depth(2).no_edge().no_spec());
            for (x, y) in [(10.0, 8.0), (27.0, 24.0), (12.0, 23.0), (26.0, 9.0)] {
                dots(&mut p.s, SLATE[3], &[(x, y), (x + 1.0, y)]);
            }
            fill(&mut p.s, &sh_cut(sh_e(20.0, 14.4, 9.0, 7.6), sh_e(20.0, 14.4, 7.6, 6.2)), hex(0xf6f4ea));
            for (x, y) in [(16.4, 12.6), (22.8, 13.6)] {
                fill(&mut p.s, &sh_cut(sh_e(x, y, 2.6, 2.2), sh_e(x, y, 1.4, 1.1)), hex(0xf27a68));
                fill(&mut p.s, &sh_e(x, y, 1.2, 1.0), hex(0xf27a68));
            }
            for (x, y) in [(19.6, 17.4), (24.0, 17.0), (15.4, 16.8)] {
                fill(&mut p.s, &sh_e(x, y, 1.5, 1.2), hex(0xffffff));
            }
            path(&mut p.s, hex(0x7adc6a), &[(18.0, 10.2), (20.0, 9.6), (22.0, 10.4), (21.0, 11.6), (19.6, 11.4)]);
            path(&mut p.s, hex(0xffe27a), &[(11.0, 24.0), (14.0, 25.0), (17.0, 24.0), (20.0, 25.0), (23.0, 24.0), (26.0, 25.0), (29.0, 24.0)]);
            dots(&mut p.s, hex(0xf6f4ea), &[(10.0, 7.0), (30.0, 7.0), (30.0, 25.0 - ff)]);
            solid(&mut p.s, &sh_p(&[(27.0, 8.0), (31.0, 8.0), (29.0, 17.0), (33.0, 17.0), (30.0, 13.0)]), ramp::RED, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_p(&[(30.0, 8.0), (34.0, 8.0), (36.6, 17.0), (33.0, 14.4)]), ramp::RED, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_c(31.4, 6.4, 5.2), ramp::RED, SolidOpts::default().depth(1).no_spec());
            solid(
                &mut p.s,
                &sh_p(&[
                    (31.4, 2.6),
                    (32.6, 5.2),
                    (35.4, 5.4),
                    (33.2, 7.2),
                    (34.0, 10.0),
                    (31.4, 8.4),
                    (28.8, 10.0),
                    (29.6, 7.2),
                    (27.4, 5.4),
                    (30.2, 5.2),
                ]),
                ramp::GOLD,
                SolidOpts::default().depth(1).no_spec(),
            );
            sparkle(Some(&mut p.light), &mut p.front, 5.0, 5.0 + ff, 2, hex(0xfff6cc));
            sparkle(Some(&mut p.light), &mut p.front, 36.0, 24.0 - ff, 2, hex(0xfff6cc));
            sparkle(Some(&mut p.light), &mut p.front, 4.0, 26.0 + ff, 1, hex(0xffffff));
            motes(&mut p.light, &mut p.front, rand, 6, &[hex(0xfff6a0), hex(0xffd45a)], [3.0, 3.0, 37.0, 34.0], f);
            true
        }
        "build_your_own" => {
            solid(&mut p.s, &sh_e(20.0, 32.4, 17.6, 7.4), ramp::DOUGH, SolidOpts::default().depth(2));
            solid(&mut p.s, &sh_e(20.0, 32.2, 14.8, 5.4), ramp::SAUCE, SolidOpts::default().depth(2).no_edge().no_spec());
            for (x, y) in [(11.0, 32.0), (22.0, 30.0), (29.0, 33.0), (16.0, 35.0), (8.0, 31.4)] {
                dots(&mut p.s, ramp::SAUCE[3], &[(x, y), (x + 1.0, y)]);
            }
            line(&mut p.s, 6.0, 35.0, 9.0, 37.0, ramp::DOUGH[4]);
            let topping = |g: &mut Layer, kind: &str, x: f64, y: f64, r: f64| match kind {
                "pep" => pep(g, x, y, r + 0.8),
                "olive" => {
                    solid(g, &sh_e(x, y, r, r * 0.85), OLIVE, SolidOpts::default().depth(1).no_spec());
                    dots(g, ramp::CHEESE[3], &[(x, y)]);
                }
                "pepper" => {
                    solid(g, &sh_e(x, y, r + 0.4, r), ramp::LEAF, SolidOpts::default().depth(1).no_spec());
                    dots(g, ramp::LEAF[0], &[(x, y), (x + 1.0, y)]);
                }
                _ => {
                    solid(g, &sh_cut(sh_e(x, y, r + 0.6, r), sh_r(x - r - 1.0, y + r * 0.3, r * 2.0 + 2.0, r)), ramp::DOUGH, SolidOpts::default().depth(1).no_spec());
                    fill(g, &sh_r(x - 0.6, y + r * 0.3, 1.6, r * 0.9), ramp::CREAM[3]);
                    dots(g, ramp::DOUGH[1], &[(x - 1.0, y - 1.0), (x + 1.0, y)]);
                }
            };
            for (x, kind) in [(5.4, "pep"), (14.9, "olive"), (24.7, "pepper"), (34.5, "mush")] {
                bowl(&mut p.s, x, 11.4, 4.2, 1.6, 5.0, ramp::STEEL, hex(0x202838));
                for (dx, dy) in [(-2.2, -0.8), (2.2, -0.6), (0.0, -2.4)] {
                    topping(&mut p.s, kind, x + dx, 10.2 + dy, 2.0);
                }
                lip(&mut p.s, x, 11.4, 4.2, 1.6, ramp::STEEL[3], Some(ramp::STEEL[2]));
            }
            for (kind, a, b, lag) in [
                ("pep", (5.6, 12.0), (12.0, 32.0), 0.0),
                ("olive", (15.4, 12.0), (20.0, 33.0), 0.04),
                ("pepper", (24.8, 12.0), (27.0, 31.0), -0.04),
                ("mush", (34.4, 12.0), (32.0, 33.0), 0.02),
            ] {
                let t = (if f != 0 { 0.6 } else { 0.34 }) + lag;
                let x = a.0 + (b.0 - a.0) * t;
                let y = a.1 + (b.1 - a.1) * t - (t * PI).sin() * 3.0;
                path(
                    &mut p.front,
                    hex(0xd8e8ff),
                    &[
                        (x - (b.0 - a.0) * 0.2, y - (b.1 - a.1) * 0.2 - 2.0),
                        (x - (b.0 - a.0) * 0.08, y - (b.1 - a.1) * 0.08 - 0.6),
                    ],
                );
                topping(&mut p.s, kind, x, y, 2.4);
            }
            pep(&mut p.s, 10.4, 33.6, 3.0);
            topping(&mut p.s, "olive", 24.4, 34.6, 2.0);
            topping(&mut p.s, "pepper", 30.0, 31.0, 2.0);
            sparkle(Some(&mut p.light), &mut p.front, 20.0, 21.0 - ff, 1, hex(0xfff6cc));
            sparkle(Some(&mut p.light), &mut p.front, 37.0, 24.0 + ff, 1, hex(0xfff6cc));
            motes(&mut p.light, &mut p.front, rand, 6, &[hex(0xfff6a0), hex(0xff9a4a)], [3.0, 15.0, 37.0, 38.0], f);
            true
        }
        "house_salad" => {
            bowl(&mut p.s, 20.0, 28.0, 16.0, 3.6, 8.0, ramp::WOOD, hex(0x2a0f06));
            let heap = sh_cut(sh_e(20.0, 29.0, 15.6, 20.0), sh_r(0.0, 29.0, 40.0, 16.0));
            solid(&mut p.s, &heap, ramp::EMERALD, SolidOpts::default().depth(3).no_spec());
            for (x, y, a, len, rmp) in [
                (14.0, 17.0, -1.9, 9.0, ramp::EMERALD),
                (20.0, 14.0, -1.57, 10.0, ramp::LEAF),
                (26.0, 17.0, -1.2, 9.0, ramp::EMERALD),
                (9.0, 21.0, -2.5, 8.0, ramp::LEAF),
                (31.0, 21.0, -0.6, 8.0, ramp::LEAF),
                (13.0, 23.0, -2.2, 8.0, ramp::OLIVE),
                (20.0, 20.0, -1.7, 9.0, ramp::OLIVE),
                (27.0, 23.0, -1.0, 8.0, ramp::OLIVE),
                (7.0, 26.0, -2.8, 7.0, ramp::EMERALD),
                (33.0, 26.0, -0.3, 7.0, ramp::EMERALD),
                (16.0, 26.0, -2.4, 7.0, ramp::LEAF),
                (24.0, 27.0, -0.8, 7.0, ramp::LEAF),
            ] {
                leaf(&mut p.s, x, y, len + if f != 0 && x > 20.0 { 0.6 } else { 0.0 }, a, rmp);
            }
            for (x, y, a) in [(12.4, 20.4, -0.5), (28.0, 18.6, 0.5), (21.0, 25.6, 0.0)] {
                let pts = turn(x, y, a, &[(-3.6, 0.0), (0.0, -2.8), (3.6, 0.0), (0.0, 1.9)]);
                solid(&mut p.s, &sh_p(&pts), ramp::RED, SolidOpts::default().depth(1).no_spec());
                dots(&mut p.s, ramp::RED[4], &[(x - 1.6, y - 1.0)]);
            }
            for (x, y) in [(18.0, 17.6), (26.0, 24.0)] {
                fill(&mut p.s, &sh_cut(sh_e(x, y, 3.0, 2.4), sh_e(x, y, 1.5, 1.1)), hex(0xd85a9c));
            }
            for (x, y) in [(9.6, 25.0), (22.6, 15.6), (31.0, 24.4)] {
                solid(&mut p.s, &sh_e(x, y, 2.6, 2.0), ramp::ORANGE, SolidOpts::default().depth(1).no_spec());
                dots(&mut p.s, ramp::ORANGE[4], &[(x - 1.0, y - 1.0)]);
                dots(&mut p.s, ramp::ORANGE[1], &[(x + 1.0, y)]);
            }
            for (x, y) in [(15.4, 25.4), (29.0, 28.4), (19.0, 21.4)] {
                solid(&mut p.s, &sh_e(x, y, 2.7, 2.1), ramp::OLIVE, SolidOpts::default().depth(1).no_spec());
                fill(&mut p.s, &sh_e(x, y, 1.6, 1.2), hex(0xe8f6b0));
                dots(&mut p.s, ramp::OLIVE[1], &[(x, y)]);
            }
            lip(&mut p.s, 20.0, 28.0, 16.0, 3.6, ramp::WOOD[4], Some(ramp::WOOD[3]));
            path(&mut p.s, hex(0xfffbe8), &[(10.0, 22.6), (14.0, 21.4), (18.0, 23.0), (22.0, 21.4), (26.0, 23.0), (30.0, 21.6)]);
            dots(&mut p.s, hex(0xffffff), &[(14.0, 21.0), (22.0, 21.0)]);
            solid(&mut p.s, &sh_p(&[(34.0, 4.0 + ff), (36.0, 8.0 + ff), (34.0, 10.4 + ff), (32.0, 8.0 + ff)]), ramp::FROST, SolidOpts::default().depth(1).no_spec());
            dots(&mut p.s, hex(0xffffff), &[(33.0, 7.0 + ff)]);
            sparkle(Some(&mut p.light), &mut p.front, 5.0, 10.0 + ff, 2, hex(0xe4ff9a));
            sparkle(Some(&mut p.light), &mut p.front, 35.0, 15.0 - ff, 1, hex(0xffffff));
            motes(&mut p.light, &mut p.front, rand, 6, &[hex(0xe4ff7a), hex(0xffffff)], [3.0, 3.0, 37.0, 16.0], f);
            true
        }
        "curdle" => {
            glow(Some(&mut p.light), &mut p.back, 20.0, 18.0, 16.0, hex(0xc8f0ff), 0.45);
            let fur_rmp = ramp::ORANGE;
            solid(&mut p.s, &sh_u(vec![sh_e(20.0, 15.4, 7.8, 7.2), sh_r(13.0, 15.0, 14.0, 12.0)]), fur_rmp, SolidOpts::default().depth(2));
            for (x, y, r) in [(11.6, 8.4, 2.9), (16.6, 4.4, 2.9), (23.4, 4.4, 2.9), (28.4, 8.4, 2.9)] {
                solid(&mut p.s, &sh_e(x, y, r, r + 0.8), fur_rmp, SolidOpts::default().depth(1).no_spec());
                solid(&mut p.s, &sh_e(x, y + 0.6, 1.4, 1.5), ramp::PINK, SolidOpts::default().depth(1).no_spec().no_edge());
            }
            solid(&mut p.s, &sh_u(vec![sh_e(20.0, 17.4, 4.0, 3.2), sh_e(20.0, 15.0, 3.0, 2.0)]), ramp::PINK, SolidOpts::default().depth(1).no_spec().no_edge());
            dots(&mut p.s, ramp::PINK[4], &[(18.6, 15.8)]);
            path(&mut p.s, ramp::ORANGE[1], &[(13.0, 11.6), (14.6, 9.6)]);
            path(&mut p.s, ramp::ORANGE[1], &[(27.0, 11.6), (25.4, 9.6)]);
            solid(&mut p.s, &sh_r(0.0, 29.0, 40.0, 12.0), CURD, SolidOpts::default().depth(2).no_spec());
            let lumps = [
                (5.0, 27.4, 5.4, 4.6),
                (14.0, 23.8, 6.0, 5.4),
                (22.6, 25.4, 5.6, 5.0),
                (31.0, 22.8, 6.0, 5.4),
                (37.0, 27.4, 4.6, 4.4),
                (9.0, 32.0, 5.0, 4.0),
                (18.0, 31.0, 5.6, 4.6),
                (28.0, 30.0, 5.4, 4.6),
                (35.0, 33.0, 4.6, 4.0),
                (3.0, 36.0, 4.4, 3.6),
                (13.0, 37.0, 5.0, 3.6),
                (24.0, 37.0, 5.2, 3.6),
                (32.0, 38.0, 5.0, 3.0),
            ];
            for (x, y, rx, ry) in lumps {
                solid(&mut p.s, &sh_e(x, y + if f != 0 && x > 20.0 { -0.6 } else { 0.0 }, rx, ry), CURD, SolidOpts::default().depth(2).no_spec());
                dots(&mut p.s, CURD[4], &[(x - rx * 0.4, y - ry * 0.5), (x - rx * 0.4 + 1.0, y - ry * 0.5)]);
            }
            for (x, y, len) in [(8.0, 29.0, 6.0), (20.0, 31.0, 4.0), (27.0, 27.0, 5.0), (34.0, 28.0, 6.0)] {
                solid(&mut p.s, &sh_l(2.2, &[(x, y), (x, y + len + ff)]), CURD, SolidOpts::default().depth(1).no_spec().no_edge());
                solid(&mut p.s, &sh_e(x, y + len + 1.0 + ff, 1.6, 1.8), CURD, SolidOpts::default().depth(1).no_spec().no_edge());
            }
            let glass = sh_p(&turn(8.0, 7.6, 2.2, &[(-3.8, -5.0), (3.8, -5.0), (3.0, 5.0), (-3.0, 5.0)]));
            solid(&mut p.s, &glass, ramp::FROST, SolidOpts::default().depth(1).no_spec());
            fill(&mut p.s, &sh_p(&turn(8.0, 7.6, 2.2, &[(-2.8, -4.4), (2.8, -4.4), (3.0, 0.4), (-3.0, 0.4)])), WHITE_SAUCE[3]);
            path(&mut p.s, ramp::FROST[4], &turn(8.0, 7.6, 2.2, &[(-3.0, 4.0), (-3.0, -4.0)]));
            path(&mut p.s, WHITE_SAUCE[3], &[(12.0, 11.0), (13.4, 14.0), (13.6 + ff, 17.0), (13.4, 19.6)]);
            path(&mut p.s, hex(0xffffff), &[(11.6, 11.4), (12.6, 14.6)]);
            for (x, y, r) in [(4.0, 20.0, 1.6), (33.0, 14.0, 2.0), (36.0, 19.0, 1.4), (28.0, 18.0, 1.2), (8.0, 24.0, 1.2), (37.6, 23.0, 1.2)] {
                let dy = if f != 0 && x > 20.0 { -1.0 } else { 0.0 };
                solid(&mut p.s, &sh_e(x, y + dy, r, r * 1.2), CURD, SolidOpts::default().depth(1).no_spec());
            }
            sparkle(Some(&mut p.light), &mut p.front, 34.0, 6.0 + ff, 2, hex(0xffffff));
            sparkle(Some(&mut p.light), &mut p.front, 4.0, 15.0 - ff, 1, hex(0xe4faff));
            motes(&mut p.light, &mut p.front, rand, 7, &[hex(0xffffff), hex(0xc8f0ff)], [3.0, 3.0, 37.0, 26.0], f);
            true
        }
        "greek_salad" => {
            bloom(&mut p.light, 20.0, 21.0, 20.0, hex(0xcfeaff));
            each(&mut p.back, &sh_cut(sh_c(20.0, 21.0, 19.6), sh_c(20.0, 21.0, 18.5)), |l, x, y| {
                if (x + y + f as i32) % 2 == 0 {
                    l.set_i(x, y, hex(0xe8f8ff));
                }
            });
            solid(&mut p.s, &sh_e(20.0, 21.6, 16.8, 16.2), PORCELAIN, SolidOpts::default().depth(2));
            each(&mut p.s, &sh_cut(sh_e(20.0, 21.6, 15.2, 14.6), sh_e(20.0, 21.6, 13.4, 12.8)), |l, x, y| {
                if l.get(x, y) != TRANSPARENT {
                    l.set_i(x, y, if (x + y) % 2 != 0 { ramp::ROYAL[3] } else { ramp::ROYAL[1] });
                }
            });
            solid(&mut p.s, &sh_e(20.0, 21.6, 12.8, 12.2), ramp::EMERALD, SolidOpts::default().depth(2).no_edge().no_spec());
            for (x, y, a, len, rmp) in [
                (9.0, 17.0, -0.5, 7.0, ramp::LEAF),
                (31.0, 16.0, 2.8, 7.0, ramp::LEAF),
                (10.0, 27.0, 0.6, 7.0, ramp::LEAF),
                (30.0, 28.0, 2.4, 7.0, ramp::LEAF),
                (14.0, 31.0, -1.1, 6.0, ramp::OLIVE),
                (26.0, 31.0, -2.0, 6.0, ramp::OLIVE),
            ] {
                leaf(&mut p.s, x, y, len, a, rmp);
            }
            for (x, y, a) in [(10.8, 20.4, -0.5), (29.4, 20.6, 0.5), (20.0, 30.4, 0.0)] {
                let pts = turn(x, y, a, &[(-3.6, 0.0), (0.0, -2.8), (3.6, 0.0), (0.0, 2.0)]);
                solid(&mut p.s, &sh_p(&pts), ramp::RED, SolidOpts::default().depth(1).no_spec());
                dots(&mut p.s, ramp::RED[4], &[(x - 1.6, y - 1.0)]);
            }
            for (x, y) in [(13.6, 27.4), (26.6, 27.6), (14.0, 13.4)] {
                solid(&mut p.s, &sh_e(x, y, 2.7, 2.4), ramp::OLIVE, SolidOpts::default().depth(1).no_spec());
                fill(&mut p.s, &sh_e(x, y, 1.5, 1.3), hex(0xe8f6b0));
            }
            for (x, y) in [(26.4, 13.4), (10.0, 25.0)] {
                fill(&mut p.s, &sh_cut(sh_e(x, y, 3.0, 2.3), sh_e(x, y, 1.5, 1.1)), hex(0xd85a9c));
            }
            solid(&mut p.s, &sh_l(2.2, &[(28.0, 24.0), (30.4, 25.4), (31.4, 28.0)]), PEPPER, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_l(2.2, &[(10.0, 15.6), (8.6, 19.6), (10.0, 22.0)]), PEPPER, SolidOpts::default().depth(1).no_spec());
            for (x, y) in [(16.4, 30.4), (24.0, 30.6), (12.0, 23.4), (29.4, 16.6)] {
                solid(&mut p.s, &sh_e(x, y, 2.2, 1.9), OLIVE, SolidOpts::default().depth(1).no_spec());
                dots(&mut p.s, OLIVE[4], &[(x - 1.0, y - 1.0)]);
            }
            fill(&mut p.s, &sh_p(&[(20.0, 12.6), (27.0, 16.0), (20.0, 19.6), (13.0, 16.0)]), FETA[3]);
            fill(&mut p.s, &sh_p(&[(13.0, 16.4), (20.0, 20.0), (20.0, 28.4), (13.0, 24.8)]), FETA[2]);
            fill(&mut p.s, &sh_p(&[(20.4, 20.0), (27.0, 16.4), (27.0, 24.8), (20.4, 28.4)]), FETA[1]);
            path(&mut p.s, FETA[0], &[(13.0, 16.4), (13.0, 24.8), (20.0, 28.4), (27.0, 24.8), (27.0, 16.4)]);
            path(&mut p.s, FETA[0], &[(20.0, 20.0), (20.0, 28.4)]);
            path(&mut p.s, FETA[4], &[(13.6, 16.0), (20.0, 12.8), (26.4, 16.0)]);
            dots(&mut p.s, FETA[1], &[(16.0, 22.0), (17.0, 25.0), (23.0, 23.0), (24.0, 26.0)]);
            dots(&mut p.s, FETA[1], &[(19.0, 15.0), (21.0, 17.0), (16.0, 15.6)]);
            dots(&mut p.s, FETA[2], &[(22.4, 31.4), (27.6, 21.4)]);
            for (x, y, a) in [(19.6_f64, 14.4_f64, -1.9_f64), (23.4, 15.0, -1.1)] {
                path(&mut p.s, ramp::LEAF[3], &[(x, y), (x + a.cos() * 3.4, y + a.sin() * 3.4)]);
                dots(
                    &mut p.s,
                    ramp::LEAF[4],
                    &[(x + (a - 0.7).cos() * 4.0, y + (a - 0.7).sin() * 4.0), (x + (a + 0.7).cos() * 4.0, y + (a + 0.7).sin() * 4.0)],
                );
            }
            for d in [-1.0, 1.0] {
                let px = 20.0 + d * 16.4;
                let py = 28.4 + if d > 0.0 { ff } else { 0.0 };
                solid(&mut p.s, &sh_l(3.8, &[(20.0 + d * 22.0, 40.0), (20.0 + d * 19.0, 34.0), (px + d * 1.4, py + 2.0)]), ramp::CREAM, SolidOpts::default().depth(1).no_spec());
                solid(&mut p.s, &sh_e(px, py, 3.6, 3.2), ramp::CREAM, SolidOpts::default().depth(1));
                for dy in [-2.2, 0.0, 2.2] {
                    solid(&mut p.s, &sh_e(px - d * 3.0, py + dy, 1.5, 1.3), ramp::CREAM, SolidOpts::default().depth(1).no_spec());
                }
            }
            sparkle(Some(&mut p.light), &mut p.front, 5.0, 6.0 + ff, 2, hex(0xffffff));
            sparkle(Some(&mut p.light), &mut p.front, 36.0, 7.0 - ff, 2, hex(0xd8f0ff));
            motes(&mut p.light, &mut p.front, rand, 5, &[hex(0xffffff), hex(0xcfeaff)], [3.0, 3.0, 37.0, 12.0], f);
            true
        }
        "the_penny" => {
            solid(&mut p.s, &sh_e(20.0, 29.6, 19.8, 10.8), ramp::IRON, SolidOpts::default().depth(2).no_spec());
            solid(&mut p.s, &sh_e(20.0, 28.4, 18.4, 10.2), ramp::CRUST, SolidOpts::default().depth(2));
            solid(&mut p.s, &sh_e(20.0, 28.2, 15.8, 8.0), ramp::CHEESE, SolidOpts::default().depth(2).no_edge().no_spec());
            for (x, y) in [(9.0, 29.0), (31.0, 31.0), (24.0, 35.0), (14.0, 34.4)] {
                dots(&mut p.s, ramp::CHEESE[4], &[(x, y), (x + 1.0, y)]);
            }
            for (x, y) in [(8.4, 27.6), (31.4, 27.8), (19.4, 22.2), (22.0, 34.4)] {
                solid(&mut p.s, &sh_e(x, y, 3.4, 2.2), PORK, SolidOpts::default().depth(1).no_spec());
                for (dx, dy) in [(-2, -1), (0, 0), (2, 1), (-1, 1)] {
                    let c = if (dx + 4) % 2 != 0 { PORK[4] } else { PORK[3] };
                    line(&mut p.s, x + dx as f64 - 1.0, y + dy as f64, x + dx as f64 + 1.0, y + dy as f64 - 1.0, c);
                }
            }
            for (x, y) in [(16.4, 25.6), (24.6, 25.2), (12.6, 31.6), (28.4, 32.0), (20.4, 29.6)] {
                solid(
                    &mut p.s,
                    &sh_p(&[(x - 3.0, y - 0.6), (x - 1.2, y - 2.2), (x + 2.0, y - 1.8), (x + 3.0, y + 0.4), (x + 1.0, y + 2.2), (x - 2.0, y + 1.8)]),
                    SAUSAGE,
                    SolidOpts::default().depth(1).no_spec(),
                );
                dots(&mut p.s, SAUSAGE[4], &[(x - 1.0, y - 1.0), (x + 1.0, y + 1.0)]);
            }
            for (x, y, d) in [(13.0, 27.6, 1.0), (27.6, 28.2, -1.0), (20.4, 33.0, 1.0)] {
                let strip = sh_l(2.8, &[(x - 5.0 * d, y - 1.2), (x - 2.4 * d, y + 0.8), (x + 0.8 * d, y - 1.0), (x + 4.6 * d, y + 0.8)]);
                solid(&mut p.s, &strip, BACON, SolidOpts::default().depth(1).no_spec());
                each(&mut p.s, &strip, |l, px, py| {
                    if (px + py) % 4 < 2 {
                        l.set_i(px, py, FAT[2]);
                    }
                });
            }
            for (x, y, r) in [(10.2, 31.0, 3.0), (29.4, 25.8, 3.1), (16.8, 22.4, 2.9), (24.4, 30.0, 3.0), (22.4, 22.6, 2.5)] {
                pep(&mut p.s, x, y, r);
            }
            for (x, y) in [(9.6, 30.4), (28.6, 25.2), (16.0, 21.8), (23.6, 29.4)] {
                p.front.set(x + ff, y, hex(0xffffff));
            }
            vapor(&mut p.front, 20.0, 16.0, f, 3);
            solid(&mut p.s, &sh_c(33.0, 8.0, 5.4), COPPER, SolidOpts::default().depth(2));
            fill(&mut p.s, &sh_cut(sh_c(33.0, 8.0, 4.0), sh_c(33.0, 8.0, 3.0)), COPPER[3]);
            fill(&mut p.s, &sh_c(33.0, 8.0, 2.6), COPPER[2]);
            dots(&mut p.s, COPPER[0], &[(33.0, 6.0), (34.0, 6.0), (34.0, 7.0), (34.0, 8.0), (33.0, 9.0), (32.0, 10.0), (33.0, 10.0)]);
            sparkle(Some(&mut p.light), &mut p.front, 29.0, 4.0 + ff, 2 + f as i32, hex(0xfff0d0));
            bloom(&mut p.light, 33.0, 8.0, 6.0, hex(0xff9a4a));
            motes(&mut p.light, &mut p.front, rand, 6, &[hex(0xffd45a), hex(0xff9a4a)], [3.0, 3.0, 26.0, 14.0], f);
            true
        }
        "classic_cheese" => {
            solid(&mut p.s, &sh_e(29.0, 39.0, 16.0, 6.6), ramp::CRUST, SolidOpts::default().depth(2));
            solid(&mut p.s, &sh_e(29.0, 38.6, 13.6, 4.8), ramp::CHEESE, SolidOpts::default().depth(2).no_edge().no_spec());
            for (x, y) in [(22.0, 37.0), (30.0, 39.0), (36.0, 37.0)] {
                dots(&mut p.s, ramp::CHEESE[4], &[(x, y), (x + 1.0, y)]);
            }
            cat(
                p,
                f,
                CatOpts {
                    coat: "cream",
                    x: 10.0,
                    head: CatHeadOpts { mood: "happy", whiskers: false, ..Default::default() },
                    ..Default::default()
                },
            );
            solid(&mut p.s, &sh_l(3.4, &[(16.0, 30.0), (21.0, 26.4), (26.0, 21.0)]), ramp::CREAM, SolidOpts::default().depth(1).no_spec());
            cheese_slice(&mut p.s, 31.0, 15.0 - ff, 13.0, 0.0);
            solid(&mut p.s, &sh_e(27.0, 20.6 - ff, 3.4, 3.0), ramp::CREAM, SolidOpts::default().depth(1).no_spec());
            for dy in [-1.4, 0.4] {
                dots(&mut p.s, ramp::CREAM[1], &[(28.2, 20.0 + dy - ff)]);
            }
            let sag = if f != 0 { 1.0 } else { 0.0 };
            path(&mut p.s, ramp::CHEESE[4], &[(31.0, 25.4 - ff), (31.0 + sag, 29.0), (30.4, 33.0), (30.4, 37.0)]);
            path(&mut p.s, ramp::CHEESE[3], &[(34.8, 21.0 - ff), (36.6 + sag, 26.0), (35.6, 31.0), (35.0, 37.0)]);
            path(&mut p.s, ramp::CHEESE[3], &[(27.6, 22.6 - ff), (29.0 - sag, 27.0), (28.0, 32.0), (27.4, 37.0)]);
            dots(&mut p.s, hex(0xffffff), &[(31.0, 28.0 - ff), (36.0, 26.0), (28.0, 29.0)]);
            sparkle(Some(&mut p.light), &mut p.front, 37.0, 6.0 + ff, 2, hex(0xffffff));
            motes(&mut p.light, &mut p.front, rand, 5, &[hex(0xfff6c0), hex(0xffe27a)], [22.0, 3.0, 38.0, 12.0], f);
            true
        }
        "breakfast_pizza" => {
            solid(&mut p.s, &sh_e(20.0, 28.0, 18.8, 11.4), ramp::CRUST, SolidOpts::default().depth(2));
            solid(&mut p.s, &sh_e(20.0, 27.6, 16.2, 9.2), ramp::CHEESE, SolidOpts::default().depth(2).no_edge().no_spec());
            for (x, y) in [(9.0, 28.0), (31.0, 30.0), (14.0, 34.0), (27.0, 22.0)] {
                dots(&mut p.s, ramp::CHEESE[4], &[(x, y), (x + 1.0, y)]);
            }
            for (x, y, r) in [(10.4, 27.0, 3.0), (30.0, 27.0, 3.2), (15.0, 21.4, 2.6), (27.0, 33.4, 3.2), (12.6, 33.0, 2.6), (31.6, 32.0, 2.2)] {
                solid(&mut p.s, &sh_e(x, y, r, r * 0.72), GRAVY, SolidOpts::default().depth(1).no_spec());
                dots(&mut p.s, GRAVY[0], &[(x - 1.0, y), (x + 1.0, y - 1.0)]);
            }
            for (x, y, d) in [(10.0, 22.6, 1.0), (30.0, 22.6, -1.0)] {
                let strip = sh_l(2.8, &[(x - 4.0 * d, y + 2.0), (x - 1.0 * d, y), (x + 2.0 * d, y - 1.4), (x + 5.0 * d, y - 3.0)]);
                solid(&mut p.s, &strip, BACON, SolidOpts::default().depth(1).no_spec());
                each(&mut p.s, &strip, |l, px, py| {
                    if (px + py) % 4 < 2 {
                        l.set_i(px, py, FAT[2]);
                    }
                });
            }
            for (x, y) in [(17.0, 33.0), (25.0, 20.0), (13.6, 25.6), (21.0, 35.0), (32.4, 28.0)] {
                solid(&mut p.s, &sh_e(x, y, 1.9, 1.5), SAUSAGE, SolidOpts::default().depth(1).no_spec());
                dots(&mut p.s, SAUSAGE[4], &[(x - 1.0, y - 1.0)]);
            }
            let white = sh_u(vec![
                sh_e(19.0, 25.4, 6.0, 4.8),
                sh_e(14.6, 27.6, 3.4, 3.0),
                sh_e(24.6, 22.6, 3.8, 3.0),
                sh_e(24.0, 28.4, 4.2, 3.2),
                sh_e(16.4, 22.4, 3.0, 2.4),
            ]);
            solid(&mut p.s, &white, ramp::WHITE, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_e(21.0, 26.0, 3.0, 2.7), ramp::GOLD, SolidOpts::default().depth(1).no_spec());
            fill(&mut p.s, &sh_e(21.4, 26.4, 1.8, 1.5), ramp::ORANGE[2]);
            dots(&mut p.s, hex(0xffffff), &[(19.6, 25.0), (19.0, 26.0)]);
            p.front.set(31.0, 26.0 + ff, hex(0xffffff));
            vapor(&mut p.front, 20.0, 16.0, f, 3);
            sparkle(Some(&mut p.light), &mut p.front, 5.0, 8.0 + ff, 2, hex(0xffffff));
            sparkle(Some(&mut p.light), &mut p.front, 35.0, 10.0 - ff, 1, hex(0xfff6cc));
            motes(&mut p.light, &mut p.front, rand, 5, &[hex(0xfff6c0), hex(0xffe27a)], [3.0, 3.0, 37.0, 18.0], f);
            true
        }
        _ => false,
    }
}
