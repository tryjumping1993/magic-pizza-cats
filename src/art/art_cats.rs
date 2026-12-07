//! The nine house cats of Cast Iron Pizza (`kds_cards_art_cats.js`).

use super::pix::*;

const BUTTON: Ramp = [hex(0x4a3028), hex(0xb49a8c), hex(0xeadccc), hex(0xfff6ea), hex(0xffffff)];
const GARLIC: Ramp = [hex(0x4a3258), hex(0xb8a0c8), hex(0xf6ecf2), hex(0xffffff), hex(0xffffff)];
const OLIVE: Ramp = [hex(0x050408), hex(0x26222e), hex(0x3a3646), hex(0x6a6480), hex(0xb4aec8)];

fn mushroom(layer: &mut Layer, x: f64, y: f64, r: f64) {
    solid(
        layer,
        &sh_p(&[
            (x - r * 0.55, y + r * 0.2),
            (x + r * 0.55, y + r * 0.2),
            (x + r * 0.7, y + r * 1.8),
            (x - r * 0.7, y + r * 1.8),
        ]),
        BUTTON,
        SolidOpts::default().no_spec().depth(1),
    );
    solid(
        layer,
        &sh_cut(sh_e(x, y + r * 0.5, r, r * 0.95), sh_r(x - r - 1.0, y + r * 0.5, r * 2.0 + 2.0, r + 1.0)),
        BUTTON,
        SolidOpts::default().depth(1),
    );
    line(layer, x - r + 1.0, y + r * 0.55, x + r - 1.0, y + r * 0.55, hex(0x8a6a58));
    dots(layer, hex(0xd8b8a0), &[(x + r * 0.4, y - r * 0.1), (x + r * 0.1, y + r * 0.1)]);
}

fn garlic(layer: &mut Layer, x: f64, y: f64, r: f64) {
    solid(
        layer,
        &sh_u(vec![
            sh_e(x - r * 0.45, y + r * 0.15, r * 0.62, r * 0.85),
            sh_e(x + r * 0.45, y + r * 0.15, r * 0.62, r * 0.85),
            sh_e(x, y, r * 0.7, r),
            sh_p(&[(x - 1.6, y - r * 0.6), (x + 0.3, y - r * 1.9), (x + 1.6, y - r * 0.6)]),
        ]),
        GARLIC,
        SolidOpts::default().no_spec().depth(1),
    );
    line(layer, x, y - r * 0.4, x, y + r * 0.8, hex(0xa07cb4));
    dots(
        layer,
        hex(0x9a6cb8),
        &[
            (x - r * 0.78, y - r * 0.1),
            (x - r * 0.84, y + r * 0.3),
            (x + r * 0.78, y - r * 0.1),
            (x + r * 0.84, y + r * 0.3),
        ],
    );
    dots(layer, hex(0xd8c8a0), &[(x - 1.0, y + r + 0.6), (x, y + r + 1.0), (x + 1.0, y + r + 0.6)]);
}

fn olive(layer: &mut Layer, x: f64, y: f64, r: f64) {
    solid(layer, &sh_cut(sh_c(x, y, r), sh_c(x, y, r * 0.45)), OLIVE, SolidOpts::default().no_spec().depth(1));
    layer.set(x - r * 0.6, y - r * 0.6, hex(0xe4e0f4));
}

fn dill(layer: &mut Layer, x: f64, y: f64, angle: f64, len: f64) {
    let stem = turn(x, y, angle, &[(0.0, 0.0), (len, 0.0)]);
    path(layer, ramp::LEAF[1], &stem);
    let mut i = 2.0;
    while i < len {
        let (bx, by) = turn(x, y, angle, &[(i, 0.0)])[0];
        let (ax, ay) = turn(x, y, angle, &[(i + 2.0, -3.4 + i * 0.12)])[0];
        let (cx, cy) = turn(x, y, angle, &[(i + 2.0, 3.4 - i * 0.12)])[0];
        line(layer, bx, by, ax, ay, ramp::LEAF[3]);
        line(layer, bx, by, cx, cy, ramp::LEAF[2]);
        layer.set(ax, ay, ramp::LEAF[4]);
        i += 2.0;
    }
}

fn bacon(layer: &mut Layer, x: f64, y: f64, w: i32, f: u8) {
    let cols = [ramp::SAUCE[3], hex(0xffd0b0), ramp::SAUCE[2], ramp::SAUCE[1]];
    for i in 0..=w {
        let cy = js_round(y + ((i + f as i32) as f64 * 0.7).sin() * 1.3) as f64;
        for (j, &color) in cols.iter().enumerate() {
            layer.set(x + i as f64, cy + j as f64 - 1.0, color);
        }
    }
}

fn tomato(layer: &mut Layer, x: f64, y: f64, r: f64) {
    solid(layer, &sh_e(x, y, r, r * 0.9), ramp::RED, SolidOpts::default().depth(1));
    leaf(layer, x, y - r * 0.8, r * 0.8, -2.4, ramp::LEAF);
    leaf(layer, x, y - r * 0.8, r * 0.8, -0.7, ramp::LEAF);
}

fn pepperoni(layer: &mut Layer, x: f64, y: f64, r: f64) {
    solid(layer, &sh_c(x, y, r), ramp::SAUCE, SolidOpts::default().depth(1));
    dots(layer, ramp::SAUCE[4], &[(x - 1.0, y - 1.0), (x + 1.0, y + 1.0)]);
    dots(layer, ramp::SAUCE[1], &[(x + 1.0, y - 1.0), (x - 1.0, y + 1.0)]);
}

fn dipper(p: &mut PixelCtx, x: f64, y: f64, f: u8) {
    let ff = f as f64;
    bloom(&mut p.light, x, y + 8.0, 7.0, hex(0xffc43a));
    solid(
        &mut p.s,
        &sh_l(2.4, &[(x + 3.0, y - 18.0), (x + 0.5, y - 2.0)]),
        ramp::WOOD,
        SolidOpts::default().depth(1).no_spec(),
    );
    solid(&mut p.s, &sh_e(x, y + 3.0, 4.0, 4.4), ramp::CHEESE, SolidOpts::default().depth(1));
    for dy in [1.5, 3.5, 5.5] {
        line(&mut p.s, x - 3.0, y + dy, x + 3.0, y + dy, ramp::CHEESE[1]);
    }
    line(&mut p.s, x, y + 7.0, x, y + 12.0 + ff, ramp::CHEESE[3]);
    line(&mut p.s, x - 1.0, y + 7.0, x - 1.0, y + 10.0, ramp::CHEESE[2]);
    solid(
        &mut p.s,
        &sh_e(x, y + 14.0 + ff, 1.8, 2.3),
        ramp::CHEESE,
        SolidOpts::default().depth(1).no_spec(),
    );
    sparkle(Some(&mut p.light), &mut p.front, x + 5.0, y - 2.0, 1, hex(0xfff6c0));
}

fn bottle(layer: &mut Layer, x: f64, y: f64, body: Ramp, label: Color) {
    solid(layer, &sh_r(x - 4.0, y, 8.0, 14.0), body, SolidOpts::default().depth(1).no_spec());
    solid(
        layer,
        &sh_p(&[(x - 4.0, y), (x + 4.0, y), (x + 2.0, y - 4.0), (x - 2.0, y - 4.0)]),
        body,
        SolidOpts::default().depth(1).no_spec(),
    );
    solid(layer, &sh_r(x - 1.0, y - 7.0, 2.0, 3.4), ramp::CREAM, SolidOpts::default().depth(1).no_spec());
    fill(layer, &sh_r(x - 3.0, y + 4.0, 6.0, 6.0), label);
    line(layer, x - 3.0, y + 2.0, x - 3.0, y + 12.0, body[4]);
}

fn smoke(layer: &mut Layer, x: f64, y: f64, f: u8) {
    let ff = f as f64;
    for (dx, dy, r, color) in [
        (0.0, 0.0, 1.4, hex(0xf6f0ff)),
        (1.2 - ff, -4.0, 1.7, hex(0xe0d2f8)),
        (-0.4 + ff, -8.0, 2.0, hex(0xc4acec)),
        (1.0, -12.0, 1.4, hex(0xa48ad0)),
    ] {
        fill(layer, &sh_c(x + dx, y + dy - ff, r), color);
    }
}

pub const CAT_ART_KEYS: &[&str] = &[
    "cat_raven",
    "cat_boomer",
    "cat_arya",
    "cat_sansa",
    "cat_eevee",
    "cat_scar",
    "cat_slinky",
    "cat_rosa",
    "cat_chichi",
];

pub fn scene_for(id: &str) -> Option<&'static str> {
    match id {
        "cat_raven" | "cat_slinky" => Some("oven"),
        "cat_boomer" | "cat_eevee" | "cat_rosa" => Some("basil"),
        "cat_arya" => Some("mozzarella"),
        "cat_sansa" | "cat_scar" => Some("marinara"),
        "cat_chichi" => Some("truffle"),
        _ => None,
    }
}

pub fn draw(id: &str, p: &mut PixelCtx, f: u8, _rand: &mut Seeded) -> bool {
    let ff = f as f64;
    match id {
        "cat_raven" => {
            for (y, x0, x1) in [(9.0, 2.0 - ff, 10.0), (14.0, 0.0, 7.0 + ff), (19.0, 3.0 - ff, 8.0)] {
                line(&mut p.back, x0, y, x1, y, hex(0xbfe4ff));
                p.back.set(x1 + 1.0, y, hex(0xffffff));
            }
            cat(
                p,
                f,
                CatOpts {
                    coat: "tux",
                    x: 20.0,
                    y: 1.0,
                    size: 0.9,
                    tail: false,
                    head: CatHeadOpts { ruff: 2.8, tufts: Tufts::Lynx, ..Default::default() },
                    behind: Some(Box::new(move |sl, _, _, _| {
                        plume(
                            sl,
                            fur("tux"),
                            &[
                                (27.0, 38.0),
                                (31.0, 37.5),
                                (34.5, 34.0),
                                (35.5 + ff, 29.0),
                                (34.5 + ff * 2.0, 24.5),
                            ],
                            &[2.8, 3.4, 4.0, 4.0, 3.0],
                            None,
                            3.0,
                        );
                    })),
                    ..Default::default()
                },
            );
            bottle(&mut p.s, 6.0, 25.0, ramp::WHITE, ramp::LEAF[2]);
            dots(&mut p.s, ramp::LEAF[4], &[(5.0, 29.0), (7.0, 31.0), (6.0, 33.0)]);
            bacon(&mut p.s, 2.0, 37.0, 12, f);
            dots(&mut p.front, hex(0xffffff), &[(5.0, 34.0 + ff), (10.0, 33.0 + ff), (12.0, 35.0 + ff)]);
            dill(&mut p.s, 31.0, 38.0, -1.2, 9.0);
            true
        }
        "cat_boomer" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "forest",
                    x: 18.0,
                    tail: false,
                    head: CatHeadOpts { ruff: 4.4, tufts: Tufts::Lynx, tabby: true, ..Default::default() },
                    behind: Some(Box::new(move |sl, _, _, _| {
                        plume(
                            sl,
                            fur("forest"),
                            &[
                                (24.0, 38.0),
                                (30.0, 37.0),
                                (35.0, 32.0),
                                (36.0 + ff, 25.0),
                                (33.0 + ff * 2.0, 18.0),
                            ],
                            &[4.0, 4.8, 5.4, 5.4, 4.0],
                            Some([hex(0x14090a), hex(0x2a1408), hex(0x4a2a12), hex(0x6a4424), hex(0xa07a44)]),
                            3.0,
                        );
                    })),
                    body: Some(Box::new(|sl, _, x, _| {
                        for d in [-1.0, 1.0] {
                            for (a, b) in [(8.6, 29.0), (9.6, 33.0), (10.0, 37.0)] {
                                line(sl, x + d * a, b, x + d * (a - 2.6), b + 1.0, hex(0x2a1408));
                            }
                        }
                    })),
                    ..Default::default()
                },
            );
            mushroom(&mut p.s, 5.0, 31.0, 3.4);
            mushroom(&mut p.s, 9.0, 35.0, 2.8);
            mushroom(&mut p.s, 2.0, 36.0, 2.2);
            true
        }
        "cat_arya" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "buff",
                    x: 22.0,
                    y: 1.0,
                    size: 0.94,
                    head: CatHeadOpts { mood: "fierce", ruff: 2.4, ..Default::default() },
                    ..Default::default()
                },
            );
            sword(&mut p.s, 8.0, 30.0, 3.0, 8.0 + ff, ramp::STEEL, ramp::GOLD, 2.0);
            solid(&mut p.s, &sh_e(8.6, 34.4, 3.0, 2.6), fur("buff"), SolidOpts::default().no_spec().depth(1));
            sparkle(Some(&mut p.light), &mut p.front, 3.0, 7.0 + ff, 2, hex(0xffffff));
            true
        }
        "cat_sansa" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "ginger",
                    x: 21.0,
                    size: 0.96,
                    tail: false,
                    head: CatHeadOpts { mood: "cute", ruff: 2.8, ..Default::default() },
                    behind: Some(Box::new(move |sl, _, _, _| {
                        plume(
                            sl,
                            fur("ginger"),
                            &[
                                (27.0, 38.0),
                                (32.0, 37.0),
                                (35.5, 33.0),
                                (36.0 + ff, 27.0),
                                (34.0 + ff * 2.0, 22.0),
                            ],
                            &[3.0, 3.6, 4.2, 4.2, 3.0],
                            None,
                            3.0,
                        );
                    })),
                    ..Default::default()
                },
            );
            dipper(p, 6.0, 19.0, f);
            pepperoni(&mut p.s, 33.0, 36.0, 3.0);
            leaf(&mut p.s, 29.0, 39.0, 6.0, -0.9, ramp::LEAF);
            true
        }
        "cat_eevee" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "van",
                    head_coat: Some("auburn"),
                    x: 20.0,
                    size: 0.94,
                    tail: false,
                    head: CatHeadOpts { mood: "cute", blaze: true, ..Default::default() },
                    behind: Some(Box::new(move |sl, _, _, _| {
                        plume(
                            sl,
                            fur("van"),
                            &[
                                (26.0, 38.0),
                                (31.0, 37.0),
                                (35.0, 33.0),
                                (36.0 + ff, 27.0),
                                (34.0 + ff * 2.0, 21.0),
                            ],
                            &[3.0, 3.5, 4.0, 4.0, 3.2],
                            Some(fur("auburn")),
                            3.0,
                        );
                    })),
                    ..Default::default()
                },
            );
            leaf(&mut p.s, 5.0, 36.0, 8.0, -0.5, ramp::LEAF);
            leaf(&mut p.s, 3.0, 31.0, 7.0, -1.1, ramp::LEAF);
            leaf(&mut p.s, 8.0, 38.0, 6.0, -0.1, ramp::LEAF);
            sparkle(Some(&mut p.light), &mut p.front, 7.0, 12.0 + ff, 2, hex(0xd4ffd0));
            sparkle(Some(&mut p.light), &mut p.front, 34.0, 8.0 - ff, 1, hex(0xfff6c0));
            sparkle(Some(&mut p.light), &mut p.front, 5.0, 24.0, 1, hex(0xbff0ff));
            true
        }
        "cat_scar" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "tabby",
                    x: 20.0,
                    size: 0.94,
                    head: CatHeadOpts { mood: "fierce", scar: true, tabby: true, ..Default::default() },
                    body: Some(Box::new(|sl, _, x, _| {
                        for d in [-1.0, 1.0] {
                            for (a, b) in [(7.0, 30.0), (8.4, 33.0), (9.0, 36.0)] {
                                line(sl, x + d * a, b, x + d * (a - 3.0), b + 1.0, hex(0x26201a));
                            }
                        }
                    })),
                    ..Default::default()
                },
            );
            olive(&mut p.s, 6.0, 32.0, 3.6);
            olive(&mut p.s, 11.0, 37.0, 3.0);
            olive(&mut p.s, 3.0, 38.0, 2.4);
            solid(&mut p.s, &sh_e(33.0, 35.0, 3.6, 3.2), ramp::RED, SolidOpts::default().depth(1));
            leaf(&mut p.s, 33.0, 31.0, 4.0, -1.2, ramp::LEAF);
            true
        }
        "cat_slinky" => {
            line(&mut p.s, 6.0, 0.0, 6.0, 24.0, hex(0xc8b498));
            for (gx, gy, gr) in [(6.0, 7.0, 3.4), (8.0, 15.0, 3.4), (5.0, 22.0, 3.2)] {
                garlic(&mut p.s, gx, gy, gr);
            }
            cat(
                p,
                f,
                CatOpts {
                    coat: "tux",
                    x: 22.0,
                    y: 1.0,
                    size: 0.78,
                    head: CatHeadOpts { mood: "cute", ear: 1.3, ..Default::default() },
                    ..Default::default()
                },
            );
            garlic(&mut p.s, 35.0, 36.0, 3.2);
            true
        }
        "cat_rosa" => {
            glow(Some(&mut p.light), &mut p.back, 20.0, 21.0, 16.0, hex(0xa8ffcc), 0.42);
            cat(
                p,
                f,
                CatOpts {
                    coat: "jet",
                    x: 20.0,
                    size: 0.92,
                    head: CatHeadOpts { mood: "calm", ..Default::default() },
                    ..Default::default()
                },
            );
            leaf(&mut p.s, 5.0, 36.0, 8.0, -0.5, ramp::LEAF);
            leaf(&mut p.s, 3.0, 31.0, 7.0, -1.1, ramp::LEAF);
            tomato(&mut p.s, 33.0, 35.0, 4.0);
            true
        }
        "cat_chichi" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "peach",
                    x: 18.0,
                    y: 1.0,
                    size: 0.84,
                    tail: false,
                    head: CatHeadOpts { mood: "happy", ..Default::default() },
                    behind: Some(Box::new(move |sl, _, _, _| {
                        plume(
                            sl,
                            fur("peach"),
                            &[
                                (23.0, 39.0),
                                (28.0, 38.5),
                                (32.0, 36.0),
                                (34.5 + ff, 31.5),
                                (34.5 + ff * 2.0, 27.0),
                                (32.5 + ff * 2.0, 24.0),
                            ],
                            &[2.6, 3.0, 3.3, 3.3, 3.0, 2.2],
                            None,
                            3.0,
                        );
                    })),
                    ..Default::default()
                },
            );
            bottle(&mut p.s, 6.0, 27.0, ramp::LEATHER, ramp::CREAM[3]);
            solid(&mut p.s, &sh_cut(sh_c(34.0, 36.0, 4.4), sh_c(34.0, 36.0, 2.0)), ramp::CRUST, SolidOpts::default().depth(1));
            dots(&mut p.s, ramp::CRUST[4], &[(31.0, 34.0), (32.0, 33.0)]);
            smoke(&mut p.front, 4.0, 19.0, f);
            dots(&mut p.s, hex(0xff5a2a), &[(5.0, 33.0), (5.0, 34.0), (6.0, 34.0)]);
            dots(&mut p.s, hex(0xffc83c), &[(5.0, 35.0), (6.0, 35.0), (6.0, 36.0)]);
            true
        }
        _ => false,
    }
}
