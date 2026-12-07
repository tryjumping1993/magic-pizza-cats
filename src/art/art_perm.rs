//! Enchantments and ability cats (`kds_cards_art_perm.js`).

use std::f64::consts::{PI, TAU};

use super::pix::*;

fn counter(g: &mut Layer, y: f64) {
    solid(g, &sh_r(-2.0, y, 44.0, 40.0 - y + 2.0), ramp::WOOD, SolidOpts::default().no_edge().no_spec().depth(1));
    line(g, 0.0, y, 39.0, y, ramp::WOOD[4]);
    line(g, 0.0, y + 1.0, 39.0, y + 1.0, ramp::WOOD[3]);
    for (x, yy, n) in [(3.0, y + 3.0, 8.0), (20.0, y + 4.0, 10.0), (30.0, y + 2.0, 7.0)] {
        line(g, x, yy, x + n, yy, ramp::WOOD[1]);
    }
}

fn chef_hat(s: &mut Layer, x: f64, y: f64) {
    solid(
        s,
        &sh_u(vec![
            sh_e(x - 3.6, y - 11.6, 3.4, 3.0),
            sh_e(x + 3.6, y - 11.6, 3.4, 3.0),
            sh_e(x, y - 12.6, 4.2, 3.6),
        ]),
        ramp::WHITE,
        SolidOpts::default().depth(1).no_spec(),
    );
    solid(s, &sh_r(x - 5.6, y - 9.6, 11.2, 4.0), ramp::WHITE, SolidOpts::default().depth(1).no_spec());
    dots(s, ramp::WHITE[1], &[(x - 2.0, y - 8.0), (x - 2.0, y - 7.0), (x + 2.0, y - 8.0), (x + 2.0, y - 7.0)]);
}

fn puffs(g: &mut Layer, x: f64, y: f64, f: u8, n: usize) {
    let ff = f as f64;
    for i in 0..n {
        let fi = i as f64;
        let cx = x + (fi * 1.9 + ff * 1.5).sin() * 1.4;
        let cy = y - fi * 5.0 - if i % 2 != 0 { ff } else { 0.0 };
        let r = 1.7 + fi * 0.7;
        let thresh = 1.0 - fi * 0.17;
        let col = mix(hex(0xf2ecfa), hex(0x8a7aa8), fi / n as f64);
        each(g, &sh_c(cx, cy, r), |l, px, py| {
            if bayer(px, py) < thresh {
                l.set_i(px, py, col);
            }
        });
    }
}

fn bubble(g: &mut Layer, x: f64, y: f64, r: f64, tint_col: Color) {
    let fill_col = mix(tint_col, hex(0x6a8ab8), 0.2);
    each(g, &sh_c(x, y, r), |l, px, py| {
        if bayer(px, py) < 0.5 {
            l.set_i(px, py, fill_col);
        }
    });
    fill(g, &sh_cut(sh_c(x, y, r), sh_c(x, y, (r - 0.9).max(0.4))), tint_col);
    dots(g, hex(0xffffff), &[(x - r * 0.45, y - r * 0.5)]);
}

fn mix_ramp(r: Ramp, target: Color, t: f64) -> Ramp {
    [
        mix(r[0], target, t),
        mix(r[1], target, t),
        mix(r[2], target, t),
        mix(r[3], target, t),
        mix(r[4], target, t),
    ]
}

fn panel(g: &mut Layer, x: f64, y: f64, w: f64, h: f64) -> Ramp {
    let steel = mix_ramp(ramp::IRON, hex(0x150822), 0.5);
    solid(g, &sh_r(x, y, w, h), steel, SolidOpts::default().depth(1).no_spec());
    line(g, x + w / 2.0, y, x + w / 2.0, y + h - 1.0, steel[1]);
    for (dx, dy) in [(2.0, 2.0), (w - 3.0, 2.0), (2.0, h - 3.0), (w - 3.0, h - 3.0)] {
        dots(g, steel[4], &[(x + dx, y + dy)]);
    }
    steel
}

fn fish(g: &mut Layer, x: f64, y: f64, rmp: Ramp, dir: f64, k: f64) {
    solid(g, &sh_e(x, y, 3.2 * k, 1.9 * k), rmp, SolidOpts::default().depth(1).no_spec());
    solid(
        g,
        &sh_p(&[(x - dir * 2.4 * k, y), (x - dir * 5.0 * k, y - 2.2 * k), (x - dir * 5.0 * k, y + 2.2 * k)]),
        rmp,
        SolidOpts::default().depth(1).no_spec(),
    );
    dots(g, rmp[0], &[(x + dir * 1.6 * k, y - 0.6 * k)]);
    if k > 0.8 {
        line(g, x - dir * 0.4, y - 1.0, x - dir * 0.4, y + 1.0, rmp[1]);
    }
}

fn specs(s: &mut Layer, x: f64, y: f64) {
    for cx in [x - 5.0, x + 4.0] {
        fill(s, &sh_cut(sh_e(cx, y - 0.4, 3.9, 3.6), sh_e(cx, y - 0.4, 2.7, 2.4)), ramp::GOLD[3]);
        dots(s, ramp::GOLD[4], &[(cx - 2.6, y - 2.4), (cx - 3.0, y - 1.4)]);
        dots(s, ramp::GOLD[1], &[(cx + 2.8, y + 1.6)]);
    }
    line(s, x - 1.4, y - 1.6, x + 0.4, y - 1.6, ramp::GOLD[3]);
    line(s, x - 8.8, y - 1.6, x - 11.4, y - 3.0, ramp::GOLD[2]);
    line(s, x + 8.2, y - 1.6, x + 10.8, y - 3.0, ramp::GOLD[2]);
}

fn dollop(s: &mut Layer, x: f64, y: f64) {
    let foam = [hex(0x5a78b4), hex(0xb4cef0), hex(0xeaf4ff), hex(0xffffff), hex(0xffffff)];
    solid(s, &sh_e(x - 2.6, y - 8.4, 3.0, 2.4), foam, SolidOpts::default().depth(1).no_spec());
    solid(s, &sh_e(x + 2.8, y - 8.2, 2.8, 2.2), foam, SolidOpts::default().depth(1).no_spec());
    solid(s, &sh_e(x, y - 10.4, 2.6, 2.2), foam, SolidOpts::default().depth(1).no_spec());
    dots(s, hex(0xbff0ff), &[(x + 3.0, y - 8.0)]);
}

fn quill(g: &mut Layer, x0: f64, y0: f64, x1: f64, y1: f64, rmp: Ramp) {
    let d = (x1 - x0).hypot(y1 - y0);
    let nx = -(y1 - y0) / d;
    let ny = (x1 - x0) / d;
    let ts: [f64; 7] = [0.0, 0.2, 0.4, 0.6, 0.8, 0.94, 1.0];
    let mut pts = Vec::with_capacity(ts.len() * 2);
    for &t in &ts {
        let w = 1.7 * (PI * (t * 0.92 + 0.08).min(1.0)).sin() * if t > 0.15 { 1.0 } else { 0.3 };
        pts.push((x0 + (x1 - x0) * t + nx * w, y0 + (y1 - y0) * t + ny * w));
    }
    for &t in ts.iter().rev() {
        let w = -1.7 * (PI * (t * 0.92 + 0.08).min(1.0)).sin() * if t > 0.15 { 1.0 } else { 0.3 };
        pts.push((x0 + (x1 - x0) * t + nx * w, y0 + (y1 - y0) * t + ny * w));
    }
    solid(g, &sh_p(&pts), rmp, SolidOpts::default().no_spec().depth(1));
    line(g, x0, y0, x1, y1, rmp[1]);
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

fn stamp_z(g: &mut Layer, x: f64, y: f64, n: usize) {
    let rows: &[&str] = match n {
        3 => &["zzz", ".z.", "zzz"],
        4 => &["zzzz", "..z.", ".z..", "zzzz"],
        _ => &["zzzzz", "...zz", "..zz.", ".zz..", "zzzzz"],
    };
    for (j, row) in rows.iter().enumerate() {
        for (i, c) in row.bytes().enumerate() {
            if c == b'z' {
                g.set(x + i as f64 + 1.0, y + j as f64 + 1.0, hex(0x3a2060));
                g.set(x + i as f64, y + j as f64, hex(0xfffbe8));
            }
        }
    }
}

fn witch_hat(s: &mut Layer, x: f64, y: f64) {
    solid(
        s,
        &sh_p(&[
            (x - 5.6, y - 8.2),
            (x - 3.0, y - 12.6),
            (x + 0.6, y - 16.0),
            (x + 6.0, y - 17.4),
            (x + 10.4, y - 14.4),
            (x + 5.4, y - 14.4),
            (x + 3.8, y - 11.4),
            (x + 5.6, y - 8.2),
        ]),
        ramp::EMERALD,
        SolidOpts::default().depth(2).no_spec(),
    );
    solid(s, &sh_e(x, y - 8.0, 11.6, 2.4), ramp::EMERALD, SolidOpts::default().depth(1).no_spec());
    fill(s, &sh_r(x - 5.4, y - 10.4, 11.0, 2.4), ramp::GOLD[1]);
    dots(s, ramp::GOLD[4], &[(x - 1.0, y - 10.0), (x, y - 10.0), (x - 1.0, y - 9.0), (x, y - 9.0)]);
    leaf(s, x + 5.0, y - 9.0, 5.0, -0.5, ramp::LEAF);
}

pub const PERM_ART_KEYS: &[&str] = &[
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

pub fn scene_for(id: &str) -> Option<&'static str> {
    match id {
        "sous_chef" | "pizza_stone" | "cat_tree" | "lucky_collar" | "treat_jar" => Some("iron"),
        "grill_cat" | "heat_lamp" | "sizzling_griddle" | "pilot_light" => Some("marinara"),
        "herb_witch" | "catnip_garden" | "sourdough_culture" => Some("basil"),
        "nap_tabby" | "warm_welcome" | "open_kitchen" => Some("mozzarella"),
        "recipe_box" | "foam_cat" => Some("oven"),
        "wake_of_whiskers" | "dough_altar" | "ledger_cat" => Some("truffle"),
        _ => None,
    }
}

pub fn draw(id: &str, p: &mut PixelCtx, f: u8, rand: &mut Seeded) -> bool {
    let ff = f as f64;
    match id {
        "sous_chef" => {
            glow(None, &mut p.back, 22.0, 19.0, 14.0, hex(0xffd8a8), 0.5);
            cat(
                p,
                f,
                CatOpts {
                    coat: "ash",
                    x: 22.0,
                    size: 0.9,
                    head: CatHeadOpts { mood: "happy", whiskers: false, ..Default::default() },
                    hat: Some(Box::new(|s, _, hx, hy| chef_hat(s, hx, hy))),
                    body: Some(Box::new(|sl, _, x, _| {
                        solid(
                            sl,
                            &sh_p(&[(x - 4.0, 26.0), (x + 4.0, 26.0), (x + 6.4, 36.0), (x - 6.4, 36.0)]),
                            ramp::WHITE,
                            SolidOpts::default().depth(1).no_spec(),
                        );
                        line(sl, x - 6.0, 35.0, x + 5.0, 35.0, hex(0xc4343a));
                        fill(sl, &sh_r(x - 3.0, 30.0, 6.0, 3.0), ramp::WHITE[3]);
                        line(sl, x - 3.0, 30.0, x + 2.0, 30.0, ramp::WHITE[1]);
                    })),
                    ..Default::default()
                },
            );
            line(&mut p.front, 14.0, 24.0, 9.0, 23.0, hex(0xe0dcea));
            line(&mut p.front, 14.0, 26.0, 10.0, 27.0, hex(0xe0dcea));
            solid(&mut p.front, &sh_l(1.8, &[(26.4, 28.0), (33.0, 36.4)]), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.front, &sh_l(3.6, &[(23.6, 27.6), (26.2, 27.0)]), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            fill(&mut p.front, &sh_l(2.2, &[(23.8, 27.4), (26.0, 26.8)]), ramp::RED[2]);
            dots(&mut p.front, ramp::RED[4], &[(24.0, 27.0)]);
            dots(&mut p.front, ramp::RED[3], &[(26.0, 26.0)]);
            solid(&mut p.s, &sh_e(31.4, 33.4, 3.2, 2.8), fur("ash"), SolidOpts::default().depth(1).no_spec());
            dots(&mut p.s, fur("ash")[1], &[(30.0, 35.0), (32.0, 35.0)]);
            let pot = sh_p(&[(1.5, 27.0), (14.0, 27.0), (13.4, 39.0), (2.2, 39.0)]);
            solid(&mut p.s, &pot, ramp::STEEL, SolidOpts::default().depth(3).no_spec());
            cyl(&mut p.s, &pot, 1.5, 14.0, ramp::STEEL, 3.4);
            solid(&mut p.s, &sh_e(7.8, 27.0, 6.8, 2.0), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
            fill(&mut p.s, &sh_e(7.8, 27.2, 5.6, 1.2), ramp::RED[2]);
            dots(&mut p.s, ramp::RED[4], &[(5.0 + ff, 27.0), (9.0, 27.0 - ff)]);
            line(&mut p.s, 2.0, 34.0, 13.0, 34.0, ramp::STEEL[1]);
            for (x0, x1) in [(1.5, -0.5), (14.0, 16.0)] {
                solid(&mut p.s, &sh_l(1.6, &[(x0, 29.0), (x1, 30.0), (x1, 33.0)]), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
            }
            steam(&mut p.front, 8.0, 25.0, f);
            sparkle(Some(&mut p.light), &mut p.front, 36.0, 9.0 - ff, 2, hex(0xfff6cc));
            true
        }
        "grill_cat" => {
            let steel = mix_ramp(ramp::IRON, hex(0x150822), 0.5);
            solid(&mut p.back, &sh_r(2.0, -2.0, 36.0, 33.0), steel, SolidOpts::default().depth(1).no_spec());
            each(&mut p.back, &sh_r(3.0, 18.0, 34.0, 12.0), |l, x, y| {
                if bayer(x, y) < (y as f64 - 18.0) / 16.0 {
                    let cur = l.get(x, y);
                    let base = if cur != TRANSPARENT { cur } else { steel[2] };
                    l.set_i(x, y, mix(base, hex(0xff7a1e), 0.38));
                }
            });
            line(&mut p.back, 20.0, 0.0, 20.0, 29.0, steel[1]);
            for (x, y) in [(4.0, 2.0), (35.0, 2.0), (4.0, 27.0), (35.0, 27.0)] {
                dots(&mut p.back, steel[4], &[(x, y)]);
            }
            line(&mut p.back, 3.0, 4.0, 36.0, 4.0, steel[3]);
            cat(
                p,
                f,
                CatOpts {
                    coat: "orange",
                    x: 20.0,
                    y: -3.0,
                    size: 0.94,
                    tail: false,
                    head: CatHeadOpts { mood: "happy", ..Default::default() },
                    ..Default::default()
                },
            );
            solid(&mut p.s, &sh_p(&[(15.4, 23.4), (24.6, 23.4), (20.0, 29.4)]), ramp::RED, SolidOpts::default().depth(1).no_spec());
            dots(&mut p.s, ramp::RED[4], &[(16.4, 24.0)]);
            solid(&mut p.s, &sh_p(&[(0.0, 33.0), (40.0, 33.0), (39.0, 40.0), (1.0, 40.0)]), ramp::BLACK, SolidOpts::default().depth(2).no_spec());
            line(&mut p.s, 1.0, 34.0, 38.0, 34.0, ramp::BLACK[4]);
            for x in [7.0, 17.0, 27.0, 35.0] {
                line(&mut p.s, x, 37.0, x + 3.0, 37.0, ramp::BLACK[1]);
            }
            gradient(
                &mut p.s,
                &sh_r(1.0, 30.0, 38.0, 3.0),
                &[ramp::FIRE[4], ramp::FIRE[3], ramp::FIRE[2], ramp::FIRE[1]],
                |x, y| (y - 30.0) / 3.0 + (x - 20.0).abs() / 60.0,
            );
            let mut x = 2;
            while x < 39 {
                line(&mut p.s, x as f64, 30.0, x as f64, 32.0, hex(0x1a0c0c));
                x += 3;
            }
            line(&mut p.s, 0.0, 29.0, 39.0, 29.0, ramp::IRON[3]);
            solid(&mut p.s, &sh_l(4.6, &[(4.0, 27.0), (13.0, 27.0)]), ramp::SAUCE, SolidOpts::default().depth(1).no_spec());
            for x in [6.0, 9.0, 12.0] {
                dots(&mut p.s, hex(0x2a0a0a), &[(x, 25.6), (x + 1.0, 26.6), (x, 27.6)]);
            }
            dots(&mut p.s, ramp::SAUCE[4], &[(5.0, 25.6)]);
            solid(&mut p.s, &sh_e(32.0, 27.4, 3.8, 2.6), ramp::LEAF, SolidOpts::default().depth(1).no_spec());
            for x in [30.0, 33.0] {
                dots(&mut p.s, ramp::LEAF[0], &[(x, 26.2), (x, 28.2)]);
            }
            dots(&mut p.s, ramp::LEAF[4], &[(30.0, 25.6)]);
            solid(&mut p.s, &sh_e(37.0, 28.0, 2.4, 1.8), ramp::RED, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_l(1.8, &[(26.6, 28.0), (34.0, 14.0)]), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            solid(
                &mut p.s,
                &sh_p(&turn(35.2, 10.4, 0.3, &[(-3.4, -3.6), (3.4, -3.6), (3.4, 3.6), (-3.4, 3.6)])),
                ramp::STEEL,
                SolidOpts::default().depth(1).no_spec(),
            );
            dots(&mut p.s, ramp::STEEL[0], &[(34.0, 8.0), (36.0, 8.0), (34.0, 10.0), (36.0, 10.0)]);
            solid(&mut p.s, &sh_e(26.4, 28.4, 3.0, 2.2), fur("orange"), SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_e(14.6, 28.6, 3.0, 2.2), fur("orange"), SolidOpts::default().depth(1).no_spec());
            flame(Some(&mut p.light), &mut p.s, 2.0, 31.0, 5.0, 7.0, f, 0.0);
            flame(Some(&mut p.light), &mut p.s, 22.0, 31.0, 5.0, 6.0, 1 - f, 0.0);
            puffs(&mut p.front, 8.0, 24.0, f, 3);
            motes(&mut p.light, &mut p.front, rand, 6, &[hex(0xffd45a), hex(0xff7a1e)], [3.0, 6.0, 37.0, 24.0], f);
            true
        }
        "herb_witch" => {
            line(&mut p.s, 5.0, 0.0, 5.0, 5.0, hex(0xc8b078));
            for (a, len, rmp) in [
                (1.15, 10.0, ramp::OLIVE),
                (2.0, 10.0, ramp::OLIVE),
                (1.4, 12.0, ramp::LEAF),
                (1.75, 12.0, ramp::LEAF),
                (1.57, 14.0, ramp::EMERALD),
            ] {
                leaf(&mut p.s, 5.0, 6.0, len, a, rmp);
            }
            fill(&mut p.s, &sh_r(3.0, 5.0, 5.0, 2.0), ramp::RED[2]);
            dots(&mut p.s, hex(0xd49cff), &[(3.0, 18.0), (8.0, 18.0), (5.0, 21.0)]);
            cat(
                p,
                f,
                CatOpts {
                    coat: "druid",
                    x: 19.0,
                    y: -3.0,
                    size: 0.8,
                    tail: false,
                    head: CatHeadOpts { mood: "glow", ..Default::default() },
                    hat: Some(Box::new(|s, _, hx, hy| witch_hat(s, hx, hy))),
                    ..Default::default()
                },
            );
            let pot = sh_u(vec![sh_e(20.0, 35.6, 16.4, 5.8), sh_r(3.6, 31.0, 32.8, 4.6)]);
            solid(&mut p.s, &pot, ramp::BLACK, SolidOpts::default().depth(2).no_spec());
            cyl(&mut p.s, &pot, 3.6, 36.4, ramp::BLACK, 3.0);
            for x in [8.0, 32.0] {
                solid(&mut p.s, &sh_r(x - 1.5, 38.0, 3.0, 2.0), ramp::BLACK, SolidOpts::default().depth(1).no_spec());
            }
            solid(&mut p.s, &sh_e(20.0, 31.0, 15.0, 3.6), ramp::BLACK, SolidOpts::default().depth(1).no_spec());
            gradient(
                &mut p.s,
                &sh_e(20.0, 31.2, 13.2, 2.5),
                &[ramp::LEAF[4], ramp::LEAF[3], ramp::LEAF[2]],
                |x, y| (x - 20.0).hypot((y - 31.2) * 3.0) / 13.0,
            );
            path(&mut p.s, ramp::BLACK[4], &[(6.0, 33.0), (9.0, 35.2), (13.0, 36.2)]);
            for (x, y, r) in [(12.0 + ff, 30.4, 1.5), (17.0, 31.6 - ff, 1.1), (29.0, 30.6, 1.2)] {
                fill(&mut p.s, &sh_e(x, y, r, r * 0.8), ramp::LEAF[4]);
                dots(&mut p.s, hex(0xffffff), &[(x - r * 0.4, y - r * 0.4)]);
            }
            solid(&mut p.s, &sh_l(1.8, &[(25.0 + ff, 31.0), (35.0, 14.0)]), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_l(3.2, &[(27.0, 33.0), (32.0, 24.6)]), fur("druid"), SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_e(33.0, 22.8, 2.8, 2.5), fur("druid"), SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_e(9.4, 31.4, 2.8, 2.0), fur("druid"), SolidOpts::default().depth(1).no_spec());
            for (x, ph) in [(8.0, 0.0), (34.0, 2.0)] {
                for y in (14..=29).rev() {
                    let xx = js_round(x + (y as f64 / 3.0 + ph + ff * 1.3).sin() * 1.6);
                    if bayer(xx, y) < 0.2 + (y as f64 - 13.0) / 24.0 {
                        p.front.set_i(xx, y, if (y + xx) % 3 != 0 { hex(0xa8f0a0) } else { hex(0xe4ffcc) });
                    }
                }
            }
            for (x, y, r) in [(4.0, 22.0 - ff, 1.4), (37.0, 18.0 - ff, 1.1), (3.0, 14.0 - ff, 1.0)] {
                fill(&mut p.front, &sh_c(x, y, r), hex(0xc8ffc0));
                dots(&mut p.front, hex(0xffffff), &[(x - r * 0.5, y - r * 0.5)]);
            }
            sparkle(Some(&mut p.light), &mut p.front, 36.0, 7.0 + ff, 1, hex(0xe4ff9a));
            true
        }
        "nap_tabby" => {
            let fur_rmp = fur("forest");
            let flour = ramp::CREAM;
            bloom(&mut p.light, 20.0, 6.0, 9.0, hex(0xffd070));
            let sack = sh_u(vec![
                sh_e(19.6, 33.4, 16.2, 6.4),
                sh_p(&[(33.0, 29.6), (38.6, 27.4), (38.6, 38.8), (33.0, 37.4)]),
            ]);
            solid(&mut p.s, &sack, flour, SolidOpts::default().depth(3).no_spec());
            for y in [34.0, 37.0] {
                line(&mut p.s, 5.0, y, 31.0, y, ramp::RED[2]);
            }
            each(&mut p.s, &sack, |l, x, y| {
                if l.get(x, y) != TRANSPARENT && (x * 3 + y) % 5 == 0 && bayer(x, y) < 0.4 {
                    l.set_i(x, y, flour[1]);
                }
            });
            line(&mut p.s, 33.4, 29.4, 33.4, 38.0, hex(0xa04a2c));
            path(&mut p.s, flour[4], &[(4.0, 32.0), (7.0, 29.4)]);
            solid(&mut p.s, &sh_e(12.0, 35.4, 2.6, 2.0), ramp::SAUCE, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_e(26.0, 35.4, 2.6, 2.0), ramp::LEAF, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_e(22.4, 21.4, 10.2, 8.2), fur_rmp, SolidOpts::default().depth(3).no_spec());
            for a in [-2.3_f64, -1.95, -1.6, -1.25, -0.9, -0.55] {
                let x0 = 22.4 + a.cos() * 10.2;
                let y0 = 21.4 + a.sin() * 8.2;
                let x1 = 22.4 + a.cos() * 6.0;
                let y1 = 21.4 + a.sin() * 4.6;
                line(&mut p.s, x0, y0, x1, y1, fur_rmp[0]);
                line(&mut p.s, x0 + 1.0, y0, x1 + 1.0, y1, fur_rmp[1]);
            }
            dots(&mut p.s, fur_rmp[4], &[(17.0, 15.0), (18.0, 14.4), (23.0, 12.8)]);
            plume(
                &mut p.s,
                fur_rmp,
                &[(32.0, 28.2), (28.6, 29.8), (24.0, 30.2), (20.0, 29.6)],
                &[2.4, 2.8, 2.8, 2.2],
                Some([hex(0x120804), hex(0x2a1408), hex(0x4a2a12), hex(0x6a4424), hex(0xa07a44)]),
                3.0,
            );
            cat_head(p, 14.0, 23.0, "forest", CatHeadOpts { mood: "calm", size: 0.76, tabby: true, ..Default::default() });
            fill(&mut p.s, &sh_r(8.0, 21.0, 4.0, 4.0), fur_rmp[2]);
            fill(&mut p.s, &sh_r(16.0, 21.0, 4.0, 4.0), fur_rmp[2]);
            dots(&mut p.s, INK, &[(8.0, 23.0), (9.0, 24.0), (10.0, 24.0), (11.0, 23.0), (16.0, 23.0), (17.0, 24.0), (18.0, 24.0), (19.0, 23.0)]);
            for (x, y, z) in [(25.0, 8.0, 3), (29.0, 4.0, 4), (33.0, 0.0, 5)] {
                stamp_z(&mut p.front, x + ff, y - ff, z);
            }
            for (x, y) in [(4, 24), (36, 22), (8, 12), (34, 12)] {
                p.front.set(x as f64, y as f64 + if x % 2 != 0 { ff } else { -ff }, hex(0xfffbe8));
            }
            true
        }
        "pizza_stone" => {
            let st = ramp::STONE;
            bloom(&mut p.light, 20.0, 30.0, 17.0, hex(0xff6a14));
            let side = sh_u(vec![sh_e(20.0, 32.4, 17.4, 6.2), sh_r(2.6, 27.4, 34.8, 5.0)]);
            solid(&mut p.s, &side, st, SolidOpts::default().depth(2).no_spec());
            cyl(&mut p.s, &side, 2.6, 37.4, st, 3.2);
            haze_fn(&mut p.s, &sh_r(3.0, 34.0, 34.0, 5.0), ramp::FIRE[2], |_x, y| (y as f64 - 33.0) / 7.0, 0);
            solid(&mut p.s, &sh_e(20.0, 27.4, 17.4, 6.6), st, SolidOpts::default().no_edge().depth(1).no_spec().flat());
            fill(&mut p.s, &sh_e(20.0, 27.4, 17.4, 6.6), st[3]);
            fill(&mut p.s, &sh_cut(sh_e(20.0, 27.4, 17.4, 6.6), sh_e(20.0, 27.9, 16.6, 6.0)), st[4]);
            haze_fn(&mut p.s, &sh_e(20.0, 28.0, 16.0, 5.6), st[2], |_x, y| 0.25 + (y as f64 - 24.0) / 12.0, 0);
            gradient(
                &mut p.s,
                &sh_cut(sh_e(20.0, 27.6, 15.4, 5.7), sh_e(20.0, 27.6, 12.4, 4.4)),
                &[ramp::FIRE[4], ramp::FIRE[3], ramp::FIRE[2]],
                |x, y| 1.0 - (((x - 20.0) / 15.4).hypot((y - 27.6) / 5.7) - 0.86).abs() * 5.0,
            );
            haze_const(&mut p.s, &sh_cut(sh_e(20.0, 27.6, 16.6, 6.2), sh_e(20.0, 27.6, 15.2, 5.6)), ramp::FIRE[1], 0.5, f as i32);
            pizza(&mut p.s, 20.0, 26.8, 10.0, 0.42);
            for (x, y) in [(16.0, 25.0), (24.4, 27.6)] {
                p.front.set(x, y, hex(0xfff6cc));
            }
            steam(&mut p.front, 20.0, 21.0, f);
            for (x, ph) in [(9.0, 0.0), (16.0, 2.0), (24.0, 4.0), (31.0, 1.0)] {
                for y in (6..=20).rev() {
                    let xx = js_round(x + ((y as f64 + ff * 2.4) / 2.6 + ph).sin() * 1.7);
                    if bayer(xx, y) < 0.95 - (20 - y) as f64 / 18.0 {
                        p.front.set_i(xx, y, if y % 3 != 0 { hex(0xffc880) } else { hex(0xfff0c8) });
                    }
                }
            }
            motes(&mut p.light, &mut p.front, rand, 8, &[hex(0xffe27a), hex(0xff8a2a), hex(0xffffff)], [3.0, 6.0, 37.0, 30.0], f);
            true
        }
        "heat_lamp" => {
            panel(&mut p.back, 2.0, -2.0, 36.0, 34.0);
            let cone = sh_p(&[(18.6, 16.0), (25.4, 16.0), (41.0, 32.0), (3.0, 32.0)]);
            let boost = if f != 0 { 0.06 } else { 0.0 };
            haze_fn(&mut p.back, &cone, hex(0xffb43a), |_x, y| 0.74 - (y as f64 - 16.0) / 44.0 + boost, f as i32);
            haze_fn(
                &mut p.back,
                &sh_and(cone, sh_p(&[(20.4, 16.0), (23.6, 16.0), (32.0, 32.0), (12.0, 32.0)])),
                hex(0xfff0a0),
                |_x, y| 0.62 - (y as f64 - 16.0) / 34.0,
                f as i32 + 1,
            );
            line(&mut p.back, 18.6, 16.0, 3.0, 31.0, hex(0xffc25a));
            line(&mut p.back, 25.4, 16.0, 41.0, 31.0, hex(0xffc25a));
            bloom(&mut p.light, 22.0, 26.0, 12.0, hex(0xff8a1e));
            solid(&mut p.s, &sh_r(-1.0, 31.0, 42.0, 9.0), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
            line(&mut p.s, 0.0, 31.0, 39.0, 31.0, ramp::STEEL[4]);
            line(&mut p.s, 0.0, 32.0, 39.0, 32.0, ramp::STEEL[3]);
            for x in [6.0, 17.0, 28.0, 38.0] {
                line(&mut p.s, x, 35.0, x + 2.0, 35.0, ramp::STEEL[1]);
            }
            solid(&mut p.s, &sh_e(22.0, 30.4, 14.0, 3.8), ramp::IRON, SolidOpts::default().depth(1).no_spec());
            pizza(&mut p.s, 22.0, 29.6, 12.0, 0.34);
            solid(&mut p.s, &sh_r(34.0, 10.0, 2.6, 22.0), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_l(2.2, &[(35.2, 10.4), (35.2, 7.4), (26.0, 6.4), (22.0, 7.4)]), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_e(35.2, 31.4, 3.6, 1.2), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_p(&[(17.4, 15.0), (20.0, 9.2), (24.0, 9.2), (26.6, 15.0)]), ramp::STEEL, SolidOpts::default().depth(2).no_spec());
            line(&mut p.s, 19.0, 11.4, 20.6, 10.0, ramp::STEEL[4]);
            solid(&mut p.s, &sh_e(22.0, 15.2, 6.0, 1.6), ramp::IRON, SolidOpts::default().depth(1).no_spec());
            fill(&mut p.s, &sh_e(22.0, 15.8, 4.2, 1.4), if f != 0 { ramp::FIRE[4] } else { hex(0xffe9a0) });
            fill(&mut p.s, &sh_e(22.0, 16.0, 2.4, 0.9), hex(0xffffff));
            bloom(&mut p.light, 22.0, 17.0, 5.0 + ff, hex(0xff8a1e));
            for x in [14.0, 22.0, 30.0] {
                for y in (19..=25).rev() {
                    let xx = js_round(x + ((y as f64 + ff * 2.0) / 1.7 + x).sin());
                    if bayer(xx, y) < 0.3 {
                        p.front.set_i(xx, y, hex(0xffe9b0));
                    }
                }
            }
            sparkle(Some(&mut p.light), &mut p.front, 6.0, 22.0 - ff, 1, hex(0xfff0a0));
            motes(&mut p.light, &mut p.front, rand, 4, &[hex(0xffd45a), hex(0xffffff)], [4.0, 14.0, 38.0, 28.0], f);
            true
        }
        "recipe_box" => {
            glow(Some(&mut p.light), &mut p.back, 20.0, 20.0, 14.0, hex(0xffe4a0), 0.22);
            solid(&mut p.s, &sh_p(&[(6.0, 26.0), (34.0, 26.0), (33.0, 22.0), (7.0, 22.0)]), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            let draw_card = |s: &mut Layer, bx: f64, ty: f64, lean: f64, w: f64, tab: Option<Color>| {
                let at = |y: f64| bx + lean * (27.0 - y) / (27.0 - ty);
                solid(
                    s,
                    &sh_p(&[(bx, 27.0), (bx + w, 27.0), (bx + w + lean, ty), (bx + lean, ty)]),
                    ramp::CREAM,
                    SolidOpts::default().depth(1).no_spec(),
                );
                if let Some(tc) = tab {
                    fill(s, &sh_r(js_round(bx + lean) as f64 + 1.0, ty - 2.0, w - 2.0, 2.4), tc);
                }
                let mut y = ty + 2.0;
                while y < 25.0 {
                    let ax = js_round(at(y)) as f64;
                    let lc = if (y - (ty + 2.0)).abs() < 1e-6 { hex(0xd0443c) } else { hex(0x8aaed8) };
                    line(s, ax + 1.0, y, ax + w - 1.0, y, lc);
                    y += 3.0;
                }
            };
            let specs_cards: [(f64, f64, f64, f64, Option<Color>); 6] = [
                (7.0, 15.0, -1.0, 5.0, Some(hex(0xe84a4a))),
                (11.6, 13.0, -1.0, 5.0, None),
                (16.0, 16.0, 0.0, 5.0, Some(hex(0xffd23c))),
                (21.0, 14.0, 1.0, 5.0, None),
                (25.6, 16.0, 1.0, 5.0, Some(hex(0x4ac8ff))),
                (29.6, 18.0, 2.0, 4.0, None),
            ];
            for (i, (bx, ty, lean, w, tab)) in specs_cards.into_iter().enumerate() {
                draw_card(&mut p.s, bx, ty - if f != 0 && i % 2 != 0 { 1.0 } else { 0.0 }, lean, w, tab);
            }
            draw_card(&mut p.s, 16.4, 7.0 - ff, 3.0, 8.0, Some(hex(0x6ad86a)));
            line(&mut p.s, 19.0, 12.0 - ff, 23.0, 11.0 - ff, hex(0xd0443c));
            solid(&mut p.s, &sh_r(4.0, 26.0, 32.0, 12.0), ramp::WOOD, SolidOpts::default().depth(2).no_spec());
            line(&mut p.s, 5.0, 26.0, 34.0, 26.0, ramp::WOOD[4]);
            line(&mut p.s, 5.0, 32.0, 34.0, 32.0, ramp::WOOD[1]);
            for x in [9.0, 24.0, 31.0] {
                line(&mut p.s, x, 33.0, x + 3.0, 33.0, ramp::WOOD[1]);
            }
            solid(&mut p.s, &sh_r(13.0, 27.8, 14.0, 5.4), ramp::GOLD, SolidOpts::default().depth(1).no_spec());
            fill(&mut p.s, &sh_r(14.6, 29.2, 10.8, 2.6), ramp::CREAM[3]);
            path(&mut p.s, hex(0xb84a3a), &[(16.0, 30.6), (18.0, 29.8), (20.0, 31.2), (22.0, 29.8), (24.0, 30.8)]);
            for (x, y) in [(5.0, 27.0), (34.0, 27.0), (5.0, 36.6), (34.0, 36.6)] {
                fill(&mut p.s, &sh_r(x - 1.0, y - 1.0, 2.4, 2.4), ramp::GOLD[3]);
            }
            for (x, y, c) in [(6, 7.0, hex(0x7aff9a)), (34, 8.0, hex(0x7ad8ff)), (29, 2.0, hex(0xffe27a))] {
                let fx = x as f64;
                let dy = if x % 2 != 0 { -ff } else { ff };
                fill(&mut p.front, &sh_p(&[(fx, y + dy - 2.0), (fx + 2.0, y + dy), (fx, y + dy + 2.0), (fx - 2.0, y + dy)]), c);
                dots(&mut p.front, hex(0xffffff), &[(fx, y + dy - 1.0)]);
                bloom(&mut p.light, fx, y + dy, 3.0, c);
            }
            sparkle(Some(&mut p.light), &mut p.front, 4.0, 17.0 - ff, 1, hex(0xffffff));
            sparkle(Some(&mut p.light), &mut p.front, 36.0, 20.0 + ff, 1, hex(0xe4faff));
            motes(&mut p.light, &mut p.front, rand, 4, &[hex(0xffffff), hex(0xc4f0ff)], [3.0, 3.0, 37.0, 20.0], f);
            true
        }
        "catnip_garden" => {
            let sage: Ramp = [hex(0x142a1c), hex(0x3c6a48), hex(0x6c9a70), hex(0x9cc496), hex(0xd8f0c8)];
            for (x, top) in [(17.0, 7), (23.5, 11), (35.0, 12)] {
                line(&mut p.s, x, top as f64, x, 24.0, sage[2]);
                let mut y = top;
                while y < top + 8 {
                    let c = if y % 2 != 0 { hex(0xd8b8ff) } else { hex(0xf0e0ff) };
                    dots(&mut p.s, c, &[(x - 1.0, y as f64), (x + 1.0, y as f64), (x, (y - 1) as f64)]);
                    y += 3;
                }
                dots(&mut p.s, hex(0xffffff), &[(x, (top - 1) as f64)]);
            }
            plume(
                &mut p.s,
                fur("orange"),
                &[(10.0, 26.0), (9.6, 20.4), (8.4 + ff * 0.6, 15.0), (9.4 + ff, 10.4), (12.4 + ff * 1.8, 8.0)],
                &[2.5, 2.7, 2.7, 2.5, 2.1],
                Some([hex(0x3a1008), hex(0x9c3410), hex(0xc8581c), hex(0xe87a2a), hex(0xffb870)]),
                3.0,
            );
            dots(&mut p.s, hex(0xfff2d8), &[(12.0 + ff * 1.8, 7.0), (13.0 + ff * 1.8, 7.6)]);
            let clumps = [
                (7.0, 27.0, 6.4, 5.4),
                (14.4, 23.4, 7.6, 6.6),
                (22.5, 21.6, 8.0, 7.4),
                (30.0, 23.6, 7.6, 6.8),
                (35.0, 28.0, 5.6, 5.0),
                (20.0, 28.0, 11.0, 6.0),
            ];
            for &(x, y, rx, ry) in &clumps {
                solid(&mut p.s, &sh_e(x, y, rx, ry), sage, SolidOpts::default().depth(2).no_spec());
            }
            for (i, &(x, y, rx, ry)) in clumps.iter().enumerate() {
                for k in 0..4 {
                    let a = rand.next_f64() * 6.28;
                    let d = rand.next_f64() * 0.55;
                    let len = 4.4 + rand.next_f64() * 2.0;
                    let ang = -1.57 + (rand.next_f64() - 0.5) * 2.4;
                    leaf(
                        &mut p.s,
                        x + a.cos() * rx * d,
                        y + a.sin() * ry * d - 1.0,
                        len,
                        ang,
                        if (i + k) % 3 != 0 { sage } else { ramp::OLIVE },
                    );
                }
            }
            for (x, y) in [(8, 22), (13, 17), (19, 14), (25, 16), (31, 19), (36, 24), (11, 28), (28, 26), (17, 22)] {
                let c = if (x + y) % 2 != 0 { hex(0xe8d4ff) } else { hex(0xffffff) };
                dots(&mut p.s, c, &[(x as f64, y as f64), ((x + 1) as f64, (y + 1) as f64)]);
            }
            solid(&mut p.s, &sh_r(1.0, 30.6, 38.0, 12.0), ramp::WOOD, SolidOpts::default().depth(2).no_spec());
            fill(&mut p.s, &sh_r(2.0, 30.6, 36.0, 1.8), hex(0x2a1608));
            dots(&mut p.s, hex(0x4a2c14), &[(6.0, 31.0), (14.0, 31.0), (25.0, 31.0), (33.0, 31.0)]);
            line(&mut p.s, 1.0, 35.0, 38.0, 35.0, ramp::WOOD[1]);
            line(&mut p.s, 2.0, 36.0, 37.0, 36.0, ramp::WOOD[3]);
            for (x, y) in [(3.0, 33.0), (36.0, 33.0), (3.0, 38.4), (36.0, 38.4)] {
                dots(&mut p.s, ramp::WOOD[4], &[(x, y)]);
            }
            sparkle(Some(&mut p.light), &mut p.front, 32.0, 7.0 + ff, 2, hex(0xe4ff9a));
            sparkle(Some(&mut p.light), &mut p.front, 5.0, 17.0 - ff, 1, hex(0xffffff));
            sparkle(Some(&mut p.light), &mut p.front, 36.0, 14.0 + ff, 1, hex(0xd8c4ff));
            motes(&mut p.light, &mut p.front, rand, 5, &[hex(0xe4ff7a), hex(0xffffff), hex(0xd8c4ff)], [3.0, 4.0, 37.0, 27.0], f);
            true
        }
        "warm_welcome" => {
            let lea = ramp::LEATHER;
            let porc: Ramp = [hex(0x2c2a52), hex(0x7c80b4), hex(0xcfd6ee), hex(0xf2f6ff), hex(0xffffff)];
            bloom(&mut p.light, 18.0, 20.0, 15.0, hex(0xffd070));
            let back = sh_u(vec![sh_e(14.6, 14.0, 9.6, 7.4), sh_r(5.0, 14.0, 19.2, 15.0)]);
            solid(&mut p.s, &back, lea, SolidOpts::default().depth(3).no_spec());
            for (x, y) in [(11.0, 12.0), (18.0, 12.0), (8.0, 17.0), (14.6, 17.0), (21.0, 17.0)] {
                dots(&mut p.s, lea[0], &[(x, y)]);
                dots(&mut p.s, lea[3], &[(x - 1.0, y - 1.0)]);
            }
            for x in [3.4, 22.6] {
                solid(&mut p.s, &sh_u(vec![sh_e(x + 2.8, 22.4, 3.6, 3.4), sh_r(x - 0.8, 22.4, 7.2, 12.0)]), lea, SolidOpts::default().depth(2).no_spec());
                line(&mut p.s, x + 1.4, 20.6, x + 4.4, 20.6, lea[4]);
            }
            solid(&mut p.s, &sh_r(7.6, 27.0, 14.0, 5.4), ramp::CREAM, SolidOpts::default().depth(2).no_spec());
            line(&mut p.s, 8.6, 27.0, 20.0, 27.0, ramp::CREAM[4]);
            line(&mut p.s, 8.0, 31.0, 21.0, 31.0, ramp::CREAM[1]);
            fill(&mut p.s, &sh_r(7.6, 32.4, 14.0, 3.6), lea[2]);
            line(&mut p.s, 7.6, 32.4, 20.6, 32.4, lea[1]);
            solid(&mut p.s, &sh_p(&[(22.4, 21.4), (28.0, 22.4), (28.4, 33.0), (24.4, 34.0), (24.0, 27.0)]), ramp::PINK, SolidOpts::default().depth(1).no_spec());
            for y in [25.0, 29.0] {
                line(&mut p.s, 24.4, y, 27.6, y, ramp::CREAM[3]);
            }
            for x in [3.4, 23.6] {
                solid(&mut p.s, &sh_r(x, 35.0, 3.4, 3.0), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            }
            let coir: Ramp = [hex(0x2a1a0c), hex(0x6a4a28), hex(0xa07840), hex(0xc8a060), hex(0xe8c88c)];
            solid(&mut p.s, &sh_p(&[(1.0, 37.6), (39.0, 37.6), (40.0, 40.0), (0.0, 40.0)]), coir, SolidOpts::default().depth(1).no_spec());
            line(&mut p.s, 2.0, 38.4, 38.0, 38.4, coir[4]);
            dots(&mut p.s, coir[0], &[(11.0, 39.0), (13.0, 39.0), (15.0, 39.0)]);
            solid(&mut p.s, &sh_cut(sh_e(32.4, 33.6, 5.8, 4.0), sh_r(25.0, 28.0, 15.0, 5.6)), porc, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_e(32.4, 33.4, 6.0, 2.2), porc, SolidOpts::default().depth(1).no_spec());
            fill(&mut p.s, &sh_e(32.4, 33.6, 4.6, 1.4), hex(0xfffaf0));
            dots(&mut p.s, hex(0xffffff), &[(30.0, 33.0), (31.0, 33.0)]);
            line(&mut p.s, 28.0, 36.4, 36.0, 36.4, ramp::ROYAL[2]);
            heart(&mut p.front, 30.0, 20.0 - ff * 2.0);
            bloom(&mut p.light, 32.5, 22.5 - ff * 2.0, 4.0, hex(0xff7a8a));
            heart(&mut p.front, 26.0, 11.0 - ff);
            sparkle(Some(&mut p.light), &mut p.front, 5.0, 7.0 + ff, 2, hex(0xfff6cc));
            sparkle(Some(&mut p.light), &mut p.front, 36.0, 8.0 - ff, 1, hex(0xffffff));
            motes(&mut p.light, &mut p.front, rand, 5, &[hex(0xfff6a0), hex(0xffe27a)], [3.0, 3.0, 37.0, 30.0], f);
            true
        }
        "cat_tree" => {
            let cp = ramp::TEAL;
            let si = ramp::DOUGH;
            let slab = |s: &mut Layer, x0: f64, x1: f64, y: f64, t: f64, skew: f64| {
                solid(s, &sh_r(x0 - skew, y + skew, x1 - x0 + skew * 2.0, t), cp, SolidOpts::default().depth(1).no_spec());
                solid(
                    s,
                    &sh_p(&[(x0, y), (x1, y), (x1 + skew, y + skew), (x0 - skew, y + skew)]),
                    cp,
                    SolidOpts::default().depth(1).no_spec().no_edge(),
                );
                let inner = sh_p(&[(x0 + 1.0, y + 0.5), (x1 - 1.0, y + 0.5), (x1, y + skew - 0.5), (x0, y + skew - 0.5)]);
                fill(s, &inner, cp[3]);
                haze_const(s, &inner, cp[4], 0.3, 0);
                line(s, x0 - skew, y + skew, x1 + skew, y + skew, cp[4]);
            };
            solid(&mut p.s, &sh_r(16.6, 11.0, 7.0, 24.0), si, SolidOpts::default().depth(2).no_spec());
            each(&mut p.s, &sh_r(16.6, 11.0, 7.0, 24.0), |l, x, y| {
                let rope = (x + y) % 4;
                l.set_i(x, y, if x as f64 > 21.4 { if rope < 2 { si[1] } else { si[2] } } else if rope < 2 { si[2] } else { si[3] });
                if (x + y) % 4 == 3 {
                    l.set_i(x, y, si[1]);
                }
            });
            slab(&mut p.s, 6.0, 33.0, 9.0, 3.0, 2.0);
            solid(&mut p.s, &sh_e(20.0, 8.0, 6.0, 2.4), ramp::CREAM, SolidOpts::default().depth(1).no_spec());
            slab(&mut p.s, 24.0, 36.0, 21.0, 3.0, 2.0);
            slab(&mut p.s, 2.0, 15.0, 26.0, 3.0, 2.0);
            solid(&mut p.s, &sh_r(1.0, 36.0, 38.0, 3.0), cp, SolidOpts::default().depth(1).no_spec());
            slab(&mut p.s, 4.0, 35.0, 33.0, 3.0, 2.0);
            line(&mut p.s, 3.0, 38.0, 36.0, 38.0, cp[1]);
            path(&mut p.s, hex(0xe8d8b8), &[(10.0, 15.0), (10.0 + ff, 20.0), (10.0 + ff * 2.0, 24.0)]);
            let mx = 10.0 + ff * 2.0;
            solid(&mut p.s, &sh_e(mx, 26.0, 2.8, 2.0), ramp::RAT, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_e(mx - 1.6, 24.2, 1.2, 1.2), ramp::PINK, SolidOpts::default().depth(1).no_spec());
            dots(&mut p.s, INK, &[(mx + 1.0, 25.6)]);
            dots(&mut p.s, ramp::PINK[3], &[(mx - 3.4, 27.0), (mx - 4.4, 27.8)]);
            for (x, y) in [(9.0, 35.0), (14.0, 36.0), (27.0, 35.0)] {
                dots(&mut p.s, cp[0], &[(x, y), (x - 1.0, y - 2.0), (x + 1.0, y - 2.0), (x, y - 3.0), (x, y - 1.0)]);
            }
            sparkle(Some(&mut p.light), &mut p.front, 33.0, 4.0 + ff, 2, hex(0xfff6cc));
            sparkle(Some(&mut p.light), &mut p.front, 3.0, 14.0 - ff, 1, hex(0xffffff));
            motes(&mut p.light, &mut p.front, rand, 5, &[hex(0xffd45a), hex(0xff8a1e)], [3.0, 8.0, 37.0, 30.0], f);
            true
        }
        "sizzling_griddle" => {
            panel(&mut p.back, 2.0, -2.0, 36.0, 17.0);
            solid(&mut p.s, &sh_r(1.0, 14.4, 38.0, 2.2), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
            let top = sh_p(&[(2.0, 16.6), (38.0, 16.6), (40.0, 33.0), (0.0, 33.0)]);
            fill(&mut p.s, &top, hex(0x10131c));
            gradient(
                &mut p.s,
                &top,
                &[hex(0x10131c), hex(0x1c2030), hex(0x2c3448), hex(0x1c2030)],
                |x, y| (y - 16.0) / 17.0 + (x - 20.0).abs() / 90.0,
            );
            haze_const(&mut p.s, &sh_p(&[(6.0, 18.0), (12.0, 18.0), (6.0, 32.0), (1.0, 32.0)]), hex(0x4a5470), 0.4, 0);
            haze_const(&mut p.s, &sh_p(&[(28.0, 18.0), (31.0, 18.0), (29.0, 32.0), (24.0, 32.0)]), hex(0x4a5470), 0.28, 0);
            line(&mut p.s, 0.0, 33.0, 39.0, 33.0, ramp::STEEL[4]);
            solid(&mut p.s, &sh_r(-1.0, 33.6, 42.0, 4.4), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
            for x in [9.0, 31.0] {
                solid(&mut p.s, &sh_e(x, 35.8, 2.4, 2.0), ramp::IRON, SolidOpts::default().depth(1).no_spec());
                dots(&mut p.s, ramp::FIRE[2], &[(x, 34.8)]);
            }
            gradient(&mut p.s, &sh_r(0.0, 38.0, 40.0, 3.0), &[ramp::FIRE[3], ramp::FIRE[2], ramp::FIRE[1]], |_x, y| (y - 38.0) / 3.0);
            for (x, y, r) in [
                (9.0, 22.0, 3.4),
                (20.0, 20.8, 3.4),
                (31.0, 22.0, 3.4),
                (6.6, 29.2, 4.8),
                (17.6, 29.8, 5.0),
                (28.6, 29.4, 4.8),
                (36.0, 25.0, 3.2),
            ] {
                solid(&mut p.s, &sh_e(x, y, r, r * 0.66), ramp::SAUCE, SolidOpts::default().depth(1).no_spec());
                fill(&mut p.s, &sh_e(x + 0.3, y + 0.6, r * 0.66, r * 0.38), hex(0x5a0e10));
                fill(&mut p.s, &sh_e(x + 0.2, y + 0.4, r * 0.5, r * 0.26), hex(0xb83a1c));
                dots(&mut p.s, hex(0xffd870), &[(x - r * 0.3 + ff, y + 0.2), (x + r * 0.2 - ff, y + 0.6)]);
                path(&mut p.s, ramp::SAUCE[4], &[(x - r * 0.8, y - r * 0.1), (x - r * 0.4, y - r * 0.5)]);
            }
            for (i, (x, y)) in [(5.0, 18.0), (13.0, 15.0), (24.0, 16.0), (34.0, 17.0), (27.0, 11.0), (11.0, 25.0), (21.0, 25.0)].into_iter().enumerate() {
                let k = (i + f as usize) % 2 != 0;
                let dy = if k { -3.0 } else { 0.0 };
                let dx = if k { if x < 20.0 { -1.0 } else { 1.0 } } else { 0.0 };
                fill(&mut p.front, &sh_e(x + dx, y + dy, 0.9, 1.2), ramp::CHEESE[3]);
                dots(&mut p.front, hex(0xffffff), &[(x + dx, y + dy - 1.0)]);
                if k {
                    dots(&mut p.front, ramp::CHEESE[1], &[(x + dx * 2.0, y + dy + 2.0)]);
                }
            }
            for (x, y) in [(8.0, 20.0), (19.0, 19.0), (32.0, 21.0), (15.0, 27.0), (26.0, 27.0)] {
                sparkle(None, &mut p.front, x + ff, y - ff, 1, hex(0xfff0b0));
            }
            vapor(&mut p.front, 20.0, 12.0, f, 3);
            motes(&mut p.light, &mut p.front, rand, 3, &[hex(0xffd45a), hex(0xffffff)], [3.0, 2.0, 37.0, 10.0], f);
            true
        }
        "lucky_collar" => {
            let le = ramp::CRIMSON;
            bloom(&mut p.light, 27.0, 29.0, 8.0, hex(0x9aff9a));
            solid(&mut p.s, &sh_l(2.0, &[(20.0, 0.0), (20.0, 4.0)]), ramp::GOLD, SolidOpts::default().depth(1).no_spec());
            let ring = sh_cut(sh_e(20.0, 14.0, 14.4, 10.6), sh_e(20.0, 14.4, 11.4, 7.8));
            solid(&mut p.s, &ring, le, SolidOpts::default().depth(1).no_spec());
            let mut a = 0.0_f64;
            while a < 6.28 {
                dots(&mut p.s, if a < 3.1 { le[4] } else { le[3] }, &[(20.0 + a.cos() * 12.9, 14.2 + a.sin() * 9.1)]);
                a += 0.5;
            }
            solid(&mut p.s, &sh_r(9.6, 6.0, 5.6, 4.6), ramp::GOLD, SolidOpts::default().depth(1).no_spec());
            fill(&mut p.s, &sh_r(11.0, 7.4, 2.8, 1.8), le[1]);
            line(&mut p.s, 9.6, 8.6, 15.0, 8.6, ramp::GOLD[4]);
            let sw = ff;
            for x in [14.0, 26.4] {
                dots(&mut p.s, ramp::GOLD[3], &[(x, 22.0), (x + 1.0, 22.0), (x + 0.5 + sw * 0.5, 23.4)]);
            }
            let bx = 13.6 + sw * 0.6;
            solid(&mut p.s, &sh_e(bx, 28.0, 3.6, 3.6), ramp::GOLD, SolidOpts::default().depth(1));
            line(&mut p.s, bx - 3.0, 28.8, bx + 3.0, 28.8, ramp::GOLD[0]);
            dots(&mut p.s, ramp::GOLD[0], &[(bx, 30.4), (bx, 31.0)]);
            dots(&mut p.s, ramp::GOLD[4], &[(bx - 1.6, 26.4)]);
            let cx = 26.8 + sw;
            let cy = 30.4;
            for (dx, dy) in [(-2.7, -2.7), (2.7, -2.7), (-2.7, 2.7), (2.7, 2.7)] {
                solid(&mut p.s, &sh_e(cx + dx, cy + dy, 2.8, 2.6), ramp::LEAF, SolidOpts::default().depth(1).no_spec());
                dots(&mut p.s, ramp::LEAF[4], &[(cx + dx - 1.0, cy + dy - 1.0)]);
                dots(&mut p.s, ramp::LEAF[1], &[(cx + dx * 1.7, cy + dy * 1.7)]);
            }
            dots(&mut p.s, ramp::LEAF[0], &[(cx, cy - 1.0), (cx - 1.0, cy), (cx, cy), (cx, cy + 1.0)]);
            dots(&mut p.s, ramp::GOLD[3], &[(cx, cy)]);
            path(&mut p.s, ramp::LEAF[1], &[(cx, cy + 5.0), (cx + 1.0, cy + 7.0), (cx + 3.0, cy + 8.0)]);
            sparkle(Some(&mut p.light), &mut p.front, 33.0 + sw, 23.0 - ff, 2, hex(0xe4ffb0));
            sparkle(Some(&mut p.light), &mut p.front, 6.0, 24.0 + ff, 1, hex(0xffffff));
            sparkle(Some(&mut p.light), &mut p.front, 11.0 + sw, 24.0, 1, hex(0xfff6cc));
            motes(&mut p.light, &mut p.front, rand, 6, &[hex(0xb8ff9a), hex(0xfff6a0), hex(0xffffff)], [4.0, 6.0, 36.0, 36.0], f);
            true
        }
        "treat_jar" => {
            let ice = ramp::ICE;
            bloom(&mut p.light, 18.0, 24.0, 11.0, hex(0xbfe8ff));
            counter(&mut p.s, 34.0);
            let body = sh_p(&[(8.4, 17.4), (10.6, 13.6), (25.4, 13.6), (27.6, 17.4), (27.6, 32.0), (26.0, 34.0), (10.0, 34.0), (8.4, 32.0)]);
            fill(&mut p.s, &body, hex(0x0e1a2c));
            haze_const(&mut p.s, &body, hex(0x2a4a70), 0.3, 0);
            let treat = [ramp::ORANGE, ramp::GOLD, ramp::CRUST];
            for (x, y, d, c) in [
                (14.6, 18.6, 1.0, 0),
                (23.2, 19.0, -1.0, 1),
                (13.4, 22.4, -1.0, 1),
                (21.6, 23.0, 1.0, 0),
                (15.0, 26.0, 1.0, 2),
                (23.4, 26.4, -1.0, 0),
                (13.4, 29.6, -1.0, 0),
                (21.4, 30.0, 1.0, 1),
                (18.0, 32.4, -1.0, 2),
            ] {
                fish(&mut p.s, x, y, treat[c], d, 1.0);
            }
            let inner = sh_p(&[(9.6, 17.8), (11.2, 14.6), (24.8, 14.6), (26.4, 17.8), (26.4, 31.6), (25.4, 32.8), (10.6, 32.8), (9.6, 31.6)]);
            fill(&mut p.s, &sh_cut(body, inner), ice[3]);
            line(&mut p.s, 9.0, 18.0, 9.0, 31.0, ice[4]);
            line(&mut p.s, 11.0, 17.0, 11.0, 24.0, ice[4]);
            dots(&mut p.s, ice[4], &[(11.0, 26.0), (11.0, 28.0)]);
            line(&mut p.s, 27.0, 18.0, 27.0, 31.0, ice[2]);
            line(&mut p.s, 11.0, 33.0, 25.0, 33.0, ice[2]);
            solid(&mut p.s, &sh_r(11.0, 10.6, 14.0, 3.6), ice, SolidOpts::default().depth(1).no_spec());
            line(&mut p.s, 11.0, 11.6, 24.0, 11.6, hex(0xc89a5a));
            dots(&mut p.s, hex(0xe8c88c), &[(12.0, 12.6), (13.0, 13.6), (23.0, 12.6), (24.0, 13.6)]);
            solid(&mut p.s, &sh_p(&[(22.6, 12.6), (26.6, 12.6), (27.0, 17.6), (23.0, 17.6)]), ramp::CREAM, SolidOpts::default().depth(1).no_spec());
            fish(&mut p.s, 24.8, 15.2, ramp::ORANGE, -1.0, 0.6);
            let cork: Ramp = [hex(0x3a2410), hex(0x7a5230), hex(0xb07c48), hex(0xd8a468), hex(0xf4cc90)];
            solid(&mut p.s, &sh_r(12.4, 5.0, 11.2, 6.0), cork, SolidOpts::default().depth(1).no_spec());
            dots(&mut p.s, cork[1], &[(14.0, 8.0), (18.0, 6.0), (21.0, 9.0), (16.0, 9.0)]);
            line(&mut p.s, 13.0, 5.0, 22.0, 5.0, cork[4]);
            fish(&mut p.s, 32.0, 32.4, ramp::ORANGE, 1.0, 1.0);
            fish(&mut p.s, 36.4, 31.0, ramp::GOLD, -1.0, 1.0);
            fish(&mut p.s, 4.6, 32.6, ramp::CRUST, -1.0, 1.0);
            fish(&mut p.s, 31.0, 36.4, ramp::GOLD, -1.0, 1.0);
            sparkle(Some(&mut p.light), &mut p.front, 12.0, 18.0 - ff, 2 - f as i32, hex(0xffffff));
            sparkle(Some(&mut p.light), &mut p.front, 34.0, 24.0 + ff, 1, hex(0xfff6cc));
            sparkle(Some(&mut p.light), &mut p.front, 5.0, 10.0, 1, hex(0xc4f0ff));
            motes(&mut p.light, &mut p.front, rand, 4, &[hex(0xffffff), hex(0xffd45a)], [3.0, 3.0, 37.0, 24.0], f);
            true
        }
        "open_kitchen" => {
            solid(&mut p.s, &sh_r(1.0, 3.0, 38.0, 30.0), ramp::WOOD, SolidOpts::default().depth(2).no_spec());
            let hole = sh_r(4.0, 6.0, 32.0, 21.0);
            gradient(
                &mut p.s,
                &hole,
                &[hex(0xfff0b0), hex(0xffc050), hex(0xe8781c), hex(0xa84010), hex(0x5a1c0c)],
                |x, y| ((x - 22.0) / 17.0).hypot((y - 17.0) / 12.0),
            );
            let mut y = 9;
            while y < 27 {
                haze_const(&mut p.s, &sh_r(4.0, y as f64, 32.0, 1.0), hex(0x7a2c0c), 0.4, 0);
                y += 5;
            }
            solid(&mut p.s, &sh_r(4.0, 7.0, 13.0, 1.6), ramp::STEEL, SolidOpts::default().depth(1).no_spec().no_edge());
            for (x, c) in [(6.0, hex(0xd0443c)), (10.0, hex(0x3a6cc8)), (14.0, hex(0x3a8c4c))] {
                let sw = if f != 0 && x == 10.0 { 1.0 } else { 0.0 };
                solid(&mut p.s, &sh_r(x + sw, 8.8, 3.0, 5.0 + if x == 10.0 { 1.0 } else { 0.0 }), ramp::CREAM, SolidOpts::default().depth(1).no_spec());
                line(&mut p.s, x + sw + 1.0, 10.4, x + sw + 1.0, 12.4, c);
            }
            line(&mut p.s, 31.0, 6.0, 31.0, 11.0, ramp::BLACK[3]);
            solid(&mut p.s, &sh_e(31.0, 15.0, 4.0, 4.0), ramp::BLACK, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_l(2.0, &[(34.0, 15.0), (36.0, 13.0)]), ramp::BLACK, SolidOpts::default().depth(1).no_spec());
            dots(&mut p.s, ramp::BLACK[4], &[(29.4, 13.6), (29.4, 14.6)]);
            let sil = hex(0x26091a);
            fill(
                &mut p.s,
                &sh_u(vec![
                    sh_e(22.0, 18.6, 5.4, 4.8),
                    sh_p(&[(16.4, 17.0), (16.6, 10.8), (20.8, 14.6)]),
                    sh_p(&[(27.6, 17.0), (27.4, 10.8), (23.2, 14.6)]),
                    sh_e(22.0, 28.4, 8.0, 7.4),
                ]),
                sil,
            );
            fill(&mut p.s, &sh_u(vec![sh_e(22.0, 10.2, 4.6, 3.0), sh_r(18.0, 11.0, 8.0, 3.0)]), hex(0x4a1c2a));
            path(&mut p.s, hex(0xff9a3a), &[(17.4, 10.8), (20.8, 14.6)]);
            path(&mut p.s, hex(0xff9a3a), &[(26.6, 10.6), (23.2, 14.6)]);
            line(&mut p.s, 18.0, 11.0, 25.0, 11.0, hex(0x6a2c32));
            path(&mut p.s, sil, &[(28.0, 25.0), (31.0 + ff, 22.6), (32.0 + ff * 1.4, 19.0)]);
            dots(&mut p.s, hex(0xffe66a), &[(19.6, 18.6), (20.6, 18.6), (23.4, 18.6), (24.4, 18.6)]);
            solid(&mut p.s, &sh_r(0.0, 26.4, 40.0, 3.6), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            line(&mut p.s, 0.0, 26.4, 39.0, 26.4, ramp::WOOD[4]);
            solid(&mut p.s, &sh_r(1.0, 30.0, 38.0, 4.0), ramp::WOOD, SolidOpts::default().depth(2).no_spec());
            line(&mut p.s, 2.0, 31.0, 37.0, 31.0, ramp::WOOD[1]);
            pizza(&mut p.s, 12.6, 26.4, 9.0, 0.36);
            solid(&mut p.s, &sh_cut(sh_e(32.0, 27.4, 3.8, 3.4), sh_r(27.0, 27.4, 10.0, 5.0)), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_r(28.0, 27.2, 8.0, 1.8), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
            dots(&mut p.s, ramp::GOLD[3], &[(31.0, 23.6), (32.0, 23.6)]);
            for x in [9.0, 15.0] {
                path(&mut p.front, hex(0xfff2d8), &[(x, 22.0 - ff), (x + 1.0, 20.0 - ff), (x - 1.0, 18.0 - ff), (x, 16.0 - ff)]);
            }
            sparkle(Some(&mut p.light), &mut p.front, 36.0, 21.0 - ff, 1, hex(0xfff0b0));
            sparkle(Some(&mut p.light), &mut p.front, 4.0, 19.0 + ff, 1, hex(0xfff0b0));
            true
        }
        "wake_of_whiskers" => {
            let st: Ramp = [hex(0x120a1c), hex(0x3a2c4c), hex(0x5e4c78), hex(0x8a76a8), hex(0xc0aedc)];
            bloom(&mut p.light, 20.0, 20.0, 9.0, hex(0xffb45a));
            let sw = ff;
            let ghost = sh_u(vec![
                sh_e(19.6 + sw, 7.4, 5.0, 4.2),
                sh_p(&[(14.8 + sw, 7.0), (15.4 + sw, 0.6), (19.4 + sw, 4.2)]),
                sh_p(&[(24.6 + sw, 7.0), (24.0 + sw, 0.6), (20.4 + sw, 4.2)]),
                sh_p(&[(16.0 + sw, 10.6), (23.6 + sw, 10.6), (26.4 + sw * 0.6, 17.4), (12.8 + sw * 0.6, 17.4)]),
                sh_l(2.4, &[(25.4, 16.6), (29.0 + sw, 14.8), (30.0 + sw * 1.4, 10.4), (28.4 + sw * 1.4, 7.6)]),
            ]);
            each(&mut p.front, &ghost, |l, x, y| {
                if y > 15 && bayer(x, y) > 0.85 - (y - 15) as f64 * 0.22 {
                    return;
                }
                let edge = !ghost.has(x as f64 - 0.5, y as f64 + 0.5)
                    || !ghost.has(x as f64 + 0.5, y as f64 - 0.5)
                    || !ghost.has(x as f64 + 1.5, y as f64 + 0.5);
                l.set_i(x, y, if edge { hex(0xf6f0ff) } else if (x + y) % 5 == 0 { hex(0xc8aef2) } else { hex(0xb496e6) });
            });
            dots(&mut p.front, hex(0x3a1c70), &[(17.6 + sw, 7.2), (18.6 + sw, 7.2), (21.6 + sw, 7.2), (22.6 + sw, 7.2)]);
            dots(&mut p.front, hex(0x8a5ad0), &[(20.0 + sw, 9.4)]);
            for y in 18..21 {
                p.front.set_i(js_round(19.6 + (y as f64 * 1.1 + ff * 1.6).sin() * 1.2), y, hex(0xd8c8f4));
            }
            solid(&mut p.s, &sh_r(4.0, 33.0, 32.0, 6.0), st, SolidOpts::default().depth(2).no_spec());
            line(&mut p.s, 4.0, 33.0, 35.0, 33.0, st[4]);
            solid(&mut p.s, &sh_r(9.0, 26.0, 22.0, 7.0), st, SolidOpts::default().depth(2).no_spec());
            line(&mut p.s, 9.0, 26.0, 30.0, 26.0, st[4]);
            solid(
                &mut p.s,
                &sh_r(12.4, 27.6, 15.2, 4.4),
                [hex(0x08040e), hex(0x1c1228), hex(0x2c1e3c), hex(0x4a3866), hex(0x8a76a8)],
                SolidOpts::default().depth(1).no_spec(),
            );
            dots(
                &mut p.s,
                hex(0xd8c4ff),
                &[
                    (19.0, 30.4), (20.0, 30.4), (21.0, 30.4), (19.6, 31.0), (20.4, 31.0),
                    (17.8, 29.2), (19.0, 28.4), (21.0, 28.4), (22.4, 29.2),
                ],
            );
            solid(&mut p.s, &sh_r(17.6, 20.0, 4.8, 6.0), ramp::CREAM, SolidOpts::default().depth(1).no_spec());
            dots(&mut p.s, ramp::CREAM[4], &[(18.4, 21.0), (18.4, 22.0)]);
            line(&mut p.s, 21.0, 20.0, 21.0, 23.0, ramp::CREAM[2]);
            dots(&mut p.s, ramp::CREAM[4], &[(21.0, 23.6)]);
            flame(Some(&mut p.light), &mut p.front, 20.0, 20.0, 4.0, 6.4, f, 0.0);
            for x in [8.0, 32.0] {
                solid(&mut p.s, &sh_r(x - 1.6, 28.6, 3.2, 4.4), ramp::CREAM, SolidOpts::default().depth(1).no_spec());
                flame(Some(&mut p.light), &mut p.front, x, 28.6, 3.0, 4.4, 1 - f, 0.0);
            }
            fish(&mut p.s, 28.6, 36.0, ramp::ORANGE, -1.0, 1.0);
            for (x, y) in [(6.0, 35.4), (8.6, 36.6), (11.0, 35.2)] {
                dots(&mut p.s, hex(0xffffff), &[(x, y), (x + 1.0, y), (x, y - 1.0), (x, y + 1.0)]);
                dots(&mut p.s, ramp::GOLD[3], &[(x, y)]);
            }
            motes(&mut p.light, &mut p.front, rand, 5, &[hex(0xe09aff), hex(0xffd8a0), hex(0xffffff)], [3.0, 20.0, 37.0, 32.0], f);
            true
        }
        "dough_altar" => {
            let st = ramp::STONE;
            fill(&mut p.back, &sh_cut(sh_e(20.0, 31.4, 18.6, 5.8), sh_e(20.0, 31.4, 17.2, 4.8)), hex(0xb46af2));
            haze_const(&mut p.back, &sh_cut(sh_e(20.0, 31.4, 19.8, 6.6), sh_e(20.0, 31.4, 18.4, 5.8)), hex(0xd482ff), 0.5, f as i32);
            haze_const(&mut p.back, &sh_e(20.0, 31.4, 17.0, 4.6), hex(0x58168e), 0.6, f as i32);
            for i in 0..12 {
                let a = (i as f64) / 12.0 * TAU + 0.26;
                let x = 20.0 + a.cos() * 18.0;
                let y = 31.4 + a.sin() * 5.3;
                dots(&mut p.front, hex(0xfadcff), &[(x, y - 1.0), (x, y), (x, y + 1.0)]);
                if i % 3 == 0 {
                    dots(&mut p.front, hex(0xfadcff), &[(x + 1.0, y - 1.0)]);
                }
                if i % 3 == 1 {
                    dots(&mut p.front, hex(0xfadcff), &[(x - 1.0, y)]);
                }
                if i % 3 == 2 {
                    dots(&mut p.front, hex(0xfadcff), &[(x + 1.0, y + 1.0), (x - 1.0, y - 1.0)]);
                }
            }
            bloom(&mut p.light, 20.0, 31.0, 13.0, hex(0xb45aff));
            solid(&mut p.s, &sh_r(7.0, 25.0, 26.0, 7.0), st, SolidOpts::default().depth(2).no_spec());
            solid(&mut p.s, &sh_p(&[(11.0, 18.0), (29.0, 18.0), (33.0, 25.0), (7.0, 25.0)]), st, SolidOpts::default().depth(1).no_spec().no_edge());
            let top = sh_p(&[(11.6, 18.8), (28.4, 18.8), (31.8, 24.4), (8.2, 24.4)]);
            fill(&mut p.s, &top, st[3]);
            haze_const(&mut p.s, &top, st[4], 0.4, 0);
            line(&mut p.s, 8.0, 25.0, 32.0, 25.0, st[4]);
            for x in [11.0, 21.0, 28.0] {
                line(&mut p.s, x, 28.0, x + 3.0, 28.0, st[1]);
            }
            haze_const(&mut p.s, &sh_p(&[(9.0, 25.0), (26.0, 25.0), (23.0, 29.0), (12.0, 29.0)]), hex(0xfffbe8), 0.5, 0);
            solid(&mut p.s, &sh_e(15.6, 15.6, 6.4, 5.6), ramp::DOUGH, SolidOpts::default().depth(2));
            dots(&mut p.s, ramp::DOUGH[1], &[(16.6, 16.4), (17.6, 15.6)]);
            haze_const(&mut p.s, &sh_e(15.6, 14.4, 4.4, 2.8), hex(0xffffff), 0.4, 0);
            solid(&mut p.s, &sh_r(14.0, 21.4, 15.0, 3.4), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_r(9.4, 22.2, 5.0, 1.8), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_r(28.6, 22.2, 5.0, 1.8), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            line(&mut p.s, 15.0, 21.4, 28.0, 21.4, ramp::WOOD[4]);
            solid(&mut p.s, &sh_cut(sh_e(28.0, 19.6, 3.6, 2.6), sh_r(22.0, 19.6, 12.0, 4.0)), ramp::WHITE, SolidOpts::default().depth(1).no_spec());
            for (x, y) in [(8, 14), (14, 7), (33, 12), (30, 5), (21, 4)] {
                p.front.set(x as f64, y as f64 - if f != 0 && x % 2 != 0 { 1.0 } else { 0.0 }, hex(0xfadcff));
                p.light.set(x as f64, y as f64, hex(0xd482ff));
            }
            sparkle(Some(&mut p.light), &mut p.front, 10.0, 5.0 + ff, 2, hex(0xe8c4ff));
            sparkle(Some(&mut p.light), &mut p.front, 35.0, 19.0 - ff, 1, hex(0xffffff));
            motes(&mut p.light, &mut p.front, rand, 5, &[hex(0xe09aff), hex(0xfadcff)], [3.0, 3.0, 37.0, 22.0], f);
            true
        }
        "ledger_cat" => {
            let lea = ramp::LEATHER;
            let pages = ramp::CREAM;
            cat(
                p,
                f,
                CatOpts {
                    coat: "shadow",
                    x: 24.0,
                    size: 0.88,
                    girth: 0.86,
                    head: CatHeadOpts { mood: "fierce", ..Default::default() },
                    hat: Some(Box::new(|s, _, hx, hy| specs(s, hx, hy))),
                    ..Default::default()
                },
            );
            solid(&mut p.s, &sh_p(&[(1.0, 16.4), (13.0, 13.0), (16.4, 11.4), (4.4, 14.8)]), pages, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_p(&[(13.0, 13.0), (16.4, 11.4), (16.4, 35.6), (13.0, 37.2)]), pages, SolidOpts::default().depth(1).no_spec());
            let mut y = 14;
            while y < 36 {
                line(&mut p.s, 14.6, (y - 1) as f64, 14.6, y as f64 + 0.6, pages[1]);
                y += 3;
            }
            solid(&mut p.s, &sh_p(&[(1.0, 16.4), (13.0, 13.0), (13.0, 37.2), (1.0, 39.6)]), lea, SolidOpts::default().depth(2).no_spec());
            fill(&mut p.s, &sh_p(&[(1.0, 16.4), (4.0, 15.5), (4.0, 38.7), (1.0, 39.6)]), lea[1]);
            for y in [19.0, 24.0, 32.0, 37.0] {
                line(&mut p.s, 1.0, y, 4.0, y - 0.8, ramp::GOLD[3]);
            }
            fill(
                &mut p.s,
                &sh_cut(
                    sh_p(&[(5.4, 17.8), (12.0, 15.8), (12.0, 35.0), (5.4, 37.0)]),
                    sh_p(&[(6.4, 19.0), (11.0, 17.6), (11.0, 33.8), (6.4, 35.2)]),
                ),
                ramp::GOLD[2],
            );
            fill(&mut p.s, &sh_p(&[(7.0, 22.4), (10.4, 21.4), (10.4, 28.0), (7.0, 29.0)]), pages[3]);
            for (y, w) in [(24.4, 2.4), (26.2, 2.4), (28.0, 1.6)] {
                line(&mut p.s, 7.6, y, 7.6 + w, y - 0.7, hex(0x6a5a8a));
            }
            dots(&mut p.s, ramp::GOLD[4], &[(4.4, 16.4), (12.0, 13.8)]);
            path(&mut p.s, hex(0xd0443c), &[(11.0, 37.0), (11.0, 39.4)]);
            quill(&mut p.s, 30.0, 29.0, 37.6, 12.4, [hex(0x2a2040), hex(0x8a80b0), hex(0xcfc8e8), hex(0xf2eeff), hex(0xffffff)]);
            dots(&mut p.s, hex(0x1c1030), &[(29.4, 29.0), (29.2, 30.0), (29.0, 31.0)]);
            solid(&mut p.s, &sh_e(30.0, 29.4, 2.8, 2.4), fur("shadow"), SolidOpts::default().depth(1).no_spec());
            for (x, y) in [(33.4, 37.4), (33.4, 35.2), (33.4, 33.0)] {
                solid(&mut p.s, &sh_e(x, y, 3.6, 1.7), ramp::GOLD, SolidOpts::default().depth(1).no_spec());
            }
            solid(&mut p.s, &sh_e(37.2, 36.4, 2.6, 2.6), ramp::GOLD, SolidOpts::default().depth(1).no_spec());
            dots(&mut p.s, ramp::GOLD[0], &[(37.0, 36.0), (37.0, 37.0)]);
            dots(&mut p.s, ramp::GOLD[4], &[(36.0, 35.4)]);
            sparkle(Some(&mut p.light), &mut p.front, 33.0, 29.0 - ff, 1 + f as i32, hex(0xfff6b0));
            sparkle(Some(&mut p.light), &mut p.front, 6.0, 7.0 + ff, 1, hex(0xe8c4ff));
            motes(&mut p.light, &mut p.front, rand, 4, &[hex(0xffe27a), hex(0xfadcff)], [14.0, 4.0, 30.0, 12.0], f);
            true
        }
        "foam_cat" => {
            let foam: Ramp = [hex(0x5a78b4), hex(0xb4cef0), hex(0xeaf4ff), hex(0xffffff), hex(0xffffff)];
            cat(
                p,
                f,
                CatOpts {
                    coat: "cream",
                    x: 20.0,
                    y: -2.0,
                    size: 0.9,
                    tail: false,
                    head: CatHeadOpts { mood: "cute", ..Default::default() },
                    hat: Some(Box::new(|s, _, hx, hy| dollop(s, hx, hy))),
                    ..Default::default()
                },
            );
            let lumps = [
                (3.0, 32.0, 5.2),
                (10.0, 29.8, 4.6),
                (30.4, 29.4, 4.4),
                (37.0, 31.0, 4.8),
                (24.0, 29.2, 3.6),
                (15.0, 28.6, 3.0),
                (7.0, 35.0, 5.0),
                (15.6, 35.4, 5.4),
                (24.6, 35.6, 5.6),
                (33.0, 36.0, 5.2),
                (20.0, 31.6, 4.0),
                (38.0, 38.0, 4.0),
            ];
            for (i, (x, y, r)) in lumps.into_iter().enumerate() {
                let bob = if f != 0 && i % 3 == 0 { -1.0 } else { 0.0 };
                solid(&mut p.s, &sh_e(x, y + bob, r, r * 0.94), foam, SolidOpts::default().depth(1));
                let dc = if i % 2 != 0 { hex(0xffd0ec) } else { hex(0xbff0ff) };
                dots(&mut p.s, dc, &[(x + r * 0.4, y + bob + r * 0.3), (x + r * 0.5, y + bob + r * 0.1)]);
            }
            for (x, y, r, tint_col) in [
                (5.0, 22.0, 2.6, hex(0xbff0ff)),
                (34.0, 18.0, 2.2, hex(0xffd0ec)),
                (30.0, 8.0, 3.0, hex(0xd8f4ff)),
                (9.0, 11.0, 2.0, hex(0xc8ffe0)),
                (36.0, 26.0, 1.6, hex(0xffffff)),
                (13.0, 4.0, 1.6, hex(0xffd0ec)),
                (24.0, 4.0, 1.2, hex(0xbff0ff)),
            ] {
                let dx = if f != 0 { 1.0 } else { -1.0 } * if r > 2.0 { 1.0 } else { 0.0 };
                let dy = if f != 0 { 2.0 } else { 0.0 };
                bubble(&mut p.front, x + dx, y - dy, r, tint_col);
            }
            sparkle(Some(&mut p.light), &mut p.front, 7.0, 5.0 + ff, 2, hex(0xffffff));
            sparkle(Some(&mut p.light), &mut p.front, 36.0, 4.0 - ff, 1, hex(0xd8f4ff));
            true
        }
        "pilot_light" => {
            let lean = ff;
            gradient(
                &mut p.s,
                &sh_r(1.0, 2.0, 38.0, 36.0),
                &[hex(0x8a3416), hex(0x4a1c10), hex(0x220e0c), hex(0x0e0608)],
                |x, y| ((x - 20.0) / 22.0).hypot((y - 30.0) / 26.0),
            );
            solid(
                &mut p.s,
                &sh_cut(sh_r(-1.0, 0.0, 42.0, 40.0), sh_r(2.0, 3.0, 36.0, 34.0)),
                mix_ramp(ramp::STEEL, hex(0x150822), 0.45),
                SolidOpts::default().depth(1).no_spec(),
            );
            for y in [12.0, 13.0] {
                line(&mut p.s, 3.0, y, 36.0, y, if y == 12.0 { ramp::IRON[3] } else { ramp::IRON[1] });
            }
            let mut x = 6;
            while x < 36 {
                line(&mut p.s, x as f64, 12.0, x as f64, 15.0, ramp::IRON[2]);
                x += 5;
            }
            haze_const(&mut p.s, &sh_r(3.0, 14.0, 33.0, 2.0), hex(0xff8a2a), 0.45, 0);
            solid(&mut p.s, &sh_cut(sh_e(25.0, 11.0, 7.0, 5.4), sh_r(16.0, 11.0, 18.0, 6.0)), ramp::CRUST, SolidOpts::default().depth(1).no_spec());
            for x in [21.4, 25.0, 28.6] {
                path(&mut p.s, ramp::CRUST[4], &[(x - 1.0, 8.0), (x + 1.0, 10.4)]);
            }
            solid(
                &mut p.s,
                &sh_p(&[(2.0, 28.0), (38.0, 28.0), (38.0, 37.0), (2.0, 37.0)]),
                [hex(0x050304), hex(0x120a0a), hex(0x1e100e), hex(0x34201a), hex(0x6a3a28)],
                SolidOpts::default().depth(1).no_spec().no_edge(),
            );
            solid(&mut p.s, &sh_e(20.0, 32.8, 12.6, 4.2), ramp::IRON, SolidOpts::default().depth(2).no_spec());
            solid(&mut p.s, &sh_e(20.0, 32.4, 8.8, 2.6), ramp::BLACK, SolidOpts::default().depth(1).no_spec().no_edge());
            let mut a = 0.0_f64;
            while a < 6.28 {
                let c = if a.sin() > -0.2 { ramp::IRON[4] } else { ramp::IRON[0] };
                dots(&mut p.s, c, &[(20.0 + a.cos() * 10.6, 32.8 + a.sin() * 3.2)]);
                a += 0.56;
            }
            solid(&mut p.s, &sh_e(21.0, 32.6, 3.2, 1.3), ramp::IRON, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_l(1.8, &[(3.0, 37.0), (8.0, 35.4), (11.4, 31.4)]), ramp::STEEL, SolidOpts::default().depth(1).no_spec());
            let fx = 11.4;
            fill(
                &mut p.front,
                &sh_p(&[(fx - 2.2, 30.6), (fx + 2.2, 30.6), (fx + 1.6, 27.2), (fx + 0.8 + lean, 21.4), (fx - 0.4 + lean * 0.5, 26.2), (fx - 1.8, 28.0)]),
                ramp::FIRE[2],
            );
            fill(
                &mut p.front,
                &sh_p(&[(fx - 1.2, 30.6), (fx + 1.2, 30.6), (fx + 0.9, 27.6), (fx + 0.3 + lean * 0.8, 24.0), (fx - 0.4 + lean * 0.4, 27.0)]),
                ramp::FIRE[3],
            );
            fill(&mut p.front, &sh_p(&[(fx - 1.8, 30.6), (fx + 1.8, 30.6), (fx + 1.4, 28.4), (fx - 1.4, 28.4)]), hex(0x3a78ff));
            fill(&mut p.front, &sh_e(fx, 29.8, 1.1, 1.3), hex(0xbfe4ff));
            dots(&mut p.front, ramp::FIRE[4], &[(fx + lean * 0.6, 25.0), (fx + lean * 0.3, 26.0)]);
            bloom(&mut p.light, fx, 28.4, 6.0, hex(0x6aa8ff));
            bloom(&mut p.light, fx + 4.0, 29.0, 16.0 + lean, hex(0xff8a2a));
            sparkle(Some(&mut p.light), &mut p.front, 5.0, 22.0 + lean, 1, hex(0xffd890));
            sparkle(Some(&mut p.light), &mut p.front, 34.0, 24.0 - lean, 1, hex(0xffd890));
            motes(&mut p.light, &mut p.front, rand, 4, &[hex(0xffd45a), hex(0xff8a2a)], [6.0, 15.0, 30.0, 27.0], f);
            true
        }
        "sourdough_culture" => {
            let ice = ramp::ICE;
            counter(&mut p.s, 34.0);
            bloom(&mut p.light, 18.0, 24.0, 10.0, hex(0xe8ffc8));
            let body = sh_p(&[(7.0, 14.4), (9.0, 12.0), (27.0, 12.0), (29.0, 14.4), (29.0, 32.0), (27.4, 34.0), (8.6, 34.0), (7.0, 32.0)]);
            fill(&mut p.s, &body, hex(0x0e2418));
            let mass = sh_p(&[(8.0, 20.4), (28.0, 20.4), (28.0, 32.4), (26.8, 33.4), (9.2, 33.4), (8.0, 32.4)]);
            fill(&mut p.s, &mass, hex(0xf2e6c4));
            gradient(
                &mut p.s,
                &mass,
                &[hex(0xfff6dc), hex(0xf2e6c4), hex(0xd8c498), hex(0xb89c68)],
                |x, y| (x - 8.0) / 20.0 * 0.8 + (y - 20.0) / 30.0 * 0.3,
            );
            solid(&mut p.s, &sh_e(18.0, 20.4, 10.4, 2.6), ramp::DOUGH, SolidOpts::default().depth(1).no_spec().no_edge());
            fill(&mut p.s, &sh_e(18.0, 20.4, 9.4, 1.8), hex(0xfff6dc));
            for (x, y, r) in [
                (12.0, 24.0, 2.0),
                (18.0, 26.6, 2.4),
                (24.0, 24.4, 1.8),
                (14.0, 30.0, 2.4),
                (22.0, 30.4, 2.0),
                (10.6, 27.4, 1.3),
                (26.0, 28.2, 1.5),
                (17.0, 22.6, 1.3),
                (27.4, 31.6, 1.1),
            ] {
                fill(&mut p.s, &sh_cut(sh_c(x, y, r + 0.8), sh_c(x, y, (r - 0.3).max(0.4))), hex(0x8c6a38));
                fill(&mut p.s, &sh_c(x, y, (r - 0.3).max(0.4)), hex(0xfff6dc));
                dots(&mut p.s, hex(0xffffff), &[(x - r * 0.4, y - r * 0.5)]);
            }
            for (x, y, r) in [(12.0, 20.4, 1.4), (20.0, 20.0, 1.2), (24.0, 20.6, 1.6)] {
                fill(&mut p.s, &sh_e(x, y - ff, r, r), hex(0xfffaf0));
                dots(&mut p.s, hex(0xd8c498), &[(x + 1.0, y + 1.0 - ff)]);
            }
            line(&mut p.s, 7.0, 27.4, 29.0, 27.4, hex(0xd0443c));
            line(&mut p.s, 7.0, 28.4, 29.0, 28.4, hex(0x8a1c1c));
            let inner = sh_p(&[(8.2, 14.8), (9.8, 13.0), (26.2, 13.0), (27.8, 14.8), (27.8, 31.6), (26.8, 32.8), (9.2, 32.8), (8.2, 31.6)]);
            fill(&mut p.s, &sh_cut(body, inner), ice[3]);
            line(&mut p.s, 8.0, 16.0, 8.0, 30.0, ice[4]);
            dots(&mut p.s, ice[4], &[(10.0, 15.0), (11.0, 15.0)]);
            line(&mut p.s, 28.0, 16.0, 28.0, 30.0, ice[2]);
            line(&mut p.s, 9.0, 33.0, 27.0, 33.0, ice[2]);
            let cloth = sh_p(&[(15.0, 11.4), (29.6, 11.4), (32.0, 15.0), (32.6, 22.0), (30.4, 25.4), (28.6, 22.6), (27.0, 25.8), (25.0, 20.4), (20.0, 14.4)]);
            solid(&mut p.s, &cloth, ramp::CREAM, SolidOpts::default().depth(1).no_spec());
            each(&mut p.s, &cloth, |l, x, y| {
                let cur = l.get(x, y);
                if cur == TRANSPARENT || cur == ramp::CREAM[0] {
                    return;
                }
                let a = ((x >> 1) & 1) != 0;
                let b = ((y >> 1) & 1) != 0;
                l.set_i(x, y, if a && b { hex(0xc8342c) } else if a || b { hex(0xf09088) } else { hex(0xfff6ee) });
            });
            path(&mut p.s, hex(0x8a1c1c), &[(20.0, 14.6), (25.0, 20.6), (27.0, 26.0)]);
            solid(&mut p.s, &sh_l(1.6, &[(31.0, 37.4), (38.0, 34.6)]), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_e(30.0, 37.6, 2.6, 1.6), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            haze_const(&mut p.s, &sh_e(18.0, 37.4, 12.0, 1.6), hex(0xfffbe8), 0.5, 0);
            for (x, y, r) in [(12.0, 9.0, 2.2), (17.0, 4.0, 1.6), (10.0, 3.0, 1.2), (21.0, 8.4, 1.4)] {
                bubble(&mut p.front, x + ff, y - if f != 0 { 2.0 } else { 0.0 }, r, hex(0xe4ffd8));
            }
            sparkle(Some(&mut p.light), &mut p.front, 5.0, 20.0 + ff, 1, hex(0xe4ff9a));
            sparkle(Some(&mut p.light), &mut p.front, 34.0, 6.0 - ff, 2, hex(0xffffff));
            motes(&mut p.light, &mut p.front, rand, 4, &[hex(0xe4ff7a), hex(0xffffff)], [3.0, 4.0, 37.0, 20.0], f);
            true
        }
        _ => false,
    }
}
